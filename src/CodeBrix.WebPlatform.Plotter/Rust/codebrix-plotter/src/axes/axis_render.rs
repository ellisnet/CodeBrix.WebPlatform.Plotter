//! Drawing a horizontal or vertical axis (C# `HorizontalAndVerticalAxisRenderer`), in the order
//! the .NET library draws (observed, `out_draw.txt` and
//! the observation program): pass Minor: minor gridlines, minor ticks; pass Major: labels, extra
//! gridlines, axis line, major gridlines, major ticks, title.
//!
//! The rules, as observed:
//! - THE AXIS LINE sits at the plot area edge moved out by `axis_distance` and the lower tiers
//!   (each lower tier's size and the tier distances between them, less one tier distance: .NET
//!   draws the tiers flush and leaves the reserved distance outside the outermost one);
//!   with `position_at_zero_crossing` it sits where the first perpendicular XY axis has the value
//!   0, held inside the plot area (no axis distance, no tier shift then). The axis line runs from
//!   the clip minimum to the clip maximum.
//! - Ticks start at the axis line (Outside: away from the plot area; Inside: into it; Crossing:
//!   three quarters of the size each way; None: no ticks); the major ticks are drawn in
//!   `major_gridline_thickness`, the minor ticks in `minor_gridline_thickness` (as .NET does).
//! - Labels sit `axis_tick_to_label_distance` beyond the outside ticks, aligned by
//!   [`label_alignment`]. When this axis AND the perpendicular one are both at the zero
//!   crossing, the value 0 gets no label, no major tick and no major gridline (the two axes
//!   cross there).
//! - Gridlines span the plot area; with `crop_gridlines` each gridline is drawn once over the
//!   screen range of EACH perpendicular XY axis (collection order) instead. Extra gridlines are
//!   cropped the same way.
//! - The title is anchored the model's `axis_tier_distance` inside the outer edge of the axis'
//!   tier (the tier's line plus the tier's size; whatever `axis_title_distance` is - that
//!   distance is reserved while measuring, the title is not moved by it), rotated -90 degrees on
//!   a vertical axis, clipped to
//!   `title_clipping_length` of the axis length while `clip_title` is on.

use super::axis_measure::tick_outside;
use super::{Axis, AxisPosition, AxisRenderPass, TickStyle};
use crate::model::PlotContext;
use crate::rendering::RenderContext;
use crate::{EdgeRenderingMode, HorizontalAlignment, LineJoin, LineStyle, PlotterSize, ScreenPoint, VerticalAlignment};

/// How far (in degrees, exclusive) a label angle counts as one of the special angles of the
/// alignment rule (observed: 9.99 does, 10 does not).
const ANGLE_SNAP: f64 = 10.0;

/// The text alignment of the labels of an axis at `position` rotated by `angle` degrees (the
/// .NET rule, observed for every angle from -720 to 450 on all four sides): for a horizontal
/// axis an angle within 10 degrees of 0 centres the label, within 10 degrees of -180 centres it
/// flipped, an angle between -180 and 0 aligns it to one side and every other angle (positive
/// ones, and those below -190) to the other; a vertical axis the same about -90 and 90. The
/// angle is NOT reduced modulo 360 (+180 and -180 align differently), as in .NET.
pub(crate) fn label_alignment(position: AxisPosition, angle: f64) -> (HorizontalAlignment, VerticalAlignment) {
    use HorizontalAlignment::{Center, Left, Right};
    use VerticalAlignment::{Bottom, Middle, Top};
    let near = |target: f64| (angle - target).abs() < ANGLE_SNAP;
    match position {
        AxisPosition::Top => {
            if near(0.0) {
                (Center, Bottom)
            } else if near(-180.0) {
                (Center, Top)
            } else if angle > -180.0 && angle < 0.0 {
                (Left, Middle)
            } else {
                (Right, Middle)
            }
        }
        AxisPosition::Left => {
            if near(90.0) {
                (Center, Top)
            } else if near(-90.0) {
                (Center, Bottom)
            } else if angle > -90.0 && angle < 90.0 {
                (Right, Middle)
            } else {
                (Left, Middle)
            }
        }
        AxisPosition::Right => {
            if near(90.0) {
                (Center, Bottom)
            } else if near(-90.0) {
                (Center, Top)
            } else if angle > -90.0 && angle < 90.0 {
                (Left, Middle)
            } else {
                (Right, Middle)
            }
        }
        _ => {
            if near(0.0) {
                (Center, Top)
            } else if near(-180.0) {
                (Center, Bottom)
            } else if angle > -180.0 && angle < 0.0 {
                (Right, Middle)
            } else {
                (Left, Middle)
            }
        }
    }
}

/// The first XY axis perpendicular to a horizontal (or vertical) axis, in collection order: the
/// model's default axis of the other direction.
fn first_perpendicular<'a>(ctx: &PlotContext<'a>, horizontal: bool) -> Option<&'a dyn Axis> {
    ctx.axes.iter().find(|a| a.is_xy_axis() && if horizontal { a.common().is_vertical() } else { a.common().is_horizontal() })
}

/// Where an axis lies across the plot area: its axis line, the line its title is measured from
/// (the plot area edge, or the axis line at the zero crossing), and whether the value 0 is left
/// out (both this axis and its perpendicular one at the zero crossing).
pub(crate) struct AxisLinePosition {
    pub line: f64,
    pub base: f64,
    pub skip_zero: bool,
}

/// Where the axis line of an axis lies across the plot area (see [`AxisLinePosition`]).
pub(crate) fn axis_line_position<A: Axis + ?Sized>(axis: &A, ctx: &PlotContext<'_>) -> AxisLinePosition {
    let c = axis.common();
    let pa = ctx.plot_area;
    let horizontal = c.is_horizontal();
    if c.position_at_zero_crossing {
        if let Some(p) = first_perpendicular(ctx, horizontal) {
            let t = p.transform(0.0);
            let (lo, hi) = if horizontal { (pa.top, pa.bottom()) } else { (pa.left, pa.right()) };
            let pos = if t.is_finite() { t.clamp(lo.min(hi), hi.max(lo)) } else { lo };
            return AxisLinePosition { line: pos, base: pos, skip_zero: p.common().position_at_zero_crossing };
        }
    }
    let (edge, out) = match c.position {
        AxisPosition::Bottom => (pa.bottom(), 1.0),
        AxisPosition::Top => (pa.top, -1.0),
        AxisPosition::Left => (pa.left, -1.0),
        _ => (pa.right(), 1.0),
    };
    let tier = c.computed.position_tier_line_shift;
    AxisLinePosition { line: edge + out * (c.axis_distance + tier), base: edge + out * tier, skip_zero: false }
}

/// Draws one pass of an axis.
pub(crate) fn render<A: Axis + ?Sized>(axis: &A, rc: &mut dyn RenderContext, ctx: &PlotContext<'_>, pass: AxisRenderPass) {
    let c = axis.common();
    if !c.is_axis_visible || !(axis.is_xy_axis() || axis.as_color_axis().is_some()) || matches!(c.position, AxisPosition::None | AxisPosition::All) {
        return;
    }
    rc.set_tool_tip(&c.element.tool_tip);
    let pa = ctx.plot_area;
    let horizontal = c.is_horizontal();
    let out = if matches!(c.position, AxisPosition::Bottom | AxisPosition::Right) { 1.0 } else { -1.0 };
    let place = axis_line_position(axis, ctx);
    let pos = place.line;
    let mode = c.element.edge_rendering_mode.get_actual(EdgeRenderingMode::PreferSharpness);
    let (mut labels, mut majors, mut minors) = (Vec::new(), Vec::new(), Vec::new());
    axis.get_tick_values(&mut labels, &mut majors, &mut minors);
    if place.skip_zero {
        labels.retain(|v| *v != 0.0);
        majors.retain(|v| *v != 0.0);
    }
    let (lo, hi) = (c.computed.clip_minimum, c.computed.clip_maximum);
    let tol = (hi - lo).abs() * 1e-9;
    let inside = |v: &f64| *v >= lo - tol && *v <= hi + tol;
    // A point at value `v`, `offset` screen units outward from the axis line.
    let at = |v: f64, offset: f64| {
        let t = axis.transform(v);
        if horizontal {
            ScreenPoint::new(t, pos + out * offset)
        } else {
            ScreenPoint::new(pos + out * offset, t)
        }
    };
    // The spans a gridline covers across the plot area: the whole plot area, or (cropped) the
    // screen range of each perpendicular XY axis.
    let spans: Vec<(f64, f64)> = if c.crop_gridlines {
        ctx.axes
            .iter()
            .filter(|a| a.is_xy_axis() && if horizontal { a.common().is_vertical() } else { a.common().is_horizontal() })
            .map(|a| (a.transform(a.common().clip_minimum()), a.transform(a.common().clip_maximum())))
            .collect()
    } else if horizontal {
        vec![(pa.top, pa.bottom())]
    } else {
        vec![(pa.left, pa.right())]
    };
    let gridline = |v: f64, buf: &mut Vec<ScreenPoint>| {
        let t = axis.transform(v);
        for &(a, b) in &spans {
            if horizontal {
                buf.push(ScreenPoint::new(t, a));
                buf.push(ScreenPoint::new(t, b));
            } else {
                buf.push(ScreenPoint::new(a, t));
                buf.push(ScreenPoint::new(b, t));
            }
        }
    };
    let tick_span = |size: f64| match c.tick_style {
        TickStyle::Outside => (0.0, size),
        TickStyle::Inside => (-size, 0.0),
        TickStyle::Crossing => (-size * 0.75, size * 0.75),
        TickStyle::None => (0.0, 0.0),
    };
    let mut seg: Vec<ScreenPoint> = Vec::new();
    let draw_segments = |rc: &mut dyn RenderContext, seg: &mut Vec<ScreenPoint>, color: crate::PlotterColor, thickness: f64, style: LineStyle| {
        if seg.len() >= 2 && color.is_visible() && thickness > 0.0 {
            rc.draw_line_segments(seg, color, thickness, mode, style.dash_array(), LineJoin::Miter);
        }
        seg.clear();
    };
    match pass {
        AxisRenderPass::Minor => {
            if c.minor_gridline_style != LineStyle::None {
                minors.iter().filter(|v| inside(v)).for_each(|&v| gridline(v, &mut seg));
                draw_segments(rc, &mut seg, c.minor_gridline_color, c.minor_gridline_thickness, c.minor_gridline_style);
            }
            if c.tick_style != TickStyle::None && c.minor_tick_size > 0.0 {
                let (a, b) = tick_span(c.minor_tick_size);
                for &v in minors.iter().filter(|v| inside(v)) {
                    seg.push(at(v, a));
                    seg.push(at(v, b));
                }
                draw_segments(rc, &mut seg, c.minor_tickline_color.get_actual_color(c.tickline_color), c.minor_gridline_thickness, LineStyle::Solid);
            }
        }
        AxisRenderPass::Major => {
            let d = &ctx.defaults;
            let font = c.element.actual_font(d);
            let size = c.label_font_size(d);
            let color = c.element.actual_text_color(d);
            let (ha, va) = label_alignment(c.position, c.angle);
            let label_offset = tick_outside(c.tick_style, c.major_tick_size) + c.axis_tick_to_label_distance;
            for &v in labels.iter().filter(|v| inside(v)) {
                let text = axis.format_value(v);
                if text.is_empty() {
                    continue; // .NET draws no empty label
                }
                crate::rendering::draw_math_text(rc, at(v, label_offset), &text, color, font, size, c.element.font_weight, c.angle, ha, va, None);
            }
            if !c.extra_gridlines.is_empty() && c.extra_gridline_style != LineStyle::None {
                c.extra_gridlines.iter().filter(|v| inside(v)).for_each(|&v| gridline(v, &mut seg));
                draw_segments(rc, &mut seg, c.extra_gridline_color, c.extra_gridline_thickness, c.extra_gridline_style);
            }
            if c.axisline_style != LineStyle::None && c.axisline_color.is_visible() {
                let (p0, p1) = (at(c.computed.clip_minimum, 0.0), at(c.computed.clip_maximum, 0.0));
                rc.draw_line(&[p0, p1], c.axisline_color, c.axisline_thickness, mode, c.axisline_style.dash_array(), LineJoin::Miter);
            }
            if c.major_gridline_style != LineStyle::None {
                majors.iter().filter(|v| inside(v)).for_each(|&v| gridline(v, &mut seg));
                draw_segments(rc, &mut seg, c.major_gridline_color, c.major_gridline_thickness, c.major_gridline_style);
            }
            if c.tick_style != TickStyle::None && c.major_tick_size > 0.0 {
                let (a, b) = tick_span(c.major_tick_size);
                for &v in majors.iter().filter(|v| inside(v)) {
                    seg.push(at(v, a));
                    seg.push(at(v, b));
                }
                draw_segments(rc, &mut seg, c.tickline_color, c.major_gridline_thickness, LineStyle::Solid);
            }
            render_title(axis, rc, ctx, place.base, out);
        }
    }
}

/// Draws the axis title near the outer edge of its tier; `base` is where the tier starts across
/// the axis (the plot area edge moved out by the lower tiers, or the zero-crossing line).
fn render_title<A: Axis + ?Sized>(axis: &A, rc: &mut dyn RenderContext, ctx: &PlotContext<'_>, base: f64, out: f64) {
    let c = axis.common();
    if c.computed.actual_title.is_empty() {
        return;
    }
    let d = &ctx.defaults;
    let (smin, smax) = (c.computed.screen_min, c.computed.screen_max);
    let m = c.computed.desired_margin;
    let own = match c.position {
        AxisPosition::Bottom => m.bottom,
        AxisPosition::Top => m.top,
        AxisPosition::Left => m.left,
        _ => m.right,
    };
    // The tier's size (the widest axis of the tier, observed); the axis' own margin at the zero
    // crossing or before the first layout.
    let size = if c.position_at_zero_crossing || c.computed.position_tier_size <= 0.0 { own } else { c.computed.position_tier_size };
    let across = base + out * (size - c.computed.axis_tier_distance);
    let (p, rotation, va, length) = match c.position {
        AxisPosition::Bottom => (ScreenPoint::new(smin.x + (smax.x - smin.x) * c.title_position, across), 0.0, VerticalAlignment::Bottom, (smax.x - smin.x).abs()),
        AxisPosition::Top => (ScreenPoint::new(smin.x + (smax.x - smin.x) * c.title_position, across), 0.0, VerticalAlignment::Top, (smax.x - smin.x).abs()),
        AxisPosition::Left => (ScreenPoint::new(across, smax.y + (smin.y - smax.y) * c.title_position), -90.0, VerticalAlignment::Top, (smax.y - smin.y).abs()),
        _ => (ScreenPoint::new(across, smax.y + (smin.y - smax.y) * c.title_position), -90.0, VerticalAlignment::Bottom, (smax.y - smin.y).abs()),
    };
    let max_size = if c.clip_title { Some(PlotterSize::new(length * c.title_clipping_length, f64::MAX)) } else { None };
    let color = c.title_color.get_actual_color(d.text_color);
    crate::rendering::draw_math_text(rc, p, &c.computed.actual_title, color, c.actual_title_font(d), c.actual_title_font_size(d), c.title_font_weight, rotation, HorizontalAlignment::Center, va, max_size);
}
