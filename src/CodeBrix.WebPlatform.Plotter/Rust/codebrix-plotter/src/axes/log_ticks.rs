//! Tick selection of a logarithmic axis, as observed in the .NET library (the
//! observation program, about 250 axes; the observed tables are the tests).
//!
//! With `L` the number of decades (powers of the base) the axis shows, `N` = axis length /
//! `interval_length`, and `tpd = N / L` the major ticks wanted per decade:
//! - `tpd < 0.75` (MANY DECADES): a major tick every `k` decades, `k` the smallest power of two at
//!   least `1 / tpd`, from the first whole decade in range; minor ticks every `max(1, k / 8)`
//!   decades.
//! - a NON-INTEGER base (e, 10.5): major ticks every `1 / n` power (`n = floor(tpd)`, at least 1),
//!   minor ticks half-way between.
//! - `tpd > 1.5 * base` (LESS THAN A DECADE OR SO, WELL SPREAD): linear ticks of the axis'
//!   linear steps (`actual_major_step`, `actual_minor_step`).
//! - otherwise `n = floor(tpd)`: `n <= 1` gives a major tick at every decade; `n >= 2` places `n`
//!   positions evenly per decade in log space and takes for each the "integer mantissa" value
//!   (`m * base^d`, `m` = 1 .. base-1) nearest to it IN LOG SPACE (4 per decade give 1 2 3 6, 8
//!   give 1 2 3 4 6 8). Minor ticks: every integer-mantissa value that is not a major tick, and,
//!   when a mantissa step `[m, m+1]` spans more than two of the `n` positions, its tenths
//!   (1.1 .. 1.9). The decade just above the range, when outside it, is labelled by the last
//!   mantissa below it (9 for base 10) when that is in range.
//!
//! A huge integer base (above about a thousand) gets no integer-mantissa minor ticks (there would
//! be base - 1 of them per decade); its major ticks follow the rule above.
//!
//! DIFFERENCE from .NET: an axis whose range ends EXACTLY at 1000 (or another power whose
//! logarithm is not exact in floating point) is labelled 1000 there; .NET labels it 900 (the
//! last position falls a rounding error short of the decade and picks the nearest mantissa in the
//! decade below).

use super::axis_ticks;
use super::AxisCommon;

/// Relative tolerance of "in range" checks in log space (a tick a rounding error outside the
/// clip range is kept, as .NET keeps 1e98 for a range starting at 1.000000000000002e98).
const LOG_EPS: f64 = 1e-9;

/// Fills the three buffers with the tick values of a logarithmic axis of base `base`.
pub(crate) fn log_tick_values(c: &AxisCommon, base: f64, major_labels: &mut Vec<f64>, major_ticks: &mut Vec<f64>, minor_ticks: &mut Vec<f64>) {
    major_labels.clear();
    major_ticks.clear();
    minor_ticks.clear();
    let (cmin, cmax) = (c.computed.clip_minimum.min(c.computed.clip_maximum), c.computed.clip_minimum.max(c.computed.clip_maximum));
    if !crate::foundation::is_positive(cmin) || !cmax.is_finite() || !crate::foundation::is_greater(base, 1.0) {
        return;
    }
    let lb = base.ln();
    let (lmin, lmax) = (cmin.ln() / lb, cmax.ln() / lb);
    let decades = lmax - lmin;
    let n_wanted = if c.interval_length > 0.0 { c.computed.screen_length / c.interval_length } else { 0.0 };
    if !crate::foundation::is_positive(decades) || !crate::foundation::is_positive(n_wanted) {
        axis_ticks::linear_tick_values(c, major_labels, major_ticks, minor_ticks);
        return;
    }
    let tpd = n_wanted / decades;
    let in_range = |p: f64| p >= lmin - LOG_EPS * lmin.abs().max(1.0) && p <= lmax + LOG_EPS * lmax.abs().max(1.0);
    let pow = |p: f64| base.powf(p);
    let integer_base = (base - base.round()).abs() < 1e-9;
    if tpd < 0.75 {
        let mut k = 1.0f64;
        while k < 1.0 / tpd {
            k *= 2.0;
        }
        let start = (lmin - LOG_EPS * lmin.abs().max(1.0)).ceil();
        let mut p = start;
        while p <= lmax + LOG_EPS * lmax.abs().max(1.0) {
            major_ticks.push(pow(p));
            p += k;
        }
        // Minor ticks stop short of the end (observed: a range ending at 10^302 has no minor
        // tick there).
        let m = (k / 8.0).max(1.0);
        let mut p = start;
        while p < lmax - LOG_EPS * lmax.abs().max(1.0) {
            if ((p - start) / k).fract().abs() > 1e-9 {
                minor_ticks.push(pow(p));
            }
            p += m;
        }
    } else if !integer_base {
        let n = tpd.floor().max(1.0);
        let first = lmin.floor();
        let count = ((lmax - first) * n).ceil() as i64 + 1;
        for i in 0..=count.clamp(0, 100_000) {
            let p = first + i as f64 / n;
            if in_range(p) {
                major_ticks.push(pow(p));
            }
            let q = p + 0.5 / n;
            if in_range(q) {
                minor_ticks.push(pow(q));
            }
        }
    } else if tpd > 1.5 * base {
        axis_ticks::linear_tick_values(c, major_labels, major_ticks, minor_ticks);
        return;
    } else {
        let b = base.round() as i64;
        let n = tpd.floor().max(1.0);
        let d0 = lmin.floor() as i64;
        let d1 = lmax.ceil() as i64;
        let value = |m: i64, d: i64| m as f64 * base.powi(d as i32);
        let value_in_range = |v: f64| v > 0.0 && in_range(v.ln() / lb);
        if n <= 1.0 {
            for d in d0..=d1 {
                let v = value(1, d);
                if value_in_range(v) {
                    major_ticks.push(v);
                }
            }
        } else {
            let steps = ((d1 - d0) as f64 * n) as i64;
            for i in 0..=steps.clamp(0, 100_000) {
                let p = d0 as f64 + i as f64 / n;
                let d = (p + 1e-12).floor();
                let frac = p - d;
                // The integer mantissa (1 ..= base) nearest in log space: the whole number just
                // below base^frac or the one above it (the lower one on a tie).
                let lo = (base.powf(frac).floor() as i64).clamp(1, b);
                let hi = (lo + 1).min(b);
                let dist = |m: i64| ((m as f64).ln() / lb - frac).abs();
                let best = if dist(hi) < dist(lo) - 1e-12 { hi } else { lo };
                let v = value(best, d as i64);
                if value_in_range(v) && major_ticks.last().is_none_or(|&last| !same(last, v)) {
                    major_ticks.push(v);
                }
            }
            // The decade above the range, when it falls outside, is labelled by the last
            // mantissa below it ((base - 1) * base^d, 9 for base 10) when that is in range
            // (observed: 1..9 ends with a label 9; 2..849 does not end with 800).
            if !value_in_range(value(1, d1)) {
                let v = value(b - 1, d1 - 1);
                if value_in_range(v) && major_ticks.last().is_none_or(|&last| !same(last, v) && last < v) {
                    major_ticks.push(v);
                }
            }
        }
        // Integer-mantissa minor ticks only while they stay few (a huge integer base would ask
        // for millions: then none, and no tenths).
        let decades_spanned = (d1 - d0 + 2) as f64;
        let mantissa_minors = decades_spanned * (b - 1) as f64 <= axis_ticks::MAX_TICKS as f64;
        let tenths = decades_spanned * ((b - 1) as f64).powi(2) <= 100.0 * axis_ticks::MAX_TICKS as f64;
        for d in (d0 - 1)..=d1 {
            if !mantissa_minors {
                break;
            }
            for m in 1..b {
                let v = value(m, d);
                if value_in_range(v) && !major_ticks.iter().any(|&t| same(t, v)) {
                    minor_ticks.push(v);
                }
                if tenths && n >= 2.0 && n * ((m + 1) as f64 / m as f64).ln() / lb > 2.0 + 1e-9 {
                    for j in 1..b {
                        let v = (m as f64 + j as f64 / b as f64) * base.powi(d as i32);
                        if value_in_range(v) && !major_ticks.iter().any(|&t| same(t, v)) {
                            minor_ticks.push(v);
                        }
                    }
                }
            }
        }
        minor_ticks.sort_by(f64::total_cmp);
    }
    major_labels.extend_from_slice(major_ticks);
}

/// Two tick values that are the same within rounding.
fn same(a: f64, b: f64) -> bool {
    (a - b).abs() <= 1e-9 * a.abs().max(b.abs())
}
