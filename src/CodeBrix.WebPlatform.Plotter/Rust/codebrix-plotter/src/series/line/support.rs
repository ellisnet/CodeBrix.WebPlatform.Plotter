//! Small pieces the line family shares beyond `LineSeries`' own: the tracker over a list of
//! points (the line series' rule, for series that do not hold a `LineSeries`), the hit test
//! built on it, and the orientation helpers of the transposable series.

use super::super::line_series_render::tracker_text;
use super::super::tracking::{hit_result, nearest_index, nearest_on_line};
use crate::axes::Axis;
use crate::model::{ElementHit, HitTestArguments, PlotContext, TrackerHitResult};
use crate::series::SeriesCommon;
use crate::{DataPoint, ScreenPoint};

/// The line series' tracker over `points` (C# `DataPointSeries.GetNearestPoint`): with
/// `interpolate` (and `can_interpolate`) the nearest point on the line, else the nearest valid
/// data point; `None` without data.
pub(crate) fn nearest_on_points(c: &SeriesCommon, points: &[DataPoint], can_interpolate: bool, ctx: &PlotContext<'_>, point: ScreenPoint, interpolate: bool) -> Option<TrackerHitResult> {
    let (xi, yi) = (c.x_axis_index(), c.y_axis_index());
    let (x, y) = (ctx.axis(xi)?, ctx.axis(yi)?);
    if interpolate {
        if !can_interpolate {
            return None;
        }
        if let Some((i, t, q, _)) = nearest_on_line(points, x, y, point) {
            let dp = x.inverse_transform_xy(q.x, q.y, y);
            let index = i as f64 + t;
            return Some(hit_result(ctx, xi, yi, dp, q, index, Some(index.round() as usize), tracker_text(c, x, y, dp, &[])));
        }
    }
    nearest_data_point(c, points, ctx, point)
}

/// The nearest valid data point (no distance limit), as the line series' tracker without
/// interpolation.
pub(crate) fn nearest_data_point(c: &SeriesCommon, points: &[DataPoint], ctx: &PlotContext<'_>, point: ScreenPoint) -> Option<TrackerHitResult> {
    let (xi, yi) = (c.x_axis_index(), c.y_axis_index());
    let (x, y) = (ctx.axis(xi)?, ctx.axis(yi)?);
    let valid = |p: &DataPoint| x.is_valid_value(p.x) && y.is_valid_value(p.y);
    let (i, _) = nearest_index(points.iter().enumerate().filter(|(_, p)| valid(p)).map(|(i, p)| (i, x.transform_xy(p.x, p.y, y))), point)?;
    let dp = points[i];
    Some(hit_result(ctx, xi, yi, dp, x.transform_xy(dp.x, dp.y, y), i as f64, Some(i), tracker_text(c, x, y, dp, &[])))
}

/// A hit when a tracker result lies within the tolerance.
pub(crate) fn hit_within(hit: Option<TrackerHitResult>, args: &HitTestArguments) -> Option<ElementHit> {
    let hit = hit?;
    (hit.position.distance_to(args.point) <= args.tolerance).then_some(ElementHit { nearest_hit_point: hit.position, item: hit.item, index: hit.index })
}

/// The screen coordinate along the x axis' direction (x for a horizontal x axis, y for a
/// transposed series).
pub(crate) fn along_x(x: &dyn Axis, s: ScreenPoint) -> f64 {
    if x.common().is_vertical() {
        s.y
    } else {
        s.x
    }
}

/// A screen point from its coordinate along the x axis' direction and the one along the y
/// axis' direction.
pub(crate) fn oriented(x: &dyn Axis, along_x: f64, along_y: f64) -> ScreenPoint {
    if x.common().is_vertical() {
        ScreenPoint::new(along_y, along_x)
    } else {
        ScreenPoint::new(along_x, along_y)
    }
}

/// The screen coordinate along the y axis' direction.
pub(crate) fn along_y(x: &dyn Axis, s: ScreenPoint) -> f64 {
    if x.common().is_vertical() {
        s.x
    } else {
        s.y
    }
}

/// The distance from a point to the segment a..b.
pub(crate) fn distance_to_segment(p: ScreenPoint, a: ScreenPoint, b: ScreenPoint) -> f64 {
    let (dx, dy) = (b.x - a.x, b.y - a.y);
    let l2 = dx * dx + dy * dy;
    let t = if l2 > 0.0 { (((p.x - a.x) * dx + (p.y - a.y) * dy) / l2).clamp(0.0, 1.0) } else { 0.0 };
    ScreenPoint::new(a.x + t * dx, a.y + t * dy).distance_to(p)
}
