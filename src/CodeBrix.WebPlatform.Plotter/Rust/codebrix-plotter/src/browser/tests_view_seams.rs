//! The view's seams: the tracker callback told when the tracker hides, the keyboard taken by a
//! touch, a shared model as a component property, a PlotLayer on an application's own canvas,
//! and the Animation renderer's stats (`last_render_stats`).

use std::cell::RefCell;
use std::rc::Rc;

use codebrix_webgpu::{CanvasInput, ModifierKeys, PointerButton, PointerButtons, PointerKind};
use codebrix_webgpu_animation::text::FontRegistry;

use super::*;
use crate::axes::{AxisPosition, LinearAxis};
use crate::series::LineSeries;
use crate::{DataPoint, PlotController, PlotModel, PlotterRect, SharedPlotModel, TrackerHitResult};

fn model() -> PlotModel {
    let mut m = PlotModel::default();
    m.axes.push(LinearAxis::new(AxisPosition::Bottom));
    m.axes.push(LinearAxis::new(AxisPosition::Left));
    m.series.push(LineSeries::from_points((0..=10).map(|i| DataPoint::new(i as f64, i as f64))));
    m
}

fn hover(x: f64, y: f64) -> CanvasInput {
    CanvasInput::PointerMove { x, y, dx: 0.0, dy: 0.0, pressed: false, pointer_id: 1, buttons: PointerButtons::NONE, kind: PointerKind::Mouse, modifiers: ModifierKeys::NONE, movement_x: 0.0, movement_y: 0.0, pointer_locked: false }
}

fn down(x: f64, y: f64, kind: PointerKind) -> CanvasInput {
    CanvasInput::PointerDown { x, y, pointer_id: 7, button: PointerButton::Primary, buttons: PointerButtons::NONE, kind, modifiers: ModifierKeys::NONE, tap_count: 1 }
}

fn up(kind: PointerKind) -> CanvasInput {
    CanvasInput::PointerUp { x: 0.0, y: 0.0, pointer_id: 7, button: PointerButton::Primary, buttons: PointerButtons::NONE, kind, modifiers: ModifierKeys::NONE, cancelled: false }
}

type Events = Rc<RefCell<Vec<Option<TrackerHitResult>>>>;

/// A layer over `shared` with a hover tracker shown, and the list of what its tracker callback got.
fn layer_with_tracker(shared: &SharedPlotModel) -> (PlotLayer, Events) {
    let layer = PlotLayer::interactive(shared.clone(), FontRegistry::new(), PlotController::new());
    let events: Events = Rc::default();
    let e = events.clone();
    layer.set_tracker_callback(Some(Rc::new(move |hit: Option<&TrackerHitResult>| e.borrow_mut().push(hit.cloned()))));
    layer.build_scenes(400.0, 300.0, 1.0);
    let p = shared.read(|m| (m.axes[0].transform(5.0), m.axes[1].transform(5.0)));
    layer.handle_input(&hover(p.0, p.1));
    layer.handle_input(&hover(p.0 + 1.0, p.1));
    assert!(layer.tracker().is_some(), "the hover tracker shows");
    assert_eq!(events.borrow().last().map(|e| e.is_some()), Some(true));
    (layer, events)
}

// ---- hiding the tracker by swapping the model or the controller tells the application --------

#[test]
fn swapping_the_model_hides_the_tracker_and_tells_the_application() {
    let shared = SharedPlotModel::new(model());
    let (layer, events) = layer_with_tracker(&shared);
    layer.set_model(SharedPlotModel::new(model()));
    assert!(layer.tracker().is_none());
    assert_eq!(events.borrow().last().map(|e| e.is_some()), Some(false), "the application was told the tracker hid");
    // Nothing shown: another swap tells nothing more.
    let n = events.borrow().len();
    layer.set_model(SharedPlotModel::new(model()));
    assert_eq!(events.borrow().len(), n);
}

#[test]
fn taking_the_controller_away_or_replacing_it_hides_the_tracker_and_tells_the_application() {
    for replace in [false, true] {
        let shared = SharedPlotModel::new(model());
        let (layer, events) = layer_with_tracker(&shared);
        if replace {
            layer.set_shared_controller(Some(Rc::new(RefCell::new(PlotController::new()))));
        } else {
            layer.set_controller(None);
        }
        assert!(layer.tracker().is_none());
        assert_eq!(events.borrow().last().map(|e| e.is_some()), Some(false), "replace {replace}");
    }
}

#[test]
fn the_tracker_callback_may_use_the_layer_when_it_is_told_the_tracker_hid() {
    let shared = SharedPlotModel::new(model());
    let (layer, _events) = layer_with_tracker(&shared);
    let seen = Rc::new(RefCell::new(None));
    let (s, l) = (seen.clone(), layer.clone());
    layer.set_tracker_callback(Some(Rc::new(move |hit: Option<&TrackerHitResult>| *s.borrow_mut() = Some((hit.is_some(), l.tracker().is_some())))));
    layer.set_model(SharedPlotModel::new(model()));
    assert_eq!(*seen.borrow(), Some((false, false)));
}

// ---- a touch on one plot takes the keyboard from the others ----------------------------------

#[test]
fn a_touch_on_one_plot_takes_the_keyboard_from_the_other_plots() {
    let a = PlotLayer::interactive(SharedPlotModel::new(model()), FontRegistry::new(), PlotController::new());
    let b = PlotLayer::interactive(SharedPlotModel::new(model()), FontRegistry::new(), PlotController::new());
    a.set_area(Some(PlotterRect::new(0.0, 0.0, 200.0, 300.0)));
    b.set_area(Some(PlotterRect::new(200.0, 0.0, 200.0, 300.0)));
    for l in [&a, &b] {
        l.build_scenes(400.0, 300.0, 1.0);
    }
    for kind in [PointerKind::Mouse, PointerKind::Touch, PointerKind::Pen] {
        for (x, a_has, b_has) in [(100.0, true, false), (300.0, false, true), (100.0, true, false)] {
            let press = down(x, 150.0, kind);
            a.handle_input(&press);
            b.handle_input(&press);
            a.handle_input(&up(kind));
            b.handle_input(&up(kind));
            assert_eq!((a.has_keyboard(), b.has_keyboard()), (a_has, b_has), "{kind:?} press at {x}");
        }
    }
}

// ---- a shared model is a component property ------------------------------------------------------

#[test]
fn shared_model_handles_compare_by_identity() {
    let a = SharedPlotModel::new(model());
    let same = a.clone();
    let other = SharedPlotModel::new(model());
    assert!(a == same && a != other);
    assert!(SharedPlotModel::ptr_eq(&a, &same) && !SharedPlotModel::ptr_eq(&a, &other));
    // Changing the model does not change what the handle equals.
    same.update(|m| m.title = "changed".into());
    assert!(a == same);
}

// ---- a PlotLayer on an application's own canvas -----------------------------------------------------

#[test]
fn the_canvas_settings_of_a_layer_are_what_the_plot_canvas_sets() {
    use crate::PlotterMouseButton;
    let web = PlotLayer::interactive(SharedPlotModel::new(model()), FontRegistry::new(), PlotController::new());
    assert_eq!(web.canvas_settings(), PlotCanvasSettings { interactive: true, suppress_context_menu: false, idle_when_paused: true });
    // The web bindings leave the context menu, Back and Forward to the browser.
    for b in [PlotterMouseButton::Right, PlotterMouseButton::XButton1, PlotterMouseButton::XButton2] {
        assert!(!web.keeps_button_from_browser(b), "{b:?}");
    }
    let desktop = PlotLayer::interactive(SharedPlotModel::new(model()), FontRegistry::new(), PlotController::with_desktop_bindings());
    assert_eq!(desktop.canvas_settings(), PlotCanvasSettings { interactive: true, suppress_context_menu: true, idle_when_paused: true });
    for b in [PlotterMouseButton::Right, PlotterMouseButton::XButton1, PlotterMouseButton::XButton2] {
        assert!(desktop.keeps_button_from_browser(b), "{b:?}");
    }
    // The left and middle buttons have no browser action the plot keeps away.
    assert!(!desktop.keeps_button_from_browser(PlotterMouseButton::Left) && !desktop.keeps_button_from_browser(PlotterMouseButton::Middle));
    // Rebinding the shared controller counts at once.
    web.controller().unwrap().borrow_mut().bind_desktop_defaults();
    assert!(web.canvas_settings().suppress_context_menu && web.keeps_button_from_browser(PlotterMouseButton::XButton1));
    let still = PlotLayer::new(SharedPlotModel::new(model()), FontRegistry::new());
    assert_eq!(still.canvas_settings(), PlotCanvasSettings { interactive: false, suppress_context_menu: false, idle_when_paused: true });
}

// ---- the Animation renderer's stats -----------------------------------------------------------------

#[test]
fn the_render_stats_are_none_before_a_frame_is_drawn_on_a_canvas() {
    let layer = PlotLayer::new(SharedPlotModel::new(model()), FontRegistry::new());
    assert!(layer.build_scenes(400.0, 300.0, 1.0));
    // Built (scene stats) but not drawn: the renderer has not run on the host.
    assert!(layer.scene_stats().0.strokes + layer.scene_stats().0.sharp_strokes > 0, "{:?}", layer.scene_stats().0);
    assert_eq!(layer.last_render_stats(), None);
}
