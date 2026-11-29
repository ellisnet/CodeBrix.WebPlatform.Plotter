//! Range resolution of a linear-scaled axis: from the data range, the explicit minimum and
//! maximum (NaN = automatic), the padding and the pan / zoom view, to the actual range; then the
//! limits (absolute limits, minimum and maximum range).
//!
//! The rules, as observed in the .NET library (`out_ranges.txt`,
//! `out_zero.txt`, `out_pz2.txt`) and written here from those numbers:
//! - a PAN / ZOOM range (the view) wins over everything until `reset`;
//! - else the maximum is the explicit one or `data max + maximum_padding * range`, and the minimum
//!   the explicit one or `data min - minimum_padding * (actual max - data min) / (1 +
//!   maximum_padding)` (for an automatic maximum that is `data min - minimum_padding * range`);
//! - a single data value `v` (zero range) with both ends automatic first becomes the range
//!   `[v/2, 3v/2]` for `v > 0`, `[-0.5, 0.5]` for 0 and `[v - 0.5, v + 0.5]` for `v < 0`, the
//!   maximum padding then taken of HALF that range;
//! - no data: `[0, 100]` (an explicit end kept, the other 100 away);
//! - an empty or inverted range (`max <= min`) becomes `[c, c + 100]` with `c` the middle of the
//!   two;
//! - then: both ends are clamped to the absolute limits; a range below `minimum_range` grows about
//!   its middle to that size and is shifted back inside the absolute limits; a range above
//!   `maximum_range` shrinks about its middle.

use super::AxisCommon;

/// Resolves the actual range of an axis (C# `UpdateActualMaxMin` followed by
/// `CoerceActualMaxMin`).
pub(crate) fn update_actual_max_min(c: &mut AxisCommon) {
    let (min, max) = if let Some((vmin, vmax)) = c.view_range() { (vmin, vmax) } else { resolve_from_data(c) };
    let (min, max) = coerce(c, min, max);
    c.set_actual_max_min(min, max);
}

/// The range from the data, the explicit ends and the padding (no limits yet).
fn resolve_from_data(c: &AxisCommon) -> (f64, f64) {
    let (dmin, dmax) = (c.computed.data_minimum, c.computed.data_maximum);
    let (emin, emax) = (c.minimum, c.maximum);
    let has_data = dmin.is_finite() && dmax.is_finite();
    let (pmin, pmax) = (c.minimum_padding, c.maximum_padding);
    let (mut min, mut max);
    if !has_data {
        min = if !emin.is_nan() { emin } else if !emax.is_nan() { emax - 100.0 } else { 0.0 };
        max = if !emax.is_nan() { emax } else { min + 100.0 };
    } else {
        let (mut lo, mut hi, mut max_range) = (dmin, dmax, dmax - dmin);
        if max_range == 0.0 && emin.is_nan() && emax.is_nan() {
            let v = dmin;
            (lo, hi) = if v > 0.0 {
                (v * 0.5, v * 1.5)
            } else if v == 0.0 {
                (-0.5, 0.5)
            } else {
                (v - 0.5, v + 0.5)
            };
            max_range = (hi - lo) * 0.5;
        }
        max = if !emax.is_nan() { emax } else { hi + pmax * max_range };
        min = if !emin.is_nan() { emin } else { lo - pmin * (max - lo) / (1.0 + pmax) };
    }
    if !crate::foundation::is_greater(max, min) {
        let center = (min + max) * 0.5;
        min = if center.is_finite() { center } else { 0.0 };
        max = min + 100.0;
    }
    (min, max)
}

/// Applies the absolute limits and the minimum and maximum range (C# `CoerceActualMaxMin`).
pub(crate) fn coerce(c: &AxisCommon, mut min: f64, mut max: f64) -> (f64, f64) {
    let (amin, amax) = (c.absolute_minimum, c.absolute_maximum);
    min = min.max(amin);
    max = max.min(amax);
    if max - min < c.minimum_range {
        let center = (min + max) * 0.5;
        min = center - c.minimum_range * 0.5;
        max = center + c.minimum_range * 0.5;
        if min < amin {
            max += amin - min;
            min = amin;
        }
        if max > amax {
            min -= max - amax;
            max = amax;
        }
        min = min.max(amin);
    }
    if max - min > c.maximum_range {
        let center = (min + max) * 0.5;
        min = center - c.maximum_range * 0.5;
        max = center + c.maximum_range * 0.5;
    }
    (min, max)
}
