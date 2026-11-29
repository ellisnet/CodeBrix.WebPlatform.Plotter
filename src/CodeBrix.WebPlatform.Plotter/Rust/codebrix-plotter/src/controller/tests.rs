//! Tests of the shared model handle, the view trait's defaults, and a whole drag as a browser
//! view sends it.

use std::cell::Cell;
use std::rc::Rc;

use super::tests_support::{assert_ranges, fixed_margin_model, line_model, FakeView, START};
use crate::{
    CursorType, PlotController, PlotModel, PlotView, PlotterModifierKeys, PlotterMouseButton, PlotterMouseDownEventArgs, PlotterMouseEventArgs, PlotterRect, ScreenPoint,
    SharedPlotModel,
};

#[test]
fn the_shared_model_is_one_model_behind_every_clone() {
    let a = SharedPlotModel::new(PlotModel { title: "one".into(), ..Default::default() });
    let b = a.clone();
    b.update(|m| m.title = "two".into());
    assert_eq!(a.read(|m| m.title.clone()), "two");
    assert_eq!(a.borrow().title, "two");
    a.borrow_mut().subtitle = "sub".into();
    assert_eq!(b.borrow().subtitle, "sub");
    assert!(SharedPlotModel::ptr_eq(&a, &b));
    assert!(!SharedPlotModel::ptr_eq(&a, &SharedPlotModel::from(PlotModel::default())));
    let held = a.borrow_mut();
    assert_eq!(b.try_read(|m| m.title.clone()), None, "mutably borrowed: try_read declines");
    drop(held);
    assert_eq!(b.try_read(|m| m.title.clone()).as_deref(), Some("two"));
}

#[test]
fn invalidate_plot_marks_the_model_and_requests_a_redraw() {
    let shared = SharedPlotModel::new(line_model());
    assert_eq!(shared.take_invalidation(), Some(true), "a new model starts invalidated with data");
    assert!(!shared.is_invalidated());
    let requests = Rc::new(Cell::new(0));
    let r = requests.clone();
    shared.set_redraw_request(move || r.set(r.get() + 1));
    assert!(shared.has_redraw_request());
    shared.invalidate_plot(false);
    assert_eq!((shared.is_invalidated(), requests.get()), (true, 1));
    shared.invalidate_plot(true);
    shared.invalidate_plot(false);
    assert_eq!(requests.get(), 3);
    assert_eq!(shared.take_invalidation(), Some(true), "true wins over a later false");
    assert_eq!(shared.take_invalidation(), None);
    shared.invalidate_plot(false);
    assert_eq!(shared.take_invalidation(), Some(false));
    // While the model is borrowed (an application changing it), invalidating still works.
    {
        let _m = shared.borrow_mut();
        shared.invalidate_plot(true);
    }
    assert!(shared.update_if_invalidated(), "the view's draw updates the model once");
    assert!(!shared.update_if_invalidated());
    assert!(shared.borrow().axes.len() == 2);
    shared.clear_redraw_request();
    shared.invalidate_plot(false);
    assert_eq!(requests.get(), 5, "no request once cleared");
}

/// A view that implements only the three required members.
struct MinimalView(SharedPlotModel);

impl PlotView for MinimalView {
    fn actual_model(&self) -> Option<SharedPlotModel> {
        Some(self.0.clone())
    }
    fn client_area(&self) -> PlotterRect {
        PlotterRect::new(0.0, 0.0, 600.0, 400.0)
    }
}

#[test]
fn the_view_traits_defaults_invalidate_the_shared_model_and_ignore_the_rest() {
    let shared = SharedPlotModel::new(line_model());
    shared.take_invalidation();
    let mut v = MinimalView(shared.clone());
    v.invalidate_plot(false);
    assert_eq!(shared.take_invalidation(), Some(false));
    v.show_tracker(Default::default());
    v.hide_tracker();
    v.show_zoom_rectangle(PlotterRect::new(1.0, 2.0, 3.0, 4.0));
    v.hide_zoom_rectangle();
    v.set_cursor_type(CursorType::Pan);
    v.set_clipboard_text("x");
    assert!(!shared.is_invalidated());
    // A wheel turn through the defaults: the model is zoomed and invalidated.
    shared.update_if_invalidated();
    {
        let mut m = shared.borrow_mut();
        let mut rc = crate::rendering::RecordingRenderContext::new();
        m.render(&mut rc, PlotterRect::new(0.0, 0.0, 600.0, 400.0));
    }
    let mut c = PlotController::new();
    let mut e = crate::PlotterMouseWheelEventArgs::new(ScreenPoint::new(300.0, 200.0), 120, PlotterModifierKeys::NONE);
    assert!(c.handle_mouse_wheel(&mut v, &mut e));
    assert_eq!(shared.take_invalidation(), Some(false));
    assert!((shared.borrow().axes[0].common().actual_maximum() - 9.535535519975127).abs() < 1e-9);
}

#[test]
fn a_view_without_a_model_handles_nothing() {
    struct Empty;
    impl PlotView for Empty {
        fn actual_model(&self) -> Option<SharedPlotModel> {
            None
        }
        fn client_area(&self) -> PlotterRect {
            PlotterRect::default()
        }
    }
    for mut c in [PlotController::new(), PlotController::with_desktop_bindings()] {
        let mut e = PlotterMouseDownEventArgs::new(ScreenPoint::new(1.0, 1.0), PlotterMouseButton::Left, 1, PlotterModifierKeys::NONE);
        c.handle_mouse_down(&mut Empty, &mut e);
        c.handle_mouse_move(&mut Empty, &mut PlotterMouseEventArgs::default());
        c.handle_mouse_up(&mut Empty, &mut PlotterMouseEventArgs::default());
        let mut k = crate::PlotterKeyEventArgs::new(crate::PlotterKey::A, PlotterModifierKeys::NONE);
        c.handle_key_down(&mut Empty, &mut k);
        c.handle_touch_started(&mut Empty, &mut crate::PlotterTouchEventArgs::at(ScreenPoint::new(1.0, 1.0)));
        c.handle_touch_completed(&mut Empty, &mut crate::PlotterTouchEventArgs::default());
    }
}

/// A whole drag as the browser sends it with the web table: the pointer enters (hover tracker),
/// moves, presses, drags in several moves, releases, Shift-drags a zoom rectangle, double-clicks
/// to reset, leaves. Manipulator counts follow the gesture.
#[test]
fn a_full_drag_sequence_with_the_web_table() {
    let mut c = PlotController::new();
    let mut v = FakeView::new(line_model());
    let m = |x: f64, y: f64| PlotterMouseEventArgs::new(ScreenPoint::new(x, y), PlotterModifierKeys::NONE);
    assert!(c.handle_mouse_enter(&mut v, &mut m(300.0, 200.0)));
    assert_eq!(c.mouse_hover_manipulator_count(), 1);
    c.handle_mouse_move(&mut v, &mut m(301.0, 200.0));
    let mut press = PlotterMouseDownEventArgs::new(ScreenPoint::new(300.0, 200.0), PlotterMouseButton::Left, 1, PlotterModifierKeys::NONE);
    assert!(c.handle_mouse_down(&mut v, &mut press));
    assert_eq!((c.mouse_down_manipulator_count(), v.cursor), (1, CursorType::Pan));
    for i in 1..=10 {
        assert!(c.handle_mouse_move(&mut v, &mut m(300.0 + 5.0 * i as f64, 200.0 - 2.0 * i as f64)));
    }
    assert!(c.handle_mouse_up(&mut v, &mut m(350.0, 180.0)));
    assert_eq!((c.mouse_down_manipulator_count(), v.cursor), (0, CursorType::Default));
    let after_pan = v.ranges();
    // With fixed margins, the data point that was under the press is under the pointer at the
    // end (with automatic margins the plot area moves a little when the labels change width).
    let mut fixed = FakeView::new(fixed_margin_model());
    let mut cf = PlotController::new();
    let pressed = fixed.model.read(|md| (md.axes[0].inverse_transform(300.0), md.axes[1].inverse_transform(200.0)));
    cf.handle_mouse_down(&mut fixed, &mut press.clone());
    for i in 1..=10 {
        cf.handle_mouse_move(&mut fixed, &mut m(300.0 + 5.0 * i as f64, 200.0 - 2.0 * i as f64));
    }
    cf.handle_mouse_up(&mut fixed, &mut m(350.0, 180.0));
    let (sx, sy) = fixed.model.read(|md| (md.axes[0].transform(pressed.0), md.axes[1].transform(pressed.1)));
    assert!((sx - 350.0).abs() < 1e-9 && (sy - 180.0).abs() < 1e-9, "the plot followed the pointer: ({sx}, {sy})");
    // Shift + drag: a zoom rectangle.
    let mut shift = PlotterMouseDownEventArgs::new(ScreenPoint::new(200.0, 100.0), PlotterMouseButton::Left, 1, PlotterModifierKeys::SHIFT);
    assert!(c.handle_mouse_down(&mut v, &mut shift));
    assert_eq!(v.cursor, CursorType::ZoomRectangle);
    c.handle_mouse_move(&mut v, &mut PlotterMouseEventArgs::new(ScreenPoint::new(400.0, 300.0), PlotterModifierKeys::SHIFT));
    assert_eq!(v.zoom_rectangle, Some(PlotterRect::new(200.0, 100.0, 200.0, 200.0)));
    c.handle_mouse_up(&mut v, &mut m(400.0, 300.0));
    assert_eq!(v.zoom_rectangle, None);
    assert!(v.ranges() != after_pan, "zoomed");
    // Double-click: reset.
    let mut first = PlotterMouseDownEventArgs::new(ScreenPoint::new(300.0, 200.0), PlotterMouseButton::Left, 1, PlotterModifierKeys::NONE);
    c.handle_mouse_down(&mut v, &mut first);
    c.handle_mouse_up(&mut v, &mut m(300.0, 200.0));
    let mut second = PlotterMouseDownEventArgs::new(ScreenPoint::new(300.0, 200.0), PlotterMouseButton::Left, 2, PlotterModifierKeys::NONE);
    assert!(c.handle_mouse_down(&mut v, &mut second));
    c.handle_mouse_up(&mut v, &mut m(300.0, 200.0));
    assert_ranges(&v, &START, "reset by the double-click");
    assert!(c.handle_mouse_leave(&mut v, &mut m(700.0, 200.0)));
    assert_eq!(c.mouse_hover_manipulator_count(), 0);
}
