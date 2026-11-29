//! Robustness of the controller and the shared model: the tracker's fall-back to the nearest
//! point, a cancelled gesture, redraw requests of several views, re-entrant closures, trackers
//! looking again after a change.

use std::cell::Cell;
use std::rc::Rc;

use super::tests_support::{down, left, line_model, mv, FakeView};
use crate::axes::{AxisPosition, LinearAxis};
use crate::series::{LineSeries, ScatterPoint, ScatterSeries};
use crate::{DataPoint, PlotCommands, PlotController, PlotModel, PlotterModifierKeys, PlotterMouseButton, ScreenPoint, SharedPlotModel};

fn scatter_model() -> PlotModel {
    let mut m = PlotModel::new();
    m.axes.push(LinearAxis::new(AxisPosition::Bottom));
    m.axes.push(LinearAxis::new(AxisPosition::Left));
    m.series.push(ScatterSeries { points: (0..=10).map(|i| ScatterPoint::new(i as f64, i as f64)).collect(), ..Default::default() });
    m
}

fn screen_of(v: &FakeView, x: f64, y: f64) -> ScreenPoint {
    v.model.read(|m| m.axes[0].transform_xy(x, y, &m.axes[1]))
}

// ---- the tracker on a series without points between its data points ----------------------

#[test]
fn the_series_under_a_point_is_found_for_a_scatter_series() {
    let v = FakeView::new(scatter_model());
    let p = screen_of(&v, 5.0, 5.0);
    assert_eq!(v.model.read(|m| m.get_series_from_point(p, 20.0)), Some(0), "before the fix: None (only the interpolated search was asked)");
    assert_eq!(v.model.read(|m| m.get_series_from_point(ScreenPoint::new(p.x + 60.0, p.y - 60.0), 20.0)), None, "nothing near");
}

#[test]
fn the_hover_tracker_shows_on_a_scatter_point() {
    let mut v = FakeView::new(scatter_model());
    let p = screen_of(&v, 5.0, 5.0);
    let mut c = PlotController::new();
    assert!(c.handle_mouse_enter(&mut v, &mut mv(p.x, p.y)));
    c.handle_mouse_move(&mut v, &mut mv(p.x + 1.0, p.y));
    let t = v.tracker.clone().expect("before the fix: no tracker on a scatter series");
    assert_eq!((t.data_point.x, t.data_point.y), (5.0, 5.0));
}

#[test]
fn the_press_trackers_show_on_a_scatter_point_and_track_falls_back_to_the_nearest_point() {
    for (modifiers, name) in [(PlotterModifierKeys::NONE, "SnapTrack"), (PlotterModifierKeys::CONTROL, "Track")] {
        let mut v = FakeView::new(scatter_model());
        let p = screen_of(&v, 5.0, 5.0);
        let mut c = PlotController::with_desktop_bindings();
        c.handle_mouse_down(&mut v, &mut down(p.x + 2.0, p.y, PlotterMouseButton::Left, modifiers, 1));
        let t = v.tracker.clone().unwrap_or_else(|| panic!("{name}: before the fix no tracker"));
        assert_eq!((t.data_point.x, t.data_point.y), (5.0, 5.0), "{name}");
    }
}

#[test]
fn a_line_that_does_not_interpolate_still_shows_the_tracker_at_its_data_points() {
    let mut m = PlotModel::new();
    m.axes.push(LinearAxis::new(AxisPosition::Bottom));
    m.axes.push(LinearAxis::new(AxisPosition::Left));
    let mut l = LineSeries::from_points((0..=10).map(|i| DataPoint::new(i as f64, (i * i) as f64)));
    l.can_tracker_interpolate_points = false;
    m.series.push(l);
    let mut v = FakeView::new(m);
    let p = screen_of(&v, 4.0, 16.0);
    let mut c = PlotController::new();
    c.handle_mouse_enter(&mut v, &mut mv(p.x, p.y + 3.0));
    let t = v.tracker.clone().expect("before the fix: never a tracker");
    assert_eq!((t.data_point.x, t.data_point.y), (4.0, 16.0));
}

// ---- a cancelled pointer ends the gesture without acting ---------------------------------

#[test]
fn a_cancelled_zoom_rectangle_hides_and_zooms_nothing() {
    let mut v = FakeView::new(line_model());
    let before = v.ranges();
    let mut c = PlotController::new();
    c.handle_mouse_down(&mut v, &mut down(200.0, 150.0, PlotterMouseButton::Left, PlotterModifierKeys::SHIFT, 1));
    c.handle_mouse_move(&mut v, &mut mv(400.0, 300.0));
    assert!(v.zoom_rectangle.is_some());
    assert!(c.handle_mouse_cancel(&mut v, &mut mv(400.0, 300.0)), "a press was in progress");
    assert_eq!(c.mouse_down_manipulator_count(), 0);
    assert_eq!(v.zoom_rectangle, None, "the rectangle is hidden");
    assert_eq!(v.cursor, crate::CursorType::Default);
    v.draw(false);
    assert_eq!(v.ranges(), before, "nothing zoomed");
    assert!(!c.handle_mouse_cancel(&mut v, &mut mv(0.0, 0.0)), "nothing in progress any more");
}

#[test]
fn a_cancelled_press_tracker_hides_and_the_hover_goes_on() {
    let mut v = FakeView::new(line_model());
    let p = screen_of(&v, 3.0, 4.0);
    let mut c = PlotController::with_desktop_bindings();
    c.handle_mouse_down(&mut v, &mut left(p.x, p.y));
    assert!(v.tracker.is_some());
    c.handle_mouse_cancel(&mut v, &mut mv(p.x, p.y));
    assert!(v.tracker.is_none());
    let mut w = PlotController::new();
    let mut v = FakeView::new(line_model());
    w.handle_mouse_enter(&mut v, &mut mv(p.x, p.y));
    w.handle_mouse_down(&mut v, &mut left(p.x, p.y));
    w.handle_mouse_cancel(&mut v, &mut mv(p.x, p.y));
    assert_eq!(w.mouse_hover_manipulator_count(), 1, "the hover is not the press's");
}

// ---- several views of one model each keep their redraw request ----------------------------

#[test]
fn each_view_removes_only_its_own_redraw_request() {
    let shared = SharedPlotModel::new(PlotModel::new());
    let (a, b) = (Rc::new(Cell::new(0)), Rc::new(Cell::new(0)));
    let (ra, rb) = (a.clone(), b.clone());
    let ta = shared.add_redraw_request(move || ra.set(ra.get() + 1));
    let tb = shared.add_redraw_request(move || rb.set(rb.get() + 1));
    assert_ne!(ta, tb);
    shared.invalidate_plot(false);
    assert_eq!((a.get(), b.get()), (1, 1), "both views are asked");
    assert!(shared.remove_redraw_request(ta));
    assert!(!shared.remove_redraw_request(ta), "removed once");
    assert!(shared.has_redraw_request(), "before the fix: the other view's request was gone too");
    shared.invalidate_plot(true);
    assert_eq!((a.get(), b.get()), (1, 2));
    assert_eq!(shared.redraw_request_count(), 1);
    shared.set_redraw_request(|| {});
    assert_eq!(shared.redraw_request_count(), 1, "set_redraw_request replaces every request (one view)");
    shared.clear_redraw_request();
    assert!(!shared.has_redraw_request());
}

// ---- a closure that runs inside the model and reads it --------------------------------------

#[test]
fn a_label_formatter_that_reads_its_model_gets_none_from_try_read_instead_of_a_panic() {
    let shared = SharedPlotModel::new(line_model());
    let inside = shared.clone();
    let seen = Rc::new(Cell::new((0, 0)));
    let s = seen.clone();
    shared.update(|m| {
        m.axes[0].common_mut().label_formatter = Some(Rc::new(move |v| {
            let (busy, free) = s.get();
            match inside.try_read(|mm| mm.title.clone()) {
                Some(_) => s.set((busy, free + 1)),
                None => s.set((busy + 1, free)),
            }
            assert!(inside.try_borrow().is_err() && inside.try_update(|_| ()).is_err(), "busy while drawn");
            format!("{v}")
        }))
    });
    shared.update_if_invalidated();
    let mut rc = crate::rendering::RecordingRenderContext::new();
    shared.borrow_mut().render(&mut rc, crate::PlotterRect::new(0.0, 0.0, 600.0, 400.0));
    assert!(seen.get().0 > 0 && seen.get().1 == 0, "every call inside the render found the model busy: {:?}", seen.get());
    assert!(shared.try_read(|m| m.axes.len()).is_some() && shared.try_update(|_| 1).is_ok(), "free again afterwards");
}

#[test]
fn a_busy_model_is_not_updated_and_stays_invalidated() {
    let shared = SharedPlotModel::new(line_model());
    let held = shared.borrow();
    assert!(!shared.update_if_invalidated(), "before the fix: a RefCell panic");
    drop(held);
    assert!(shared.is_invalidated());
    assert!(shared.update_if_invalidated());
}

#[test]
fn the_panic_of_a_busy_read_says_what_to_do() {
    let shared = SharedPlotModel::new(line_model());
    let _held = shared.borrow_mut();
    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| shared.read(|m| m.axes.len())));
    let message = r.err().and_then(|e| e.downcast_ref::<String>().cloned()).unwrap_or_default();
    assert!(message.contains("try_read"), "{message}");
}

// ---- the hover tracker hides outside the plot area and follows a change of the plot ----------

#[test]
fn the_hover_tracker_hides_when_the_pointer_leaves_the_plot_area() {
    let mut v = FakeView::new(line_model());
    let mut c = PlotController::new();
    let pa = v.model.read(|m| m.plot_area());
    // On the line, at the plot area's left edge.
    let p = screen_of(&v, 0.0, 25.0);
    c.handle_mouse_enter(&mut v, &mut mv(p.x + 1.0, p.y));
    assert!(v.tracker.is_some());
    c.handle_mouse_move(&mut v, &mut mv(pa.left - 5.0, p.y));
    assert!(v.tracker.is_none(), "before the fix: kept while the pointer was over the axis");
}

#[test]
fn a_refresh_moves_the_hover_tracker_with_the_plot_or_hides_it() {
    let mut v = FakeView::new(line_model());
    let mut c = PlotController::new();
    let p = screen_of(&v, 5.0, 0.0);
    c.handle_mouse_enter(&mut v, &mut mv(p.x, p.y));
    let before = v.tracker.clone().expect("shown");
    // A key pan moves the plot under the still pointer.
    v.model.update(|m| m.pan_all_axes(40.0, 0.0));
    v.draw(false);
    c.refresh_mouse_manipulators(&mut v, &mut mv(p.x, p.y));
    let after = v.tracker.clone();
    assert!(after.as_ref().is_none_or(|t| t.data_point != before.data_point), "the tracker looked again: {before:?} -> {after:?}");
    // Data that leaves nothing near: the hover tracker hides.
    v.model.update(|m| m.series.clear());
    v.draw(true);
    c.refresh_mouse_manipulators(&mut v, &mut mv(p.x, p.y));
    assert!(v.tracker.is_none());
    let _ = PlotCommands::reset();
}
