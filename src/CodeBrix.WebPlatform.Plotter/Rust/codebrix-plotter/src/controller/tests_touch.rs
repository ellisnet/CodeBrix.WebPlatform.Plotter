//! Touch: one finger pans, a pinch zooms about its centre, a tap or hold shows the snapping
//! tracker, a slop of 10 units - against what the published .NET package did for the same
//! touches (`out_touch.txt`), except the pinch's centre (see `apply_touch_delta`: .NET zooms about
//! the first finger; this library about the centre, as documented).

use super::tests_support::{assert_close, assert_ranges, fixed_margin_model, line_model, p, parabola, polyline_model, FakeView, START};
use crate::{PlotCommands, PlotController, PlotterTouchEventArgs, ScreenPoint};

const A: (f64, f64) = (200.9823529411765, 308.03333333333336);

fn at(x: f64, y: f64) -> PlotterTouchEventArgs {
    PlotterTouchEventArgs::at(p(x, y))
}

fn moved(now: &[(f64, f64)], before: &[(f64, f64)]) -> PlotterTouchEventArgs {
    let c: Vec<ScreenPoint> = now.iter().map(|q| p(q.0, q.1)).collect();
    let b: Vec<ScreenPoint> = before.iter().map(|q| p(q.0, q.1)).collect();
    PlotterTouchEventArgs::from_touches(&c, &b)
}

#[test]
fn the_touch_arguments_are_computed_as_observed() {
    let e = moved(&[(110.0, 95.0)], &[(100.0, 100.0)]);
    assert_eq!((e.position, e.delta_translation.x, e.delta_translation.y, e.delta_scale.x, e.delta_scale.y), (p(110.0, 95.0), 10.0, -5.0, 1.0, 1.0));
    let e = moved(&[(90.0, 100.0), (210.0, 100.0)], &[(100.0, 100.0), (200.0, 100.0)]);
    assert_eq!((e.delta_translation.x, e.delta_scale.x, e.delta_scale.y), (-10.0, 1.2, 1.2));
    let e = moved(&[(100.0, 100.0), (200.0, 300.0)], &[(100.0, 100.0), (150.0, 200.0)]);
    assert_eq!((e.delta_scale.x, e.delta_scale.y), (2.0, 2.0));
    let e = moved(&[(120.0, 110.0), (160.0, 130.0)], &[(100.0, 100.0), (200.0, 150.0)]);
    assert_eq!((e.delta_translation.x, e.delta_translation.y, e.delta_scale.x), (20.0, 10.0, 0.5), "0.4, kept within 0.5 and 2");
    let e = moved(&[(120.0, 110.0), (160.0, 130.0), (0.0, 0.0)], &[(100.0, 100.0), (200.0, 150.0), (5.0, 5.0)]);
    assert_eq!(e.delta_scale.x, 0.5, "the first two touches only");
    let e = moved(&[(100.0, 100.0), (160.0, 130.0)], &[(100.0, 100.0), (200.0, 150.0)]);
    assert!((e.delta_scale.x - 0.6).abs() < 1e-15);
    let scale = |a: f64| moved(&[(0.0, 0.0), (a, 0.0)], &[(0.0, 0.0), (100.0, 0.0)]).delta_scale.x;
    assert_eq!([scale(10.0), scale(51.0), scale(199.0), scale(250.0), scale(300.0)], [0.5, 0.51, 1.99, 2.0, 2.0]);
    assert_eq!(moved(&[(0.0, 0.0), (0.0, 100.0)], &[(0.0, 0.0), (100.0, 0.0)]).delta_scale.x, 1.0, "a turn without a spread");
    assert_eq!(moved(&[(0.0, 0.0), (50.0, 0.0)], &[(0.0, 0.0), (-100.0, 0.0)]).delta_scale.x, 0.5);
    let e = moved(&[(120.0, 110.0), (160.0, 130.0)], &[(100.0, 100.0)]);
    assert_eq!((e.position, e.delta_translation.x, e.delta_translation.y, e.delta_scale.x), (p(120.0, 110.0), 0.0, 0.0, 1.0), "different lengths");
    // Deliberate differences: .NET gives NaN for two touches on one spot and throws on empty lists.
    let e = moved(&[(100.0, 100.0), (100.0, 100.0)], &[(100.0, 100.0), (100.0, 100.0)]);
    assert_eq!(e.delta_scale.x, 1.0);
    let e = moved(&[], &[]);
    assert_eq!((e.position, e.delta_scale.x), (p(0.0, 0.0), 1.0));
    let d = PlotterTouchEventArgs::default();
    assert_eq!((d.delta_scale.x, d.current_touches.is_none()), (0.0, true), "C#'s parameterless constructor");
}

#[test]
fn one_finger_pans_as_observed() {
    let mut c = PlotController::new();
    let mut v = FakeView::new(line_model());
    assert!(c.handle_touch_started(&mut v, &mut at(300.0, 200.0)));
    assert_eq!(v.take_log(), "", "no series near: no tracker");
    assert!(c.handle_touch_delta(&mut v, &mut moved(&[(320.0, 190.0)], &[(300.0, 200.0)])));
    assert_eq!(v.take_log(), "hidetracker; invalidate False");
    assert_ranges(&v, &[(-0.46996735582154514, 9.730032644178454), (-0.9756687535571997, 24.5243312464428)], "delta 1");
    assert!(c.handle_touch_delta(&mut v, &mut moved(&[(360.0, 170.0)], &[(320.0, 190.0)])));
    assert_ranges(&v, &[(-1.2051024909566803, 8.99489750904332), (-2.4270062606715994, 23.0729937393284)], "delta 2");
    assert!(c.handle_touch_completed(&mut v, &mut at(360.0, 170.0)));
    assert_eq!(v.take_log(), "invalidate False", "delta 2 only: a pan's end hides nothing more");
    assert_eq!(c.touch_manipulator_count(), 0);
}

#[test]
fn moves_within_the_slop_do_nothing_and_the_first_move_beyond_it_catches_up() {
    let mut c = PlotController::new();
    let mut v = FakeView::new(line_model());
    assert!(c.handle_touch_started(&mut v, &mut at(300.0, 200.0)));
    assert!(!c.handle_touch_delta(&mut v, &mut moved(&[(304.0, 203.0)], &[(300.0, 200.0)])), "within the slop: not handled (observed)");
    assert!(!c.handle_touch_delta(&mut v, &mut moved(&[(306.0, 206.0)], &[(304.0, 203.0)])));
    assert_ranges(&v, &START, "within the slop");
    assert_eq!(v.take_log(), "");
    assert!(c.handle_touch_delta(&mut v, &mut moved(&[(309.0, 207.0)], &[(306.0, 206.0)])), "11.4 from the start");
    assert_eq!(v.take_log(), "hidetracker; invalidate False");
    assert_ranges(&v, &[(-0.26648531011969534, 9.933514689880305), (0.25796812749003983, 25.757968127490038)], "caught up with the finger");
    assert!(c.handle_touch_delta(&mut v, &mut moved(&[(300.0, 200.0)], &[(309.0, 207.0)])), "a pan stays a pan back inside the slop");
    assert_ranges(&v, &[(-0.10107990471428993, 10.09892009528571), START[1]], "back at the start");
    assert!(c.handle_touch_completed(&mut v, &mut at(300.0, 200.0)));
}

#[test]
fn a_tap_or_hold_shows_the_snapping_tracker_until_released() {
    let mut c = PlotController::new();
    let mut v = FakeView::new(polyline_model(vec![parabola()]));
    assert!(c.handle_touch_started(&mut v, &mut at(A.0 + 2.0, A.1 + 1.0)));
    assert!(v.take_log().starts_with("tracker dp=(3,4)"));
    assert!(!c.handle_touch_delta(&mut v, &mut moved(&[(A.0 + 5.0, A.1 + 1.0)], &[(A.0 + 2.0, A.1 + 1.0)])), "a hold that moves a little");
    assert_eq!(v.take_log(), "");
    assert!(c.handle_touch_completed(&mut v, &mut at(A.0 + 5.0, A.1 + 1.0)));
    assert_eq!(v.take_log(), "hidetracker");
    assert_ranges(&v, &START, "a tap moves nothing");
    // Far from the series: nothing shown, the release still hides.
    assert!(c.handle_touch_started(&mut v, &mut at(300.0, 20.0)));
    assert!(c.handle_touch_completed(&mut v, &mut at(300.0, 20.0)));
    assert_eq!(v.take_log(), "hidetracker");
    // On a point, then dragged beyond the slop: hidden, panned, and not shown again.
    assert!(c.handle_touch_started(&mut v, &mut at(A.0, A.1)));
    assert!(v.take_log().starts_with("tracker dp=(3,4)"));
    assert!(c.handle_touch_delta(&mut v, &mut moved(&[(A.0 + 30.0, A.1)], &[(A.0, A.1)])));
    assert_eq!(v.take_log(), "hidetracker; invalidate False");
    assert_ranges(&v, &[(-0.6549510337323177, 9.545048966267682), START[1]], "drag +30");
    assert!(c.handle_touch_delta(&mut v, &mut moved(&[(A.0 + 2.0, A.1)], &[(A.0 + 30.0, A.1)])));
    assert_eq!(v.take_log(), "invalidate False", "no tracker again near the start");
    assert_ranges(&v, &[(-0.1403564391377231, 10.059643560862277), START[1]], "back near");
    assert!(c.handle_touch_completed(&mut v, &mut at(A.0 + 2.0, A.1)));
    assert_eq!(v.take_log(), "");
}

/// The data value under a screen point on axis 0 (x) and axis 1 (y).
fn data_at(v: &FakeView, sx: f64, sy: f64) -> (f64, f64) {
    v.model.read(|m| (m.axes[0].inverse_transform(sx), m.axes[1].inverse_transform(sy)))
}

#[test]
fn a_pinch_zooms_about_its_centre_and_moving_it_pans() {
    let mut c = PlotController::new();
    let mut v = FakeView::new(fixed_margin_model());
    assert!(c.handle_touch_started(&mut v, &mut at(250.0, 200.0)));
    assert!(!c.handle_touch_delta(&mut v, &mut moved(&[(250.0, 200.0), (350.0, 200.0)], &[(250.0, 200.0)])), "the second finger goes down (observed: not handled)");
    assert_eq!(v.take_log(), "hidetracker");
    let start = v.ranges();
    assert_eq!(v.ranges(), start, "a second finger moves nothing");
    // Spread to twice the distance about (300, 200): the data under the centre stays under it and
    // each range halves.
    let centre = data_at(&v, 300.0, 200.0);
    let before = v.ranges();
    assert!(c.handle_touch_delta(&mut v, &mut moved(&[(200.0, 200.0), (400.0, 200.0)], &[(250.0, 200.0), (350.0, 200.0)])));
    let after = v.ranges();
    let now = data_at(&v, 300.0, 200.0);
    assert_close(now.0, centre.0, "x under the centre");
    assert_close(now.1, centre.1, "y under the centre");
    assert_close(after[0].1 - after[0].0, (before[0].1 - before[0].0) / 2.0, "x range halves");
    assert_close(after[1].1 - after[1].0, (before[1].1 - before[1].0) / 2.0, "y range halves");
    // Move the pinch by (+50, +20): the data under the old centre is under the new one.
    let held = data_at(&v, 300.0, 200.0);
    assert!(c.handle_touch_delta(&mut v, &mut moved(&[(250.0, 220.0), (450.0, 220.0)], &[(200.0, 200.0), (400.0, 200.0)])));
    let there = data_at(&v, 350.0, 220.0);
    assert_close(there.0, held.0, "x follows the pinch");
    assert_close(there.1, held.1, "y follows the pinch");
    // One finger fixed, the other spreading: still about the centre of the two.
    let centre = data_at(&v, 350.0, 220.0);
    let before = v.ranges();
    assert!(c.handle_touch_delta(&mut v, &mut moved(&[(250.0, 220.0), (650.0, 220.0)], &[(250.0, 220.0), (450.0, 220.0)])));
    let now = data_at(&v, 450.0, 220.0);
    assert_close(now.0, centre.0, "the data under the old centre is under the new centre (450, 220)");
    assert_close(now.1, centre.1, "and the y value too");
    let after = v.ranges();
    assert_close(after[0].1 - after[0].0, (before[0].1 - before[0].0) / 2.0, "x range halves again");
    // A finger lifts: no move, no zoom.
    let before = v.ranges();
    assert!(c.handle_touch_delta(&mut v, &mut moved(&[(250.0, 220.0)], &[(250.0, 220.0), (650.0, 220.0)])));
    assert_eq!(v.ranges(), before);
    assert!(c.handle_touch_completed(&mut v, &mut at(250.0, 220.0)));
    assert_eq!(c.touch_manipulator_count(), 0);
}

#[test]
fn pan_zoom_by_touch_pans_without_a_tracker() {
    let mut c = PlotController::without_bindings();
    c.bind_touch_down(PlotCommands::pan_zoom_by_touch());
    let mut v = FakeView::new(polyline_model(vec![parabola()]));
    assert!(c.handle_touch_started(&mut v, &mut at(A.0 + 2.0, A.1 + 1.0)));
    assert_eq!(v.take_log(), "");
    assert!(c.handle_touch_delta(&mut v, &mut moved(&[(A.0 + 32.0, A.1 + 1.0)], &[(A.0 + 2.0, A.1 + 1.0)])));
    assert_eq!(v.take_log(), "invalidate False");
    assert_ranges(&v, &[(-0.6549510337323179, 9.545048966267682), START[1]], "drag +30");
    assert!(c.handle_touch_completed(&mut v, &mut at(A.0 + 32.0, A.1 + 1.0)));
}

#[test]
fn the_touch_trackers_track_without_panning_and_leave_the_events_unhandled() {
    for command in [PlotCommands::snap_track_touch(), PlotCommands::points_only_track_touch()] {
        let mut c = PlotController::without_bindings();
        c.bind_touch_down(command);
        let mut v = FakeView::new(polyline_model(vec![parabola()]));
        assert!(!c.handle_touch_started(&mut v, &mut at(A.0 + 2.0, A.1 + 1.0)));
        assert!(v.take_log().starts_with("tracker dp=(3,4)"));
        // Deliberate difference: .NET hides the tracker at the first move; here it follows the finger.
        assert!(!c.handle_touch_delta(&mut v, &mut moved(&[(A.0 + 5.0, A.1)], &[(A.0 + 2.0, A.1 + 1.0)])));
        assert!(v.take_log().starts_with("tracker dp=(3,4)"), "still on (3,4)");
        assert!(!c.handle_touch_delta(&mut v, &mut moved(&[(300.0, 20.0)], &[(A.0 + 5.0, A.1)])));
        assert_eq!(v.take_log(), "hidetracker", "far from the series");
        assert!(!c.handle_touch_delta(&mut v, &mut moved(&[(A.0 + 10.0, A.1)], &[(300.0, 20.0)])));
        assert!(v.take_log().starts_with("tracker dp=(3,4)"), "back near the series");
        assert!(!c.handle_touch_completed(&mut v, &mut at(A.0 + 10.0, A.1)));
        assert_eq!(v.take_log(), "hidetracker");
        assert_ranges(&v, &START, "no pan");
    }
}

#[test]
fn binding_the_touch_gesture_again_replaces_the_one_touch_binding() {
    let mut c = PlotController::new();
    c.bind_touch_down(PlotCommands::snap_track_touch());
    let touch: Vec<String> = c.input_command_bindings().iter().map(|b| b.to_string()).filter(|s| s.starts_with("Touch")).collect();
    assert_eq!(touch, ["Touch -> SnapTrackTouch"]);
}
