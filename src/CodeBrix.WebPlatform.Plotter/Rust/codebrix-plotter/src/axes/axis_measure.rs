//! The desired margin of a horizontal or vertical axis (C# `Measure` of the
//! `HorizontalAndVerticalAxisRenderer`), as observed in the .NET library:
//!
//! - ACROSS the axis (its own side): `axis_distance` + the ticks outside the plot area (Outside:
//!   `major_tick_size`; Crossing: three quarters of it; Inside, None: 0) +
//!   `axis_tick_to_label_distance` + the largest label (height for a horizontal axis, width for a
//!   vertical one; labels rotated by `angle` count with their rotated bounding box) + for a title:
//!   `axis_title_distance` + the title's height;
//! - ALONG the axis, at each end that TOUCHES the plot area edge (start or end position 0 or 1):
//!   half the largest label along the axis, less the margin (`minimum_margin` /
//!   `maximum_margin`) at that end - the labels at the ends stick out by that much. An end inside
//!   the plot area (a stacked sub-plot's inner end) needs nothing.
//! - EXCEPT for an axis that can neither pan nor zoom (`is_pan_enabled` and `is_zoom_enabled`
//!   both false: its labels cannot move): there the overhang at each end is how far the labels
//!   ACTUALLY drawn reach beyond that end of the axis (its start or end position, before the
//!   margins), at every end (observed, the observation program: a fixed axis over 1..100000
//!   needs 0.34 at the "0" end and 18.33 at the "100000" end, where a pannable one needs half of
//!   "100000" at both).

use super::{Axis, AxisPosition, TickStyle};
use crate::model::ModelDefaults;
use crate::rendering::RenderContext;
use crate::{PlotterSize, PlotterThickness};

/// How far the major ticks reach outside the axis line.
pub(crate) fn tick_outside(style: TickStyle, size: f64) -> f64 {
    match style {
        TickStyle::Outside => size,
        TickStyle::Crossing => size * 0.75,
        TickStyle::Inside | TickStyle::None => 0.0,
    }
}

/// The desired margin of an axis.
pub(crate) fn measure<A: Axis + ?Sized>(axis: &mut A, rc: &mut dyn RenderContext, defaults: &ModelDefaults<'_>) -> PlotterThickness {
    let c = axis.common();
    if !c.is_axis_visible || !(axis.is_xy_axis() || axis.as_color_axis().is_some()) || matches!(c.position, AxisPosition::None | AxisPosition::All) {
        return PlotterThickness::ZERO;
    }
    let (mut labels, mut majors, mut minors) = (Vec::new(), Vec::new(), Vec::new());
    axis.get_tick_values(&mut labels, &mut majors, &mut minors);
    let font = c.element.actual_font(defaults);
    let size = c.label_font_size(defaults);
    let mut max = PlotterSize::EMPTY;
    for v in &labels {
        let text = axis.format_value(*v);
        let s = rc.measure_text(&text, font, size, c.element.font_weight).rotated_bounds(c.angle);
        max = max.include(s);
    }
    let horizontal = c.is_horizontal();
    let title_thickness = if c.computed.actual_title.is_empty() {
        0.0
    } else {
        let t = rc.measure_text(&c.computed.actual_title, c.actual_title_font(defaults), c.actual_title_font_size(defaults), c.title_font_weight);
        c.axis_title_distance + t.height
    };
    let label_thickness = if horizontal { max.height } else { max.width };
    let across = c.axis_distance + tick_outside(c.tick_style, c.major_tick_size) + c.axis_tick_to_label_distance + label_thickness + title_thickness;
    let along = if horizontal { max.width * 0.5 } else { max.height * 0.5 };
    if !c.is_pan_enabled && !c.is_zoom_enabled {
        let (lo, hi) = fixed_axis_overhang(axis, &labels, rc, defaults);
        let margin = match c.position {
            AxisPosition::Bottom => PlotterThickness::new(lo, 0.0, hi, across),
            AxisPosition::Top => PlotterThickness::new(lo, across, hi, 0.0),
            AxisPosition::Left => PlotterThickness::new(across, lo, 0.0, hi),
            _ => PlotterThickness::new(0.0, lo, across, hi),
        };
        axis.common_mut().computed.max_label_size = max;
        return margin;
    }
    let reversed = c.is_reversed();
    let low_touches = c.start_position.min(c.end_position) <= 0.0;
    let high_touches = c.start_position.max(c.end_position) >= 1.0;
    let (low_margin, high_margin) = if reversed { (c.maximum_margin, c.minimum_margin) } else { (c.minimum_margin, c.maximum_margin) };
    let over_low = if low_touches { (along - low_margin).max(0.0) } else { 0.0 };
    let over_high = if high_touches { (along - high_margin).max(0.0) } else { 0.0 };
    let margin = match c.position {
        AxisPosition::Bottom => PlotterThickness::new(over_low, 0.0, over_high, across),
        AxisPosition::Top => PlotterThickness::new(over_low, across, over_high, 0.0),
        AxisPosition::Left => PlotterThickness::new(across, over_high, 0.0, over_low),
        _ => PlotterThickness::new(0.0, over_high, across, over_low),
    };
    axis.common_mut().computed.max_label_size = max;
    margin
}

/// How far the drawn labels of an axis that cannot move reach beyond its two ends, in screen
/// order (left / top first): measured from where the labels are, against the axis' start and
/// end positions before the margins.
fn fixed_axis_overhang<A: Axis + ?Sized>(axis: &A, labels: &[f64], rc: &mut dyn RenderContext, defaults: &ModelDefaults<'_>) -> (f64, f64) {
    let c = axis.common();
    let horizontal = c.is_horizontal();
    let (smin, smax) = (c.computed.screen_min, c.computed.screen_max);
    // The ends with the margins (the minimum end first), as the transform placed them.
    let (sa, sb) = if horizontal { (smin.x, smax.x) } else { (smax.y, smin.y) };
    let sign = if sb >= sa { 1.0 } else { -1.0 };
    let (a, b) = (sa - sign * c.minimum_margin, sb + sign * c.maximum_margin);
    let (lo_end, hi_end) = (a.min(b), a.max(b));
    let (clip_lo, clip_hi) = (c.computed.clip_minimum.min(c.computed.clip_maximum), c.computed.clip_minimum.max(c.computed.clip_maximum));
    let tol = (clip_hi - clip_lo).abs() * 1e-9;
    let font = c.element.actual_font(defaults);
    let size = c.label_font_size(defaults);
    let (mut over_lo, mut over_hi) = (0.0f64, 0.0f64);
    // The end labels only (observed: .NET measures the first and the last label for this).
    let shown = labels.iter().copied().filter(|v| *v >= clip_lo - tol && *v <= clip_hi + tol);
    let (first, last) = shown.fold((f64::NAN, f64::NAN), |(a, b), v| (if a.is_nan() { v } else { a.min(v) }, if b.is_nan() { v } else { b.max(v) }));
    let ends: &[f64] = if first.is_nan() { &[] } else if first == last { &[first][..] } else { &[first, last][..] };
    for &v in ends {
        let text = axis.format_value(v);
        let s = rc.measure_text(&text, font, size, c.element.font_weight).rotated_bounds(c.angle);
        let half = if horizontal { s.width } else { s.height } * 0.5;
        let t = axis.transform(v);
        over_lo = over_lo.max(lo_end - (t - half));
        over_hi = over_hi.max(t + half - hi_end);
    }
    (over_lo, over_hi)
}
