//! The screen transform of a linear-scaled axis and its pan and zoom arithmetic (C#
//! `UpdateTransform`, `Pan`, `Zoom`, `ZoomAt`, `ZoomAtCenter`, `Reset`).
//!
//! THE TRANSFORM: `screen = (value - offset) * scale`. The axis' ends lie at its start and end
//! positions in the plot area (a vertical axis runs bottom to top); `minimum_margin` /
//! `maximum_margin` move the ends in, `minimum_data_margin` / `maximum_data_margin` move the
//! actual minimum and maximum in further. The automatic step is chosen for the length between the
//! start and end positions WITHOUT margins (observed). Pan and zoom set the axis' VIEW range, which
//! wins over `minimum` / `maximum` and the data until `reset` (observed: a pan survives
//! `update(true)`).

use super::{axis_range, Axis, AxisCommon};
use crate::{PlotterRect, ScreenPoint};

/// Places the axis in the plot area and computes scale and offset (C# `UpdateTransform`).
pub(crate) fn update_transform(c: &mut AxisCommon, plot_area: PlotterRect) {
    let (start, end) = (c.start_position, c.end_position);
    let horizontal = !c.is_vertical();
    // `a`: where the minimum end lies, `b`: the maximum end, along the axis.
    let (a, b) = if horizontal {
        (plot_area.left + start * plot_area.width, plot_area.left + end * plot_area.width)
    } else {
        (plot_area.top + (1.0 - start) * plot_area.height, plot_area.top + (1.0 - end) * plot_area.height)
    };
    let sign = if b >= a { 1.0 } else { -1.0 };
    let sa = a + sign * c.minimum_margin;
    let sb = b - sign * c.maximum_margin;
    let da = sa + sign * c.minimum_data_margin;
    let db = sb - sign * c.maximum_data_margin;
    if horizontal {
        c.computed.screen_min = ScreenPoint::new(sa, plot_area.top);
        c.computed.screen_max = ScreenPoint::new(sb, plot_area.bottom());
    } else {
        c.computed.screen_min = ScreenPoint::new(plot_area.left, sb);
        c.computed.screen_max = ScreenPoint::new(plot_area.right(), sa);
    }
    c.computed.screen_length = (b - a).abs();
    c.computed.last_plot_area = Some(plot_area);
    c.computed.data_screen_min = da;
    c.computed.data_screen_max = db;
    set_scale_and_offset(c);
    let v0 = inverse(c, sa);
    let v1 = inverse(c, sb);
    c.computed.clip_minimum = v0.min(v1);
    c.computed.clip_maximum = v0.max(v1);
}

/// Scale and offset from the actual range and the data screen positions.
fn set_scale_and_offset(c: &mut AxisCommon) {
    let (min, max) = (c.computed.actual_minimum, c.computed.actual_maximum);
    let range = if max - min != 0.0 && (max - min).is_finite() { max - min } else { 1.0 };
    let (da, db) = (c.computed.data_screen_min, c.computed.data_screen_max);
    let scale = (db - da) / range;
    c.computed.scale = scale;
    c.computed.offset = if scale != 0.0 { min - da / scale } else { min };
}

/// The linear transform (C# `Transform(x)` of the base axis).
pub(crate) fn transform(c: &AxisCommon, x: f64) -> f64 {
    (x - c.computed.offset) * c.computed.scale
}

/// The linear inverse transform (C# `InverseTransform(sx)` of the base axis).
pub(crate) fn inverse(c: &AxisCommon, sx: f64) -> f64 {
    if c.computed.scale == 0.0 {
        return c.computed.offset;
    }
    sx / c.computed.scale + c.computed.offset
}

/// True when a range can be shown: finite ends, a finite positive width, and a finite, non-zero
/// scale over the axis' screen length (a zoom out to the f64 limits, or in below the
/// resolution of a double, is refused rather than breaking the axis until a reset).
pub(crate) fn is_representable_range(c: &AxisCommon, min: f64, max: f64) -> bool {
    if !min.is_finite() || !max.is_finite() || !crate::foundation::is_greater(max, min) {
        return false;
    }
    let width = max - min;
    let length = c.computed.data_screen_max - c.computed.data_screen_min;
    let scale = length / width;
    width.is_finite() && (length == 0.0 || (scale.is_finite() && scale != 0.0)) && (min + width * 0.5).is_finite() && width > (min.abs().max(max.abs()) * 1e-15)
}

/// Sets a new view range (after the limits) and the transform for it; a range that cannot be
/// shown ([`is_representable_range`]) is ignored (`false`).
pub(crate) fn set_view(c: &mut AxisCommon, min: f64, max: f64) -> bool {
    if !is_representable_range(c, min, max) {
        return false;
    }
    c.computed.view_minimum = min;
    c.computed.view_maximum = max;
    c.set_actual_max_min(min, max);
    set_scale_and_offset(c);
    true
}

/// Pans by a screen distance (C# `Pan(delta)`): the content moves `delta` screen units along
/// the axis. The range keeps its size and is shifted back inside the absolute limits.
pub(crate) fn pan(c: &mut AxisCommon, delta: f64) {
    if !c.is_pan_enabled || c.computed.scale == 0.0 || !delta.is_finite() {
        return;
    }
    let dx = delta / c.computed.scale;
    let (mut min, mut max) = (c.computed.actual_minimum - dx, c.computed.actual_maximum - dx);
    if min < c.absolute_minimum {
        max += c.absolute_minimum - min;
        min = c.absolute_minimum;
    }
    if max > c.absolute_maximum {
        min -= max - c.absolute_maximum;
        max = c.absolute_maximum;
    }
    min = min.max(c.absolute_minimum);
    set_view(c, min, max);
}

/// Pans by the move from one screen point to another, along the axis (C# `Pan(ppt, cpt)`).
pub(crate) fn pan_points(c: &mut AxisCommon, previous: ScreenPoint, current: ScreenPoint) {
    let delta = if c.is_vertical() { current.y - previous.y } else { current.x - previous.x };
    pan(c, delta);
}

/// Zooms to a range (after the limits: each end clamped to the absolute limits, then the minimum
/// and maximum range applied about the middle).
fn zoom_to(c: &mut AxisCommon, min: f64, max: f64) {
    if !c.is_zoom_enabled {
        return;
    }
    let (min, max) = axis_range::coerce(c, min, max);
    set_view(c, min, max);
}

/// Zooms to a scale, keeping the middle (C# `Zoom(newScale)`): the range becomes the data screen
/// length divided by the scale. A scale of the wrong sign, 0 or not finite is ignored (C# then
/// produces a meaningless range).
pub(crate) fn zoom(c: &mut AxisCommon, new_scale: f64) {
    if !new_scale.is_finite() || new_scale == 0.0 || new_scale.signum() != c.computed.scale.signum() {
        return;
    }
    let center = (c.computed.actual_minimum + c.computed.actual_maximum) * 0.5;
    let half = ((c.computed.data_screen_max - c.computed.data_screen_min) / new_scale).abs() * 0.5;
    zoom_to(c, center - half, center + half);
}

/// Zooms to the range between two values in any order (C# `Zoom(x0, x1)`); a range of no width
/// is ignored (C# then shows a range of 100 from the value).
pub(crate) fn zoom_range(c: &mut AxisCommon, x0: f64, x1: f64) {
    if !x0.is_finite() || !x1.is_finite() || x0 == x1 {
        return;
    }
    zoom_to(c, x0.min(x1), x0.max(x1));
}

/// Zooms by a factor about a DATA value (C# `ZoomAt(factor, x)`; a factor above 1 zooms in):
/// the value stays where it is. A factor that is not a positive number is ignored.
pub(crate) fn zoom_at(c: &mut AxisCommon, factor: f64, x: f64) {
    if !crate::foundation::is_positive(factor) || !factor.is_finite() || !x.is_finite() {
        return;
    }
    let (min, max) = (c.computed.actual_minimum, c.computed.actual_maximum);
    zoom_to(c, x - (x - min) / factor, x + (max - x) / factor);
}

/// Zooms by a factor about the middle of the range (C# `ZoomAtCenter(factor)`).
pub(crate) fn zoom_at_center(c: &mut AxisCommon, factor: f64) {
    let center = (c.computed.actual_minimum + c.computed.actual_maximum) * 0.5;
    zoom_at(c, factor, center);
}

/// Forgets the pan / zoom view and returns to the axis' own range at once (C# `Reset()`).
pub(crate) fn reset(c: &mut AxisCommon) {
    c.computed.view_minimum = f64::NAN;
    c.computed.view_maximum = f64::NAN;
    axis_range::update_actual_max_min(c);
    set_scale_and_offset(c);
}

// ---- the default pan / zoom of an axis with a transform of its own --------------------------------
//
// The Axis trait's default pan / zoom bodies use the LINEAR arithmetic above when the axis'
// `transform` / `inverse_transform` ARE the default linear ones (so every library axis on the
// defaults - linear, date, time span, category, polar angle - gives the same numbers to the last
// bit, as observed), and otherwise go through the axis' OWN transform: the new ends are the values
// at the moved / scaled screen ends, and the axis is placed again at once in the plot area it was
// last placed in. So an axis of an application's own that overrides only `transform`,
// `inverse_transform` and `update_transform` pans, zooms and resets correctly under the controller.

/// True when the axis transforms exactly as the default linear transform (probed at its ends
/// and at a third of its range, both ways).
pub(crate) fn transforms_linearly<A: Axis + ?Sized>(axis: &A) -> bool {
    let c = axis.common();
    let (lo, hi) = (c.computed.actual_minimum, c.computed.actual_maximum);
    let (da, db) = (c.computed.data_screen_min, c.computed.data_screen_max);
    let same = |a: f64, b: f64| a.to_bits() == b.to_bits() || (a.is_nan() && b.is_nan());
    [lo, hi, lo + (hi - lo) / 3.0].iter().all(|&v| same(axis.transform(v), transform(c, v)))
        && [da, db, da + (db - da) / 3.0].iter().all(|&s| same(axis.inverse_transform(s), inverse(c, s)))
}

/// Places a non-linear axis again where it was last placed (its own `update_transform`).
fn place_again<A: Axis + ?Sized>(axis: &mut A) {
    if let Some(area) = axis.common().computed.last_plot_area {
        axis.update_transform(area);
    }
}

/// Sets a view range found through the axis' own transform, then places it again.
fn set_view_through<A: Axis + ?Sized>(axis: &mut A, a: f64, b: f64) {
    let (min, max) = (a.min(b), a.max(b));
    if set_view(axis.common_mut(), min, max) {
        place_again(axis);
    }
}

/// Where the axis draws its actual minimum and maximum: its data screen range (set by its
/// placement - the screen ends a transform of the actual ends cannot always give, e.g. a range
/// padded below what the transform can show).
fn screen_ends<A: Axis + ?Sized>(axis: &A) -> (f64, f64) {
    let c = axis.common();
    (c.computed.data_screen_min, c.computed.data_screen_max)
}

/// The value at screen position `s` when the axis can show it there: finite, valid for the axis
/// (`is_valid_value`) and placed back at `s` by the axis' own transform (within `tolerance` screen
/// units) - so an inverse that is not monotonic beyond the axis' domain (a square root's inverse
/// that squares a negative root back to a positive value) is caught too.
fn showable_at<A: Axis + ?Sized>(axis: &A, s: f64, tolerance: f64) -> Option<f64> {
    let v = axis.inverse_transform(s);
    (v.is_finite() && axis.is_valid_value(v) && (axis.transform(v) - s).abs() <= tolerance).then_some(v)
}

/// How far from its own screen position a transformed value may land and still count as placed
/// there: a ten-millionth of the axis' screen length (at least a billionth of a unit).
fn screen_tolerance(s0: f64, s1: f64) -> f64 {
    ((s1 - s0).abs() * 1e-7).max(1e-9)
}

/// The largest part `t` (0..=1) of a move for which `ok(t)` holds, found by halving (`ok(1)`
/// first), with `ok`'s answer there; `None` when no part of it does.
fn largest_part<T>(ok: impl Fn(f64) -> Option<T>) -> Option<(f64, T)> {
    if let Some(v) = ok(1.0) {
        return Some((1.0, v));
    }
    let (mut lo, mut hi, mut best) = (0.0f64, 1.0f64, None);
    for _ in 0..60 {
        let mid = (lo + hi) * 0.5;
        match ok(mid) {
            Some(v) => {
                lo = mid;
                best = Some((mid, v));
            }
            None => hi = mid,
        }
    }
    best
}

/// The default pan by a screen distance through the axis' own transform: the content moves
/// `delta` screen units; the move stops at the absolute limits, and at the edge of what the axis
/// can show (an end whose value the axis cannot show, or ends that would change order: the move
/// is shortened to the last place where both ends are showable - the range never shrinks or
/// grows while panning).
pub(crate) fn pan_through<A: Axis + ?Sized>(axis: &mut A, delta: f64) {
    if !axis.common().is_pan_enabled || !delta.is_finite() {
        return;
    }
    let (s0, s1) = screen_ends(axis);
    if !(s0.is_finite() && s1.is_finite()) || s0 == s1 {
        return;
    }
    let mut d = delta;
    let c = axis.common();
    let (abs_min, abs_max) = (c.absolute_minimum, c.absolute_maximum);
    // The screen move that would bring an end to a limit, where the limit can be placed.
    for limit in [abs_min, abs_max] {
        if !limit.is_finite() {
            continue;
        }
        let sl = axis.transform(limit);
        if !sl.is_finite() {
            continue;
        }
        let (a, b) = (axis.inverse_transform(s0 - d), axis.inverse_transform(s1 - d));
        let (lo, hi) = (a.min(b), a.max(b));
        let beyond = if limit == abs_min { lo < abs_min } else { hi > abs_max };
        if beyond {
            // The end that crossed: the one whose value went past the limit.
            let s_end = if (a < b) == (limit == abs_min) { s0 } else { s1 };
            d = s_end - sl;
        }
    }
    // The edge of the axis' domain: the longest part of the move with both ends showable and in
    // their order (an axis whose present ends are not both showable moves only all the way).
    let tolerance = screen_tolerance(s0, s1);
    let ascending = axis.inverse_transform(s0) < axis.inverse_transform(s1);
    let ends_at = |t: f64| -> Option<(f64, f64)> {
        let (a, b) = (showable_at(axis, s0 - t * d, tolerance)?, showable_at(axis, s1 - t * d, tolerance)?);
        (a != b && (a < b) == ascending).then_some((a, b))
    };
    let moved = if ends_at(0.0).is_some() { largest_part(ends_at) } else { ends_at(1.0).map(|v| (1.0, v)) };
    // Already at the edge (what is left of the move is within the tolerance): nothing moves.
    if let Some((_, (a, b))) = moved.filter(|(t, _)| t * d.abs() > 2.0 * tolerance) {
        set_view_through(axis, a, b);
    }
}

/// The default pan between two screen points through the axis' own transform.
pub(crate) fn pan_points_through<A: Axis + ?Sized>(axis: &mut A, previous: ScreenPoint, current: ScreenPoint) {
    let delta = if axis.common().is_vertical() { current.y - previous.y } else { current.x - previous.x };
    pan_through(axis, delta);
}

/// The default zoom by a factor about a data value through the axis' own transform: the value
/// stays where it is on the screen. An end that would reach a value the axis cannot show stops at
/// the edge of what it can (each end on its own, as the absolute limits stop it); a zoom whose ends
/// would change order is refused.
pub(crate) fn zoom_at_through<A: Axis + ?Sized>(axis: &mut A, factor: f64, x: f64) {
    if !axis.common().is_zoom_enabled || !crate::foundation::is_positive(factor) || !factor.is_finite() || !x.is_finite() {
        return;
    }
    let (s0, s1) = screen_ends(axis);
    let sx = axis.transform(x);
    if !(s0.is_finite() && s1.is_finite() && sx.is_finite()) {
        return;
    }
    let tolerance = screen_tolerance(s0, s1);
    let ascending = axis.inverse_transform(s0) < axis.inverse_transform(s1);
    // Each end moves from where it is towards where the zoom puts it, as far as it stays showable.
    let end = |from: f64, to: f64| largest_part(|t| showable_at(axis, from + t * (to - from), tolerance)).map(|(_, v)| v).or_else(|| Some(axis.inverse_transform(from)).filter(|v| v.is_finite()));
    let (Some(a), Some(b)) = (end(s0, sx - (sx - s0) / factor), end(s1, sx + (s1 - sx) / factor)) else { return };
    if a == b || (a < b) != ascending {
        return;
    }
    let (a, b) = axis_range::coerce(axis.common(), a.min(b), a.max(b));
    set_view_through(axis, a, b);
}

/// The default zoom by a factor about the middle of the axis on the SCREEN.
pub(crate) fn zoom_at_center_through<A: Axis + ?Sized>(axis: &mut A, factor: f64) {
    let (s0, s1) = screen_ends(axis);
    let x = axis.inverse_transform((s0 + s1) * 0.5);
    zoom_at_through(axis, factor, x);
}

/// The default zoom to a scale: the factor of the new scale to the present one, about the
/// middle (for a non-linear axis the scale is its own; the factor is what counts).
pub(crate) fn zoom_through<A: Axis + ?Sized>(axis: &mut A, new_scale: f64) {
    let scale = axis.common().computed.scale;
    if !new_scale.is_finite() || new_scale == 0.0 || scale == 0.0 || new_scale.signum() != scale.signum() {
        return;
    }
    zoom_at_center_through(axis, new_scale / scale);
}

/// The default zoom to a range of values, then the axis placed again.
pub(crate) fn zoom_range_through<A: Axis + ?Sized>(axis: &mut A, x0: f64, x1: f64) {
    if !axis.common().is_zoom_enabled || !x0.is_finite() || !x1.is_finite() || x0 == x1 {
        return;
    }
    let (a, b) = axis_range::coerce(axis.common(), x0.min(x1), x0.max(x1));
    set_view_through(axis, a, b);
}

/// The default reset, then the axis placed again (its own scale, not the linear one).
pub(crate) fn reset_through<A: Axis + ?Sized>(axis: &mut A) {
    reset(axis.common_mut());
    place_again(axis);
}
