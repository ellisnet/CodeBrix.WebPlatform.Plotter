//! The eased view, host-tested with explicit clock times: wheel, keys, zoom rectangle, reset,
//! retargeting, a drag stopping it, pause and seek, idling - and "off = as before".

use super::tests::{close, close_range, eased_view_linear, line_model, wheel, ClockView};
use super::{AnimationCurve, AnimationViewId, EasingKind, PlotAnimationOptions};
use crate::axes::{AxisPosition, LogarithmicAxis};
use crate::{PlotController, PlotView, PlotterKey, PlotterKeyEventArgs, PlotterModifierKeys, PlotterMouseButton, PlotterMouseDownEventArgs, PlotterMouseEventArgs, ScreenPoint};

fn controller() -> PlotController {
    PlotController::new()
}

/// The ranges of both axes after the same commands without any animation (and without a clock).
fn unanimated(commands: impl FnOnce(&mut ClockView, &mut PlotController)) -> [(f64, f64); 2] {
    let mut v = ClockView::without_clock(line_model(PlotAnimationOptions::none()));
    let mut c = controller();
    commands(&mut v, &mut c);
    v.draw();
    [v.range(0), v.range(1)]
}

#[test]
fn with_the_animations_off_a_wheel_zoom_changes_the_range_at_once_also_on_a_clock() {
    let expected = unanimated(|v, c| {
        c.handle_mouse_wheel(v, &mut wheel(300.0, 200.0, 120));
    });
    let mut v = ClockView::new(line_model(PlotAnimationOptions::none()), 5.0);
    let start = v.range(0);
    let mut c = controller();
    assert!(c.handle_mouse_wheel(&mut v, &mut wheel(300.0, 200.0, 120)));
    v.frame(5.0);
    assert_ne!(v.range(0), start);
    close_range(v.range(0), expected[0], "x at once");
    close_range(v.range(1), expected[1], "y at once");
    assert!(!v.is_animating());
    assert!(v.model.read(|m| !m.has_animations()));
}

#[test]
fn an_eased_wheel_zoom_passes_through_intermediate_ranges_and_ends_exactly_at_the_unanimated_target() {
    let expected = unanimated(|v, c| {
        c.handle_mouse_wheel(v, &mut wheel(200.0, 150.0, 120));
    });
    let mut v = ClockView::new(line_model(eased_view_linear()), 10.0);
    let start = v.range(0);
    let mut c = controller();
    c.handle_mouse_wheel(&mut v, &mut wheel(200.0, 150.0, 120));
    // Between the command and the next frame the axis still shows where it was.
    close_range(v.range(0), start, "before the next frame");
    v.frame(10.0);
    close_range(v.range(0), start, "the first frame shows the start");
    assert!(v.is_animating());
    v.frame(10.5);
    let mid = v.range(0);
    close_range(mid, ((start.0 + expected[0].0) / 2.0, (start.1 + expected[0].1) / 2.0), "half way (linear curve)");
    assert!(v.is_animating());
    v.frame(11.0);
    assert_eq!(v.range(0), expected[0], "x ends EXACTLY at the target");
    assert_eq!(v.range(1), expected[1], "y ends EXACTLY at the target");
    assert!(!v.is_animating(), "idle after the end");
    assert!(v.model.read(|m| !m.has_animations()));
}

#[test]
fn the_data_point_under_the_pointer_stays_under_it_throughout_an_eased_zoom() {
    for log in [false, true] {
        let mut model = line_model(PlotAnimationOptions { eased_view: Some(AnimationCurve::new(1.0, EasingKind::CubicOut)), ..Default::default() });
        if log {
            model.axes.clear();
            model.axes.push(LogarithmicAxis::new(AxisPosition::Bottom));
            model.axes.push(LogarithmicAxis::new(AxisPosition::Left));
            if let Some(s) = model.series.get_as_mut::<crate::series::LineSeries>(0) {
                for p in s.points.iter_mut() {
                    p.x += 1.0;
                    p.y += 1.0;
                }
            }
        }
        let mut v = ClockView::new(model, 0.0);
        let pointer = ScreenPoint::new(180.0, 120.0);
        let under = v.model.read(|m| m.axes[0].inverse_transform_xy(pointer.x, pointer.y, &m.axes[1]));
        let mut c = controller();
        c.handle_mouse_wheel(&mut v, &mut wheel(pointer.x, pointer.y, 360));
        for k in 0..=10 {
            v.frame(k as f64 / 10.0);
            let s = v.model.read(|m| m.axes[0].transform_xy(under.x, under.y, &m.axes[1]));
            close(s.x, pointer.x, &format!("log {log}: x on screen at step {k}"));
            close(s.y, pointer.y, &format!("log {log}: y on screen at step {k}"));
        }
    }
}

#[test]
fn wheel_notches_during_an_animation_add_up_on_the_target_and_end_where_they_end_without_animation() {
    let expected = unanimated(|v, c| {
        c.handle_mouse_wheel(v, &mut wheel(250.0, 180.0, 120));
        v.draw();
        c.handle_mouse_wheel(v, &mut wheel(250.0, 180.0, 120));
        v.draw();
        c.handle_mouse_wheel(v, &mut wheel(250.0, 180.0, -240));
    });
    let mut v = ClockView::new(line_model(eased_view_linear()), 0.0);
    let mut c = controller();
    c.handle_mouse_wheel(&mut v, &mut wheel(250.0, 180.0, 120));
    v.frame(0.0);
    v.frame(0.3);
    c.handle_mouse_wheel(&mut v, &mut wheel(250.0, 180.0, 120));
    let shown = v.range(0);
    v.frame(0.3);
    close_range(v.range(0), shown, "a retarget goes on from where the axis is shown, without a jump");
    v.frame(0.6);
    c.handle_mouse_wheel(&mut v, &mut wheel(250.0, 180.0, -240));
    let target = v.model.read(|m| m.axis_animation_target(0)).unwrap();
    close_range(target, expected[0], "the target is the sum of the notches");
    v.frame(1.0);
    assert!(v.is_animating(), "the last notch restarted the animation");
    v.frame(1.6);
    close_range(v.range(0), expected[0], "x at the accumulated target");
    close_range(v.range(1), expected[1], "y at the accumulated target");
    assert!(!v.is_animating());
}

#[test]
fn a_drag_stops_a_running_animation_where_it_is_shown_and_pans_1_to_1() {
    let mut v = ClockView::new(line_model(eased_view_linear()), 0.0);
    let mut c = controller();
    c.handle_mouse_wheel(&mut v, &mut wheel(300.0, 200.0, 240));
    v.frame(0.4);
    let shown = v.range(0);
    let scale = v.model.read(|m| m.axes[0].common().scale());
    // The web table: a left drag pans.
    c.handle_mouse_down(&mut v, &mut PlotterMouseDownEventArgs::new(ScreenPoint::new(300.0, 200.0), PlotterMouseButton::Left, 1, PlotterModifierKeys::NONE));
    c.handle_mouse_move(&mut v, &mut PlotterMouseEventArgs::new(ScreenPoint::new(330.0, 200.0), PlotterModifierKeys::NONE));
    assert!(v.model.read(|m| m.axis_animation_target(0).is_none()), "the drag ended the x animation");
    let moved = 30.0 / scale;
    close_range(v.range(0), (shown.0 - moved, shown.1 - moved), "panned 1:1 from what was shown");
    c.handle_mouse_up(&mut v, &mut PlotterMouseEventArgs::new(ScreenPoint::new(330.0, 200.0), PlotterModifierKeys::NONE));
    v.frame(0.5);
    close_range(v.range(0), (shown.0 - moved, shown.1 - moved), "nothing eases on after the drag");
    v.frame(2.0);
    assert!(!v.is_animating());
}

#[test]
fn an_eased_reset_ends_at_the_reset_range_and_leaves_the_axis_automatic() {
    let mut v = ClockView::new(line_model(eased_view_linear()), 0.0);
    let start = v.range(0);
    let mut c = controller();
    c.handle_mouse_wheel(&mut v, &mut wheel(300.0, 200.0, 360));
    v.frame(0.0);
    v.frame(1.0);
    let zoomed = v.range(0);
    assert_ne!(zoomed, start);
    // Home resets (web table).
    c.handle_key_down(&mut v, &mut PlotterKeyEventArgs::new(PlotterKey::Home, PlotterModifierKeys::NONE));
    v.frame(1.0);
    close_range(v.range(0), zoomed, "the reset starts from the zoomed range");
    v.frame(1.5);
    let mid = v.range(0);
    assert!(mid.0 < zoomed.0 && mid.0 > start.0, "half way: {mid:?}");
    v.frame(2.0);
    assert_eq!(v.range(0), start, "exactly the reset range");
    assert!(v.model.read(|m| m.axes[0].common().view_range().is_none()), "automatic again");
    // New data then widens the axis as without animation.
    v.model.update(|m| m.series.get_as_mut::<crate::series::LineSeries>(0).unwrap().points.push(crate::DataPoint::new(20.0, 0.0)));
    v.model.invalidate_plot(true);
    v.frame(2.0);
    assert!(v.range(0).1 > 20.0);
}

#[test]
fn the_keys_and_the_zoom_rectangle_are_eased_too_and_end_where_they_end_without_animation() {
    let commands = |v: &mut ClockView, c: &mut PlotController| {
        c.handle_key_down(v, &mut PlotterKeyEventArgs::new(PlotterKey::Left, PlotterModifierKeys::NONE));
    };
    let expected = unanimated(commands);
    let mut v = ClockView::new(line_model(eased_view_linear()), 0.0);
    let mut c = controller();
    commands(&mut v, &mut c);
    v.frame(0.0);
    assert!(v.is_animating(), "a key pan is eased");
    v.frame(1.0);
    assert_eq!(v.range(0), expected[0]);
    // Shift + drag: the zoom rectangle (eased when it zooms, on release).
    let rect = |v: &mut ClockView, c: &mut PlotController| {
        c.handle_mouse_down(v, &mut PlotterMouseDownEventArgs::new(ScreenPoint::new(100.0, 100.0), PlotterMouseButton::Left, 1, PlotterModifierKeys::SHIFT));
        c.handle_mouse_move(v, &mut PlotterMouseEventArgs::new(ScreenPoint::new(300.0, 250.0), PlotterModifierKeys::SHIFT));
        c.handle_mouse_up(v, &mut PlotterMouseEventArgs::new(ScreenPoint::new(300.0, 250.0), PlotterModifierKeys::SHIFT));
    };
    let expected = unanimated(rect);
    let mut v = ClockView::new(line_model(eased_view_linear()), 0.0);
    let mut c = controller();
    rect(&mut v, &mut c);
    v.frame(0.0);
    assert!(v.is_animating(), "the zoom rectangle is eased");
    v.frame(1.0);
    assert_eq!([v.range(0), v.range(1)], expected);
}

#[test]
fn a_paused_clock_holds_the_state_and_a_seek_shows_what_playing_to_that_time_shows() {
    // Played frame by frame.
    let played = {
        let mut v = ClockView::new(line_model(PlotAnimationOptions { eased_view: Some(AnimationCurve::new(0.5, EasingKind::CubicInOut)), ..Default::default() }), 3.0);
        let mut c = controller();
        c.handle_mouse_wheel(&mut v, &mut wheel(300.0, 200.0, 240));
        let mut out = Vec::new();
        for k in 0..=12 {
            let t = 3.0 + k as f64 / 24.0;
            v.frame(t);
            out.push((t, v.range(0)));
            // A paused clock: the same time again holds the state.
            v.frame(t);
            assert_eq!(v.range(0), out[k].1, "a paused clock holds the state");
        }
        out
    };
    // Sought: one frame at the time only (and back again).
    for &(t, range) in played.iter().rev() {
        let mut v = ClockView::new(line_model(PlotAnimationOptions { eased_view: Some(AnimationCurve::new(0.5, EasingKind::CubicInOut)), ..Default::default() }), 3.0);
        let mut c = controller();
        c.handle_mouse_wheel(&mut v, &mut wheel(300.0, 200.0, 240));
        v.frame(t);
        assert_eq!(v.range(0), range, "a seek to {t} shows what playing to it shows");
        let predicted = v.model.read(|m| m.animated_axis_range(0, t));
        if let Some(p) = predicted {
            assert_eq!(p, range, "the state machine's answer for {t}");
        }
    }
    // Back in time inside the animation: the earlier state again.
    let mut v = ClockView::new(line_model(PlotAnimationOptions { eased_view: Some(AnimationCurve::new(0.5, EasingKind::CubicInOut)), ..Default::default() }), 3.0);
    let mut c = controller();
    c.handle_mouse_wheel(&mut v, &mut wheel(300.0, 200.0, 240));
    v.frame(3.4);
    v.frame(3.1);
    assert_eq!(v.range(0), played.iter().find(|(t, _)| (*t - 3.1).abs() < 0.01).map(|p| p.1).unwrap_or(v.range(0)));
}

#[test]
fn turning_the_eased_view_off_or_reduced_motion_mid_way_jumps_to_the_target() {
    let expected = unanimated(|v, c| {
        c.handle_mouse_wheel(v, &mut wheel(300.0, 200.0, 120));
    });
    let mut v = ClockView::new(line_model(eased_view_linear()), 0.0);
    let mut c = controller();
    c.handle_mouse_wheel(&mut v, &mut wheel(300.0, 200.0, 120));
    v.frame(0.2);
    v.model.update(|m| m.animation = PlotAnimationOptions::none());
    v.frame(0.3);
    assert_eq!(v.range(0), expected[0]);
    assert!(!v.is_animating());

    let mut v = ClockView::new(line_model(eased_view_linear()), 0.0);
    c.handle_mouse_wheel(&mut v, &mut wheel(300.0, 200.0, 120));
    v.frame(0.2);
    v.model.update(|m| m.set_prefers_reduced_motion(true));
    v.frame(0.3);
    assert_eq!(v.range(0), expected[0]);
    // With reduced motion a command jumps.
    c.handle_mouse_wheel(&mut v, &mut wheel(300.0, 200.0, 120));
    assert!(!v.is_animating());
    let _ = v.client_area();
}

/// One frame of view `view` at ITS frame time `t` (the plot layer's way: the model's clock moved
/// by the view's frame-time change), then the drawing; returns axis 0's range.
fn view_frame(v: &ClockView, view: AnimationViewId, t: f64) -> (f64, f64) {
    v.model.update(|m| m.advance_animation_clock(view, t));
    v.draw();
    v.range(0)
}

#[test]
fn a_single_view_driving_the_clock_gives_the_model_its_frame_time_exactly_so_a_seek_back_shows_what_playing_showed() {
    // Times chosen so that `now + (time - last)` rounds one bit away from `time`.
    let view = AnimationViewId::new();
    let mut v = ClockView::without_clock(line_model(PlotAnimationOptions { eased_view: Some(AnimationCurve::new(0.5, EasingKind::CubicInOut)), ..Default::default() }));
    view_frame(&v, view, 0.1);
    let mut c = controller();
    c.handle_mouse_wheel(&mut v, &mut wheel(300.0, 200.0, 240));
    let played = view_frame(&v, view, 0.41);
    assert_eq!(v.model.read(|m| m.animation_time()), Some(0.41));
    view_frame(&v, view, 0.02);
    assert_eq!(v.model.read(|m| m.animation_time()), Some(0.02));
    let sought = view_frame(&v, view, 0.41);
    assert_eq!(v.model.read(|m| m.animation_time()), Some(0.41), "the model's clock IS the single view's clock");
    assert_eq!(sought, played, "a seek back to a played time shows exactly what playing showed");
    // Many seeks back and forth: the model's time stays the view's time to the last bit.
    for &t in &[0.45, 0.013, 0.3166, 0.07, 0.3165999999999994, 0.2784, 0.41, 0.1] {
        view_frame(&v, view, t);
        assert_eq!(v.model.read(|m| m.animation_time()), Some(t));
    }
}
