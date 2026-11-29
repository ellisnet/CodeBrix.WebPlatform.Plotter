//! Host tests of the plot animations: the support every animation test uses (a view driven by an
//! explicit clock time), the options, the curves and the range arithmetic.

use super::{interpolate_range, AnimationCurve, EasingKind, EntranceOptions, PlotAnimationOptions};
use crate::axes::{AxisPosition, LinearAxis};
use crate::rendering::{DrawCall, RecordingRenderContext};
use crate::series::LineSeries;
use crate::{DataPoint, PlotModel, PlotView, PlotterModifierKeys, PlotterMouseWheelEventArgs, PlotterRect, ScreenPoint, SharedPlotModel};

/// The view's rectangle.
pub(super) const RECT: PlotterRect = PlotterRect { left: 0.0, top: 0.0, width: 600.0, height: 400.0 };

/// A view that draws when asked, at an explicit clock time - what the plot layer does with the
/// canvas clock's frame time.
pub(super) struct ClockView {
    pub(super) model: SharedPlotModel,
}

impl ClockView {
    /// A view of `model`, drawn once at time `t`.
    pub(super) fn new(model: PlotModel, t: f64) -> ClockView {
        let v = ClockView { model: SharedPlotModel::new(model) };
        v.frame(t);
        v
    }

    /// A view of `model` that is never given a time (an export, a test).
    pub(super) fn without_clock(model: PlotModel) -> ClockView {
        let v = ClockView { model: SharedPlotModel::new(model) };
        v.draw();
        v
    }

    /// One frame at time `t`: the time, the waiting update, the drawing. Returns what was drawn.
    pub(super) fn frame(&self, t: f64) -> Vec<DrawCall> {
        self.model.update(|m| m.set_animation_time(t));
        self.draw()
    }

    /// A drawing without a new time.
    pub(super) fn draw(&self) -> Vec<DrawCall> {
        self.model.update_if_invalidated();
        let mut rc = RecordingRenderContext::new();
        self.model.update(|m| m.render(&mut rc, RECT));
        rc.calls
    }

    /// Axis `i`'s actual range (what it shows after a drawing).
    pub(super) fn range(&self, i: usize) -> (f64, f64) {
        self.model.read(|m| (m.axes[i].common().actual_minimum(), m.axes[i].common().actual_maximum()))
    }

    pub(super) fn is_animating(&self) -> bool {
        self.model.read(|m| m.is_animating())
    }
}

impl PlotView for ClockView {
    fn actual_model(&self) -> Option<SharedPlotModel> {
        Some(self.model.clone())
    }

    fn client_area(&self) -> PlotterRect {
        RECT
    }
}

/// A bottom and a left linear axis and a parabola, with fixed plot margins (the plot area does
/// not move when the labels change width), animated with `animation`.
pub(super) fn line_model(animation: PlotAnimationOptions) -> PlotModel {
    let mut m = PlotModel { animation, plot_margins: crate::PlotterThickness::new(40.0, 10.0, 10.0, 30.0), ..Default::default() };
    m.axes.push(LinearAxis::new(AxisPosition::Bottom));
    m.axes.push(LinearAxis::new(AxisPosition::Left));
    m.series.push(LineSeries::from_points((0..=10).map(|i| DataPoint::new(i as f64, ((i - 5) * (i - 5)) as f64))));
    m
}

/// Only the eased view, 1 second linear (easy numbers).
pub(super) fn eased_view_linear() -> PlotAnimationOptions {
    PlotAnimationOptions { eased_view: Some(AnimationCurve::new(1.0, EasingKind::Linear)), ..Default::default() }
}

pub(super) fn wheel(x: f64, y: f64, delta: i32) -> PlotterMouseWheelEventArgs {
    PlotterMouseWheelEventArgs::new(ScreenPoint::new(x, y), delta, PlotterModifierKeys::NONE)
}

pub(super) fn close(a: f64, b: f64, what: &str) {
    let tol = 1e-9 * a.abs().max(b.abs()).max(1.0);
    assert!((a - b).abs() <= tol, "{what}: {a} is not {b}");
}

pub(super) fn close_range(a: (f64, f64), b: (f64, f64), what: &str) {
    close(a.0, b.0, &format!("{what} (minimum)"));
    close(a.1, b.1, &format!("{what} (maximum)"));
}

#[test]
fn the_default_options_are_all_off_and_all_turns_every_kind_on() {
    let off = PlotAnimationOptions::default();
    assert!(off.is_off() && off.honour_reduced_motion);
    assert_eq!(PlotAnimationOptions::none(), off);
    assert_eq!(PlotModel::default().animation, off);
    let all = PlotAnimationOptions::all();
    assert!(all.eased_view.is_some() && all.data_transitions.is_some() && all.entrance.is_some());
    // Reduced motion turns everything off, unless the options say not to honour it.
    assert!(all.effective(true).is_off());
    assert_eq!(all.effective(false), all);
    let insist = PlotAnimationOptions { honour_reduced_motion: false, ..all };
    assert_eq!(insist.effective(true), insist);
}

#[test]
fn a_curve_runs_from_0_to_exactly_1_on_its_easing_and_a_curve_without_time_is_at_its_end() {
    let c = AnimationCurve::new(2.0, EasingKind::QuadIn);
    assert_eq!(c.eased(10.0, 9.0), 0.0);
    assert_eq!(c.eased(10.0, 10.0), 0.0);
    close(c.eased(10.0, 11.0), 0.25, "quad in at half time");
    assert_eq!(c.eased(10.0, 12.0), 1.0);
    assert_eq!(c.eased(10.0, 99.0), 1.0);
    assert!(!c.is_finished(10.0, 11.9) && c.is_finished(10.0, 12.0));
    for none in [0.0, -1.0, f64::NAN, f64::INFINITY] {
        let c = AnimationCurve::new(none, EasingKind::Linear);
        assert!(!c.takes_time());
        assert_eq!(c.eased(0.0, 0.0), 1.0);
    }
    // Stagger: series i starts i x stagger later; no stagger, no delay.
    let e = EntranceOptions { stagger: 0.1, ..EntranceOptions::default() };
    close(e.delay_of(3), 0.3, "stagger");
    assert_eq!(EntranceOptions::default().delay_of(3), 0.0);
}

#[test]
fn a_range_is_interpolated_linearly_or_in_log_space_and_keeps_a_zooms_fixed_point_where_it_is() {
    // A zoom by 4 about x0 = 2 of 0..10: the point's place in the range (0.2) stays at every step.
    let (from, x0, f) = ((0.0, 10.0), 2.0, 4.0);
    let to = (x0 - (x0 - from.0) / f, x0 + (from.1 - x0) / f);
    for k in 0..=10 {
        let r = interpolate_range(from, to, k as f64 / 10.0, false);
        close((x0 - r.0) / (r.1 - r.0), 0.2, "linear fixed point");
    }
    assert_eq!(interpolate_range(from, to, 1.0, false), to);
    assert_eq!(interpolate_range(from, to, 0.0, false), from);
    // A logarithmic axis: the same in log space (the screen's space).
    let (from, x0, f) = ((1.0, 1e4), 10.0_f64, 2.0);
    let l = |v: f64| v.ln();
    let to = ((l(x0) - (l(x0) - l(from.0)) / f).exp(), (l(x0) + (l(from.1) - l(x0)) / f).exp());
    for k in 0..=10 {
        let r = interpolate_range(from, to, k as f64 / 10.0, true);
        close((l(x0) - l(r.0)) / (l(r.1) - l(r.0)), 0.25, "log fixed point");
    }
    // A mix that is no range (an overshoot that crosses) is the target.
    assert_eq!(interpolate_range((0.0, 1.0), (10.0, 11.0), f64::NAN, false), (10.0, 11.0));
    assert_eq!(interpolate_range((0.0, 1.0), (0.4, 0.6), 5.0, false), (0.4, 0.6));
}

#[test]
fn a_model_that_is_never_given_a_time_animates_nothing() {
    let model = line_model(PlotAnimationOptions::all());
    let mut v = ClockView::without_clock(model);
    let mut c = crate::PlotController::new();
    c.handle_mouse_wheel(&mut v, &mut wheel(300.0, 200.0, 120));
    v.draw();
    assert!(!v.is_animating());
    assert!(v.model.read(|m| !m.has_animations() && m.animation_time().is_none()));
}
