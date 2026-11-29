//! Robustness of the view: a cancelled pointer, redraw requests, re-entrant tracker looks, the
//! wheel claimed only where it acts, symbol keys, thin fills, the layer's lifetime, the clipboard,
//! the hover tracker after a change, the keyboard among several plots, content-sized targets.

use std::any::Any;
use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};

use codebrix_webgpu::{CanvasInput, CanvasLayers, CanvasRenderer, ModifierKeys, PointerButton, PointerButtons, PointerKind};
use codebrix_webgpu_animation::text::FontRegistry;

use super::*;
use crate::axes::{AxisPosition, LinearAxis};
use crate::series::{LineSeries, ScatterPoint, ScatterSeries};
use crate::{DataPoint, ElementTag, PlotController, PlotModel, PlotterRect, ScreenPoint, SharedPlotModel, TrackerHitResult};

fn fonts() -> FontRegistry {
    let fonts = FontRegistry::new();
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../../tests/CodeBrix.WebPlatform.Plotter.Tests/Fonts/Roboto/Roboto.ttf");
    if let Ok(bytes) = std::fs::read(path) {
        fonts.register_font(bytes, Some("Roboto")).unwrap();
    } else {
        println!("NOTE: no test font beside the crate; text is not drawn ({path})");
    }
    fonts
}

fn line_model() -> SharedPlotModel {
    let mut m = PlotModel::new();
    m.axes.push(LinearAxis::new(AxisPosition::Bottom));
    m.axes.push(LinearAxis::new(AxisPosition::Left));
    m.series.push(LineSeries::from_points((0..=100).map(|i| DataPoint::new(i as f64 * 0.1, (i as f64 * 0.1).sin()))));
    SharedPlotModel::new(m)
}

fn down(x: f64, y: f64, kind: PointerKind, id: i32, modifiers: ModifierKeys) -> CanvasInput {
    CanvasInput::PointerDown { x, y, pointer_id: id, button: PointerButton::Primary, buttons: PointerButtons::PRIMARY, kind, modifiers, tap_count: 1 }
}

fn moved(x: f64, y: f64, pressed: bool, kind: PointerKind, id: i32) -> CanvasInput {
    let buttons = if pressed { PointerButtons::PRIMARY } else { PointerButtons::NONE };
    CanvasInput::PointerMove { x, y, dx: 0.0, dy: 0.0, pressed, pointer_id: id, buttons, kind, modifiers: ModifierKeys::NONE, movement_x: 0.0, movement_y: 0.0, pointer_locked: false }
}

fn up(x: f64, y: f64, kind: PointerKind, id: i32, cancelled: bool) -> CanvasInput {
    CanvasInput::PointerUp { x, y, pointer_id: id, button: if cancelled { PointerButton::Other } else { PointerButton::Primary }, buttons: PointerButtons::NONE, kind, modifiers: ModifierKeys::NONE, cancelled }
}

fn key(key: &str, code: &str, modifiers: ModifierKeys) -> CanvasInput {
    CanvasInput::KeyDown { key: key.into(), code: code.into(), repeat: false, modifiers }
}

const SHIFT: ModifierKeys = ModifierKeys { ctrl: false, shift: true, alt: false, meta: false };
const CTRL: ModifierKeys = ModifierKeys { ctrl: true, shift: false, alt: false, meta: false };

fn x_range(model: &SharedPlotModel) -> (f64, f64) {
    model.read(|m| (m.axes[0].common().actual_minimum(), m.axes[0].common().actual_maximum()))
}

fn screen(model: &SharedPlotModel, x: f64, y: f64) -> ScreenPoint {
    model.read(|m| m.axes[0].transform_xy(x, y, &m.axes[1]))
}

// ---- a cancelled drag ---------------------------------------------------------------------------

#[test]
fn a_cancelled_shift_drag_zooms_nothing_and_hides_its_rectangle() {
    let model = line_model();
    let layer = PlotLayer::interactive(model.clone(), fonts(), PlotController::new());
    layer.build_scenes(800.0, 500.0, 1.0);
    let before = x_range(&model);
    layer.handle_input(&down(200.0, 150.0, PointerKind::Mouse, 1, SHIFT));
    layer.handle_input(&moved(400.0, 300.0, true, PointerKind::Mouse, 1));
    assert!(layer.zoom_rectangle().is_some());
    layer.handle_input(&up(400.0, 300.0, PointerKind::Mouse, 1, true));
    layer.build_scenes(800.0, 500.0, 1.0);
    assert_eq!(x_range(&model), before, "before the fix: the cancelled drag zoomed");
    assert_eq!(layer.zoom_rectangle(), None);
    assert_eq!(layer.cursor(), crate::CursorType::Default);
    // The same drag released normally still zooms.
    layer.handle_input(&down(200.0, 150.0, PointerKind::Mouse, 1, SHIFT));
    layer.handle_input(&moved(400.0, 300.0, true, PointerKind::Mouse, 1));
    layer.handle_input(&up(400.0, 300.0, PointerKind::Mouse, 1, false));
    assert_ne!(x_range(&model), before);
}

#[test]
fn a_cancelled_touch_ends_the_touch_gesture_and_hides_its_tracker() {
    let model = line_model();
    let layer = PlotLayer::interactive(model.clone(), fonts(), PlotController::new());
    layer.build_scenes(800.0, 500.0, 1.0);
    let p = screen(&model, 5.0, 5f64.sin());
    layer.handle_input(&down(p.x, p.y, PointerKind::Touch, 9, ModifierKeys::NONE));
    assert!(layer.tracker().is_some(), "a tap shows the tracker");
    layer.handle_input(&up(p.x, p.y, PointerKind::Touch, 9, true));
    assert!(layer.tracker().is_none());
    assert_eq!(layer.controller().unwrap().borrow().touch_manipulator_count(), 0);
    let before = x_range(&model);
    layer.handle_input(&moved(p.x - 100.0, p.y, true, PointerKind::Touch, 9));
    assert_eq!(x_range(&model), before, "the cancelled finger's moves are not the plot's");
}

// ---- redraw requests of several views -----------------------------------------------------------

#[test]
fn detaching_one_view_keeps_the_other_views_redraw_request() {
    let model = line_model();
    let a = PlotLayer::new(model.clone(), fonts());
    let b = PlotLayer::new(model.clone(), fonts());
    let la = CanvasLayers::single(a.handle());
    let lb = CanvasLayers::single(b.handle());
    a.attach(&la);
    b.attach(&lb); // the new view (the next page) attaches
    a.detach(); // the old view unmounts afterwards
    assert!(model.has_redraw_request(), "before the fix: B lost its redraw request");
    assert_eq!(model.redraw_request_count(), 1);
    assert!(b.is_attached() && !a.is_attached());
}

#[test]
fn a_layer_moved_to_a_new_canvas_keeps_its_link_when_the_old_canvas_unmounts() {
    let model = line_model();
    let layer = PlotLayer::new(model.clone(), fonts());
    let old = CanvasLayers::single(layer.handle());
    layer.attach(&old);
    let new = CanvasLayers::single(layer.handle());
    layer.attach(&new); // the page change mounts the new canvas first
    assert!(!layer.detach_from(&old), "the old canvas's unmount leaves the new link alone");
    assert!(layer.is_attached() && model.has_redraw_request());
    assert!(layer.detach_from(&new));
    assert!(!model.has_redraw_request());
}

// ---- looks and callbacks that use the layer -----------------------------------------------------

#[test]
fn a_tracker_look_and_callbacks_that_use_the_layer_do_not_panic() {
    let model = line_model();
    let layer = PlotLayer::interactive(model.clone(), fonts(), PlotController::new());
    let (l2, l3, l4) = (layer.clone(), layer.clone(), layer.clone());
    let looks = Rc::new(Cell::new(0));
    let seen = looks.clone();
    layer.set_tracker_look(Some(Rc::new(move |_rc, _hit, _ctx| {
        let _ = l2.client_area();
        let _ = l2.tracker();
        let _ = l2.stats();
        let _ = l2.model().read(|m| m.title.clone());
        seen.set(seen.get() + 1);
    })));
    let calls = Rc::new(Cell::new(0));
    let c2 = calls.clone();
    layer.set_tracker_callback(Some(Rc::new(move |_hit: Option<&TrackerHitResult>| {
        let _ = l3.tracker();
        l3.invalidate();
        c2.set(c2.get() + 1);
    })));
    layer.set_cursor_handler(Some(Rc::new(move |_c| {
        let _ = l4.cursor();
    })));
    layer.build_scenes(800.0, 500.0, 1.0);
    let p = screen(&model, 5.0, 5f64.sin());
    layer.handle_input(&moved(p.x, p.y, false, PointerKind::Mouse, 1));
    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| layer.build_scenes(800.0, 500.0, 1.0)));
    assert!(r.is_ok(), "before the fix: the look's layer.client_area() panicked (RefCell)");
    assert!(looks.get() > 0 && calls.get() > 0);
    // A press (cursor handler) and a drag.
    layer.handle_input(&down(p.x, p.y, PointerKind::Mouse, 1, ModifierKeys::NONE));
    layer.handle_input(&moved(p.x - 20.0, p.y, true, PointerKind::Mouse, 1));
    layer.handle_input(&up(p.x - 20.0, p.y, PointerKind::Mouse, 1, false));
}

#[test]
fn a_label_formatter_that_uses_the_layer_or_try_reads_its_model_does_not_panic() {
    let model = line_model();
    let layer = PlotLayer::new(model.clone(), fonts());
    let (inside, l2) = (model.clone(), layer.clone());
    let busy = Rc::new(Cell::new(0));
    let b2 = busy.clone();
    model.update(|m| {
        m.axes[0].common_mut().label_formatter = Some(Rc::new(move |v| {
            let _ = l2.client_area();
            let _ = l2.last_plot_error();
            if inside.try_read(|mm| mm.title.clone()).is_none() {
                b2.set(b2.get() + 1);
            }
            format!("{v}")
        }))
    });
    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| layer.build_scenes(800.0, 500.0, 1.0)));
    assert!(r.is_ok(), "before the fix: the formatter's layer call panicked");
    assert!(busy.get() > 0, "inside the render the model is busy: try_read says so");
    assert_eq!(layer.stats().scenes_built, 1);
}

#[test]
fn a_command_of_the_application_may_use_the_layer() {
    let model = line_model();
    let layer = PlotLayer::interactive(model.clone(), fonts(), PlotController::without_bindings());
    let l2 = layer.clone();
    let ran = Rc::new(Cell::new(false));
    let r2 = ran.clone();
    layer.controller().unwrap().borrow_mut().bind_key_down(
        crate::PlotterKey::Q,
        crate::DelegatePlotCommand::new("Mine", move |_view, _controller, args: &mut crate::PlotterKeyEventArgs| {
            let _ = l2.client_area();
            l2.set_leave_wheel_to_page(true);
            l2.invalidate();
            r2.set(true);
            args.handled = true;
        }),
    );
    layer.build_scenes(800.0, 500.0, 1.0);
    assert!(layer.handle_input(&key("q", "KeyQ", ModifierKeys::NONE)));
    assert!(ran.get() && layer.leaves_wheel_to_page());
}

// ---- the wheel claimed only where it zooms ------------------------------------------------------

#[test]
fn the_wheel_is_claimed_only_where_it_would_zoom() {
    let mut m = PlotModel { title: "A title".into(), ..Default::default() };
    m.axes.push(LinearAxis::new(AxisPosition::Bottom));
    m.axes.push(LinearAxis::new(AxisPosition::Left));
    m.series.push(LineSeries::from_points((0..=10).map(|i| DataPoint::new(i as f64, i as f64))));
    let model = SharedPlotModel::new(m);
    let mut layer = PlotLayer::interactive(model.clone(), fonts(), PlotController::new());
    layer.build_scenes(800.0, 500.0, 1.0);
    let pa = model.read(|m| m.plot_area());
    assert!(!layer.claims_wheel(3.0, 3.0, ModifierKeys::NONE), "before the fix: claimed over the title / padding");
    let before = model.read(|m| m.axes[0].common().actual_maximum());
    layer.handle_input(&CanvasInput::Wheel { delta_x: 0.0, delta_y: -100.0, x: 3.0, y: 3.0, modifiers: ModifierKeys::NONE });
    assert_eq!(model.read(|m| m.axes[0].common().actual_maximum()), before, "and nothing zoomed there");
    let middle = (pa.left + pa.width / 2.0, pa.top + pa.height / 2.0);
    assert!(layer.claims_wheel(middle.0, middle.1, ModifierKeys::NONE), "inside the plot area");
    assert!(layer.claims_wheel(pa.left - 10.0, middle.1, ModifierKeys::NONE), "over the left axis (it zooms that axis)");
    assert!(layer.claims_wheel(middle.0, pa.bottom() + 10.0, ModifierKeys::NONE), "over the bottom axis");
    // An axis that does not zoom is not a reason to take the wheel from the page.
    model.update(|m| m.axes[1].common_mut().is_zoom_enabled = false);
    assert!(!layer.claims_wheel(pa.left - 10.0, middle.1, ModifierKeys::NONE));
    assert!(layer.claims_wheel(middle.0, middle.1, ModifierKeys::NONE), "the x axis still zooms inside");
}

// ---- the zoom keys ------------------------------------------------------------------------------

#[test]
fn plus_and_equals_on_the_main_row_and_the_keypad_zoom_in_and_minus_zooms_out() {
    let model = line_model();
    let mut layer = PlotLayer::interactive(model.clone(), fonts(), PlotController::new());
    layer.build_scenes(800.0, 500.0, 1.0);
    let span = |m: &SharedPlotModel| {
        let (a, b) = x_range(m);
        b - a
    };
    assert!(layer.claims_key("Equal", SHIFT), "Shift + Equal ('+' on a US keyboard) is claimed; before the fix it was not");
    assert!(layer.claims_key("Equal", ModifierKeys::NONE), "'=' too");
    assert!(layer.claims_key("Equal", ModifierKeys { ctrl: true, shift: true, ..ModifierKeys::NONE }), "Ctrl + '+' (keeps the browser's zoom away)");
    assert!(layer.claims_key("NumpadAdd", ModifierKeys::NONE) && layer.claims_key("Minus", ModifierKeys::NONE) && layer.claims_key("NumpadSubtract", CTRL));
    assert!(!layer.claims_key("Minus", SHIFT), "'_' is not bound");
    for (k, code, held, zooms_in) in [("+", "Equal", SHIFT, true), ("=", "Equal", ModifierKeys::NONE, true), ("+", "NumpadAdd", ModifierKeys::NONE, true), ("-", "Minus", ModifierKeys::NONE, false), ("-", "NumpadSubtract", ModifierKeys::NONE, false)] {
        let before = span(&model);
        assert!(layer.handle_input(&key(k, code, held)), "{k} {code} {held:?} handled (before the fix '+' was not)");
        let after = span(&model);
        assert_eq!(after < before, zooms_in, "{k} {code}: {before} -> {after}");
        layer.build_scenes(800.0, 500.0, 1.0);
    }
}

// ---- the layer's lifetime -----------------------------------------------------------------------

#[test]
fn an_attached_layer_that_is_never_detached_is_freed_with_its_model() {
    let tag: Rc<dyn Any> = Rc::new(42u32);
    let weak: Weak<dyn Any> = Rc::downgrade(&tag);
    {
        let model = line_model();
        model.update(|m| m.series[0].common_mut().element.tag = Some(ElementTag(tag.clone())));
        let layer = PlotLayer::new(model.clone(), fonts());
        let layers = CanvasLayers::single(layer.handle());
        layer.attach(&layers);
        layer.build_scenes(800.0, 500.0, 1.0);
    }
    drop(tag);
    assert!(weak.upgrade().is_none(), "before the fix: the cycle layer -> layers -> layer kept the model alive");
}

#[test]
fn the_canvas_list_keeps_a_layer_whose_application_handles_are_gone_but_it_detaches() {
    let model = line_model();
    let layers = {
        let layer = PlotLayer::new(model.clone(), fonts());
        let layers = CanvasLayers::single(layer.handle());
        layer.attach(&layers);
        assert!(model.has_redraw_request());
        layers
    };
    assert!(!model.has_redraw_request(), "the last application handle detached it");
    assert_eq!(layers.len(), 1, "the list still draws it");
}

// ---- the hover tracker after a change -----------------------------------------------------------

#[test]
fn the_hover_tracker_hides_over_the_axes_and_follows_a_key_pan_and_new_data() {
    let model = line_model();
    let layer = PlotLayer::interactive(model.clone(), fonts(), PlotController::new());
    layer.build_scenes(800.0, 500.0, 1.0);
    let pa = model.read(|m| m.plot_area());
    let p = screen(&model, 5.0, 5f64.sin());
    layer.handle_input(&moved(p.x, p.y, false, PointerKind::Mouse, 1));
    let shown = layer.tracker().expect("shown");
    // A key pan moves the plot under the still pointer: the tracker looks again at the next build.
    layer.handle_input(&key("ArrowLeft", "ArrowLeft", ModifierKeys::NONE));
    layer.build_scenes(800.0, 500.0, 1.0);
    let after = layer.tracker();
    assert!(after.as_ref().is_none_or(|t| t.data_point != shown.data_point), "before the fix: the stale tracker stayed: {shown:?} -> {after:?}");
    // New data with nothing under the pointer: hidden at the next build.
    model.update(|m| m.series.clear());
    model.invalidate_plot(true);
    layer.build_scenes(800.0, 500.0, 1.0);
    assert!(layer.tracker().is_none(), "hidden after the data changed");
    // Back to a line; over the left axis (outside the plot area, still on the canvas) it hides.
    model.update(|m| m.series.push(LineSeries::from_points((0..=100).map(|i| DataPoint::new(i as f64 * 0.1, (i as f64 * 0.1).sin())))));
    model.invalidate_plot(true);
    layer.build_scenes(800.0, 500.0, 1.0);
    layer.handle_input(&key("a", "KeyA", ModifierKeys::NONE)); // reset: x = 0 is at the plot area's left edge again
    layer.build_scenes(800.0, 500.0, 1.0);
    let q = screen(&model, 0.0, 0.0);
    layer.handle_input(&moved(q.x + 1.0, q.y, false, PointerKind::Mouse, 1));
    assert!(layer.tracker().is_some());
    layer.handle_input(&moved(pa.left - 4.0, q.y, false, PointerKind::Mouse, 1));
    assert!(layer.tracker().is_none(), "before the fix: kept over the axis");
    // Leaving the canvas hides it too.
    layer.handle_input(&moved(p.x, p.y, false, PointerKind::Mouse, 1));
    layer.pointer_left();
    assert!(layer.tracker().is_none());
}

#[test]
fn a_hover_that_enters_with_shift_held_shows_the_tracker() {
    let model = line_model();
    let layer = PlotLayer::interactive(model.clone(), fonts(), PlotController::new());
    layer.build_scenes(800.0, 500.0, 1.0);
    let p = screen(&model, 5.0, 5f64.sin());
    let held = CanvasInput::PointerMove { x: p.x, y: p.y, dx: 0.0, dy: 0.0, pressed: false, pointer_id: 1, buttons: PointerButtons::NONE, kind: PointerKind::Mouse, modifiers: SHIFT, movement_x: 0.0, movement_y: 0.0, pointer_locked: false };
    layer.handle_input(&held);
    assert!(layer.tracker().is_some(), "before the fix: no hover tracker when Shift was held on entry");
}

// ---- a look that leaves a clip open -------------------------------------------------------------

#[test]
fn a_look_that_leaves_a_clip_open_leaves_the_overlay_balanced() {
    let model = line_model();
    let layer = PlotLayer::interactive(model.clone(), fonts(), PlotController::new());
    layer.set_tracker_look(Some(Rc::new(|rc, hit, _ctx| {
        rc.push_clip(PlotterRect::new(hit.position.x - 5.0, hit.position.y - 5.0, 10.0, 10.0));
        rc.push_clip(PlotterRect::new(hit.position.x - 2.0, hit.position.y - 2.0, 4.0, 4.0));
    })));
    layer.build_scenes(800.0, 500.0, 1.0);
    let p = screen(&model, 5.0, 5f64.sin());
    layer.handle_input(&moved(p.x, p.y, false, PointerKind::Mouse, 1));
    layer.build_scenes(800.0, 500.0, 1.0);
    assert_eq!(layer.overlay_clip_depth(), 0, "before the fix: two clips left open in the overlay's scene");
}

// ---- the keyboard among several plots -----------------------------------------------------------

#[test]
fn of_several_plots_on_one_canvas_only_the_pressed_one_takes_the_keys() {
    let (m1, m2) = (line_model(), line_model());
    let mut a = PlotLayer::interactive(m1.clone(), fonts(), PlotController::new());
    let mut b = PlotLayer::interactive(m2.clone(), fonts(), PlotController::new());
    a.set_area(Some(PlotterRect::new(0.0, 0.0, 400.0, 300.0)));
    b.set_area(Some(PlotterRect::new(400.0, 0.0, 400.0, 300.0)));
    a.build_scenes(800.0, 300.0, 1.0);
    b.build_scenes(800.0, 300.0, 1.0);
    assert!(!a.claims_key("ArrowLeft", ModifierKeys::NONE) && !b.claims_key("ArrowLeft", ModifierKeys::NONE), "before the fix: both had the keyboard before any press");
    let (r1, r2) = (x_range(&m1), x_range(&m2));
    assert!(!a.handle_input(&key("ArrowLeft", "ArrowLeft", ModifierKeys::NONE)) && !b.handle_input(&key("ArrowLeft", "ArrowLeft", ModifierKeys::NONE)));
    assert_eq!((x_range(&m1), x_range(&m2)), (r1, r2));
    // A press on B gives B the keys (and A loses them).
    for l in [&a, &b] {
        l.handle_input(&down(600.0, 150.0, PointerKind::Mouse, 1, ModifierKeys::NONE));
        l.handle_input(&up(600.0, 150.0, PointerKind::Mouse, 1, false));
    }
    assert!(!a.claims_key("ArrowLeft", ModifierKeys::NONE) && b.claims_key("ArrowLeft", ModifierKeys::NONE));
    // A plot that fills its canvas has them from the start; the application can give them.
    let whole = PlotLayer::interactive(line_model(), fonts(), PlotController::new());
    assert!(whole.has_keyboard());
    a.set_keyboard(true);
    assert!(a.claims_key("ArrowLeft", ModifierKeys::NONE));
}

// ---- content-sized targets ----------------------------------------------------------------------

#[test]
fn a_plot_on_a_part_of_the_canvas_sizes_its_renderer_targets_to_its_drawing() {
    let layer = PlotLayer::new(line_model(), fonts());
    assert!(!layer.uses_content_sized_targets(), "a plot that fills its canvas: canvas-sized targets (as before)");
    layer.set_area(Some(PlotterRect::new(0.0, 0.0, 400.0, 300.0)));
    assert!(layer.uses_content_sized_targets());
}

// ---- the tracker on a scatter series, at the layer -----------------------------------------------

#[test]
fn hover_and_desktop_press_show_the_tracker_on_a_scatter_point() {
    let scatter = || {
        let mut m = PlotModel::new();
        m.axes.push(LinearAxis::new(AxisPosition::Bottom));
        m.axes.push(LinearAxis::new(AxisPosition::Left));
        m.series.push(ScatterSeries { points: (0..=10).map(|i| ScatterPoint::new(i as f64, i as f64)).collect(), ..Default::default() });
        SharedPlotModel::new(m)
    };
    let model = scatter();
    let layer = PlotLayer::interactive(model.clone(), fonts(), PlotController::new());
    layer.build_scenes(800.0, 500.0, 1.0);
    let p = screen(&model, 5.0, 5.0);
    layer.handle_input(&moved(p.x, p.y, false, PointerKind::Mouse, 1));
    layer.handle_input(&moved(p.x + 1.0, p.y, false, PointerKind::Mouse, 1));
    assert!(layer.tracker().is_some(), "hover on a scatter point; before the fix: none");
    let model = scatter();
    let layer = PlotLayer::interactive(model.clone(), fonts(), PlotController::with_desktop_bindings());
    layer.build_scenes(800.0, 500.0, 1.0);
    let p = screen(&model, 5.0, 5.0);
    layer.handle_input(&down(p.x, p.y, PointerKind::Mouse, 1, ModifierKeys::NONE));
    assert!(layer.tracker().is_some(), "desktop preset, left press on a scatter point; before the fix: none");
    let _ = RefCell::new(0);
}
