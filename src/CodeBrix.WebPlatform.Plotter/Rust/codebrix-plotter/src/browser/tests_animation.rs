//! Host tests of the layer's part in the plot animations: the frame time it hands the model, the
//! scene it builds again at each new time while something animates, and the clock it runs while
//! an animation runs and pauses after the last one.

use codebrix_webgpu::{CanvasClock, CanvasInput, ModifierKeys};
use codebrix_webgpu_animation::text::FontRegistry;

use super::PlotLayer;
use crate::animation::{AnimationCurve, EasingKind, PlotAnimationOptions};
use crate::axes::{AxisPosition, LinearAxis};
use crate::series::LineSeries;
use crate::{DataPoint, PlotController, PlotModel, SharedPlotModel};

fn model(animation: PlotAnimationOptions) -> SharedPlotModel {
    let mut m = PlotModel { animation, ..Default::default() };
    m.axes.push(LinearAxis::new(AxisPosition::Bottom));
    m.axes.push(LinearAxis::new(AxisPosition::Left));
    m.series.push(LineSeries::from_points((0..=20).map(|i| DataPoint::new(i as f64, (i as f64).sqrt()))));
    SharedPlotModel::new(m)
}

fn x_range(model: &SharedPlotModel) -> (f64, f64) {
    model.read(|m| (m.axes[0].common().actual_minimum(), m.axes[0].common().actual_maximum()))
}

fn wheel(delta_y: f64) -> CanvasInput {
    CanvasInput::Wheel { delta_x: 0.0, delta_y, x: 300.0, y: 200.0, modifiers: ModifierKeys::NONE }
}

fn eased() -> PlotAnimationOptions {
    PlotAnimationOptions { eased_view: Some(AnimationCurve::new(0.5, EasingKind::Linear)), ..Default::default() }
}

#[test]
fn the_layer_runs_its_driven_clock_while_the_plot_animates_and_pauses_it_after_the_last_animation() {
    let m = model(eased());
    let layer = PlotLayer::interactive(m.clone(), FontRegistry::new(), PlotController::new());
    let clock = CanvasClock::new();
    clock.pause();
    layer.set_driven_clock(Some(clock.clone()));
    assert!(layer.frame_on_host(0.0, 600.0, 400.0));
    assert!(clock.is_paused(), "a still plot keeps the clock paused");
    let built = layer.stats().scenes_built;
    layer.handle_input(&wheel(-100.0));
    assert!(layer.is_animating());
    assert!(!clock.is_paused(), "the wheel's animation runs the clock");
    let start = x_range(&m);
    layer.frame_on_host(0.0, 600.0, 400.0);
    layer.frame_on_host(0.25, 600.0, 400.0);
    let mid = x_range(&m);
    assert!(mid != start, "the range moved: {start:?} -> {mid:?}");
    assert!(layer.stats().scenes_built >= built + 2, "a new scene at each new time");
    let before_end = layer.stats().scenes_built;
    layer.frame_on_host(0.25, 600.0, 400.0);
    assert_eq!(layer.stats().scenes_built, before_end, "the same time again builds nothing");
    layer.frame_on_host(0.5, 600.0, 400.0);
    assert!(!layer.is_animating());
    assert!(clock.is_paused(), "paused again after the last animation");
    let after = layer.stats().scenes_built;
    layer.frame_on_host(0.6, 600.0, 400.0);
    assert_eq!(layer.stats().scenes_built, after, "nothing more is built once it is still");
}

#[test]
fn without_a_driven_clock_the_layer_never_touches_a_clock_and_with_the_animations_off_nothing_changes() {
    let clock = CanvasClock::new();
    clock.pause();
    let m = model(eased());
    let layer = PlotLayer::interactive(m.clone(), FontRegistry::new(), PlotController::new());
    layer.frame_on_host(1.0, 600.0, 400.0);
    layer.handle_input(&wheel(-100.0));
    assert!(clock.is_paused());
    // Off: the wheel changes the range at once, the scene is built once for it.
    let m = model(PlotAnimationOptions::none());
    let layer = PlotLayer::interactive(m.clone(), FontRegistry::new(), PlotController::new());
    layer.set_driven_clock(Some(clock.clone()));
    layer.frame_on_host(1.0, 600.0, 400.0);
    let start = x_range(&m);
    layer.handle_input(&wheel(-100.0));
    assert!(!layer.is_animating() && clock.is_paused());
    layer.frame_on_host(1.0, 600.0, 400.0);
    let zoomed = x_range(&m);
    assert_ne!(zoomed, start);
    layer.frame_on_host(2.0, 600.0, 400.0);
    assert_eq!(x_range(&m), zoomed);
}

#[test]
fn reduced_motion_turns_the_animations_off_and_replay_entrance_asks_for_the_entrance_again() {
    let m = model(PlotAnimationOptions::all());
    let layer = PlotLayer::interactive(m.clone(), FontRegistry::new(), PlotController::new());
    layer.set_reduced_motion_override(Some(true));
    layer.frame_on_host(0.0, 600.0, 400.0);
    assert!(!layer.is_animating(), "no entrance with reduced motion");
    layer.handle_input(&wheel(-100.0));
    assert!(!layer.is_animating(), "no eased zoom with reduced motion");
    layer.set_reduced_motion_override(Some(false));
    layer.frame_on_host(1.0, 600.0, 400.0);
    layer.replay_entrance();
    assert!(layer.is_animating());
    layer.frame_on_host(1.0, 600.0, 400.0);
    layer.frame_on_host(9.0, 600.0, 400.0);
    assert!(!layer.is_animating());
}

// ---- Two layers of one model on their own clocks; an export during a transition;
// ---- a frame whose scene cannot be built keeps the scene it had.

fn frame(layer: &PlotLayer, t: f64) {
    layer.set_frame_time(t);
    layer.build_scenes(600.0, 400.0, 1.0);
}

#[test]
fn two_layers_of_one_model_on_different_clocks_both_ease_a_wheel_zoom_on_the_clock_of_the_layer_acted_on() {
    let m = model(PlotAnimationOptions { eased_view: Some(AnimationCurve::new(0.5, EasingKind::Linear)), ..Default::default() });
    let a = PlotLayer::interactive(m.clone(), FontRegistry::new(), PlotController::new());
    let b = PlotLayer::interactive(m.clone(), FontRegistry::new(), PlotController::new());
    // A's clock is at 5 s, B's (mounted later) at 0 s.
    frame(&a, 5.0);
    frame(&b, 0.0);
    a.handle_input(&wheel(-100.0));
    assert_eq!(m.read(|m| m.animation_clock_driver()), Some(a.animation_view_id()), "the layer acted on drives");
    let target = m.read(|m| m.axis_animation_target(0)).unwrap();
    let mut shown = Vec::new();
    for k in 1..=6 {
        frame(&a, 5.0 + k as f64 / 10.0);
        let at_a = x_range(&m);
        let built = b.stats().scenes_built;
        frame(&b, k as f64 / 10.0);
        assert!(b.stats().scenes_built > built || !m.read(|m| m.has_animations()), "B builds its scene at each new time of the model's clock");
        assert_eq!(x_range(&m), at_a, "both layers show one state");
        shown.push(at_a);
    }
    assert!(shown.windows(2).filter(|w| w[0] != w[1]).count() >= 4, "eased over A's 0.5 s: {shown:?}");
    assert_eq!(*shown.last().unwrap(), target);
    // Then a wheel on B: B takes the clock, and the zoom runs on B's clock.
    b.handle_input(&wheel(-100.0));
    assert_eq!(m.read(|m| m.animation_clock_driver()), Some(b.animation_view_id()));
    frame(&b, 0.85);
    frame(&a, 5.6);
    assert!(m.read(|m| m.is_animating()), "a quarter of B's zoom");
    frame(&b, 1.1);
    frame(&a, 5.6);
    assert!(!m.read(|m| m.is_animating()));
    // A detached layer lets go of the clock.
    b.detach();
    assert_eq!(m.read(|m| m.animation_clock_driver()), None);
}

#[test]
fn export_svg_of_a_layer_during_a_data_transition_shows_the_new_data_and_the_transition_runs_on() {
    let m = model(PlotAnimationOptions { data_transitions: Some(AnimationCurve::new(1.0, EasingKind::Linear)), ..Default::default() });
    let layer = PlotLayer::new(m.clone(), FontRegistry::new());
    frame(&layer, 0.0);
    m.update(|m| m.series.get_as_mut::<LineSeries>(0).unwrap().points.iter_mut().for_each(|p| p.y *= 4.0));
    m.invalidate_plot(true);
    frame(&layer, 0.0);
    frame(&layer, 0.5);
    let svg = super::export_svg(&layer, &crate::rendering::SvgExporter::new(600.0, 400.0)).unwrap();
    let mut still = m.read(|m| {
        let mut s = PlotModel::default();
        s.axes.push(LinearAxis::new(AxisPosition::Bottom));
        s.axes.push(LinearAxis::new(AxisPosition::Left));
        s.series.push(LineSeries::from_points(m.series.get_as::<LineSeries>(0).unwrap().points.clone()));
        s
    });
    let final_svg = crate::rendering::SvgExporter::new(600.0, 400.0).export_to_string(&mut still);
    let poly = |s: &str| s.lines().filter(|l| l.starts_with("<polyline")).map(str::to_string).collect::<Vec<_>>();
    assert_eq!(poly(&svg), poly(&final_svg), "the export shows the new data");
    assert_eq!(svg, final_svg, "the whole document is the still plot's");
    assert!(layer.is_animating(), "the live transition runs on");
    frame(&layer, 0.99);
    assert!(layer.is_animating());
    frame(&layer, 1.0);
    assert!(!layer.is_animating(), "it ends when it would have ended without the export");
}

#[test]
fn a_frame_whose_scene_cannot_be_built_keeps_the_scene_the_layer_had() {
    let m = model(PlotAnimationOptions { eased_view: Some(AnimationCurve::new(0.5, EasingKind::Linear)), ..Default::default() });
    let layer = PlotLayer::interactive(m.clone(), FontRegistry::new(), PlotController::new());
    frame(&layer, 0.0);
    let kept = layer.scene_stats().0;
    assert!(kept.points > 0);
    layer.handle_input(&wheel(-100.0));
    // The model is busy (an application holds it) during the next frame: nothing can be built ...
    let busy = m.borrow_mut();
    assert!(!layer.frame_on_host(0.1, 600.0, 400.0));
    drop(busy);
    // ... and the scene the frame draws is the one the layer kept (never a blank frame).
    assert_eq!(layer.scene_stats().0, kept);
    assert!(layer.frame_on_host(0.2, 600.0, 400.0));
}
