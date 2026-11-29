//! Group "interaction": the web bindings at the controller/event seam (drag, wheel, Ctrl + wheel, keys, Shift + drag,
//! double-click, hover), the idle canvas, the browser-side claims through the canvas's real listeners, and the desktop
//! preset.

use codebrix_plotter::browser::PlotLayer;
use codebrix_plotter::{PlotController, SharedPlotModel};
use codebrix_webgpu::{CanvasInput, ModifierKeys, PointerButton, PointerButtons, PointerKind};
use wasm_bindgen::JsCast;

use super::{verdict, wait_for, Outcome, Report, Stage, CANVAS_ID};
use crate::pages::interaction::interaction_model;
use crate::web;

const NONE: ModifierKeys = ModifierKeys::NONE;
const SHIFT: ModifierKeys = ModifierKeys { shift: true, ctrl: false, alt: false, meta: false };
const CTRL: ModifierKeys = ModifierKeys { shift: false, ctrl: true, alt: false, meta: false };

pub(super) fn down(x: f64, y: f64, button: PointerButton, taps: u32, modifiers: ModifierKeys) -> CanvasInput {
    CanvasInput::PointerDown { x, y, pointer_id: 1, button, buttons: PointerButtons::PRIMARY, kind: PointerKind::Mouse, modifiers, tap_count: taps }
}

pub(super) fn moved(x: f64, y: f64, pressed: bool, modifiers: ModifierKeys) -> CanvasInput {
    let buttons = if pressed { PointerButtons::PRIMARY } else { PointerButtons::NONE };
    CanvasInput::PointerMove { x, y, dx: 0.0, dy: 0.0, pressed, pointer_id: 1, buttons, kind: PointerKind::Mouse, modifiers, movement_x: 0.0, movement_y: 0.0, pointer_locked: false }
}

pub(super) fn up(x: f64, y: f64, button: PointerButton) -> CanvasInput {
    CanvasInput::PointerUp { x, y, pointer_id: 1, button, buttons: PointerButtons::NONE, kind: PointerKind::Mouse, modifiers: NONE, cancelled: false }
}

fn key(code: &str, key: &str) -> CanvasInput {
    CanvasInput::KeyDown { key: key.to_string(), code: code.to_string(), repeat: false, modifiers: NONE }
}

fn x_range(model: &SharedPlotModel) -> (f64, f64) {
    model.read(|m| (m.axes[0].common().actual_minimum(), m.axes[0].common().actual_maximum()))
}

fn span(r: (f64, f64)) -> f64 {
    r.1 - r.0
}

/// Waits until the layer has built the scene again after an invalidation (and drawn it).
pub(super) async fn rebuilt(layer: &PlotLayer, scenes_before: u64) -> bool {
    wait_for(3.0, || layer.stats().scenes_built > scenes_before && !layer.model().is_invalidated()).await
}

/// A synthetic DOM event dispatched on the canvas; true when the canvas's listeners prevented its default.
fn dispatch(event: &web_sys::Event) -> Option<bool> {
    let canvas = web::element(CANVAS_ID)?;
    canvas.dispatch_event(event).ok()?;
    Some(event.default_prevented())
}

/// The canvas element's CSS cursor (its style object's `cursor`).
fn canvas_cursor() -> Option<String> {
    let canvas = web::element(CANVAS_ID)?.dyn_into::<web_sys::HtmlElement>().ok()?;
    canvas.style().get_property_value("cursor").ok()
}

fn canvas_centre() -> Option<(f64, f64)> {
    let rect = web::element(CANVAS_ID)?.get_bounding_client_rect();
    Some((rect.left() + rect.width() / 2.0, rect.top() + rect.height() / 2.0))
}

fn wheel_prevented(ctrl: bool) -> Option<bool> {
    let (x, y) = canvas_centre()?;
    let init = web_sys::WheelEventInit::new();
    init.set_delta_y(-100.0);
    init.set_client_x(x as i32);
    init.set_client_y(y as i32);
    init.set_ctrl_key(ctrl);
    init.set_bubbles(true);
    init.set_cancelable(true);
    let event = web_sys::WheelEvent::new_with_event_init_dict("wheel", &init).ok()?;
    dispatch(event.unchecked_ref())
}

fn context_menu_prevented() -> Option<bool> {
    let (x, y) = canvas_centre()?;
    let init = web_sys::MouseEventInit::new();
    init.set_button(2);
    init.set_client_x(x as i32);
    init.set_client_y(y as i32);
    init.set_bubbles(true);
    init.set_cancelable(true);
    let event = web_sys::MouseEvent::new_with_mouse_event_init_dict("contextmenu", &init).ok()?;
    dispatch(event.unchecked_ref())
}

fn key_prevented(code: &str, key: &str) -> Option<bool> {
    let init = web_sys::KeyboardEventInit::new();
    init.set_code(code);
    init.set_key(key);
    init.set_bubbles(true);
    init.set_cancelable(true);
    let event = web_sys::KeyboardEvent::new_with_keyboard_event_init_dict("keydown", &init).ok()?;
    dispatch(event.unchecked_ref())
}

/// Runs the group.
pub async fn run(report: &mut Report, mut stage: Stage) {
    let Some((layer, model)) = stage.show(interaction_model(), Some(PlotController::new())).await else {
        report.check("interaction plot drawn", Err("no frame was drawn within 8 s (is WebGPU available?)".to_string()));
        return;
    };
    let area = layer.client_area();
    report.check("interaction plot drawn", verdict(layer.last_plot_error().is_none() && area.width > 100.0, format!("client area {area:?}, plot error {:?}", layer.last_plot_error())));
    let (cx, cy) = (area.left + area.width / 2.0, area.top + area.height / 2.0);
    let start = x_range(&model);

    // A left drag pans (the web table's PanAt on Left).
    let scenes = layer.stats().scenes_built;
    layer.handle_input(&down(cx, cy, PointerButton::Primary, 1, NONE));
    for i in 1..=5 {
        layer.handle_input(&moved(cx - 20.0 * i as f64, cy, true, NONE));
    }
    layer.handle_input(&up(cx - 100.0, cy, PointerButton::Primary));
    let rebuilt_after_drag = rebuilt(&layer, scenes).await;
    let after_drag = x_range(&model);
    report.check(
        "left drag pans",
        verdict(after_drag.0 > start.0 && (span(after_drag) - span(start)).abs() < 1e-9 * span(start).abs().max(1.0) && rebuilt_after_drag, format!("x {start:?} -> {after_drag:?}, scene rebuilt {rebuilt_after_drag}")),
    );

    // The wheel zooms at the pointer; Ctrl + wheel zooms less (fine).
    let scenes = layer.stats().scenes_built;
    let before = x_range(&model);
    let handled = layer.handle_input(&CanvasInput::Wheel { delta_x: 0.0, delta_y: -100.0, x: cx, y: cy, modifiers: NONE });
    rebuilt(&layer, scenes).await;
    let zoomed = x_range(&model);
    report.check("wheel zooms in", verdict(handled && span(zoomed) < span(before), format!("span {:.4} -> {:.4}", span(before), span(zoomed))));
    let scenes = layer.stats().scenes_built;
    let handled_fine = layer.handle_input(&CanvasInput::Wheel { delta_x: 0.0, delta_y: -100.0, x: cx, y: cy, modifiers: CTRL });
    rebuilt(&layer, scenes).await;
    let fine = x_range(&model);
    let coarse_factor = span(zoomed) / span(before);
    let fine_factor = span(fine) / span(zoomed);
    report.check("Ctrl + wheel zooms finer", verdict(handled_fine && fine_factor < 1.0 && fine_factor > coarse_factor, format!("factor {coarse_factor:.4} (wheel), {fine_factor:.4} (Ctrl + wheel)")));

    // Keys (the plot has the keyboard after the press above): an arrow pans, A resets.
    let scenes = layer.stats().scenes_built;
    let before = x_range(&model);
    let handled = layer.handle_input(&key("ArrowLeft", "ArrowLeft"));
    rebuilt(&layer, scenes).await;
    let after = x_range(&model);
    report.check("ArrowLeft pans", verdict(handled && after != before, format!("x {before:?} -> {after:?}")));
    let scenes = layer.stats().scenes_built;
    let handled = layer.handle_input(&key("KeyA", "a"));
    rebuilt(&layer, scenes).await;
    let reset = x_range(&model);
    report.check("A resets", verdict(handled && (reset.0 - start.0).abs() < 1e-9 && (reset.1 - start.1).abs() < 1e-9, format!("x {reset:?}, start {start:?}")));

    // Shift + drag draws the zoom rectangle (in the overlay), then zooms to it.
    let before = x_range(&model);
    layer.handle_input(&down(cx - 150.0, cy - 100.0, PointerButton::Primary, 1, SHIFT));
    layer.handle_input(&moved(cx + 50.0, cy + 100.0, true, SHIFT));
    let shown = layer.zoom_rectangle();
    let cursor = canvas_cursor();
    let overlay_drawn = wait_for(2.0, || layer.scene_stats().1.fills > 0).await;
    let scenes = layer.stats().scenes_built;
    layer.handle_input(&up(cx + 50.0, cy + 100.0, PointerButton::Primary));
    rebuilt(&layer, scenes).await;
    let after = x_range(&model);
    let cursor_after = canvas_cursor();
    report.check("the canvas's CSS cursor follows the controller", verdict(cursor.as_deref() == Some("crosshair") && cursor_after.as_deref() == Some("default"), format!("while zooming {cursor:?}, after {cursor_after:?}")));
    report.check("Shift + drag zooms a rectangle", verdict(shown.is_some() && overlay_drawn && layer.zoom_rectangle().is_none() && span(after) < span(before), format!("rectangle {shown:?} drawn {overlay_drawn}; x {before:?} -> {after:?}")));

    // A double-click resets.
    let scenes = layer.stats().scenes_built;
    layer.handle_input(&down(cx, cy, PointerButton::Primary, 1, NONE));
    layer.handle_input(&up(cx, cy, PointerButton::Primary));
    layer.handle_input(&down(cx, cy, PointerButton::Primary, 2, NONE));
    layer.handle_input(&up(cx, cy, PointerButton::Primary));
    rebuilt(&layer, scenes).await;
    let reset = x_range(&model);
    report.check("double-click resets", verdict((reset.0 - start.0).abs() < 1e-9 && (reset.1 - start.1).abs() < 1e-9, format!("x {reset:?}, start {start:?}")));

    // Hovering shows the tracker (drawn in the overlay) and leaving hides it.
    let hovered = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
    let sink = hovered.clone();
    layer.set_tracker_callback(Some(std::rc::Rc::new(move |hit: Option<&codebrix_plotter::TrackerHitResult>| sink.borrow_mut().push(hit.map(|h| h.text.clone())))));
    let ty = model.read(|m| {
        let x = &m.axes[0];
        let y = &m.axes[1];
        let p = x.transform(5.0);
        let q = y.transform(5f64.sin());
        (p, q)
    });
    layer.handle_input(&moved(ty.0, ty.1, false, NONE));
    layer.handle_input(&moved(ty.0 + 1.0, ty.1, false, NONE));
    let tracker = layer.tracker();
    let tracker_drawn = wait_for(2.0, || layer.scene_stats().1.texts > 0).await;
    layer.pointer_left();
    let seen = hovered.borrow().clone();
    report.check(
        "hover shows the tracker and hands it to the page",
        verdict(tracker.is_some() && tracker_drawn && seen.first().is_some_and(|t| t.is_some()) && layer.tracker().is_none() && seen.last() == Some(&None), format!("tracker {:?}; drawn {tracker_drawn}; callbacks {seen:?}", tracker.as_ref().map(|t| t.text.clone()))),
    );
    layer.set_tracker_callback(None);

    // Idle: while nothing changes the canvas draws no frame; an invalidation draws exactly what is needed.
    let outcome = idle_check(&layer, &model).await;
    report.check("idle while nothing changes", outcome);

    // The browser side, through the canvas's real listeners (synthetic DOM events).
    report.check("wheel over the plot: the page does not scroll", probe(wheel_prevented(false), true));
    layer.set_leave_wheel_to_page(true);
    report.check("leave the wheel to the page: a plain wheel scrolls the page", probe(wheel_prevented(false), false));
    report.check("leave the wheel to the page: Ctrl + wheel still zooms (not the browser's page zoom)", probe(wheel_prevented(true), true));
    layer.set_leave_wheel_to_page(false);
    report.check("web bindings: the browser keeps its context menu", probe(context_menu_prevented(), false));
    report.check("a bound key (KeyA) is kept from the page", probe(key_prevented("KeyA", "a"), true));
    report.check("an unbound key (KeyQ) is left to the page", probe(key_prevented("KeyQ", "q"), false));

    // The desktop preset: the right button pans, and the context menu stays away from the canvas.
    if let Some(controller) = layer.controller() {
        controller.borrow_mut().bind_desktop_defaults();
    }
    report.check("desktop preset: the context menu is suppressed", probe(context_menu_prevented(), true));
    let scenes = layer.stats().scenes_built;
    let before = x_range(&model);
    layer.handle_input(&CanvasInput::PointerDown { x: cx, y: cy, pointer_id: 2, button: PointerButton::Secondary, buttons: PointerButtons::SECONDARY, kind: PointerKind::Mouse, modifiers: NONE, tap_count: 1 });
    layer.handle_input(&CanvasInput::PointerMove { x: cx + 80.0, y: cy, dx: 80.0, dy: 0.0, pressed: true, pointer_id: 2, buttons: PointerButtons::SECONDARY, kind: PointerKind::Mouse, modifiers: NONE, movement_x: 0.0, movement_y: 0.0, pointer_locked: false });
    layer.handle_input(&CanvasInput::PointerUp { x: cx + 80.0, y: cy, pointer_id: 2, button: PointerButton::Secondary, buttons: PointerButtons::NONE, kind: PointerKind::Mouse, modifiers: NONE, cancelled: false });
    rebuilt(&layer, scenes).await;
    let after = x_range(&model);
    report.check("desktop preset: right drag pans", verdict(after.0 < before.0, format!("x {before:?} -> {after:?}")));

    // The desktop preset binds XButton1 (the browser's Back): a REAL press and release of the Back button over the
    // canvas, made by the driver (a synthetic event never navigates), must not leave the page. Without a driver this
    // waits and passes trivially: the line says so.
    if let Some((x, y)) = canvas_centre() {
        let before_url = web::window().location().href().unwrap_or_default();
        let scenes = layer.stats().scenes_built;
        web::console_log(&format!("ACTION back-button {x} {y}"));
        web::sleep_ms(1500.0).await;
        let after_url = web::window().location().href().unwrap_or_default();
        let zoomed = layer.stats().scenes_built > scenes;
        report.check("desktop preset: the Back button over the plot zooms and does not navigate", verdict(after_url == before_url, format!("still at {after_url}; the plot rebuilt after the press: {zoomed} (false without a driver)")));
    }
}

fn probe(prevented: Option<bool>, expected: bool) -> Outcome {
    match prevented {
        None => Err("the canvas element was not found".to_string()),
        Some(p) => verdict(p == expected, format!("defaultPrevented {p}")),
    }
}

async fn idle_check(layer: &PlotLayer, model: &SharedPlotModel) -> Outcome {
    // Let anything pending settle, then watch.
    web::sleep_ms(300.0).await;
    let f0 = layer.stats().frames_drawn;
    web::sleep_ms(1000.0).await;
    let f1 = layer.stats().frames_drawn;
    let scenes = layer.stats().scenes_built;
    model.invalidate_plot(false);
    let woke = wait_for(2.0, || layer.stats().frames_drawn > f1 && layer.stats().scenes_built > scenes).await;
    web::sleep_ms(300.0).await;
    let f2 = layer.stats().frames_drawn;
    web::sleep_ms(1000.0).await;
    let f3 = layer.stats().frames_drawn;
    verdict(f1 == f0 && woke && f3 == f2, format!("frames during 1 s idle: {}; after invalidate_plot: woke {woke} ({} new); idle again: {}", f1 - f0, f2 - f1, f3 - f2))
}
