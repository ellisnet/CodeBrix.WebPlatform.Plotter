//! Groups "robustness" and "robustness-clipboard": the view's robustness in the browser (the
//! wheel over the title, the keys "+" "=" "-", a cancelled drag, the hover tracker after a key pan and over an axis,
//! a canvas made again for the same model, a plot on a part of its canvas, a tracker look that calls its layer, the
//! clipboard on a page that has none). `?only=robustness-clipboard` runs the clipboard check alone - it needs no GPU, so
//! it can be run from an address that is not a secure context, where the browser offers no clipboard.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use codebrix_plotter::browser::PlotLayer;
use codebrix_plotter::{DelegatePlotCommand, PlotController, PlotView, PlotterKey, PlotterKeyEventArgs, PlotterRect, SharedPlotModel};
use codebrix_webgpu::{CanvasInput, ModifierKeys, PointerButton, PointerButtons, PointerKind};
use codebrix_webgpu_animation::text::FontRegistry;
use wasm_bindgen::JsCast;

use super::{verdict, wait_for, Report, Shown, Stage, CANVAS_ID, CURRENT, LAYER};
use crate::pages::interaction::interaction_model;
use crate::web;

const NONE: ModifierKeys = ModifierKeys::NONE;
const SHIFT: ModifierKeys = ModifierKeys { shift: true, ctrl: false, alt: false, meta: false };

fn mouse_move(x: f64, y: f64, pressed: bool, modifiers: ModifierKeys) -> CanvasInput {
    let buttons = if pressed { PointerButtons::PRIMARY } else { PointerButtons::NONE };
    CanvasInput::PointerMove { x, y, dx: 0.0, dy: 0.0, pressed, pointer_id: 1, buttons, kind: PointerKind::Mouse, modifiers, movement_x: 0.0, movement_y: 0.0, pointer_locked: false }
}

fn x_span(model: &SharedPlotModel) -> f64 {
    model.read(|m| m.axes[0].common().actual_maximum() - m.axes[0].common().actual_minimum())
}

async fn rebuilt(layer: &PlotLayer, scenes_before: u64) -> bool {
    wait_for(3.0, || layer.stats().scenes_built > scenes_before && !layer.model().is_invalidated()).await
}

/// A synthetic DOM event on the canvas through its real listeners; true when one prevented its default.
fn dispatch(event: &web_sys::Event) -> Option<bool> {
    let canvas = web::element(CANVAS_ID)?;
    canvas.dispatch_event(event).ok()?;
    Some(event.default_prevented())
}

/// A wheel turn at (x, y) in the canvas's own coordinates (CSS pixels from its top left).
fn wheel_prevented_at(x: f64, y: f64) -> Option<bool> {
    let rect = web::element(CANVAS_ID)?.get_bounding_client_rect();
    let init = web_sys::WheelEventInit::new();
    init.set_delta_y(-100.0);
    init.set_client_x((rect.left() + x).round() as i32);
    init.set_client_y((rect.top() + y).round() as i32);
    init.set_bubbles(true);
    init.set_cancelable(true);
    let event = web_sys::WheelEvent::new_with_event_init_dict("wheel", &init).ok()?;
    dispatch(event.unchecked_ref())
}

/// A key press on the canvas as the browser sends it (key, code, Shift).
fn key_prevented(code: &str, key: &str, shift: bool) -> Option<bool> {
    let init = web_sys::KeyboardEventInit::new();
    init.set_code(code);
    init.set_key(key);
    init.set_shift_key(shift);
    init.set_bubbles(true);
    init.set_cancelable(true);
    let event = web_sys::KeyboardEvent::new_with_keyboard_event_init_dict("keydown", &init).ok()?;
    dispatch(event.unchecked_ref())
}

/// Runs the groups the page's `?only=` asks for.
pub async fn run(report: &mut Report, stage: Stage) {
    if report.wants("robustness") {
        gpu_checks(report, stage).await;
    }
    if report.wants("robustness-clipboard") {
        clipboard_check(report).await;
    }
}

async fn gpu_checks(report: &mut Report, mut stage: Stage) {
    let Some((layer, model)) = stage.show(interaction_model(), Some(PlotController::new())).await else {
        report.check("robustness: plot drawn", Err("no frame was drawn within 8 s (is WebGPU available?)".to_string()));
        return;
    };
    let area = layer.client_area();
    let pa = model.read(|m| m.plot_area());
    let (cx, cy) = (pa.left + pa.width / 2.0, pa.top + pa.height / 2.0);

    // The wheel is claimed only where it would zoom.
    let corner = wheel_prevented_at(area.left + 2.0, area.top + 2.0);
    let middle = wheel_prevented_at(cx, cy);
    report.check(
        "robustness: the wheel over the padding / title corner is left to the page, over the plot it is not",
        verdict(corner == Some(false) && middle == Some(true), format!("corner (2, 2) prevented {corner:?}; plot area's middle prevented {middle:?}; plot area {pa:?}")),
    );

    // "+" (Shift + Equal), "=" and "-" through the canvas's real key listener.
    let mut lines = Vec::new();
    let mut ok = true;
    for (code, key, shift, zooms_in) in [("Equal", "+", true, true), ("Equal", "=", false, true), ("NumpadAdd", "+", false, true), ("Minus", "-", false, false)] {
        let scenes = layer.stats().scenes_built;
        let before = x_span(&model);
        let prevented = key_prevented(code, key, shift);
        let drew = rebuilt(&layer, scenes).await;
        let after = x_span(&model);
        let right = prevented == Some(true) && drew && (after < before) == zooms_in && after != before;
        ok &= right;
        lines.push(format!("{key:?} {code}{}: prevented {prevented:?}, span {before:.4} -> {after:.4}", if shift { " + Shift" } else { "" }));
    }
    report.check("robustness: '+' (Shift + Equal), '=', keypad '+' zoom in and '-' zooms out, kept from the page", verdict(ok, lines.join("; ")));

    // A cancelled Shift + drag zooms nothing.
    let scenes = layer.stats().scenes_built;
    let before = x_span(&model);
    layer.handle_input(&CanvasInput::PointerDown { x: cx - 100.0, y: cy - 80.0, pointer_id: 1, button: PointerButton::Primary, buttons: PointerButtons::PRIMARY, kind: PointerKind::Mouse, modifiers: SHIFT, tap_count: 1 });
    layer.handle_input(&mouse_move(cx + 100.0, cy + 80.0, true, SHIFT));
    let shown = layer.zoom_rectangle().is_some();
    layer.handle_input(&CanvasInput::PointerUp { x: cx + 100.0, y: cy + 80.0, pointer_id: 1, button: PointerButton::Other, buttons: PointerButtons::NONE, kind: PointerKind::Mouse, modifiers: NONE, cancelled: true });
    web::sleep_ms(200.0).await;
    let after = x_span(&model);
    report.check(
        "robustness: a cancelled Shift + drag hides its rectangle and zooms nothing",
        verdict(shown && layer.zoom_rectangle().is_none() && after == before, format!("rectangle shown {shown}, hidden after {}; span {before} -> {after}; scenes {} -> {}", layer.zoom_rectangle().is_none(), scenes, layer.stats().scenes_built)),
    );

    // Back to the whole view (the key zooms above moved (5, sin 5) off the canvas).
    let scenes = layer.stats().scenes_built;
    layer.handle_input(&CanvasInput::KeyDown { key: "a".into(), code: "KeyA".into(), repeat: false, modifiers: NONE });
    rebuilt(&layer, scenes).await;

    // A tracker look that calls its layer.
    let looks = Rc::new(Cell::new(0u32));
    let (count, me) = (looks.clone(), layer.clone());
    layer.set_tracker_look(Some(Rc::new(move |rc, hit, ctx| {
        let _ = me.client_area();
        let _ = me.tracker();
        count.set(count.get() + 1);
        codebrix_plotter::browser::draw_default_tracker(rc, hit, ctx);
    })));
    let (tx, ty) = model.read(|m| (m.axes[0].transform(5.0), m.axes[1].transform(5f64.sin())));
    layer.handle_input(&mouse_move(tx, ty, false, NONE));
    let drawn = wait_for(2.0, || looks.get() > 0 && layer.scene_stats().1.texts > 0).await;
    report.check("robustness: a tracker look that calls its own layer draws (no panic)", verdict(drawn, format!("look ran {} times; overlay texts {}", looks.get(), layer.scene_stats().1.texts)));
    layer.set_tracker_look(None);

    // The hover tracker after a key pan, and over an axis.
    let shown = layer.tracker();
    let scenes = layer.stats().scenes_built;
    layer.handle_input(&CanvasInput::KeyDown { key: "ArrowLeft".into(), code: "ArrowLeft".into(), repeat: false, modifiers: NONE });
    let drew = rebuilt(&layer, scenes).await;
    web::sleep_ms(100.0).await;
    let after = layer.tracker();
    let moved_on = after.as_ref().is_none_or(|t| Some(t.data_point) != shown.as_ref().map(|s| s.data_point));
    layer.handle_input(&mouse_move(pa.left - 4.0, ty, false, NONE));
    let over_axis = layer.tracker();
    layer.pointer_left();
    report.check(
        "robustness: the hover tracker looks again after a key pan, and hides over an axis",
        verdict(shown.is_some() && drew && moved_on && over_axis.is_none(), format!("before {:?}; after the pan {:?}; over the axis {:?}", shown.map(|t| t.data_point), after.map(|t| t.data_point), over_axis.map(|t| t.data_point))),
    );

    // The same plot on a part of its canvas (the renderer's targets follow the drawing).
    let frames = layer.stats().frames_drawn;
    layer.set_area(Some(PlotterRect::new(40.0, 30.0, 420.0, 300.0)));
    let drew = wait_for(3.0, || layer.stats().frames_drawn > frames && layer.client_area().width == 420.0).await;
    let sized = layer.uses_content_sized_targets();
    let error = layer.last_plot_error();
    layer.set_area(None);
    let frames = layer.stats().frames_drawn;
    let back = wait_for(3.0, || layer.stats().frames_drawn > frames).await;
    report.check(
        "robustness: a plot on a part of its canvas draws with content-sized targets, and back on the whole canvas",
        verdict(drew && sized && error.is_none() && back && !layer.uses_content_sized_targets(), format!("drew {drew}, content-sized {sized}, plot error {error:?}, back {back}")),
    );

    // The canvas made again (a page change) for the SAME model keeps the model's redraw request.
    let controller = layer.controller();
    LAYER.with(|l| *l.borrow_mut() = None);
    CURRENT.with(|c| *c.borrow_mut() = Some(Shown { model: model.clone(), controller }));
    let mut counter = stage.counter;
    counter += 1;
    let mounted = wait_for(8.0, || LAYER.with(|l| l.borrow().as_ref().is_some_and(|n| n.stats().frames_drawn > 0))).await;
    web::sleep_ms(300.0).await;
    let new_layer = LAYER.with(|l| l.borrow().clone());
    let requests = model.redraw_request_count();
    let (frames, scenes) = new_layer.as_ref().map_or((0, 0), |n| (n.stats().frames_drawn, n.stats().scenes_built));
    model.invalidate_plot(false);
    let woke = match &new_layer {
        Some(n) => wait_for(2.0, || n.stats().frames_drawn > frames && n.stats().scenes_built > scenes).await,
        None => false,
    };
    report.check(
        "robustness: a canvas made again for the same model keeps its redraw request (an idle canvas still wakes)",
        verdict(mounted && requests == 1 && woke, format!("new canvas drew {mounted}; the model's redraw requests {requests}; woke on invalidate_plot {woke}")),
    );
    let _ = RefCell::new(());
}

/// Text for the clipboard on a page whose browser offers none (an insecure address) is refused with a
/// reason instead of throwing into the WebAssembly (which would end the self-test here, without its DONE line).
async fn clipboard_check(report: &mut Report) {
    let secure = js_sys::Reflect::get(&web::window(), &"isSecureContext".into()).ok().and_then(|v| v.as_bool()).unwrap_or(false);
    let has_clipboard = js_sys::Reflect::get(&web::window().navigator(), &"clipboard".into()).is_ok_and(|c| !c.is_undefined());
    let mut controller = PlotController::without_bindings();
    controller.bind_key_down(
        PlotterKey::C,
        DelegatePlotCommand::new("CopyText", |view: &mut dyn PlotView, _c: &mut PlotController, args: &mut PlotterKeyEventArgs| {
            view.set_clipboard_text("plot text");
            args.handled = true;
        }),
    );
    let layer = PlotLayer::interactive(SharedPlotModel::new(interaction_model()), FontRegistry::new(), controller);
    let handled = layer.handle_input(&CanvasInput::KeyDown { key: "c".into(), code: "KeyC".into(), repeat: false, modifiers: NONE });
    web::sleep_ms(300.0).await;
    let error = codebrix_plotter::browser::last_clipboard_error();
    let right = handled && if has_clipboard { true } else { error.as_deref().is_some_and(|e| e.contains("navigator.clipboard is missing")) };
    report.check(
        "robustness: clipboard text on this page is taken or refused with a reason (never thrown)",
        verdict(right, format!("secure context {secure}; navigator.clipboard present {has_clipboard}; handled {handled}; refusal {error:?}")),
    );
}
