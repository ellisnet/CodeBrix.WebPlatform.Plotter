//! The arithmetic and the drawing of the polar axes, as observed in the .NET library on
//! (`out_*.txt`):
//!
//! - THE ANGLE AXIS draws its spokes in the Minor pass (the minor spokes, then the major ones,
//!   each a two-point line from the centre to the outer ring - to the plot area's edge for the
//!   full-plot-area axis) and its labels in the Major pass, `axis_tick_to_label_distance`
//!   outside the outer ring: to the right of the centre aligned Left/Middle and turned to read
//!   along the radius, to the left aligned Right/Middle (turned the other way), straight up
//!   Center/Bottom, straight down Center/Top. On a full circle the last spoke and label are left
//!   out when they come closer to the first than a step (the one at the maximum lies on the
//!   minimum's); the minor spokes are all drawn. Ticks, the axis line and the title are
//!   not drawn (the title still takes its room in the margins, as in .NET).
//! - ITS MARGIN, all round the plot area: `axis_distance` + the outside ticks +
//!   `axis_tick_to_label_distance` + the largest label (rotated by `angle`; its width at the
//!   sides, its height at the top and bottom) + for a title `axis_title_distance` + its height.
//! - THE MAGNITUDE AXIS draws its rings in the Minor pass (minor rings, then major ones): a
//!   solid ring over a full circle as an ellipse, every other ring as a line of one point per
//!   4 degrees of the angle axis' sweep (90 points for a full circle, both ends included), from
//!   the angle of the angle axis' minimum to that of its maximum. Its labels (Major pass) sit at
//!   the rings along the direction of the angle axis' value `angle` (0 unless set), moved 4
//!   units (`axis_tick_to_label_distance`) to the left of that direction, rotated by the
//!   magnitude axis' own `angle`, aligned by the direction (within 45 degrees of right:
//!   Center/Bottom; of up: Right/Middle; of left: Center/Top; of down: Left/Middle).

use std::f64::consts::PI;

use super::{PolarAxisKind, PolarFrame};
use crate::axes::axis_measure::tick_outside;
use crate::axes::axis_ticks::{fill_tick_values, filter_minor, MAX_TICKS};
use crate::axes::{Axis, AxisCommon, AxisRenderPass};
use crate::model::{ModelDefaults, PlotContext};
use crate::rendering::RenderContext;
use crate::{DataPoint, HorizontalAlignment, LineJoin, LineStyle, PlotterColor, PlotterColors, PlotterRect, PlotterSize, PlotterThickness, ScreenPoint, VerticalAlignment};

/// The largest sweep, in degrees, a magnitude ring is drawn over (a hundred turns).
const MAX_RING_SWEEP: f64 = 36_000.0;

/// Degrees within which an angle counts as straight up / down for the label alignment.
const CARDINAL_TOLERANCE: f64 = 1e-6;

/// The screen point `r` screen units from `mid` at `angle` degrees (counter-clockwise from the
/// right; screen y grows downwards).
pub(crate) fn point_at(mid: ScreenPoint, r: f64, angle: f64) -> ScreenPoint {
    let a = angle * PI / 180.0;
    ScreenPoint::new(mid.x + r * a.cos(), mid.y - r * a.sin())
}

/// True when the sweep from `start` to `end` is one full turn.
pub(crate) fn is_full_circle(start: f64, end: f64) -> bool {
    ((end - start).abs() - 360.0).abs() < 1e-9
}

/// Places the angle axis: `angle = (value - offset) * scale` onto `start..end` degrees. The
/// data screen ends are the two angles, so the linear pan and zoom arithmetic keeps working.
pub(crate) fn update_angle_transform(c: &mut AxisCommon, plot_area: PlotterRect, start: f64, end: f64) {
    let (min, max) = (c.computed.actual_minimum, c.computed.actual_maximum);
    let range = if max - min != 0.0 && (max - min).is_finite() { max - min } else { 1.0 };
    let scale = (end - start) / range;
    c.computed.data_screen_min = start;
    c.computed.data_screen_max = end;
    c.computed.scale = scale;
    c.computed.offset = if scale != 0.0 { min - start / scale } else { min };
    frame_common(c, plot_area);
}

/// Places the magnitude axis: the centre (moved by the midshift fractions, each held within
/// -0.5..0.5), the radius (half the smaller side), `r = (value - minimum) * scale`.
pub(crate) fn update_magnitude_transform(c: &mut AxisCommon, computed: &mut super::MagnitudeAxisComputed, plot_area: PlotterRect, shift_h: f64, shift_v: f64) {
    let clamp = |v: f64| if v.is_finite() { v.clamp(-0.5, 0.5) } else { 0.0 };
    let mid = ScreenPoint::new(plot_area.left + plot_area.width * (0.5 + clamp(shift_h)), plot_area.top + plot_area.height * (0.5 + clamp(shift_v)));
    let radius = plot_area.width.min(plot_area.height) * 0.5;
    let (min, max) = (c.computed.actual_minimum, c.computed.actual_maximum);
    let range = if max - min != 0.0 && (max - min).is_finite() { max - min } else { 1.0 };
    c.computed.data_screen_min = 0.0;
    c.computed.data_screen_max = radius;
    c.computed.scale = radius / range;
    c.computed.offset = min;
    frame_common(c, plot_area);
    computed.mid_point = mid;
    computed.radius = radius;
    computed.plot_area = plot_area;
}

/// What both polar axes set alike: the screen corners are the plot area's (observed), the
/// steps are chosen for the plot area's height, the clip range is the actual range.
fn frame_common(c: &mut AxisCommon, plot_area: PlotterRect) {
    c.computed.screen_min = ScreenPoint::new(plot_area.left, plot_area.top);
    c.computed.screen_max = ScreenPoint::new(plot_area.right(), plot_area.bottom());
    c.computed.screen_length = plot_area.height;
    c.computed.clip_minimum = c.computed.actual_minimum;
    c.computed.clip_maximum = c.computed.actual_maximum;
}

/// The polar screen point of (magnitude `x`, screen angle `angle_degrees`).
pub(crate) fn polar_point(c: &AxisCommon, mid: ScreenPoint, x: f64, angle_degrees: f64) -> ScreenPoint {
    point_at(mid, (x - c.computed.offset) * c.computed.scale, angle_degrees)
}

/// The data point (magnitude, angle VALUE) at a screen point. The value is brought into the
/// turn that starts at the angle axis' minimum (.NET answers the angle in radians -
/// a deliberate difference: here `inverse(transform(p)) == p`).
pub(crate) fn polar_inverse(magnitude: &dyn Axis, mid: ScreenPoint, sx: f64, sy: f64, angle_axis: &dyn Axis) -> DataPoint {
    let c = magnitude.common();
    let (dx, dy) = (sx - mid.x, mid.y - sy);
    let r = if c.scale() != 0.0 { (dx * dx + dy * dy).sqrt() / c.scale() + c.offset() } else { c.offset() };
    let theta = dy.atan2(dx) * 180.0 / PI;
    let mut value = angle_axis.inverse_transform(theta);
    // One turn of the screen is 360 / |scale| of the value: bring the value into the turn that
    // starts at the axis' minimum.
    let a = angle_axis.common();
    let period = if a.scale() != 0.0 { (360.0 / a.scale()).abs() } else { 0.0 };
    let min = a.actual_minimum();
    if period > 0.0 && period.is_finite() && value.is_finite() && min.is_finite() {
        value = min + (value - min).rem_euclid(period);
    }
    DataPoint::new(r, value)
}

/// The distance from `mid` to the farthest corner of `rect`.
pub(crate) fn farthest_corner(mid: ScreenPoint, rect: PlotterRect) -> f64 {
    let dx = (mid.x - rect.left).abs().max((rect.right() - mid.x).abs());
    let dy = (mid.y - rect.top).abs().max((rect.bottom() - mid.y).abs());
    (dx * dx + dy * dy).sqrt()
}

/// The labels, majors and minors between two values (majors = labels; minors without the
/// majors).
pub(crate) fn tick_values_between(c: &AxisCommon, low: f64, high: f64, labels: &mut Vec<f64>, majors: &mut Vec<f64>, minors: &mut Vec<f64>) {
    if fill_tick_values(low, high, c.actual_major_step(), MAX_TICKS, majors).is_err() {
        majors.clear();
    }
    labels.clear();
    labels.extend_from_slice(majors);
    if fill_tick_values(low, high, c.actual_minor_step(), MAX_TICKS, minors).is_err() {
        minors.clear();
    }
    filter_minor(majors, minors);
}

/// Where the ray from `mid` at `angle` degrees leaves `rect`, and whether it leaves through a
/// side (true) or the top / bottom (false); `None` when it leaves at once (the centre on the
/// edge, the ray pointing out).
fn ray_to_rect(mid: ScreenPoint, angle: f64, rect: PlotterRect) -> Option<(ScreenPoint, bool)> {
    let a = angle * PI / 180.0;
    let (dx, dy) = (a.cos(), -a.sin());
    let eps = 1e-12;
    let tx = if dx > eps {
        (rect.right() - mid.x) / dx
    } else if dx < -eps {
        (rect.left - mid.x) / dx
    } else {
        f64::INFINITY
    };
    let ty = if dy > eps {
        (rect.bottom() - mid.y) / dy
    } else if dy < -eps {
        (rect.top - mid.y) / dy
    } else {
        f64::INFINITY
    };
    let t = tx.min(ty);
    if !t.is_finite() || t <= 1e-9 {
        return None;
    }
    Some((ScreenPoint::new(mid.x + t * dx, mid.y + t * dy), tx <= ty))
}

/// The label text: the label formatter's, a fraction of the unit (as [`LinearAxis`](crate::axes::LinearAxis)
/// writes it), or the number in the actual format.
pub(crate) fn format_label(c: &AxisCommon, x: f64, fractions: bool, unit: f64, symbol: &str) -> String {
    if let Some(f) = &c.label_formatter {
        return f(x);
    }
    if fractions {
        return crate::utilities::FractionHelper::convert_to_fraction_string(x, unit, symbol, 1e-6, &c.string_format);
    }
    c.format_number_label(x)
}

/// The values whose label (and spoke) the angle axis draws: the major ticks, less the one at
/// the maximum on a full circle.
fn angle_label_values(axis: &dyn Axis, start: f64, end: f64) -> (Vec<f64>, Vec<f64>) {
    let (mut labels, mut majors, mut minors) = (Vec::new(), Vec::new(), Vec::new());
    axis.get_tick_values(&mut labels, &mut majors, &mut minors);
    // On a full circle the last label is left out when it comes closer to the first one
    // (round the circle) than a step - on the maximum it lies ON the first (observed: 0..360 by
    // 100 draws 0, 100, 200; 10..370 by 90 draws 90..360).
    if is_full_circle(start, end) && labels.len() > 1 {
        let (first, last) = (axis.transform(labels[0]), axis.transform(labels[labels.len() - 1]));
        let step = (axis.transform(labels[1]) - first).abs();
        if 360.0 - (last - first).abs() < step - 1e-9 {
            labels.pop();
        }
    }
    (labels, minors)
}

/// The angle axis' margin, the same on every side (its width part left and right, its height
/// part at the top and bottom).
pub(crate) fn measure_angle_axis(axis: &dyn Axis, rc: &mut dyn RenderContext, defaults: &ModelDefaults<'_>) -> PlotterThickness {
    let c = axis.common();
    if !c.is_axis_visible {
        return PlotterThickness::ZERO;
    }
    let (mut labels, mut majors, mut minors) = (Vec::new(), Vec::new(), Vec::new());
    axis.get_tick_values(&mut labels, &mut majors, &mut minors);
    let font = c.element.actual_font(defaults);
    let size = c.element.actual_font_size(defaults);
    let mut max = PlotterSize::EMPTY;
    for v in &labels {
        let text = axis.format_value(*v);
        max = max.include(rc.measure_text(&text, font, size, c.element.font_weight).rotated_bounds(c.angle));
    }
    let title = c.compute_actual_title();
    let title_thickness = if title.is_empty() {
        0.0
    } else {
        let t = rc.measure_text(&title, c.actual_title_font(defaults), c.actual_title_font_size(defaults), c.title_font_weight);
        c.axis_title_distance + t.height
    };
    let base = c.axis_distance + tick_outside(c.tick_style, c.major_tick_size) + c.axis_tick_to_label_distance + title_thickness;
    PlotterThickness::new(base + max.width, base + max.height, base + max.width, base + max.height)
}

/// The first magnitude axis' frame and the first angle axis of the model.
fn find_polar<'a>(ctx: &PlotContext<'a>) -> (Option<PolarFrame>, Option<&'a dyn Axis>) {
    let frame = ctx.axes.iter().find_map(|a| if a.polar_axis_kind() == Some(PolarAxisKind::Magnitude) { a.polar_frame() } else { None });
    let angle = ctx.axes.iter().find(|a| a.polar_axis_kind() == Some(PolarAxisKind::Angle));
    (frame, angle)
}

/// Draws one pass of an angle axis.
pub(crate) fn render_angle_axis(axis: &dyn Axis, rc: &mut dyn RenderContext, ctx: &PlotContext<'_>, pass: AxisRenderPass, start: f64, end: f64, full: bool) {
    let c = axis.common();
    if !c.is_axis_visible {
        return;
    }
    let (Some(frame), _) = find_polar(ctx) else { return };
    let mid = frame.mid_point;
    let (labels, minors) = angle_label_values(axis, start, end);
    let mode = c.element.edge_rendering_mode;
    match pass {
        AxisRenderPass::Minor => {
            let mut spokes = |values: &[f64], style: LineStyle, color: PlotterColor, thickness: f64| {
                if style == LineStyle::None {
                    return;
                }
                for v in values {
                    let angle = axis.transform(*v);
                    let tip = if full { ray_to_rect(mid, angle, frame.plot_area).map(|(p, _)| p) } else { Some(point_at(mid, frame.radius, angle)) };
                    if let Some(tip) = tip {
                        rc.draw_line(&[mid, tip], color, thickness, mode, style.dash_array(), LineJoin::Miter);
                    }
                }
            };
            spokes(&minors, c.minor_gridline_style, c.minor_gridline_color, c.minor_gridline_thickness);
            spokes(&labels, c.major_gridline_style, c.major_gridline_color, c.major_gridline_thickness);
        }
        AxisRenderPass::Major => {
            let d = ctx.defaults;
            let (color, font, size, weight) = (c.element.actual_text_color(&d), c.element.actual_font(&d), c.element.actual_font_size(&d), c.element.font_weight);
            let gap = c.axis_tick_to_label_distance;
            for v in &labels {
                let angle = axis.transform(*v);
                let text = axis.format_value(*v);
                let (p, ha, va, rotation) = if full {
                    let Some((edge, side)) = ray_to_rect(mid, angle, frame.plot_area) else { continue };
                    let pa = frame.plot_area;
                    if side {
                        if edge.x >= pa.right() - 1e-9 {
                            (ScreenPoint::new(edge.x - gap, edge.y), HorizontalAlignment::Right, VerticalAlignment::Middle, 0.0)
                        } else {
                            (ScreenPoint::new(edge.x + gap, edge.y), HorizontalAlignment::Left, VerticalAlignment::Middle, 0.0)
                        }
                    } else if edge.y <= pa.top + 1e-9 {
                        (ScreenPoint::new(edge.x, edge.y + gap), HorizontalAlignment::Center, VerticalAlignment::Top, 0.0)
                    } else {
                        (ScreenPoint::new(edge.x, edge.y - gap), HorizontalAlignment::Center, VerticalAlignment::Bottom, 0.0)
                    }
                } else {
                    let p = point_at(mid, frame.radius + gap, angle);
                    let (ha, va, rotation) = angle_label_alignment(mid, p);
                    (p, ha, va, rotation)
                };
                crate::rendering::draw_math_text(rc, p, &text, color, font, size, weight, rotation, ha, va, None);
            }
        }
    }
}

/// The alignment and rotation of an angle label at `p` round `mid` (observed: the angle is
/// taken from the label point, so a label straight left reads -360 or 0 by rounding, as in
/// .NET; both draw alike).
fn angle_label_alignment(mid: ScreenPoint, p: ScreenPoint) -> (HorizontalAlignment, VerticalAlignment, f64) {
    let theta = (-(p.y - mid.y)).atan2(p.x - mid.x) * 180.0 / PI;
    if (theta - 90.0).abs() < CARDINAL_TOLERANCE {
        (HorizontalAlignment::Center, VerticalAlignment::Bottom, 0.0)
    } else if (theta + 90.0).abs() < CARDINAL_TOLERANCE {
        (HorizontalAlignment::Center, VerticalAlignment::Top, 0.0)
    } else if theta.abs() < 90.0 {
        (HorizontalAlignment::Left, VerticalAlignment::Middle, -theta)
    } else {
        (HorizontalAlignment::Right, VerticalAlignment::Middle, -theta - 180.0)
    }
}

/// The alignment of a magnitude label for the label direction `phi` (degrees).
fn magnitude_label_alignment(phi: f64) -> (HorizontalAlignment, VerticalAlignment) {
    let mut a = phi % 360.0;
    if a > 180.0 {
        a -= 360.0;
    } else if a <= -180.0 {
        a += 360.0;
    }
    if (-45.0..=45.0).contains(&a) {
        (HorizontalAlignment::Center, VerticalAlignment::Bottom)
    } else if a > 45.0 && a <= 135.0 {
        (HorizontalAlignment::Right, VerticalAlignment::Middle)
    } else if (-135.0..-45.0).contains(&a) {
        (HorizontalAlignment::Left, VerticalAlignment::Middle)
    } else {
        (HorizontalAlignment::Center, VerticalAlignment::Top)
    }
}

/// Draws one pass of a magnitude axis.
pub(crate) fn render_magnitude_axis(axis: &dyn Axis, rc: &mut dyn RenderContext, ctx: &PlotContext<'_>, pass: AxisRenderPass) {
    let c = axis.common();
    let Some(frame) = axis.polar_frame() else { return };
    if !c.is_axis_visible {
        return;
    }
    let (_, angle_axis) = find_polar(ctx);
    let (sweep_start, sweep_end, phi) = match angle_axis {
        Some(a) => {
            let ac = a.common();
            (a.transform(ac.actual_minimum()), a.transform(ac.actual_maximum()), a.transform(ac.angle))
        }
        None => (0.0, 360.0, 0.0),
    };
    let (mut labels, mut majors, mut minors) = (Vec::new(), Vec::new(), Vec::new());
    axis.get_tick_values(&mut labels, &mut majors, &mut minors);
    let mid = frame.mid_point;
    if frame.full_plot_area {
        rc.push_clip(frame.plot_area);
    }
    match pass {
        AxisRenderPass::Minor => {
            let mode = c.element.edge_rendering_mode;
            let full_circle = is_full_circle(sweep_start, sweep_end);
            // Bounded (as the pie's arcs): a sweep of more than a hundred turns
            // draws a hundred (the rest would lie on them), so a ring never takes more than 9001
            // points however large the angle axis' start / end angles are.
            let sweep_end = if (sweep_end - sweep_start).abs() > MAX_RING_SWEEP { sweep_start + MAX_RING_SWEEP.copysign(sweep_end - sweep_start) } else { sweep_end };
            let count = (((sweep_end - sweep_start).abs() / 4.0) as usize).max(2);
            let mut points = Vec::with_capacity(count);
            let mut rings = |values: &[f64], style: LineStyle, color: PlotterColor, thickness: f64| {
                if style == LineStyle::None {
                    return;
                }
                for v in values {
                    let r = axis.transform(*v);
                    if style.dash_array().is_none() && full_circle && r >= 0.0 {
                        rc.draw_ellipse(PlotterRect::new(mid.x - r, mid.y - r, r * 2.0, r * 2.0), PlotterColors::UNDEFINED, color, thickness, mode);
                    } else {
                        points.clear();
                        let step = (sweep_end - sweep_start) / (count - 1) as f64;
                        points.extend((0..count).map(|i| point_at(mid, r, sweep_start + i as f64 * step)));
                        rc.draw_line(&points, color, thickness, mode, style.dash_array(), LineJoin::Miter);
                    }
                }
            };
            rings(&minors, c.minor_gridline_style, c.minor_gridline_color, c.minor_gridline_thickness);
            rings(&majors, c.major_gridline_style, c.major_gridline_color, c.major_gridline_thickness);
        }
        AxisRenderPass::Major => {
            let d = ctx.defaults;
            let (color, font, size, weight) = (c.element.actual_text_color(&d), c.element.actual_font(&d), c.element.actual_font_size(&d), c.element.font_weight);
            let (ha, va) = magnitude_label_alignment(phi);
            let a = phi * PI / 180.0;
            let gap = c.axis_tick_to_label_distance;
            for v in &labels {
                let p = point_at(mid, axis.transform(*v), phi);
                let p = ScreenPoint::new(p.x - gap * a.sin(), p.y - gap * a.cos());
                crate::rendering::draw_math_text(rc, p, &axis.format_value(*v), color, font, size, weight, c.angle, ha, va, None);
            }
        }
    }
    if frame.full_plot_area {
        rc.pop_clip();
    }
}
