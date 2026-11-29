//! Pan, zoom rectangle, wheel, zoom steps, keys and reset against the axis ranges observed from
//! the published .NET package for the same inputs (the observation program, `out_pan.txt`,
//! `out_zoomrect.txt`, `out_wheel.txt`, `out_keys.txt`): the same model (bottom and left linear
//! axes, x 0..=10 against (x - 5)^2) in 600 x 400, measured 0.6 x 1.2 of the font size.

use super::tests_support::{assert_ranges, down, left, line_model, mv, wheel, FakeView, START};
use crate::axes::{AxisPosition, LinearAxis};
use crate::{DataPoint, PlotCommands, PlotController, PlotModel, PlotterKey, PlotterKeyEventArgs, PlotterModifierKeys, PlotterMouseButton};

const NONE: PlotterModifierKeys = PlotterModifierKeys::NONE;
const CTRL: PlotterModifierKeys = PlotterModifierKeys::CONTROL;

fn controller_with_left(command: crate::DelegatePlotCommand<crate::PlotterMouseDownEventArgs>) -> PlotController {
    let mut c = PlotController::without_bindings();
    c.bind_mouse_down(PlotterMouseButton::Left, command);
    c
}

fn view_with(f: impl FnOnce(&mut PlotModel)) -> FakeView {
    let mut m = line_model();
    f(&mut m);
    FakeView::new(m)
}

fn x_axis(m: &mut PlotModel) -> &mut LinearAxis {
    m.axes.get_as_mut::<LinearAxis>(0).unwrap()
}

fn y_axis(m: &mut PlotModel) -> &mut LinearAxis {
    m.axes.get_as_mut::<LinearAxis>(1).unwrap()
}

#[test]
fn a_pan_drag_moves_both_axes_as_observed() {
    let mut c = controller_with_left(PlotCommands::pan_at());
    let mut v = FakeView::new(line_model());
    assert_ranges(&v, &START, "start");
    assert!(c.handle_mouse_down(&mut v, &mut left(300.0, 200.0)));
    assert_eq!(v.take_log(), "cursor Pan");
    assert!(c.handle_mouse_move(&mut v, &mut mv(350.0, 180.0)));
    assert_ranges(&v, &[(-1.024918389553863, 9.175081610446137), (-1.7013375071143995, 23.7986624928856)], "move 1");
    assert!(c.handle_mouse_move(&mut v, &mut mv(400.0, 150.0)));
    assert_ranges(&v, &[(-1.9438373084727818, 8.256162691527217), (-3.878343767785999, 21.621656232214)], "move 2");
    assert_eq!(v.take_log(), "invalidate False; invalidate False");
    assert!(c.handle_mouse_up(&mut v, &mut mv(400.0, 150.0)));
    assert_eq!(v.take_log(), "cursor Default");
    assert!(!c.handle_mouse_move(&mut v, &mut mv(450.0, 150.0)), "no manipulator after the button is up");
    assert_ranges(&v, &[(-1.9438373084727818, 8.256162691527217), (-3.878343767785999, 21.621656232214)], "after up");
}

#[test]
fn a_pan_that_starts_beside_the_plot_moves_only_the_axis_there() {
    let mut c = controller_with_left(PlotCommands::pan_at());
    let mut v = FakeView::new(line_model());
    c.handle_mouse_down(&mut v, &mut left(20.0, 200.0));
    c.handle_mouse_move(&mut v, &mut mv(40.0, 250.0));
    c.handle_mouse_up(&mut v, &mut mv(40.0, 250.0));
    assert_ranges(&v, &[START[0], (3.378343767785999, 28.878343767786)], "over the left axis");
    let mut v = FakeView::new(line_model());
    c.handle_mouse_down(&mut v, &mut left(300.0, 390.0));
    c.handle_mouse_move(&mut v, &mut mv(250.0, 370.0));
    c.handle_mouse_up(&mut v, &mut mv(250.0, 370.0));
    assert_ranges(&v, &[(0.8249183895538629, 11.024918389553862), START[1]], "under the plot");
}

#[test]
fn a_pan_respects_is_pan_enabled() {
    let mut c = controller_with_left(PlotCommands::pan_at());
    let mut v = view_with(|m| x_axis(m).is_pan_enabled = false);
    c.handle_mouse_down(&mut v, &mut left(300.0, 200.0));
    c.handle_mouse_move(&mut v, &mut mv(350.0, 150.0));
    c.handle_mouse_up(&mut v, &mut mv(350.0, 150.0));
    assert_ranges(&v, &[START[0], (-3.878343767785999, 21.621656232214)], "x disabled");
    let mut v = view_with(|m| {
        x_axis(m).is_pan_enabled = false;
        y_axis(m).is_pan_enabled = false;
    });
    assert!(!c.handle_mouse_down(&mut v, &mut left(300.0, 200.0)));
    assert!(!c.handle_mouse_move(&mut v, &mut mv(350.0, 150.0)));
    assert!(!c.handle_mouse_up(&mut v, &mut mv(350.0, 150.0)));
    assert_ranges(&v, &START, "both disabled");
    assert_eq!(v.take_log(), "");
}

fn zoom_drag(v: &mut FakeView, from: (f64, f64), to: (f64, f64)) -> String {
    let mut c = controller_with_left(PlotCommands::zoom_rectangle());
    assert!(c.handle_mouse_down(v, &mut left(from.0, from.1)));
    assert!(c.handle_mouse_move(v, &mut mv(to.0, to.1)));
    assert!(c.handle_mouse_up(v, &mut mv(to.0, to.1)));
    v.take_log()
}

#[test]
fn a_zoom_rectangle_shows_while_dragged_and_zooms_as_observed() {
    let mut c = controller_with_left(PlotCommands::zoom_rectangle());
    let mut v = FakeView::new(line_model());
    assert!(c.handle_mouse_down(&mut v, &mut left(200.0, 100.0)));
    assert_eq!(v.take_log(), "zoomrect [200,100,0,0]; cursor ZoomRectangle");
    assert!(c.handle_mouse_move(&mut v, &mut mv(300.0, 150.0)));
    assert_eq!(v.take_log(), "zoomrect [200,100,100,50]");
    assert!(c.handle_mouse_move(&mut v, &mut mv(400.0, 300.0)));
    assert_eq!(v.take_log(), "zoomrect [200,100,200,200]");
    assert_ranges(&v, &START, "nothing zooms before the release");
    assert!(c.handle_mouse_up(&mut v, &mut mv(400.0, 300.0)));
    assert_eq!(v.take_log(), "cursor Default; hidezoom; invalidate True");
    let zoomed = [(2.981828073993471, 6.6815016322089225), (4.582953898690953, 19.096328969834946)];
    assert_ranges(&v, &zoomed, "plain");
    let mut v = FakeView::new(line_model());
    zoom_drag(&mut v, (400.0, 300.0), (200.0, 100.0));
    assert_ranges(&v, &zoomed, "drawn the other way");
}

#[test]
fn a_zoom_rectangle_of_ten_units_or_less_zooms_nothing() {
    for (to, what) in [((208.0, 150.0), "8 x 50"), ((250.0, 110.0), "50 x 10")] {
        let mut v = FakeView::new(line_model());
        assert_eq!(zoom_drag(&mut v, (200.0, 100.0), to), format!("zoomrect [200,100,0,0]; cursor ZoomRectangle; zoomrect [200,100,{},{}]; cursor Default; hidezoom", to.0 - 200.0, to.1 - 100.0), "{what}");
        assert_ranges(&v, &START, what);
    }
    let mut v = FakeView::new(line_model());
    zoom_drag(&mut v, (200.0, 100.0), (211.0, 111.0));
    assert_ranges(&v, &[(2.981828073993471, 3.1853101196953206), (18.29809334092203, 19.096328969834946)], "11 x 11");
}

#[test]
fn a_zoom_rectangle_beyond_the_plot_is_not_clipped() {
    let mut v = FakeView::new(line_model());
    let log = zoom_drag(&mut v, (300.0, 200.0), (700.0, 500.0));
    assert!(log.contains("zoomrect [300,200,400,300]"), "{log}");
    assert_ranges(&v, &[(4.831664853101197, 12.2310119695321), (-9.930421172453041, 11.83964143426295)], "outside");
}

#[test]
fn a_zoom_rectangle_spans_the_plot_area_along_an_axis_that_cannot_zoom() {
    let mut v = view_with(|m| x_axis(m).is_zoom_enabled = false);
    let log = zoom_drag(&mut v, (200.0, 100.0), (400.0, 300.0));
    assert!(log.contains("cursor ZoomRectangle") && log.contains("zoomrect [33.4,100,551.4,200]"), "{log}");
    assert_ranges(&v, &[START[0], (4.582953898690953, 19.096328969834946)], "x disabled");
    let mut v = view_with(|m| y_axis(m).is_zoom_enabled = false);
    let log = zoom_drag(&mut v, (200.0, 100.0), (400.0, 300.0));
    assert!(log.contains("zoomrect [200,15.2,200,351.40000000000003]"), "{log}");
    assert_ranges(&v, &[(2.981828073993471, 6.6815016322089225), START[1]], "y disabled");
    let mut v = view_with(|m| {
        x_axis(m).is_zoom_enabled = false;
        y_axis(m).is_zoom_enabled = false;
    });
    let mut c = controller_with_left(PlotCommands::zoom_rectangle());
    assert!(!c.handle_mouse_down(&mut v, &mut left(200.0, 100.0)));
    assert!(!c.handle_mouse_move(&mut v, &mut mv(400.0, 300.0)));
    assert!(!c.handle_mouse_up(&mut v, &mut mv(400.0, 300.0)));
    assert_eq!(v.take_log(), "");
}

#[test]
fn a_zoom_rectangle_started_over_the_left_axis_zooms_vertically() {
    let mut v = FakeView::new(line_model());
    let log = zoom_drag(&mut v, (20.0, 100.0), (200.0, 300.0));
    assert!(log.starts_with("zoomrect [20,100,0,0]; cursor ZoomVertical; zoomrect [33.4,100,551.4,200]"), "{log}");
    assert_ranges(&v, &[START[0], (4.582953898690953, 19.096328969834946)], "over the left axis");
}

/// Wheel turns (desktop bindings) and the ranges observed after each, from the start.
#[test]
fn the_wheel_zooms_about_the_pointer_as_observed() {
    type WheelCase = ((f64, f64), i32, PlotterModifierKeys, [(f64, f64); 2]);
    let cases: &[WheelCase] = &[
        ((300.0, 200.0), 120, NONE, [(0.4283926628322723, 9.535535519975127), (1.0453187250996034, 23.813175867956744)]),
        ((300.0, 200.0), -120, NONE, [(-0.6917997823721436, 10.732200217627856), (-1.700756972111554, 26.859243027888446)]),
        ((100.0, 50.0), 240, NONE, [(0.1384499280424022, 8.364256379655306), (4.196710852442763, 24.761226981475023)]),
        ((300.0, 200.0), 30, NONE, [(0.043640723876734455, 9.946553345235957), (0.10212547866785293, 24.85940703206591)]),
        ((300.0, 200.0), 1200, NONE, [(2.5899990107824715, 7.226362647146107), (6.344349873234337, 17.935258964143426)]),
        ((300.0, 200.0), -1200, NONE, [(-6.0179978237214335, 16.42200217627856), (-14.757569721115543, 41.342430278884464)]),
        ((300.0, 200.0), 12000, NONE, [(4.452306018247259, 5.236921402862643), (10.909669016242722, 12.871207477781184)]),
        ((300.0, 200.0), -12000, NONE, [(-59.27997823721436, 73.32002176278564), (-145.32569721115541, 186.1743027888446)]),
        ((300.0, 200.0), 120, CTRL, [(0.07137059335100826, 9.916930438910851), (0.1701033703025736, 24.784002984202186)]),
        ((300.0, 200.0), -120, CTRL, [(-0.2775399347116423, 10.289660065288356), (-0.6852270916334664, 25.732772908366535)]),
        ((20.0, 200.0), 120, NONE, [START[0], (1.0453187250996034, 23.813175867956744)]),
        ((300.0, 390.0), 120, NONE, [(0.4283926628322723, 9.535535519975127), START[1]]),
    ];
    for (at, delta, mods, expected) in cases {
        for mut c in [PlotController::new(), PlotController::with_desktop_bindings()] {
            let mut v = FakeView::new(line_model());
            assert!(c.handle_mouse_wheel(&mut v, &mut wheel(at.0, at.1, *delta, *mods)));
            assert_ranges(&v, expected, &format!("wheel {delta} {mods} at {at:?}"));
            assert_eq!(v.take_log(), "invalidate False");
        }
    }
}

#[test]
fn the_wheel_respects_is_zoom_enabled() {
    let mut c = PlotController::new();
    let mut v = view_with(|m| x_axis(m).is_zoom_enabled = false);
    assert!(c.handle_mouse_wheel(&mut v, &mut wheel(300.0, 200.0, 120, NONE)));
    assert_ranges(&v, &[START[0], (1.0453187250996034, 23.813175867956744)], "x disabled");
    let mut v = view_with(|m| {
        x_axis(m).is_zoom_enabled = false;
        y_axis(m).is_zoom_enabled = false;
    });
    assert!(!c.handle_mouse_wheel(&mut v, &mut wheel(300.0, 200.0, 120, NONE)));
    assert!(!c.handle_mouse_wheel(&mut FakeView::new(line_model()), &mut wheel(300.0, 200.0, 120, PlotterModifierKeys::SHIFT)), "Shift + wheel is not bound");
}

#[test]
fn the_extra_buttons_zoom_one_step_about_the_pointer_in_the_desktop_preset() {
    let mut c = PlotController::with_desktop_bindings();
    for (b, expected) in [
        (PlotterMouseButton::XButton1, [(0.1348411834810097, 9.849126897766723), (0.3256972111553793, 24.611411496869664)]),
        (PlotterMouseButton::XButton2, [(-0.34658324265505946, 10.36341675734494), (-0.8544820717131483, 25.920517928286856)]),
    ] {
        let mut v = FakeView::new(line_model());
        assert!(c.handle_mouse_down(&mut v, &mut down(300.0, 200.0, b, NONE, 1)));
        assert_ranges(&v, &expected, &format!("{b:?}"));
        assert!(!c.handle_mouse_up(&mut v, &mut mv(300.0, 200.0)), "observed: the release is not handled");
    }
}

#[test]
fn the_keys_pan_and_zoom_as_observed() {
    let k = |key, mods| (key, mods);
    let cases = [
        (k(PlotterKey::Left, NONE), [(0.92, 11.12), START[1]]),
        (k(PlotterKey::Right, NONE), [(-1.12, 9.08), START[1]]),
        (k(PlotterKey::Up, NONE), [START[0], (-2.8000000000000003, 22.7)]),
        (k(PlotterKey::Down, NONE), [START[0], (2.3000000000000003, 27.8)]),
        (k(PlotterKey::Left, CTRL), [(0.001999999999999988, 10.202), START[1]]),
        (k(PlotterKey::Right, CTRL), [(-0.202, 9.998), START[1]]),
        (k(PlotterKey::Up, CTRL), [START[0], (-0.505, 24.995)]),
        (k(PlotterKey::Down, CTRL), [START[0], (0.0050000000000000044, 25.505)]),
        (k(PlotterKey::Add, NONE), [(0.44642857142857206, 9.553571428571427), (1.1160714285714288, 23.88392857142857)]),
        (k(PlotterKey::Subtract, NONE), [(-0.7954545454545441, 10.795454545454543), (-1.9886363636363633, 26.988636363636363)]),
        (k(PlotterKey::Add, CTRL), [(-0.039525691699604515, 10.039525691699605), (-0.09881422924901173, 25.09881422924901)]),
        (k(PlotterKey::Subtract, CTRL), [(-0.16194331983805643, 10.161943319838056), (-0.4048582995951424, 25.40485829959514)]),
    ];
    for ((key, mods), expected) in cases {
        for mut c in [PlotController::new(), PlotController::with_desktop_bindings()] {
            let mut v = FakeView::new(line_model());
            assert!(c.handle_key_down(&mut v, &mut PlotterKeyEventArgs::new(key, mods)));
            assert_ranges(&v, &expected, &format!("{key:?} {mods}"));
            assert_eq!(v.take_log(), "invalidate False");
        }
    }
    let mut c = PlotController::with_desktop_bindings();
    for (key, expected) in [
        (PlotterKey::PageUp, [(0.44642857142857206, 9.553571428571427), (1.1160714285714288, 23.88392857142857)]),
        (PlotterKey::PageDown, [(-0.7954545454545441, 10.795454545454543), (-1.9886363636363633, 26.988636363636363)]),
    ] {
        let mut v = FakeView::new(line_model());
        assert!(c.handle_key_down(&mut v, &mut PlotterKeyEventArgs::new(key, NONE)));
        assert_ranges(&v, &expected, &format!("{key:?}"));
        assert!(!PlotController::new().handle_key_down(&mut FakeView::new(line_model()), &mut PlotterKeyEventArgs::new(key, NONE)), "web: {key:?} is the page's");
    }
}

#[test]
fn a_and_home_reset_after_several_steps() {
    let mut c = PlotController::new();
    let mut v = FakeView::new(line_model());
    for key in [PlotterKey::Left, PlotterKey::Left, PlotterKey::Up, PlotterKey::Add] {
        c.handle_key_down(&mut v, &mut PlotterKeyEventArgs::new(key, NONE));
    }
    assert_ranges(&v, &[(2.486428571428571, 11.593571428571426), (-1.4339285714285719, 21.333928571428572)], "before A");
    assert!(c.handle_key_down(&mut v, &mut PlotterKeyEventArgs::new(PlotterKey::A, NONE)));
    assert_ranges(&v, &START, "after A");
    let mut v = view_with(|m| {
        x_axis(m).minimum = 0.0;
        x_axis(m).maximum = 10.0;
    });
    c.handle_key_down(&mut v, &mut PlotterKeyEventArgs::new(PlotterKey::Right, NONE));
    assert_ranges(&v, &[(-1.0, 9.0), START[1]], "explicit range, Right");
    c.handle_key_down(&mut v, &mut PlotterKeyEventArgs::new(PlotterKey::Home, NONE));
    assert_ranges(&v, &[(0.0, 10.0), START[1]], "explicit range, Home");
}

#[test]
fn reset_at_resets_every_axis() {
    let mut c = PlotController::with_desktop_bindings();
    let mut v = FakeView::new(line_model());
    let panned = [(-1.024918389553863, 9.175081610446137), (-3.878343767785999, 21.621656232214)];
    let pan = |c: &mut PlotController, v: &mut FakeView| {
        c.handle_mouse_down(v, &mut down(300.0, 200.0, PlotterMouseButton::Right, NONE, 1));
        c.handle_mouse_move(v, &mut mv(350.0, 150.0));
        c.handle_mouse_up(v, &mut mv(350.0, 150.0));
    };
    pan(&mut c, &mut v);
    assert_ranges(&v, &panned, "right-drag pans");
    assert!(c.handle_mouse_down(&mut v, &mut down(300.0, 200.0, PlotterMouseButton::Middle, NONE, 2)));
    assert_ranges(&v, &START, "middle double-click");
    c.handle_mouse_up(&mut v, &mut mv(300.0, 200.0));
    pan(&mut c, &mut v);
    assert!(c.handle_mouse_down(&mut v, &mut down(20.0, 200.0, PlotterMouseButton::Middle, NONE, 2)));
    assert_ranges(&v, &START, "over the left axis, both axes reset (observed)");
    // The web table: left double-click.
    let mut w = PlotController::new();
    let mut v = FakeView::new(line_model());
    w.handle_mouse_down(&mut v, &mut left(300.0, 200.0));
    w.handle_mouse_move(&mut v, &mut mv(350.0, 150.0));
    w.handle_mouse_up(&mut v, &mut mv(350.0, 150.0));
    assert_ranges(&v, &panned, "web left-drag pans");
    w.handle_mouse_down(&mut v, &mut left(350.0, 150.0));
    w.handle_mouse_up(&mut v, &mut mv(350.0, 150.0));
    assert_ranges(&v, &panned, "a single click does not move the plot");
    assert!(w.handle_mouse_down(&mut v, &mut down(350.0, 150.0, PlotterMouseButton::Left, NONE, 2)));
    w.handle_mouse_up(&mut v, &mut mv(350.0, 150.0));
    assert_ranges(&v, &START, "web double-click");
}

#[test]
fn stacked_sub_plots_pan_and_zoom_the_axis_under_the_pointer() {
    // Observed: a bottom axis and two left axes stacked (y1 0..0.5, y2 0.5..1), a series on each.
    let mut m = PlotModel::default();
    m.axes.push(LinearAxis::new(AxisPosition::Bottom));
    for (key, s, e) in [("y1", 0.0, 0.5), ("y2", 0.5, 1.0)] {
        let mut a = LinearAxis::new(AxisPosition::Left);
        a.key = key.into();
        a.start_position = s;
        a.end_position = e;
        m.axes.push(a);
    }
    let mut s1 = crate::series::LineSeries::from_points((0..=10).map(|i| DataPoint::new(i as f64, i as f64)));
    s1.y_axis_key = "y1".into();
    let mut s2 = crate::series::LineSeries::from_points((0..=10).map(|i| DataPoint::new(i as f64, 100.0 - i as f64)));
    s2.y_axis_key = "y2".into();
    m.series.push(s1);
    m.series.push(s2);
    let mut v = FakeView::new(m);
    let start = [(-0.1, 10.1), (-0.1, 10.1), (89.9, 100.1)];
    assert_ranges(&v, &start, "start");
    let mut c = PlotController::with_desktop_bindings();
    let mut drag = |v: &mut FakeView, from: (f64, f64), to: (f64, f64)| {
        c.handle_mouse_down(v, &mut down(from.0, from.1, PlotterMouseButton::Right, NONE, 1));
        c.handle_mouse_move(v, &mut mv(to.0, to.1));
        c.handle_mouse_up(v, &mut mv(to.0, to.1));
    };
    drag(&mut v, (300.0, 300.0), (330.0, 280.0));
    assert_ranges(&v, &[(-0.6622932745314223, 9.537706725468578), (-1.2610700056915194, 8.93892999430848), start[2]], "lower half");
    drag(&mut v, (300.0, 100.0), (330.0, 80.0));
    assert_ranges(
        &v,
        &[(-1.220891303008969, 8.97910869699103), (-1.2610700056915194, 8.93892999430848), (88.73892999430849, 98.93892999430848)],
        "upper half",
    );
    let mut c = PlotController::with_desktop_bindings();
    c.handle_mouse_down(&mut v, &mut down(300.0, 300.0, PlotterMouseButton::Middle, NONE, 2));
    c.handle_mouse_up(&mut v, &mut mv(300.0, 300.0));
    assert_ranges(&v, &start, "ResetAt in the lower half resets all");
    c.handle_mouse_wheel(&mut v, &mut wheel(300.0, 100.0, 120, NONE));
    assert_ranges(&v, &[(0.42092455504803894, 9.528067412190897), start[1], (90.46539962598585, 99.5725424831287)], "wheel in the upper half");
    c.handle_key_down(&mut v, &mut PlotterKeyEventArgs::new(PlotterKey::A, NONE));
    c.handle_mouse_wheel(&mut v, &mut wheel(10.0, 100.0, 120, NONE));
    assert_ranges(&v, &[start[0], start[1], (90.46539962598585, 99.5725424831287)], "wheel left of the upper axis");
    c.handle_key_down(&mut v, &mut PlotterKeyEventArgs::new(PlotterKey::A, NONE));
    c.handle_mouse_wheel(&mut v, &mut wheel(300.0, 395.0, 120, NONE));
    assert_ranges(&v, &start, "wheel below the bottom axis' band: nothing");
}
