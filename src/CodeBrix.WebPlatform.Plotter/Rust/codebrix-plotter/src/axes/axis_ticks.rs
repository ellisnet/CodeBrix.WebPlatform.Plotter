//! Steps and tick values (C# `AxisUtilities` and the step selection of a linear axis).
//!
//! THE AUTOMATIC MAJOR STEP, as observed in the .NET library (60 models): with `n =
//! axis screen length / interval_length` intervals wanted, the step is the smallest "nice" number
//! (1, 2 or 5 times a power of ten) at least `range / n`; if that gives more than
//! `maximum_major_interval_count` intervals, the smallest nice number at least `range / max
//! count`; if it gives fewer than `minimum_major_interval_count`, the LARGEST nice number at most
//! `range / min count`; finally at least `minimum_major_step`. The automatic minor step is a
//! quarter of a major step whose leading digit is 2 and a fifth otherwise, taken of the major step
//! BEFORE `minimum_major_step` raised it (as observed), and at least `minimum_minor_step`.

use super::AxisCommon;

/// The largest number of ticks one call creates (C#'s `maxTicks` default).
pub const MAX_TICKS: usize = 1000;

/// The step helpers of the axes (C# static class `AxisUtilities`), for custom axes too.
#[derive(Clone, Copy, Debug)]
pub struct AxisUtilities;

impl AxisUtilities {
    /// The minor interval for a major one (C# `CalculateMinorInterval`): a quarter when the
    /// major interval's leading digit is 2, else a fifth (observed: 2 gives 0.5, 25 gives 5).
    pub fn calculate_minor_interval(major_interval: f64) -> f64 {
        if !crate::foundation::is_positive(major_interval) || !major_interval.is_finite() {
            return major_interval;
        }
        let (m, _) = mantissa_exponent(major_interval);
        if (m - 2.0).abs() < 1e-9 {
            major_interval / 4.0
        } else {
            major_interval / 5.0
        }
    }

    /// The multiples of `step` from `from` to `to`, both included within a tiny tolerance, at
    /// most `max_ticks` of them (C# `CreateTickValues(from, to, step, maxTicks)`); counting down
    /// when `from > to`. When the range holds more than `max_ticks` multiples, every k-th one is
    /// given (multiples of `k * step`, k the smallest whole number that fits), so the ticks cover
    /// the whole range - C# gives the first `max_ticks` from `from` and nothing beyond (a
    /// deliberate difference: an axis of 1500 categories is labelled to its end). Each value is `first + i * step` (the C# arithmetic, so the values
    /// carry its rounding: `0 + 3 * 0.1` is 0.30000000000000004); a value within `1e-10` steps
    /// of zero is written as exactly 0 (no "-0" or "5.55e-17" labels - a small improvement on
    /// C#). An error for a step that is not a positive finite number.
    pub fn create_tick_values(from: f64, to: f64, step: f64, max_ticks: usize) -> Result<Vec<f64>, crate::PlotterError> {
        let mut out = Vec::new();
        fill_tick_values(from, to, step, max_ticks, &mut out)?;
        Ok(out)
    }

    /// The minor ticks that do not coincide with a major tick (C#
    /// `FilterRedundantMinorTicks`).
    pub fn filter_redundant_minor_ticks(major_ticks: &[f64], minor_ticks: &[f64]) -> Vec<f64> {
        let mut out = minor_ticks.to_vec();
        filter_minor(major_ticks, &mut out);
        out
    }
}

/// [`AxisUtilities::create_tick_values`] into a buffer (cleared first).
pub(crate) fn fill_tick_values(from: f64, to: f64, step: f64, max_ticks: usize, out: &mut Vec<f64>) -> Result<(), crate::PlotterError> {
    out.clear();
    if !crate::foundation::is_positive(step) || !step.is_finite() {
        return Err(crate::PlotterError::new(format!("a tick step must be a positive number, not {step}")));
    }
    if !from.is_finite() || !to.is_finite() || max_ticks == 0 {
        return Ok(());
    }
    // More multiples than `max_ticks`: every k-th multiple (a multiple of k * step), so the
    // ticks still cover the whole range (C# keeps the first `max_ticks` from `from` and leaves
    // the rest of the range without ticks - a deliberate difference).
    let mut step = step;
    for _ in 0..64 {
        let count = tick_count(from, to, step);
        if count <= max_ticks as f64 {
            break;
        }
        let k = (count / max_ticks as f64).ceil().max(2.0);
        step *= k;
    }
    if !step.is_finite() {
        return Ok(());
    }
    // A tick up to a thousandth of a step outside the range is kept (observed in .NET's
    // CreateTickValues: 1.001..1.999 by 1 gives 1 and 2, 1.00101..1.99899 gives none).
    let snap = |v: f64| if v.abs() < step * 1e-10 { 0.0 } else { v + 0.0 };
    let (k0, _) = tick_range(from, to, step);
    let count = tick_count(from, to, step).min(max_ticks as f64);
    if count < 1.0 {
        return Ok(());
    }
    let first = k0 * step;
    let n = count as usize;
    if from <= to {
        out.extend((0..n).map(|i| snap(first + i as f64 * step)));
    } else {
        out.extend((0..n).map(|i| snap(first - i as f64 * step)));
    }
    Ok(())
}

/// The tolerance (in steps) of the tick range ends.
const TICK_EPS: f64 = 1e-3;

/// The first and last multiple index of `step` in the range, in the direction from `from`.
fn tick_range(from: f64, to: f64, step: f64) -> (f64, f64) {
    if from <= to {
        ((from / step - TICK_EPS).ceil(), (to / step + TICK_EPS).floor())
    } else {
        ((from / step + TICK_EPS).floor(), (to / step - TICK_EPS).ceil())
    }
}

/// How many multiples of `step` the range holds (as a float: it can exceed any integer type).
fn tick_count(from: f64, to: f64, step: f64) -> f64 {
    let (k0, k1) = tick_range(from, to, step);
    let n = if from <= to { k1 - k0 + 1.0 } else { k0 - k1 + 1.0 };
    if n.is_finite() { n.max(0.0) } else { f64::INFINITY }
}

/// Removes from `minor` the values that coincide with a major tick.
pub(crate) fn filter_minor(major: &[f64], minor: &mut Vec<f64>) {
    if major.is_empty() || minor.is_empty() {
        return;
    }
    let step = if minor.len() > 1 { (minor[1] - minor[0]).abs() } else { 1.0 };
    let tol = (step * 1e-6).max(1e-15);
    minor.retain(|m| !major.iter().any(|a| (a - m).abs() < tol));
}

/// The mantissa in [1, 10) and the decimal exponent of a positive number.
fn mantissa_exponent(x: f64) -> (f64, i32) {
    let mut e = x.log10().floor() as i32;
    let mut m = x / pow10(e);
    if m >= 10.0 {
        m /= 10.0;
        e += 1;
    } else if m < 1.0 {
        m *= 10.0;
        e -= 1;
    }
    (m, e)
}

/// 10^e, as exactly as f64 allows (a division for negative exponents).
fn pow10(e: i32) -> f64 {
    if e >= 0 {
        10f64.powi(e)
    } else {
        1.0 / 10f64.powi(-e)
    }
}

/// `c * 10^e` with the exponent applied by multiplication or division, so that 5 * 10^-5 is the
/// double nearest 0.00005.
fn scaled(c: f64, e: i32) -> f64 {
    if e >= 0 {
        c * 10f64.powi(e)
    } else {
        c / 10f64.powi(-e)
    }
}

const NICE: [f64; 4] = [1.0, 2.0, 5.0, 10.0];

/// The smallest nice number (1, 2, 5 times a power of ten) at least `x`.
pub(crate) fn nice_ceil(x: f64) -> f64 {
    if !crate::foundation::is_positive(x) || !x.is_finite() {
        return x;
    }
    let (m, e) = mantissa_exponent(x);
    let c = NICE.iter().copied().find(|&c| c >= m * (1.0 - 1e-12)).unwrap_or(10.0);
    scaled(c, e)
}

/// The largest nice number at most `x`.
pub(crate) fn nice_floor(x: f64) -> f64 {
    if !crate::foundation::is_positive(x) || !x.is_finite() {
        return x;
    }
    let (m, e) = mantissa_exponent(x);
    let c = NICE.iter().copied().rev().find(|&c| c <= m * (1.0 + 1e-12)).unwrap_or(1.0);
    scaled(c, e)
}

/// The automatic major step of a linear axis for an available screen length (C#
/// `CalculateActualInterval(availableSize, maxIntervalSize)`): see the module notes.
pub(crate) fn calculate_actual_interval(c: &AxisCommon, available_size: f64, max_interval_size: f64) -> f64 {
    let range = (c.computed.actual_maximum - c.computed.actual_minimum).abs();
    if !crate::foundation::is_positive(range) || !range.is_finite() {
        return 1.0;
    }
    let intervals = if max_interval_size > 0.0 { available_size / max_interval_size } else { 0.0 };
    let mut step = if intervals > 0.0 { nice_ceil(range / intervals) } else { nice_ceil(range) };
    if range / step > c.maximum_major_interval_count {
        step = nice_ceil(range / c.maximum_major_interval_count);
    }
    if c.minimum_major_interval_count > 0.0 && range / step < c.minimum_major_interval_count {
        step = nice_floor(range / c.minimum_major_interval_count);
    }
    if !crate::foundation::is_positive(step) || !step.is_finite() {
        return range;
    }
    step
}

/// Sets the actual steps, label format and title of an axis from its calculated major step
/// (the shared body of C#'s `UpdateIntervals`): the major step is the explicit one, or the
/// calculated one raised to `minimum_major_step`; the minor step is the explicit one, or derived
/// from the calculated major step and raised to `minimum_minor_step`.
pub(crate) fn apply_intervals(c: &mut AxisCommon, calculated_major_step: f64, default_format: &str) {
    c.computed.calculated_major_step = calculated_major_step;
    let major = if c.major_step > 0.0 { c.major_step } else { calculated_major_step.max(c.minimum_major_step) };
    let minor = if c.minor_step > 0.0 { c.minor_step } else { AxisUtilities::calculate_minor_interval(calculated_major_step).max(c.minimum_minor_step) };
    c.set_actual_steps(major, minor);
    let format = if c.string_format.is_empty() { default_format.to_string() } else { c.string_format.clone() };
    c.set_actual_string_format(format);
    c.computed.actual_title = c.compute_actual_title();
}

/// The major label values, major tick values and minor tick values of a linear-scaled axis
/// within its clip range (C# `GetTickValues`), into the caller's buffers.
pub(crate) fn linear_tick_values(c: &AxisCommon, major_labels: &mut Vec<f64>, major_ticks: &mut Vec<f64>, minor_ticks: &mut Vec<f64>) {
    let (lo, hi) = (c.computed.clip_minimum.min(c.computed.clip_maximum), c.computed.clip_minimum.max(c.computed.clip_maximum));
    if fill_tick_values(lo, hi, c.computed.actual_major_step, MAX_TICKS, major_ticks).is_err() {
        major_ticks.clear();
    }
    major_labels.clear();
    major_labels.extend_from_slice(major_ticks);
    if fill_tick_values(lo, hi, c.computed.actual_minor_step, MAX_TICKS, minor_ticks).is_err() {
        minor_ticks.clear();
    }
    filter_minor(major_ticks, minor_ticks);
}
