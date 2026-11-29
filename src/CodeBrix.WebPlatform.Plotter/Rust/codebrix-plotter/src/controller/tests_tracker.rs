//! The trackers (press, hover) against what the published .NET package showed for the same
//! pointer positions (`out_tracker.txt`, `out_extra.txt`). The model's series is a polyline with
//! a screen-space nearest-point search (tests_support), the .NET line series' observed answers.

use super::tests_support::{assert_close, left, line_model, mv, parabola, polyline_model, FakeView};
use crate::{DataPoint, PlotCommands, PlotController, PlotterModifierKeys, PlotterMouseButton, PlotterMouseEventArgs, ScreenPoint};

/// Where (3, 4) and (4, 1) are drawn (observed).
const A: (f64, f64) = (200.9823529411765, 308.03333333333336);
const B: (f64, f64) = (255.04117647058825, 349.3745098039216);

fn view() -> FakeView {
    FakeView::new(polyline_model(vec![parabola()]))
}

fn press(command: crate::DelegatePlotCommand<crate::PlotterMouseDownEventArgs>) -> PlotController {
    let mut c = PlotController::without_bindings();
    c.bind_mouse_down(PlotterMouseButton::Left, command);
    c
}

/// The pointer path of the observation program.
fn path() -> Vec<(f64, f64)> {
    let mid = ((A.0 + B.0) / 2.0, (A.1 + B.1) / 2.0);
    vec![(A.0 + 3.0, A.1 + 2.0), (mid.0, mid.1 - 6.0), (A.0 + 25.0, A.1), (B.0 - 15.0, B.1 + 12.0), (mid.0, mid.1 - 40.0), (mid.0, mid.1 - 150.0), (500.0, 395.0), (5.0, 200.0)]
}

/// What the tracker showed at each step: `Some((data x, data y, screen x, screen y, index))`, or
/// `None` for "nothing new shown".
type Shown = Option<(f64, f64, f64, f64, f64)>;

fn assert_shown(v: &mut FakeView, expected: Shown, what: &str) {
    let log = v.take_log();
    match expected {
        None => assert!(!log.contains("tracker dp"), "{what}: showed {log}"),
        Some((dx, dy, sx, sy, index)) => {
            assert!(log.contains("tracker dp"), "{what}: showed nothing ({log})");
            let t = v.tracker.clone().unwrap();
            assert_close(t.data_point.x, dx, &format!("{what}: data x"));
            assert_close(t.data_point.y, dy, &format!("{what}: data y"));
            assert_close(t.position.x, sx, &format!("{what}: screen x"));
            assert_close(t.position.y, sy, &format!("{what}: screen y"));
            assert_close(t.index, index, &format!("{what}: index"));
            assert_eq!(t.series, Some(0), "{what}: series");
        }
    }
}

const P34: Shown = Some((3.0, 4.0, A.0, A.1, 3.0));
const P41: Shown = Some((4.0, 1.0, B.0, B.1, 4.0));
const T1: Shown = Some((3.446442885545463, 2.66067134336361, 225.11653010684006, 326.489807448707, 3.446442885545463));
const T2: Shown = Some((3.291802955936487, 3.124591132190538, 216.75687744150775, 320.096810829343, 3.291802955936487));
const T3: Shown = Some((3.932032455347181, 1.2039026339584566, 251.3669309684741, 346.5646515461568, 3.932032455347181));
const T4: Shown = Some((3.1429525703030894, 3.5711422890907336, 208.710200712267, 313.94316076915754, 3.142952570303089));
const T5: Shown = Some((1.8817850794946582, 9.827504443537396, 140.532969885623, 227.72803680552784, 1.8817850794946578));
const T0: Shown = Some((3.0528687261972243, 3.841393821408328, 203.84037408089702, 310.218988672828, 3.0528687261972243));

fn run_press(command: crate::DelegatePlotCommand<crate::PlotterMouseDownEventArgs>, expected: &[Shown], name: &str) {
    run_press_on(view(), command, expected, name);
}

fn run_press_on(mut v: FakeView, command: crate::DelegatePlotCommand<crate::PlotterMouseDownEventArgs>, expected: &[Shown], name: &str) {
    let mut c = press(command);
    let pts = path();
    assert!(c.handle_mouse_down(&mut v, &mut left(pts[0].0, pts[0].1)), "{name}: press handled");
    assert_shown(&mut v, expected[0], &format!("{name} press"));
    for (i, q) in pts.iter().enumerate().skip(1) {
        assert!(c.handle_mouse_move(&mut v, &mut mv(q.0, q.1)), "{name}: move handled");
        assert_shown(&mut v, expected[i], &format!("{name} move {i}"));
    }
    assert!(c.handle_mouse_up(&mut v, &mut mv(0.0, 0.0)));
    assert_eq!(v.take_log(), "hidetracker");
}

#[test]
fn snap_track_snaps_within_twenty_units_and_follows_the_line_otherwise() {
    run_press(PlotCommands::snap_track(), &[P34, T1, T2, P41, T4, T5, None, None], "SnapTrack");
}

#[test]
fn the_trackers_on_the_real_line_series_show_what_dotnet_showed() {
    run_press_on(FakeView::new(line_model()), PlotCommands::snap_track(), &[P34, T1, T2, P41, T4, T5, None, None], "LineSeries SnapTrack");
    run_press_on(FakeView::new(line_model()), PlotCommands::track(), &[T0, T1, T2, T3, T4, T5, None, None], "LineSeries Track");
    let mut c = press(PlotCommands::snap_track());
    let mut v = FakeView::new(line_model());
    c.handle_mouse_down(&mut v, &mut left(A.0 + 3.0, A.1 + 2.0));
    assert_eq!(v.tracker.as_ref().map(|t| t.text.as_str()), Some("\nX: 3\nY: 4"), "the observed tracker text");
}

#[test]
fn track_follows_the_line() {
    run_press(PlotCommands::track(), &[T0, T1, T2, T3, T4, T5, None, None], "Track");
}

#[test]
fn points_only_track_shows_only_data_points_within_twenty_units() {
    run_press(PlotCommands::points_only_track(), &[P34, None, None, P41, None, None, None, None], "PointsOnlyTrack");
}

#[test]
fn a_press_tracker_finds_its_series_within_twenty_units_then_stays_on_it() {
    // Observed: pressed 40 units above (3, 4) shows nothing; 25 above shows the line; a press far
    // away shows nothing until the pointer comes near.
    for (dy, shown) in [(15.0, P34), (25.0, Some((2.775412553206901, 5.122937233965494, 188.84141978806718, 292.5588178817461, 2.775412553206901))), (40.0, None), (120.0, None)] {
        let mut c = press(PlotCommands::snap_track());
        let mut v = view();
        assert!(c.handle_mouse_down(&mut v, &mut left(A.0, A.1 - dy)));
        assert_shown(&mut v, shown, &format!("pressed {dy} above"));
        let mut c = press(PlotCommands::snap_track());
        let mut v = view();
        c.handle_mouse_down(&mut v, &mut left(300.0, 10.0));
        assert_eq!(v.take_log(), "");
        c.handle_mouse_move(&mut v, &mut mv(A.0, A.1 - dy));
        assert_shown(&mut v, shown, &format!("pressed far, moved {dy} above"));
    }
    // Two series: locked to the first while the button is held; a hover follows the nearest.
    let mut v = FakeView::new(polyline_model(vec![parabola(), (0..=10).map(|i| DataPoint::new(i as f64, 20.0 + i as f64)).collect()]));
    let s1 = (309.1, 363.1549019607843);
    let s2 = (309.1, 76.06339869281045);
    let mut c = PlotController::without_bindings();
    c.bind_mouse_down(PlotterMouseButton::Left, PlotCommands::snap_track());
    c.bind_mouse_enter(PlotCommands::hover_snap_track());
    c.handle_mouse_down(&mut v, &mut left(s1.0, s1.1));
    assert_shown(&mut v, Some((5.0, 0.0, s1.0, s1.1, 5.0)), "pressed on series 0");
    c.handle_mouse_move(&mut v, &mut mv(s2.0, s2.1));
    assert_shown(&mut v, Some((1.3603219935398885, 13.47774604522078, 112.34328894489163, 208.38104704932738, 1.3603219935398885)), "still on series 0");
    c.handle_mouse_up(&mut v, &mut mv(0.0, 0.0));
    v.take_log();
    c.handle_mouse_enter(&mut v, &mut mv(s1.0, s1.1));
    assert_eq!(v.tracker.as_ref().unwrap().series, Some(0));
    c.handle_mouse_move(&mut v, &mut mv(s2.0, s2.1));
    let t = v.tracker.clone().unwrap();
    assert_eq!(t.series, Some(1), "the hover moved to series 1");
    assert_eq!(t.data_point, DataPoint::new(5.0, 25.0));
}

#[test]
fn a_press_tracker_outside_the_plot_area_leaves_the_tracker_as_it_is() {
    let mut c = press(PlotCommands::snap_track());
    let mut v = view();
    c.handle_mouse_down(&mut v, &mut left(A.0, A.1));
    v.take_log();
    c.handle_mouse_move(&mut v, &mut mv(300.0, 10.0));
    assert_eq!(v.take_log(), "", "above the plot area");
    assert!(v.tracker.is_some());
}

#[test]
fn hover_snap_track_shows_hides_and_keeps_tracking_during_a_pan() {
    let mid = ((A.0 + B.0) / 2.0, (A.1 + B.1) / 2.0);
    let mut c = PlotController::new(); // the web table: hover + left-drag pan
    let mut v = view();
    assert!(c.handle_mouse_enter(&mut v, &mut mv(A.0, A.1)));
    assert_shown(&mut v, P34, "enter on (3,4)");
    assert!(c.handle_mouse_move(&mut v, &mut mv(mid.0, mid.1)));
    assert_shown(&mut v, Some((3.5, 2.5, 228.01176470588237, 328.7039215686275, 3.5)), "between the points");
    assert!(c.handle_mouse_move(&mut v, &mut mv(300.0, 10.0)));
    assert_eq!(v.take_log(), "hidetracker", "no series near");
    assert!(c.handle_mouse_move(&mut v, &mut mv(B.0, B.1)));
    assert_shown(&mut v, P41, "on (4,1)");
    assert!(c.handle_mouse_down(&mut v, &mut left(B.0, B.1)));
    assert_eq!(v.take_log(), "cursor Pan");
    assert!(c.handle_mouse_move(&mut v, &mut mv(B.0 + 30.0, B.1)));
    let log = v.take_log();
    assert!(log.starts_with("invalidate False; tracker dp=(4,1)"), "{log}");
    assert_close(v.tracker.as_ref().unwrap().position.x, 286.6841003648467, "the tracker moved with the plot");
    assert!(c.handle_mouse_up(&mut v, &mut mv(B.0 + 30.0, B.1)));
    assert_eq!(v.take_log(), "cursor Default");
    assert!(c.handle_mouse_leave(&mut v, &mut mv(B.0 + 30.0, B.1)));
    assert_eq!(v.take_log(), "hidetracker");
    assert!(!c.handle_mouse_move(&mut v, &mut mv(A.0, A.1)), "no hover after the pointer left");
    // The keys held on entry do not matter to the web table's hover (an enter with Ctrl falls
    // back to the enter binding without modifiers).
    assert!(c.handle_mouse_enter(&mut v, &mut PlotterMouseEventArgs::new(ScreenPoint::new(A.0, A.1), PlotterModifierKeys::CONTROL)), "Ctrl + enter hovers too");
    assert_eq!(c.mouse_hover_manipulator_count(), 1, "the hover tracker runs (the plot was panned: nothing is near A now)");
}

#[test]
fn an_enter_with_held_modifiers_starts_the_web_hover_and_an_exact_binding_still_wins() {
    for held in [PlotterModifierKeys::SHIFT, PlotterModifierKeys::CONTROL, PlotterModifierKeys::ALT, PlotterModifierKeys::SHIFT | PlotterModifierKeys::CONTROL] {
        let mut c = PlotController::new();
        let mut v = view();
        assert!(c.handle_mouse_enter(&mut v, &mut PlotterMouseEventArgs::new(ScreenPoint::new(A.0, A.1), held)), "{held:?} held on entry");
        assert_eq!(c.mouse_hover_manipulator_count(), 1);
        assert!(v.tracker.is_some(), "{held:?}: the hover tracker shows");
    }
    // A binding for exactly those modifiers wins over the fall-back.
    let mut c = PlotController::new();
    c.bind_mouse_enter_modifiers(PlotterModifierKeys::SHIFT, PlotCommands::hover_points_only_track());
    let mut v = view();
    let mid = ((A.0 + B.0) / 2.0, (A.1 + B.1) / 2.0);
    assert!(c.handle_mouse_enter(&mut v, &mut PlotterMouseEventArgs::new(ScreenPoint::new(mid.0, mid.1), PlotterModifierKeys::SHIFT)));
    assert!(v.tracker.is_none(), "points-only finds no data point between the points");
    // The desktop preset binds no enter gesture at all (as .NET): nothing hovers there, with or without keys.
    let mut d = PlotController::with_desktop_bindings();
    let mut v = view();
    assert!(!d.handle_mouse_enter(&mut v, &mut PlotterMouseEventArgs::new(ScreenPoint::new(A.0, A.1), PlotterModifierKeys::SHIFT)));
    assert_eq!(d.mouse_hover_manipulator_count(), 0);
}

fn run_hover(command: crate::DelegatePlotCommand<PlotterMouseEventArgs>, expected: &[Shown], hides: &[bool], name: &str) {
    let mut c = PlotController::without_bindings();
    c.bind_mouse_enter(command);
    let mut v = view();
    let pts = path();
    assert!(c.handle_mouse_enter(&mut v, &mut mv(pts[0].0, pts[0].1)));
    assert_shown(&mut v, expected[0], &format!("{name} enter"));
    for (i, q) in pts.iter().enumerate().skip(1) {
        assert!(c.handle_mouse_move(&mut v, &mut mv(q.0, q.1)));
        let hidden = v.log.iter().any(|l| l == "hidetracker");
        assert_eq!(hidden, hides[i], "{name} move {i}: {:?}", v.log);
        assert_shown(&mut v, expected[i], &format!("{name} move {i}"));
    }
    assert!(c.handle_mouse_leave(&mut v, &mut mv(0.0, 0.0)));
    assert_eq!(v.take_log(), "hidetracker");
}

#[test]
fn hover_track_and_hover_points_only_track_as_observed() {
    let hides = [false, false, false, false, true, true, true, true];
    run_hover(PlotCommands::hover_track(), &[T0, T1, T2, T3, None, None, None, None], &hides, "HoverTrack");
    run_hover(PlotCommands::hover_points_only_track(), &[P34, None, None, P41, None, None, None, None], &hides, "HoverPointsOnlyTrack");
}
