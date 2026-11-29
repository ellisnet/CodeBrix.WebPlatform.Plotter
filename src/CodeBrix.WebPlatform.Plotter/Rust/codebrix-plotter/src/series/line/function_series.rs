//! `FunctionSeries`: a line sampled from a function (C# `FunctionSeries`). The sampling was
//! observed in the .NET library (`out_function.txt`).

use std::any::Any;
use std::fmt;
use std::ops::{Deref, DerefMut};
use std::rc::Rc;

use crate::model::{ElementHit, HitTestArguments, PlotContext, TrackerHitResult};
use crate::rendering::RenderContext;
use crate::series::{AxisRangeSink, DefaultValueCycle, LineSeries, Series, SeriesCommon};
use crate::{DataPoint, PlotterError, PlotterRect, ScreenPoint};

/// A function of one value (the closures a [`FunctionSeries`] samples).
pub type FunctionRef = Rc<dyn Fn(f64) -> f64>;

/// What a [`FunctionSeries`] was sampled from, kept so that it can be sampled again
/// ([`FunctionSeries::resample`]).
#[derive(Clone)]
pub enum FunctionDefinition {
    /// y = f(x) from `x0` to `x1` in steps of `dx`.
    Explicit {
        /// The function.
        f: FunctionRef,
        /// The first x.
        x0: f64,
        /// The last x (reached within half a step).
        x1: f64,
        /// The step.
        dx: f64,
    },
    /// x = fx(t), y = fy(t) from `t0` to `t1` in steps of `dt`.
    Parametric {
        /// The x of t.
        fx: FunctionRef,
        /// The y of t.
        fy: FunctionRef,
        /// The first t.
        t0: f64,
        /// The last t (reached within half a step).
        t1: f64,
        /// The step.
        dt: f64,
    },
}

impl fmt::Debug for FunctionDefinition {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FunctionDefinition::Explicit { x0, x1, dx, .. } => f.debug_struct("Explicit").field("x0", x0).field("x1", x1).field("dx", dx).finish_non_exhaustive(),
            FunctionDefinition::Parametric { t0, t1, dt, .. } => f.debug_struct("Parametric").field("t0", t0).field("t1", t1).field("dt", dt).finish_non_exhaustive(),
        }
    }
}

/// The step that gives `n` samples from `a` to `b` inclusive (C#: `(b - a) / (n - 1)`); `None`
/// for fewer than two samples.
fn step_of(a: f64, b: f64, n: usize) -> Option<f64> {
    (n >= 2).then(|| (b - a) / (n - 1) as f64)
}

/// The values a .. b in steps of d, as the .NET library samples them (observed): start at `a`,
/// add `d` while the value is at most `b + d / 2`. A step that would never end the loop in .NET
/// (zero, infinite, or pointing away from `b` while `a` has not passed it) samples `a` alone;
/// a NaN step samples nothing (as .NET).
///
/// BOUNDED (rendering::clipping's rule): the loop is counted - at most one
/// sample more than `(b + d / 2 - a) / d + 1` (room for the accumulated rounding) and never more
/// than [`FunctionSeries::MAX_SAMPLES`] - and it stops when adding the step no longer moves the
/// value (a huge start with a tiny step samples the start once instead of looping forever).
fn sample(a: f64, b: f64, d: f64, mut each: impl FnMut(f64)) {
    if d.is_nan() || a.is_nan() || b.is_nan() {
        return;
    }
    if !(d > 0.0 && d.is_finite()) {
        if a <= b + d * 0.5 {
            each(a);
        }
        return;
    }
    let end = b + d * 0.5;
    let expected = ((end - a) / d).floor() + 2.0;
    let limit = if expected.is_finite() { expected.clamp(0.0, FunctionSeries::MAX_SAMPLES as f64) as usize } else { FunctionSeries::MAX_SAMPLES };
    let mut t = a;
    for _ in 0..limit {
        if t > end {
            break;
        }
        each(t);
        let next = t + d;
        if next == t {
            break;
        }
        t = next;
    }
}

/// A line through samples of a function (C# `FunctionSeries`, a `LineSeries` there): the
/// constructors sample the function into the line's points at once, as .NET does. It holds a
/// [`LineSeries`] (`line`) and dereferences to it.
///
/// ```
/// use std::rc::Rc;
/// use codebrix_plotter::series::FunctionSeries;
/// let sin = FunctionSeries::new(f64::sin, -10.0, 10.0, 0.05, "sin(x)");
/// assert_eq!(sin.points.len(), 401);
/// let circle = FunctionSeries::parametric_with_count(|t| 3.0 * t.cos(), |t| 3.0 * t.sin(), 0.0, 2.0 * std::f64::consts::PI, 200, "circle r=3");
/// assert_eq!(circle.points.len(), 200);
/// ```
///
/// SAMPLING (observed): with a step `dx` the points are at x0, x0 + dx, x0 + 2dx, ... (each the
/// previous plus `dx`, so rounding accumulates as in .NET) while x <= x1 + dx / 2; with a count
/// `n` the step is (x1 - x0) / (n - 1). The parametric forms do the same with t.
///
/// DIFFERENCE FROM .NET (deliberate): a step that never reaches the end (zero, infinite, or the
/// wrong sign) and a count below 2 do not hang: a count of 1 samples the start alone, 0 none;
/// such a step samples the start alone (.NET loops until it runs out of memory); a start so large
/// that adding the step does not change it samples the start once; at most
/// [`FunctionSeries::MAX_SAMPLES`] points are sampled.
#[derive(Clone, Debug, Default)]
pub struct FunctionSeries {
    /// The line (all the `LineSeries` members; the series dereferences to it). Its points are
    /// the samples.
    pub line: LineSeries,
    /// What the points were sampled from (none for `FunctionSeries::default()`, C#
    /// `new FunctionSeries()`).
    pub definition: Option<FunctionDefinition>,
}

impl FunctionSeries {
    /// The most samples one definition gives (no C# counterpart: .NET samples until it runs out
    /// of memory); a range and step asking for more are cut off after this many points.
    pub const MAX_SAMPLES: usize = 10_000_000;

    /// y = f(x) sampled from `x0` to `x1` in steps of `dx` (C# `FunctionSeries(f, x0, x1, dx,
    /// title)`; an empty title for none).
    pub fn new(f: impl Fn(f64) -> f64 + 'static, x0: f64, x1: f64, dx: f64, title: &str) -> FunctionSeries {
        FunctionSeries::from_definition(FunctionDefinition::Explicit { f: Rc::new(f), x0, x1, dx }, title)
    }

    /// y = f(x) sampled at `n` points from `x0` to `x1` inclusive (C# `FunctionSeries(f, x0, x1,
    /// n, title)`).
    pub fn with_count(f: impl Fn(f64) -> f64 + 'static, x0: f64, x1: f64, n: usize, title: &str) -> FunctionSeries {
        match step_of(x0, x1, n) {
            Some(dx) => FunctionSeries::new(f, x0, x1, dx, title),
            None => FunctionSeries::new(f, x0, if n == 1 { x0 } else { f64::NAN }, f64::INFINITY, title),
        }
    }

    /// x = fx(t), y = fy(t) sampled from `t0` to `t1` in steps of `dt` (C# `FunctionSeries(fx,
    /// fy, t0, t1, dt, title)`).
    pub fn parametric(fx: impl Fn(f64) -> f64 + 'static, fy: impl Fn(f64) -> f64 + 'static, t0: f64, t1: f64, dt: f64, title: &str) -> FunctionSeries {
        FunctionSeries::from_definition(FunctionDefinition::Parametric { fx: Rc::new(fx), fy: Rc::new(fy), t0, t1, dt }, title)
    }

    /// x = fx(t), y = fy(t) sampled at `n` values of t from `t0` to `t1` inclusive (C#
    /// `FunctionSeries(fx, fy, t0, t1, n, title)`).
    pub fn parametric_with_count(fx: impl Fn(f64) -> f64 + 'static, fy: impl Fn(f64) -> f64 + 'static, t0: f64, t1: f64, n: usize, title: &str) -> FunctionSeries {
        match step_of(t0, t1, n) {
            Some(dt) => FunctionSeries::parametric(fx, fy, t0, t1, dt, title),
            None => FunctionSeries::parametric(fx, fy, t0, if n == 1 { t0 } else { f64::NAN }, f64::INFINITY, title),
        }
    }

    /// A series sampled from a definition.
    pub fn from_definition(definition: FunctionDefinition, title: &str) -> FunctionSeries {
        let mut s = FunctionSeries { definition: Some(definition), ..Default::default() };
        s.line.series.title = title.to_string();
        s.resample();
        s
    }

    /// Samples the definition again into the points (after changing it); nothing without one.
    pub fn resample(&mut self) {
        let Some(d) = &self.definition else { return };
        let points = &mut self.line.points;
        points.clear();
        match d {
            FunctionDefinition::Explicit { f, x0, x1, dx } => sample(*x0, *x1, *dx, |x| points.push(DataPoint::new(x, f(x)))),
            FunctionDefinition::Parametric { fx, fy, t0, t1, dt } => sample(*t0, *t1, *dt, |t| points.push(DataPoint::new(fx(t), fy(t)))),
        }
    }
}

impl Deref for FunctionSeries {
    type Target = LineSeries;
    fn deref(&self) -> &LineSeries {
        &self.line
    }
}

impl DerefMut for FunctionSeries {
    fn deref_mut(&mut self) -> &mut LineSeries {
        &mut self.line
    }
}

impl Series for FunctionSeries {
    fn common(&self) -> &SeriesCommon {
        &self.line.series
    }
    fn common_mut(&mut self) -> &mut SeriesCommon {
        &mut self.line.series
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }

    /// The animation hook (`crate::animation`): the line (its sampled points)'s.
    fn animated_values(&self) -> Option<crate::animation::AnimatedValues> {
        self.line.animated_values()
    }

    fn animated_values_into(&self, out: &mut crate::animation::AnimatedValues) -> bool {
        self.line.animated_values_into(out)
    }

    fn set_animated_values(&mut self, values: &crate::animation::AnimatedValues) {
        self.line.set_animated_values(values);
    }

    fn entrance_values(&self, values: &crate::animation::AnimatedValues) -> Option<crate::animation::AnimatedValues> {
        self.line.entrance_values(values)
    }
    fn update_max_min(&mut self) {
        self.line.update_max_min();
    }
    fn update_axis_max_min(&self, sink: &mut AxisRangeSink<'_>) {
        self.line.update_axis_max_min(sink);
    }
    fn set_default_values(&mut self, cycle: &mut DefaultValueCycle<'_>) {
        self.line.set_default_values(cycle);
    }
    fn render(&mut self, rc: &mut dyn RenderContext, ctx: &PlotContext<'_>) -> Result<(), PlotterError> {
        self.line.render(rc, ctx)
    }
    fn render_legend(&self, rc: &mut dyn RenderContext, legend_box: PlotterRect, ctx: &PlotContext<'_>) {
        self.line.render_legend(rc, legend_box, ctx);
    }
    fn get_nearest_point(&self, ctx: &PlotContext<'_>, point: ScreenPoint, interpolate: bool) -> Option<TrackerHitResult> {
        self.line.get_nearest_point(ctx, point, interpolate)
    }
    fn hit_test(&self, ctx: &PlotContext<'_>, args: &HitTestArguments) -> Option<ElementHit> {
        self.line.hit_test(ctx, args)
    }
}
