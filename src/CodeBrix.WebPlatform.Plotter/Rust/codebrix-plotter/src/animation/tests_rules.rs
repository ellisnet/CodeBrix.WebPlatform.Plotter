//! The rules of the plot animations, host-tested: several views on their own clocks, exports during an
//! animation, identity-based matching of series and axes, entrances through live data, the tracker
//! during a transition, the cost of a transition frame, and the documented rules of time.

use std::any::Any;
use std::cell::Cell;
use std::rc::Rc;

use super::tests::{close, line_model, ClockView};
use super::{AnimationCurve, AnimationViewId, AnimatedValues, EasingKind, PlotAnimationOptions};
use crate::axes::{AxisPosition, LinearAxis, LogarithmicAxis};
use crate::model::PlotContext;
use crate::rendering::{DrawCall, RecordingRenderContext, RenderContext, SvgExporter};
use crate::series::{AxisRangeSink, DefaultValueCycle, LineSeries, Series, SeriesCommon};
use crate::{DataPoint, PlotController, PlotModel, PlotView, PlotterError, PlotterModifierKeys, PlotterMouseEventArgs, PlotterRect, SharedPlotModel, TrackerHitResult};

const R: PlotterRect = PlotterRect { left: 0.0, top: 0.0, width: 400.0, height: 300.0 };

fn lin(d: f64) -> AnimationCurve {
    AnimationCurve::new(d, EasingKind::Linear)
}

fn draw(m: &mut PlotModel) -> Vec<DrawCall> {
    let mut rc = RecordingRenderContext::new();
    m.render(&mut rc, R);
    rc.calls
}

fn lines(calls: &[DrawCall]) -> Vec<Vec<(f64, f64)>> {
    calls.iter().filter_map(|c| if let DrawCall::Line { points, .. } = c { Some(points.iter().map(|p| (p.x, p.y)).collect()) } else { None }).collect()
}

fn flat(y: f64) -> LineSeries {
    LineSeries::from_points((0..5).map(|i| DataPoint::new(i as f64, y)))
}

/// Fixed axes 0..4 and -5..15.
fn model(opts: PlotAnimationOptions) -> PlotModel {
    let mut m = PlotModel { animation: opts, ..Default::default() };
    let mut x = LinearAxis::new(AxisPosition::Bottom);
    x.minimum = 0.0;
    x.maximum = 4.0;
    let mut y = LinearAxis::new(AxisPosition::Left);
    y.minimum = -5.0;
    y.maximum = 15.0;
    m.axes.push(x);
    m.axes.push(y);
    m
}

fn x_range(m: &PlotModel) -> (f64, f64) {
    (m.axes[0].common().actual_minimum(), m.axes[0].common().actual_maximum())
}

// ---- several views of one model, each on its own clock ----

#[test]
fn two_views_on_different_clocks_both_show_an_eased_zoom_started_on_one_of_them() {
    let mut m = model(PlotAnimationOptions { eased_view: Some(lin(0.25)), ..Default::default() });
    m.axes[0].common_mut().minimum = f64::NAN;
    m.axes[0].common_mut().maximum = f64::NAN;
    m.series.push(flat(0.0));
    m.update(true);
    let (a, b) = (AnimationViewId::new(), AnimationViewId::new());
    // View A's clock is at 5.0 (it ran an entrance earlier); view B, mounted later, at 0.0.
    m.advance_animation_clock(a, 5.0);
    draw(&mut m);
    m.advance_animation_clock(b, 0.0);
    draw(&mut m);
    let before = x_range(&m);
    // A wheel zoom on view A: A takes the clock (what the plot layer does when its input started an animation).
    let generation = m.animation_generation();
    m.ease_view_change(|m| m.zoom_all_axes(2.0));
    assert_ne!(m.animation_generation(), generation);
    m.take_animation_clock(a, 5.0);
    let target = m.axis_animation_target(0).unwrap();
    // A's next frame, 1/60 s later on ITS clock, then B's frame at ITS time.
    m.advance_animation_clock(a, 5.0 + 1.0 / 60.0);
    draw(&mut m);
    let shown_a = x_range(&m);
    assert!(m.is_animating(), "A's first frame after a 0.25 s eased zoom is not the end");
    let expected = super::interpolate_range(before, target, (1.0 / 60.0) / 0.25, false);
    close(shown_a.0, expected.0, "A shows 1/15 of the zoom (minimum)");
    close(shown_a.1, expected.1, "A shows 1/15 of the zoom (maximum)");
    m.advance_animation_clock(b, 1.0 / 60.0);
    draw(&mut m);
    assert_eq!(x_range(&m), shown_a, "B shows the same state (B does not move the clock)");
    // Both views play on; the zoom ends after 0.25 s of A's clock, in both.
    for k in 2..=15 {
        m.advance_animation_clock(a, 5.0 + k as f64 / 60.0);
        draw(&mut m);
        let at_a = x_range(&m);
        m.advance_animation_clock(b, k as f64 / 60.0);
        draw(&mut m);
        assert_eq!(x_range(&m), at_a, "frame {k}: both views show one state");
    }
    assert_eq!(x_range(&m), target);
    assert!(!m.is_animating());
    assert_eq!(m.animation_clock_driver(), Some(a));
}

#[test]
fn a_view_that_keeps_drawing_takes_the_clock_when_the_driving_view_stops_drawing() {
    let mut m = model(PlotAnimationOptions { data_transitions: Some(lin(1.0)), ..Default::default() });
    m.series.push(flat(0.0));
    m.update(true);
    let (a, b) = (AnimationViewId::new(), AnimationViewId::new());
    m.advance_animation_clock(a, 100.0);
    draw(&mut m);
    m.advance_animation_clock(b, 0.0);
    draw(&mut m);
    assert_eq!(m.animation_clock_driver(), Some(a));
    // New data; view A's canvas stops drawing (hidden, or its clock paused and idle): B keeps drawing.
    m.series.get_as_mut::<LineSeries>(0).unwrap().points = flat(10.0).points;
    m.update(true);
    assert!(m.is_animating());
    m.advance_animation_clock(b, 0.25);
    assert_eq!(m.animation_clock_driver(), Some(b), "A drew nothing since B's last frame: B drives");
    close(m.animation_time().unwrap(), 100.25, "the model's clock went on by B's own step");
    draw(&mut m);
    m.advance_animation_clock(b, 1.0);
    draw(&mut m);
    assert!(!m.is_animating(), "the transition ended on B's clock");
    // A view that lets go is forgotten; the clock goes on from where it is.
    m.release_animation_clock(b);
    assert_eq!(m.animation_clock_driver(), None);
    m.advance_animation_clock(a, 7.0);
    assert_eq!(m.animation_clock_driver(), Some(a));
    close(m.animation_time().unwrap(), 101.0, "no jump to A's time");
}

#[test]
fn one_view_on_an_application_clock_pauses_and_seeks_exactly_through_its_view_identity() {
    let opts = PlotAnimationOptions { eased_view: Some(AnimationCurve::new(0.5, EasingKind::CubicInOut)), ..Default::default() };
    let start = |view: AnimationViewId| {
        let v = ClockView::without_clock(line_model(opts));
        v.model.update(|m| m.advance_animation_clock(view, 3.0));
        v.draw();
        v.model.update(|m| m.ease_view_change(|m| m.zoom_all_axes(3.0)));
        v
    };
    let view = AnimationViewId::new();
    let v = start(view);
    let mut played = Vec::new();
    for k in 0..=12 {
        let t = 3.0 + k as f64 / 24.0;
        v.model.update(|m| m.advance_animation_clock(view, t));
        v.draw();
        played.push((t, v.range(0)));
        // A paused clock: the same time again holds the state.
        v.model.update(|m| m.advance_animation_clock(view, t));
        v.draw();
        assert_eq!(v.range(0), played[k].1);
    }
    for &(t, range) in played.iter().rev() {
        let view = AnimationViewId::new();
        let v = start(view);
        v.model.update(|m| m.advance_animation_clock(view, t));
        v.draw();
        assert_eq!(v.range(0), range, "a seek to {t} shows what playing to it shows");
        assert_eq!(v.model.read(|m| m.animation_time()), Some(t), "one view: the model's clock is the view's clock");
    }
}

#[test]
fn a_seek_back_before_an_animation_that_ended_and_was_drawn_shows_the_final_state() {
    // The documented rule (set_animation_time): an animation that reached its end and was drawn there is dropped.
    let v = ClockView::new(line_model(PlotAnimationOptions { eased_view: Some(lin(1.0)), ..Default::default() }), 0.0);
    let before = v.range(0);
    v.model.update(|m| m.ease_view_change(|m| m.zoom_all_axes(2.0)));
    v.frame(0.5);
    assert_ne!(v.range(0), before);
    v.frame(2.0);
    let end = v.range(0);
    assert!(!v.is_animating());
    v.frame(0.5);
    assert_eq!(v.range(0), end, "the final state, not the replayed animation");
}

// ---- exports show final states and leave the live animation alone ----

#[test]
fn an_export_right_after_new_data_writes_the_new_data_when_transitions_are_on() {
    let mut m = model(PlotAnimationOptions { data_transitions: Some(lin(0.5)), ..Default::default() });
    m.series.push(flat(0.0));
    m.update(true);
    m.set_animation_time(3.0);
    draw(&mut m);
    m.update(true);
    draw(&mut m);
    m.series.get_as_mut::<LineSeries>(0).unwrap().points = flat(10.0).points;
    let svg = SvgExporter::new(400.0, 300.0).export_to_string(&mut m);
    let y10 = m.axes[1].transform(10.0);
    let last = svg.lines().rfind(|l| l.starts_with("<polyline")).unwrap();
    let first_y: f64 = last.split("points=\"").nth(1).and_then(|p| p.split([',', ' ']).nth(1)).and_then(|y| y.parse().ok()).unwrap();
    assert!((first_y - y10).abs() < 1e-3, "export shows the new data: {last}");
    // The live view still eases to the new data at its next update.
    m.update(true);
    m.set_animation_time(3.25);
    assert!(m.is_animating(), "the export did not take the transition from the live view");
}

#[test]
fn an_export_right_after_an_eased_reset_writes_the_reset_view() {
    let mut m = model(PlotAnimationOptions { eased_view: Some(lin(0.25)), ..Default::default() });
    m.series.push(flat(0.0));
    m.update(true);
    m.set_animation_time(1.0);
    draw(&mut m);
    m.ease_view_change(|m| m.zoom_all_axes(4.0));
    m.set_animation_time(2.0);
    draw(&mut m);
    m.ease_view_change(|m| m.reset_all_axes());
    let _svg = SvgExporter::new(400.0, 300.0).export_to_string(&mut m);
    assert_eq!(x_range(&m), (0.0, 4.0));
    assert!(m.is_animating(), "the live reset still runs");
}

#[test]
fn an_export_during_a_transition_shows_the_final_state_and_the_live_transition_runs_on_undisturbed() {
    let build = || {
        let mut m = line_model(PlotAnimationOptions { data_transitions: Some(lin(1.0)), eased_view: Some(lin(1.0)), ..Default::default() });
        m.update(true);
        m
    };
    let start = |m: &mut PlotModel| {
        m.set_animation_time(0.0);
        draw(m);
        let s = m.series.get_as_mut::<LineSeries>(0).unwrap();
        for p in s.points.iter_mut() {
            p.y *= 2.0;
        }
        m.update(true);
        m.ease_view_change(|m| m.zoom_all_axes(1.5));
        m.set_animation_time(0.4);
        draw(m);
    };
    // Without an export.
    let mut plain = build();
    start(&mut plain);
    plain.set_animation_time(0.7);
    let expected = draw(&mut plain);
    // With an SVG export and a still drawing in between.
    let mut m = build();
    start(&mut m);
    let svg = SvgExporter::new(600.0, 400.0).export_to_string(&mut m);
    let mut still = RecordingRenderContext::new();
    m.without_animations(|m| m.render(&mut still, crate::PlotterRect::new(0.0, 0.0, 600.0, 400.0)));
    m.set_animation_time(0.7);
    assert_eq!(draw(&mut m), expected, "the live animation was neither restarted nor finished");
    // The export's polyline is the final drawing (the same model without animations at that size).
    let mut fin = line_model(PlotAnimationOptions::none());
    for p in fin.series.get_as_mut::<LineSeries>(0).unwrap().points.iter_mut() {
        p.y *= 2.0;
    }
    fin.update(true);
    fin.zoom_all_axes(1.5);
    let final_svg = SvgExporter::new(600.0, 400.0).export_to_string(&mut fin);
    let poly = |s: &str| s.lines().filter(|l| l.starts_with("<polyline")).map(str::to_string).collect::<Vec<_>>();
    assert_eq!(poly(&svg), poly(&final_svg), "the export shows the final state");
    let mut fin_still = RecordingRenderContext::new();
    fin.render(&mut fin_still, crate::PlotterRect::new(0.0, 0.0, 600.0, 400.0));
    assert_eq!(lines(&still.calls), lines(&fin_still.calls), "a still drawing shows the final state");
}

#[test]
fn a_model_never_given_a_time_draws_final_states_into_any_context() {
    let mut m = line_model(PlotAnimationOptions::all());
    let calls = draw(&mut m);
    let mut off = line_model(PlotAnimationOptions::none());
    assert_eq!(calls, draw(&mut off));
    assert!(!m.has_animations());
}

// ---- identity-based matching ----

#[test]
fn removing_a_series_leaves_the_next_one_still() {
    let mut m = model(PlotAnimationOptions { data_transitions: Some(lin(1.0)), ..Default::default() });
    m.series.push(flat(0.0));
    m.series.push(flat(10.0));
    m.update(true);
    m.set_animation_time(0.0);
    draw(&mut m);
    m.update(true);
    draw(&mut m);
    let y10 = m.axes[1].transform(10.0);
    m.series.remove(0);
    m.update(true);
    m.set_animation_time(0.5);
    assert!(!m.is_animating());
    let l = lines(&draw(&mut m));
    let drawn_y = l.iter().find(|l| l.len() == 5).unwrap()[0].1;
    close(drawn_y, y10, "B drawn at its own value");
}

#[test]
fn reordering_series_starts_nothing_and_a_changed_series_eases_wherever_it_moved() {
    let mut m = model(PlotAnimationOptions { data_transitions: Some(lin(1.0)), ..Default::default() });
    m.series.push(flat(0.0));
    m.series.push(flat(10.0));
    m.update(true);
    m.set_animation_time(0.0);
    draw(&mut m);
    m.update(true);
    draw(&mut m);
    let b = m.series.remove(1).unwrap();
    m.series.insert(0, b);
    m.update(true);
    m.set_animation_time(0.5);
    assert!(!m.is_animating(), "nothing's data changed");
    // The series that was first (y = 0), now second, gets new data: it eases from ITS old line.
    m.series.get_as_mut::<LineSeries>(1).unwrap().points = flat(4.0).points;
    m.update(true);
    m.set_animation_time(1.0);
    let l = lines(&draw(&mut m));
    let y2 = m.axes[1].transform(2.0);
    assert!(l.iter().any(|l| l.len() == 5 && (l[0].1 - y2).abs() < 1e-6), "half way from 0 to 4: {l:?}");
}

#[test]
fn an_application_that_builds_its_series_anew_at_every_update_still_gets_its_transitions_by_index() {
    let mut m = model(PlotAnimationOptions { data_transitions: Some(lin(1.0)), ..Default::default() });
    m.series.push(flat(0.0));
    m.update(true);
    m.set_animation_time(0.0);
    draw(&mut m);
    m.series.clear();
    m.series.push(flat(10.0));
    m.update(true);
    m.set_animation_time(0.5);
    assert!(m.is_animating());
    let l = lines(&draw(&mut m));
    let y5 = m.axes[1].transform(5.0);
    close(l[0][0].1, y5, "a rebuilt series eases from the one it replaced (same index, same type)");
}

#[test]
fn replacing_a_linear_axis_by_a_log_axis_never_gives_the_log_axis_a_range_through_zero() {
    let mut m = PlotModel { animation: PlotAnimationOptions { data_transitions: Some(lin(1.0)), eased_view: Some(lin(1.0)), ..Default::default() }, ..Default::default() };
    m.axes.push(LinearAxis::new(AxisPosition::Bottom));
    m.axes.push(LinearAxis::new(AxisPosition::Left));
    m.series.push(LineSeries::from_points((1..=5).map(|i| DataPoint::new(i as f64, (i * i) as f64))));
    m.update(true);
    m.set_animation_time(0.0);
    draw(&mut m);
    let mut lin_y = LinearAxis::new(AxisPosition::Left);
    lin_y.minimum = -100.0;
    m.axes.remove(1);
    m.axes.insert(1, lin_y);
    m.update(true);
    m.set_animation_time(2.0);
    draw(&mut m);
    m.axes.remove(1);
    m.axes.insert(1, LogarithmicAxis::new(AxisPosition::Left));
    m.update(true);
    for k in 0..=10 {
        m.set_animation_time(2.0 + k as f64 / 10.0);
        let calls = draw(&mut m);
        let a = m.axes[1].common();
        assert!(a.actual_minimum() > 0.0, "step {k}: the log axis shows {} .. {}", a.actual_minimum(), a.actual_maximum());
        assert!(lines(&calls).iter().all(|l| l.iter().all(|p| p.1.is_finite())));
    }
    // An eased zoom on a log axis whose old range is not positive jumps; the arithmetic never mixes through zero.
    assert_eq!(super::interpolate_range((-10.0, 100.0), (1.0, 100.0), 0.5, true), (1.0, 100.0));
}

#[test]
fn reordering_axes_keeps_each_axis_animation_with_its_axis() {
    let mut m = line_model(PlotAnimationOptions { eased_view: Some(lin(1.0)), ..Default::default() });
    m.update(true);
    m.set_animation_time(0.0);
    draw(&mut m);
    m.ease_view_change(|m| {
        let a = &mut m.axes[0];
        a.zoom(a.common().scale() * 2.0);
    });
    let target = m.axis_animation_target(0).unwrap();
    assert!(m.axis_animation_target(1).is_none());
    let x = m.axes.remove(0).unwrap();
    m.axes.push(x);
    m.update(false);
    m.set_animation_time(0.5);
    draw(&mut m);
    assert_eq!(m.axis_animation_target(1), Some(target), "the bottom axis' animation moved with it");
    assert!(m.axis_animation_target(0).is_none());
}

// ---- an entrance survives data updates ----

#[test]
fn a_data_update_during_the_draw_on_entrance_lets_the_entrance_go_on() {
    let mut m = model(PlotAnimationOptions::all());
    m.series.push(LineSeries::from_points((0..5).map(|i| DataPoint::new(i as f64, i as f64))));
    m.update(true);
    m.set_animation_time(0.0);
    draw(&mut m);
    m.set_animation_time(0.1);
    let drawn_before = lines(&draw(&mut m)).iter().map(|l| l.len()).max().unwrap_or(0);
    // Live updates change the data every frame.
    let mut t = 0.1;
    for k in 0..5 {
        m.series.get_as_mut::<LineSeries>(0).unwrap().points[4].y = 4.5 + k as f64 * 0.1;
        m.update(true);
        t += 0.02;
        m.set_animation_time(t);
        let drawn = lines(&draw(&mut m)).iter().map(|l| l.len()).max().unwrap_or(0);
        assert!(drawn <= drawn_before + 1 && drawn < 5, "update {k}: the line jumped to {drawn} points (before {drawn_before})");
    }
    assert!(m.is_animating());
    m.set_animation_time(2.0);
    let full = lines(&draw(&mut m));
    assert_eq!(full[0].len(), 5, "the entrance ends with the whole (new) line");
}

// ---- the tracker during a transition answers for what is drawn ----

struct TrackerView {
    model: SharedPlotModel,
    hits: Vec<TrackerHitResult>,
}

impl PlotView for TrackerView {
    fn actual_model(&self) -> Option<SharedPlotModel> {
        Some(self.model.clone())
    }
    fn client_area(&self) -> PlotterRect {
        R
    }
    fn show_tracker(&mut self, hit: TrackerHitResult) {
        self.hits.push(hit);
    }
}

#[test]
fn the_tracker_during_a_data_transition_answers_for_the_drawn_line() {
    let mut m = model(PlotAnimationOptions { data_transitions: Some(lin(1.0)), ..Default::default() });
    m.series.push(flat(0.0));
    m.update(true);
    m.set_animation_time(0.0);
    draw(&mut m);
    m.series.get_as_mut::<LineSeries>(0).unwrap().points = flat(10.0).points;
    m.update(true);
    m.set_animation_time(0.5);
    draw(&mut m);
    let on_screen = m.axes[0].transform_xy(2.0, 5.0, &m.axes[1]);
    let mut view = TrackerView { model: SharedPlotModel::new(m), hits: Vec::new() };
    let mut c = PlotController::new();
    c.handle_mouse_enter(&mut view, &mut PlotterMouseEventArgs::new(on_screen, PlotterModifierKeys::NONE));
    c.handle_mouse_move(&mut view, &mut PlotterMouseEventArgs::new(on_screen, PlotterModifierKeys::NONE));
    let hit = view.hits.last().expect("the hover tracker shows over the drawn line");
    close(hit.data_point.y, 5.0, "the drawn (half-way) value");
    close(hit.position.y, on_screen.y, "on the drawn line");
    // The series still holds its own values between drawings, and the application reads them.
    assert!(view.model.read(|m| m.series.get_as::<LineSeries>(0).unwrap().points.iter().all(|p| p.y == 10.0)));
    // The same answer through the public route.
    let near = view.model.update(|m| m.with_drawn_values(|m| m.series[0].get_nearest_point(&m.context(), on_screen, true)));
    close(near.unwrap().data_point.y, 5.0, "with_drawn_values");
}

// ---- the cost of a transition frame ----

/// A line series that counts its `update_max_min` calls.
#[derive(Clone)]
struct CountingLine {
    line: LineSeries,
    calls: Rc<Cell<usize>>,
}

impl Series for CountingLine {
    fn common(&self) -> &SeriesCommon {
        self.line.common()
    }
    fn common_mut(&mut self) -> &mut SeriesCommon {
        self.line.common_mut()
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }
    fn render(&mut self, rc: &mut dyn RenderContext, ctx: &PlotContext<'_>) -> Result<(), PlotterError> {
        self.line.render(rc, ctx)
    }
    fn update_max_min(&mut self) {
        self.calls.set(self.calls.get() + 1);
        self.line.update_max_min();
    }
    fn update_axis_max_min(&self, sink: &mut AxisRangeSink<'_>) {
        self.line.update_axis_max_min(sink);
    }
    fn set_default_values(&mut self, cycle: &mut DefaultValueCycle<'_>) {
        self.line.set_default_values(cycle);
    }
    fn animated_values(&self) -> Option<AnimatedValues> {
        self.line.animated_values()
    }
    fn animated_values_into(&self, out: &mut AnimatedValues) -> bool {
        self.line.animated_values_into(out)
    }
    fn set_animated_values(&mut self, values: &AnimatedValues) {
        self.line.set_animated_values(values);
    }
}

#[test]
fn a_transition_frame_reuses_its_buffers_and_makes_the_series_computed_state_once() {
    let calls = Rc::new(Cell::new(0));
    let mut m = model(PlotAnimationOptions { data_transitions: Some(lin(1.0)), ..Default::default() });
    m.series.push(CountingLine { line: LineSeries::from_points((0..2000).map(|i| DataPoint::new(i as f64 / 500.0, 0.0))), calls: calls.clone() });
    m.update(true);
    m.set_animation_time(0.0);
    draw(&mut m);
    m.series.get_as_mut::<CountingLine>(0).unwrap().line.points.iter_mut().for_each(|p| p.y = 10.0);
    m.update(true);
    m.set_animation_time(0.1);
    draw(&mut m);
    let buffers = |m: &PlotModel| {
        let an = &m.computed.animation;
        (an.series[0].own.lists[0].values.as_ptr(), an.series[0].own.lists[0].values.capacity(), an.scratch.lists[0].values.as_ptr())
    };
    let first = buffers(&m);
    calls.set(0);
    for k in 2..9 {
        m.set_animation_time(k as f64 / 10.0);
        draw(&mut m);
        assert_eq!(buffers(&m), first, "frame {k}: the same buffers");
    }
    assert_eq!(calls.get(), 7, "one update_max_min a frame (for the drawn values), none to give the own values back");
    m.set_animation_time(1.0);
    calls.set(0);
    draw(&mut m);
    assert_eq!(calls.get(), 2, "the last frame: once for the drawn values, once for the own values at the end");
    assert!(!m.is_animating());
    calls.set(0);
    draw(&mut m);
    assert_eq!(calls.get(), 0, "a still frame: none");
}

// ---- between drawings an animated axis holds the range it shows ----

#[test]
fn between_drawings_an_animated_axis_holds_the_range_it_shows_and_its_target_is_reported() {
    let v = ClockView::new(line_model(PlotAnimationOptions { data_transitions: Some(lin(1.0)), ..Default::default() }), 0.0);
    let shown = v.range(1);
    v.model.update(|m| m.series.get_as_mut::<LineSeries>(0).unwrap().points.push(DataPoint::new(11.0, 100.0)));
    v.model.invalidate_plot(true);
    v.model.update_if_invalidated();
    // Right after the update (no drawing yet): the axis shows what it showed; the target is the new range.
    assert_eq!(v.range(1), shown);
    let target = v.model.read(|m| m.axis_animation_target(1)).unwrap();
    assert!(target.1 > shown.1);
    v.frame(1.0);
    assert_eq!(v.range(1), target);
}
