//! Drawing helpers over any [`RenderContext`] (the part of C#'s `RenderingExtensions` the
//! foundation needs; markers, multi-line text and the reduced polygon come with the series and
//! annotations that use them).

use super::RenderContext;
use crate::{EdgeRenderingMode, LineJoin, PlotterColor, PlotterColors, PlotterPen, PlotterRect, PlotterSize, PlotterThickness, ScreenPoint};

/// Draws one segment with a pen (C# `DrawLine(x0, y0, x1, y1, pen, mode)`); nothing for no pen.
pub fn draw_line_pen(rc: &mut dyn RenderContext, x0: f64, y0: f64, x1: f64, y1: f64, pen: Option<&PlotterPen>, edge_rendering_mode: EdgeRenderingMode) {
    if let Some(pen) = pen {
        rc.draw_line(&[ScreenPoint::new(x0, y0), ScreenPoint::new(x1, y1)], pen.color, pen.thickness, edge_rendering_mode, pen.actual_dash_array(), pen.line_join);
    }
}

/// Draws segments (pairs of points) with a pen (C# `DrawLineSegments(points, pen, mode)`);
/// nothing for no pen or no points.
pub fn draw_line_segments_pen(rc: &mut dyn RenderContext, points: &[ScreenPoint], pen: Option<&PlotterPen>, edge_rendering_mode: EdgeRenderingMode) {
    if let Some(pen) = pen {
        if points.len() >= 2 {
            rc.draw_line_segments(points, pen.color, pen.thickness, edge_rendering_mode, pen.actual_dash_array(), pen.line_join);
        }
    }
}

/// Fills a rectangle with no outline (C# `FillRectangle`).
pub fn fill_rectangle(rc: &mut dyn RenderContext, rectangle: PlotterRect, fill: PlotterColor, edge_rendering_mode: EdgeRenderingMode) {
    rc.draw_rectangle(rectangle, fill, PlotterColors::UNDEFINED, 0.0, edge_rendering_mode);
}

/// Draws a rectangle's outline with a thickness per side (C# `DrawRectangle(rect, stroke,
/// thickness, mode)`): one `draw_rectangle` when all four sides are equal, else one line per
/// side that has a thickness.
pub fn draw_rectangle_thickness(rc: &mut dyn RenderContext, rect: PlotterRect, stroke: PlotterColor, thickness: PlotterThickness, edge_rendering_mode: EdgeRenderingMode) {
    if stroke.is_invisible() {
        return;
    }
    if thickness.is_uniform() {
        if thickness.left > 0.0 {
            rc.draw_rectangle(rect, PlotterColors::UNDEFINED, stroke, thickness.left, edge_rendering_mode);
        }
        return;
    }
    let (l, t, r, b) = (rect.left, rect.top, rect.right(), rect.bottom());
    let mut side = |t_side: f64, p0: ScreenPoint, p1: ScreenPoint| {
        if t_side > 0.0 {
            rc.draw_line(&[p0, p1], stroke, t_side, edge_rendering_mode, None, LineJoin::Miter);
        }
    };
    side(thickness.left, ScreenPoint::new(l, t), ScreenPoint::new(l, b));
    side(thickness.top, ScreenPoint::new(l, t), ScreenPoint::new(r, t));
    side(thickness.right, ScreenPoint::new(r, t), ScreenPoint::new(r, b));
    side(thickness.bottom, ScreenPoint::new(l, b), ScreenPoint::new(r, b));
}

/// Draws a circle of radius `r` about a centre (C# `DrawCircle`).
pub fn draw_circle(rc: &mut dyn RenderContext, center: ScreenPoint, r: f64, fill: PlotterColor, stroke: PlotterColor, thickness: f64, edge_rendering_mode: EdgeRenderingMode) {
    rc.draw_ellipse(PlotterRect::new(center.x - r, center.y - r, r * 2.0, r * 2.0), fill, stroke, thickness, edge_rendering_mode);
}

/// Copies `points` into `output` without the points that lie closer than
/// `minimum_segment_length` to the last point kept (the reduction of C#'s `DrawReducedLine`):
/// the first point is always kept, and the LAST point always is too, however close (observed in
/// the .NET library). A length of 0 or less keeps every point. `output` is cleared
/// first; a caller that keeps it between frames allocates nothing once it has grown.
pub fn reduce_points(points: &[ScreenPoint], minimum_segment_length: f64, output: &mut Vec<ScreenPoint>) {
    output.clear();
    if points.is_empty() {
        return;
    }
    if !crate::foundation::is_positive(minimum_segment_length) || points.len() < 3 {
        output.extend_from_slice(points);
        return;
    }
    let min_sq = minimum_segment_length * minimum_segment_length;
    let mut last = points[0];
    output.push(last);
    let end = points.len() - 1;
    for &p in &points[1..end] {
        if last.distance_to_squared(p) > min_sq {
            output.push(p);
            last = p;
        }
    }
    output.push(points[end]);
}

/// The clip of a text block whose measured size is `size`, limited by `max_size` (`draw_text`'s
/// `max_size`), in the block's own space (origin at the block's top left, before rotation) as
/// `(x0, y0, x1, y1)`; `None` when the text fits. A side is LIMITED when `max_size` gives a number
/// smaller than the measured size there (clipped from 0 to that number, at least 0); a side that
/// is not - the `f64::MAX` height the title and axis titles pass, an infinity, a NaN - is clipped
/// to the measured size plus one line height on both ends (room for glyphs that reach past their
/// box). So no absurd or non-finite size ever reaches a renderer or a document (an
/// `f64::MAX` height became an infinite device size at a pixel ratio of 2, and NaN once rotated).
pub(crate) fn text_clip_box(size: PlotterSize, max_size: Option<PlotterSize>) -> Option<(f64, f64, f64, f64)> {
    let m = max_size?;
    let limited = |limit: f64, measured: f64| limit < measured;
    let (lw, lh) = (limited(m.width, size.width), limited(m.height, size.height));
    if !(lw || lh) {
        return None;
    }
    let margin = if size.height.is_finite() && size.height > 0.0 { size.height } else { 0.0 };
    let side = |is_limited: bool, limit: f64, measured: f64| if is_limited { (0.0, limit.max(0.0)) } else { (-margin, measured + margin) };
    let (x0, x1) = side(lw, m.width, size.width);
    let (y0, y1) = side(lh, m.height, size.height);
    Some((x0, y0, x1, y1))
}
