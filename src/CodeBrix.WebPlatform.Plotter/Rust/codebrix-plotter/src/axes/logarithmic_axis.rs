//! `LogarithmicAxis`: a base-N logarithmic axis (C# `LogarithmicAxis`).
//!
//! THE RANGE, as observed in the .NET library: the padding is applied in LOG space
//! by the linear axis' rule (`log max = log dmax + maximum_padding * log range`, `log min = log
//! dmin - minimum_padding * (log max - log dmin) / (1 + maximum_padding)`); a single data value
//! `v` first becomes `[v/2, 3v/2]` (the maximum padding then taken of `log(3v/2) - log v`); values
//! <= 0 are not data (`is_valid_value`); no data gives `[1, 100]`; an explicit end <= 0 gives a
//! minimum of 1; a maximum not above the minimum becomes `100 * minimum`. Then the linear limits
//! (absolute minimum / maximum, minimum / maximum range - in DATA units, as in .NET); a minimum
//! range that would take the minimum to 0 or below makes it 0.1. `power_padding` had no
//! observable effect in .NET in any case tried; it is kept as a member.
//!
//! THE TRANSFORM: `screen = (log_base(value) - offset) * scale` (`scale` in screen units per
//! power of the base, `offset` a power). Pan and zoom work in log space.
//!
//! DIFFERENCE from .NET: `pan(delta)` moves the range by `delta` screen units in LOG space (what
//! `pan_points` does in both libraries); .NET's `Pan(delta)` shifts the LINEAR minimum and maximum
//! by the log amount, which barely moves the top of the axis.

use std::any::Any;
use std::ops::{Deref, DerefMut};

use super::{axis_range, axis_transform, log_ticks, Axis, AxisCommon, AxisPosition};
use crate::{PlotterRect, ScreenPoint};

/// The smallest value a logarithmic axis can show and read back (C#
/// `LogarithmicAxis.LowestValidRoundtripValue`, observed 2.22507385850726E-308).
pub const LOWEST_VALID_ROUNDTRIP_VALUE: f64 = 2.22507385850726E-308;

/// A base-N logarithmic axis (C# `LogarithmicAxis`): the values are positive; equal ratios get
/// equal lengths.
///
/// ```
/// use codebrix_plotter::axes::{AxisPosition, LinearAxis, LogarithmicAxis};
/// use codebrix_plotter::rendering::RecordingRenderContext;
/// use codebrix_plotter::series::LineSeries;
/// use codebrix_plotter::{DataPoint, PlotModel, PlotterRect};
///
/// let mut model = PlotModel::new();
/// model.axes.push(LinearAxis::new(AxisPosition::Bottom));
/// model.axes.push(LogarithmicAxis::new(AxisPosition::Left));
/// model.series.push(LineSeries::from_points((0..=50).map(|i| DataPoint::new(0.1 * i as f64, 10f64.powf(0.1 * i as f64)))));
/// model.update(true);
/// let mut rc = RecordingRenderContext::new();
/// model.render(&mut rc, PlotterRect::new(0.0, 0.0, 600.0, 400.0));
/// assert!(rc.texts().contains(&"100000"));
/// ```
#[derive(Clone, Debug)]
pub struct LogarithmicAxis {
    /// The members every axis has (the axis dereferences to them). A logarithmic axis' default
    /// `filter_min_value` is 0 (C#'s, observed).
    pub axis: AxisCommon,
    /// The base of the logarithm (C# `Base`, default 10). A base that is not above 1 is treated
    /// as 10.
    pub base: f64,
    /// Pads the range to whole powers (C# `PowerPadding`, default true). Observed in .NET: no
    /// effect on the range in any case tried; kept for parity, it has none here either.
    pub power_padding: bool,
}

impl Default for LogarithmicAxis {
    fn default() -> LogarithmicAxis {
        LogarithmicAxis { axis: AxisCommon { filter_min_value: 0.0, ..AxisCommon::default() }, base: 10.0, power_padding: true }
    }
}

impl LogarithmicAxis {
    /// A logarithmic axis (base 10) at a position, everything else default.
    pub fn new(position: AxisPosition) -> LogarithmicAxis {
        LogarithmicAxis { axis: AxisCommon { position, filter_min_value: 0.0, ..AxisCommon::default() }, ..Default::default() }
    }

    /// A logarithmic axis of a base at a position.
    pub fn with_base(position: AxisPosition, base: f64) -> LogarithmicAxis {
        LogarithmicAxis { base, ..LogarithmicAxis::new(position) }
    }

    /// The base in use (10 when `base` is not above 1).
    pub fn actual_base(&self) -> f64 {
        if self.base > 1.0 && self.base.is_finite() {
            self.base
        } else {
            10.0
        }
    }

    /// The logarithm of a value to the axis' base (NaN for a value that is not positive).
    pub fn log(&self, value: f64) -> f64 {
        if value > 0.0 {
            value.ln() / self.actual_base().ln()
        } else {
            f64::NAN
        }
    }

    fn pow(&self, p: f64) -> f64 {
        self.actual_base().powf(p)
    }

    /// The range from the data, the explicit ends and the padding, in data units, before the
    /// limits.
    fn resolve_from_data(&self) -> (f64, f64) {
        let c = &self.axis;
        let (dmin, dmax) = (c.computed.data_minimum, c.computed.data_maximum);
        let has_data = dmin > 0.0 && dmax > 0.0 && dmin.is_finite() && dmax.is_finite();
        let (has_min, has_max) = (!c.minimum.is_nan(), !c.maximum.is_nan());
        let log_or = |v: f64| if v > 0.0 { self.log(v) } else if v == 0.0 { f64::NEG_INFINITY } else { f64::NAN };
        let (min, max) = if !has_data {
            match (has_min, has_max) {
                (false, false) => (1.0, 100.0),
                (true, true) => (c.minimum, c.maximum),
                (true, false) => (c.minimum, c.minimum * 100.0),
                (false, true) => (c.maximum / 100.0, c.maximum),
            }
        } else {
            let (mut lo, mut hi) = (self.log(dmin), self.log(dmax));
            let mut padding_range = hi - lo;
            if padding_range == 0.0 && !has_min && !has_max {
                lo = self.log(dmin * 0.5);
                hi = self.log(dmin * 1.5);
                padding_range = hi - self.log(dmin);
            }
            let max_l = if has_max { log_or(c.maximum) } else { hi + c.maximum_padding * padding_range };
            let min_l = if has_min { log_or(c.minimum) } else { lo - c.minimum_padding * (max_l - lo) / (1.0 + c.maximum_padding) };
            (self.pow(min_l), self.pow(max_l))
        };
        fix(min, max)
    }

    /// Applies the limits, then keeps the range positive.
    fn coerce(&self, min: f64, max: f64) -> (f64, f64) {
        let (min, max) = axis_range::coerce(&self.axis, min, max);
        let min = if min > 0.0 {
            min
        } else if max > 0.1 {
            0.1
        } else {
            max / 100.0
        };
        fix(min, max)
    }

    /// Scale, offset and clip range in log space, after the linear placement.
    fn set_log_transform(&mut self) {
        let (lmin, lmax) = (self.log(self.axis.computed.actual_minimum), self.log(self.axis.computed.actual_maximum));
        let c = &mut self.axis.computed;
        let range = if (lmax - lmin).is_finite() && lmax != lmin { lmax - lmin } else { 1.0 };
        let scale = (c.data_screen_max - c.data_screen_min) / range;
        c.scale = scale;
        c.offset = if scale != 0.0 { lmin - c.data_screen_min / scale } else { lmin };
        let vertical = self.axis.is_vertical();
        let (s0, s1) = if vertical { (self.axis.computed.screen_min.y, self.axis.computed.screen_max.y) } else { (self.axis.computed.screen_min.x, self.axis.computed.screen_max.x) };
        let (v0, v1) = (self.inverse_transform(s0), self.inverse_transform(s1));
        // The round trip through log and power is not exact; an end that is the actual minimum
        // or maximum within rounding is taken as it.
        let snap = |v: f64, to: f64| if (v - to).abs() <= 1e-12 * to.abs() { to } else { v };
        let (amin, amax) = (self.axis.computed.actual_minimum, self.axis.computed.actual_maximum);
        self.axis.computed.clip_minimum = snap(snap(v0.min(v1), amin), amax);
        self.axis.computed.clip_maximum = snap(snap(v0.max(v1), amax), amin);
    }

    /// Sets a view range (data units) and the transform for it.
    fn set_view(&mut self, min: f64, max: f64) {
        if !crate::foundation::is_positive(min) || !max.is_finite() || !crate::foundation::is_greater(max, min) {
            return;
        }
        let c = &mut self.axis.computed;
        c.view_minimum = min;
        c.view_maximum = max;
        self.axis.set_actual_max_min(min, max);
        self.set_log_transform();
    }

    /// Zooms to a log range: the limits, then the view.
    fn zoom_to_log(&mut self, lmin: f64, lmax: f64) {
        self.zoom_to(self.pow(lmin), self.pow(lmax));
    }

    /// Zooms to a range in data units: the limits, then the view.
    fn zoom_to(&mut self, min: f64, max: f64) {
        if !self.axis.is_zoom_enabled {
            return;
        }
        let (min, max) = self.coerce(min, max);
        self.set_view(min, max);
    }

    /// The log of the absolute limits (minus / plus infinity when they allow everything).
    fn log_limits(&self) -> (f64, f64) {
        let c = &self.axis;
        let lo = if c.absolute_minimum > 0.0 { self.log(c.absolute_minimum) } else { f64::NEG_INFINITY };
        let hi = if c.absolute_maximum > 0.0 && c.absolute_maximum.is_finite() && c.absolute_maximum < f64::MAX { self.log(c.absolute_maximum) } else { f64::INFINITY };
        (lo, hi)
    }
}

/// A positive minimum, a maximum above it.
fn fix(min: f64, max: f64) -> (f64, f64) {
    let min = if min > 0.0 && min.is_finite() { min } else { 1.0 };
    let max = if max > min && max.is_finite() { max } else { min * 100.0 };
    (min, max)
}

impl Deref for LogarithmicAxis {
    type Target = AxisCommon;
    fn deref(&self) -> &AxisCommon {
        &self.axis
    }
}

impl DerefMut for LogarithmicAxis {
    fn deref_mut(&mut self) -> &mut AxisCommon {
        &mut self.axis
    }
}

impl Axis for LogarithmicAxis {
    fn common(&self) -> &AxisCommon {
        &self.axis
    }
    fn common_mut(&mut self) -> &mut AxisCommon {
        &mut self.axis
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }

    fn is_logarithmic(&self) -> bool {
        true
    }

    /// Positive, finite and accepted by the filter.
    fn is_valid_value(&self, value: f64) -> bool {
        value > 0.0 && self.axis.is_valid_value_default(value)
    }

    /// The range: a pan / zoom view as it was set (its limits were applied then), else the
    /// range from the data with the limits.
    fn update_actual_max_min(&mut self) {
        let (min, max) = match self.axis.view_range() {
            Some(v) => v,
            None => {
                let (min, max) = self.resolve_from_data();
                self.coerce(min, max)
            }
        };
        self.axis.set_actual_max_min(min, max);
    }

    fn update_transform(&mut self, plot_area: PlotterRect) {
        axis_transform::update_transform(&mut self.axis, plot_area);
        self.set_log_transform();
    }

    fn transform(&self, x: f64) -> f64 {
        (self.log(x) - self.axis.computed.offset) * self.axis.computed.scale
    }

    fn inverse_transform(&self, sx: f64) -> f64 {
        let c = &self.axis.computed;
        if c.scale == 0.0 {
            return self.pow(c.offset);
        }
        self.pow(sx / c.scale + c.offset)
    }

    fn get_tick_values(&self, major_labels: &mut Vec<f64>, major_ticks: &mut Vec<f64>, minor_ticks: &mut Vec<f64>) {
        log_ticks::log_tick_values(&self.axis, self.actual_base(), major_labels, major_ticks, minor_ticks);
    }

    /// Pans by a screen distance, in log space (see the module notes for the difference from
    /// .NET); the range keeps its size in powers and is shifted back inside the absolute limits.
    fn pan(&mut self, delta: f64) {
        let c = &self.axis;
        if !c.is_pan_enabled || c.computed.scale == 0.0 || !delta.is_finite() {
            return;
        }
        let d = delta / c.computed.scale;
        let (mut lmin, mut lmax) = (self.log(c.computed.actual_minimum) - d, self.log(c.computed.actual_maximum) - d);
        let (amin, amax) = self.log_limits();
        if lmin < amin {
            lmax += amin - lmin;
            lmin = amin;
        }
        if lmax > amax {
            lmin -= lmax - amax;
            lmax = amax;
        }
        lmin = lmin.max(amin);
        self.set_view(self.pow(lmin), self.pow(lmax));
    }

    fn pan_points(&mut self, previous: ScreenPoint, current: ScreenPoint) {
        let delta = if self.axis.is_vertical() { current.y - previous.y } else { current.x - previous.x };
        self.pan(delta);
    }

    /// Zooms to a scale (screen units per power), keeping the middle in log space; a scale of the
    /// wrong sign, 0 or not finite is ignored.
    fn zoom(&mut self, new_scale: f64) {
        let c = &self.axis.computed;
        if !new_scale.is_finite() || new_scale == 0.0 || new_scale.signum() != c.scale.signum() {
            return;
        }
        let (lmin, lmax) = (self.log(c.actual_minimum), self.log(c.actual_maximum));
        let center = (lmin + lmax) * 0.5;
        let half = ((c.data_screen_max - c.data_screen_min) / new_scale).abs() * 0.5;
        self.zoom_to_log(center - half, center + half);
    }

    /// Zooms to the range between two values in any order. A lower end <= 0 becomes 1 (as in
    /// .NET); a range of no width, or with no positive end, is ignored.
    fn zoom_range(&mut self, x0: f64, x1: f64) {
        let (lo, hi) = (x0.min(x1), x0.max(x1));
        if !lo.is_finite() || !hi.is_finite() || !crate::foundation::is_positive(hi) || lo == hi {
            return;
        }
        let lo = if lo > 0.0 { lo } else { 1.0 };
        if !crate::foundation::is_greater(hi, lo) {
            return;
        }
        self.zoom_to(lo, hi);
    }

    /// Zooms by a factor about a positive data value, in log space.
    fn zoom_at(&mut self, factor: f64, x: f64) {
        if !crate::foundation::is_positive(factor) || !factor.is_finite() || !crate::foundation::is_positive(x) || !x.is_finite() {
            return;
        }
        let c = &self.axis.computed;
        let (lmin, lmax, lx) = (self.log(c.actual_minimum), self.log(c.actual_maximum), self.log(x));
        self.zoom_to_log(lx - (lx - lmin) / factor, lx + (lmax - lx) / factor);
    }

    /// Zooms by a factor about the middle of the range in log space.
    fn zoom_at_center(&mut self, factor: f64) {
        let c = &self.axis.computed;
        let center = (self.log(c.actual_minimum) + self.log(c.actual_maximum)) * 0.5;
        self.zoom_at(factor, self.pow(center));
    }

    fn reset(&mut self) {
        self.axis.computed.view_minimum = f64::NAN;
        self.axis.computed.view_maximum = f64::NAN;
        self.update_actual_max_min();
        self.set_log_transform();
    }
}
