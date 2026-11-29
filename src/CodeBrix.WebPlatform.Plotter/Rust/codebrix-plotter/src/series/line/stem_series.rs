//! `StemSeries`: a stem from a base value up (or down) to each point (C# `StemSeries`),
//! observed in the .NET library (`out_stem.txt`,
//! `out_tracker.txt`, `out_extra.txt`).

use std::any::Any;
use std::ops::{Deref, DerefMut};

use super::super::line_series_render::{custom_outline_error, tracker_text};
use super::super::tracking::{can_search_by_x, hit_result, nearest_by_x, visible_window};
use super::support::{along_x, distance_to_segment, hit_within};
use crate::model::{ElementHit, HitTestArguments, PlotContext, TrackerHitResult};
use crate::rendering::{draw_markers, MarkerSizes, RenderContext};
use crate::series::{AxisRangeSink, DefaultValueCycle, LineSeries, Series, SeriesCommon};
use crate::{DataPoint, EdgeRenderingMode, MarkerType, PlotterError, PlotterRect, ScreenPoint};

/// A stem (a line from `base` to the point) at every point, with the line's markers at the
/// points (C# `StemSeries`, a `LineSeries` there). It holds a [`LineSeries`] (`line`) and
/// dereferences to it.
///
/// ```
/// use codebrix_plotter::series::StemSeries;
/// use codebrix_plotter::{DataPoint, MarkerType, PlotterColors};
/// let mut s = StemSeries::from_points((0..=30).map(|i| DataPoint::new(i as f64, (-(i as f64) / 10.0).exp() * (i as f64 / 2.0).cos())));
/// s.marker_type = MarkerType::Circle;
/// s.color = PlotterColors::TEAL;
/// # let _ = s;
/// ```
///
/// DRAWING (observed): one two-point `draw_line` per valid point (from the base to the point,
/// with the edge mode's sharp default, the line's colour, thickness and dashes), then the
/// markers of all those points in one call. The base does not widen the y axis; point labels,
/// broken-line segments and the line-legend title are not drawn. The tracker is the data point
/// of the stem (base to point) nearest the cursor; with `interpolate` there is none (observed).
#[derive(Clone, Debug, Default)]
pub struct StemSeries {
    /// The line (all the `LineSeries` members; the series dereferences to it).
    pub line: LineSeries,
    /// The value the stems start from (C# `Base`, 0).
    pub base: f64,
    /// What the series computed (its drawing buffer).
    pub computed: StemSeriesComputed,
}

/// The buffer a stem series keeps between frames.
#[derive(Clone, Debug, Default)]
pub struct StemSeriesComputed {
    points: Vec<ScreenPoint>,
}

impl StemSeries {
    /// A stem series through points, from base 0.
    pub fn from_points(points: impl IntoIterator<Item = DataPoint>) -> StemSeries {
        StemSeries { line: LineSeries::from_points(points), ..Default::default() }
    }
}

impl Deref for StemSeries {
    type Target = LineSeries;
    fn deref(&self) -> &LineSeries {
        &self.line
    }
}

impl DerefMut for StemSeries {
    fn deref_mut(&mut self) -> &mut LineSeries {
        &mut self.line
    }
}

impl Series for StemSeries {
    fn common(&self) -> &SeriesCommon {
        &self.line.series
    }
    fn common_mut(&mut self) -> &mut SeriesCommon {
        &mut self.line.series
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }

    /// The animation hook (`crate::animation`): the line's points.
    fn animated_values(&self) -> Option<crate::animation::AnimatedValues> {
        self.line.animated_values()
    }

    fn animated_values_into(&self, out: &mut crate::animation::AnimatedValues) -> bool {
        self.line.animated_values_into(out)
    }

    fn set_animated_values(&mut self, values: &crate::animation::AnimatedValues) {
        self.line.set_animated_values(values);
    }

    /// The entrance: every point rises from `base`.
    fn entrance_values(&self, values: &crate::animation::AnimatedValues) -> Option<crate::animation::AnimatedValues> {
        Some(crate::animation::series_hooks::rise_from(values, 1, self.base))
    }

    fn update_max_min(&mut self) {
        self.line.update_max_min();
    }

    fn update_axis_max_min(&self, sink: &mut AxisRangeSink<'_>) {
        self.line.update_axis_max_min(sink);
    }

    fn set_default_values(&mut self, cycle: &mut DefaultValueCycle<'_>) {
        self.line.set_default_values(cycle);
    }

    fn render(&mut self, rc: &mut dyn RenderContext, ctx: &PlotContext<'_>) -> Result<(), PlotterError> {
        let (Some(x), Some(y)) = (ctx.axis(self.line.series.x_axis_index()), ctx.axis(self.line.series.y_axis_index())) else {
            return Err(PlotterError::new("a stem series was rendered without its axes; call model.update(true) after changing the model"));
        };
        let mut markers = std::mem::take(&mut self.line.computed.markers);
        let window_start = self.line.computed.window_start;
        let l = &self.line;
        let (lo, hi) = (x.common().clip_minimum(), x.common().clip_maximum());
        // The window is searched among the points with a defined x only (as the line series).
        let r = l.computed.defined.range(l.points.len());
        let (start, end) = visible_window(&l.points[r.clone()], |p| p.x, l.computed.x_monotonic, lo.min(hi), lo.max(hi), window_start.saturating_sub(r.start));
        let (start, end) = (start + r.start, end + r.start);
        let mode = l.series.element.edge_rendering_mode.get_actual(EdgeRenderingMode::PreferSharpness);
        let (color, thickness, dashes, join) = (l.actual_color(), l.stroke_thickness, l.actual_dash_array(), l.line_join);
        let line_visible = l.line_is_visible();
        let buffer = &mut self.computed.points;
        buffer.clear();
        for p in &l.points[start..end] {
            if x.is_valid_value(p.x) && y.is_valid_value(p.y) {
                let s = x.transform_xy(p.x, p.y, y);
                if line_visible {
                    rc.draw_line(&[x.transform_xy(p.x, self.base, y), s], color, thickness, mode, dashes, join);
                }
                buffer.push(s);
            }
        }
        let outline_missing = l.marker_type == MarkerType::Custom && l.marker_outline.is_empty();
        if l.marker_type != MarkerType::None && !outline_missing {
            draw_markers(rc, buffer, MarkerSizes::Uniform(l.marker_size), &l.marker_style(), &mut markers);
        }
        self.line.computed.markers = markers;
        self.line.computed.window_start = start;
        if outline_missing {
            Err(custom_outline_error())
        } else {
            Ok(())
        }
    }

    fn render_legend(&self, rc: &mut dyn RenderContext, legend_box: PlotterRect, _ctx: &PlotContext<'_>) {
        self.line.render_line_legend(rc, legend_box);
    }

    /// The data point of the stem nearest the cursor; nothing with `interpolate` (observed). A
    /// stem without a length on the screen (a NaN base, or a base its axis cannot show) counts
    /// by the distance to its point. Points sorted by x on XY axes are searched near the
    /// pointer only (`tracking::nearest_by_x`: the same answer as the full search).
    fn get_nearest_point(&self, ctx: &PlotContext<'_>, point: ScreenPoint, interpolate: bool) -> Option<TrackerHitResult> {
        if interpolate {
            return None;
        }
        let c = &self.line.series;
        let (xi, yi) = (c.x_axis_index(), c.y_axis_index());
        let (x, y) = (ctx.axis(xi)?, ctx.axis(yi)?);
        let pts = &self.line.points;
        let r = self.line.computed.defined.range(pts.len());
        let part = &pts[r.clone()];
        let distance = |i: usize| {
            let p = part[i];
            if !(x.is_valid_value(p.x) && y.is_valid_value(p.y)) {
                return None;
            }
            let s = x.transform_xy(p.x, p.y, y);
            let d = distance_to_segment(point, x.transform_xy(p.x, self.base, y), s);
            Some(if d.is_finite() { d } else { s.distance_to(point) })
        };
        let (i, _) = if can_search_by_x(self.line.computed.x_monotonic, x, y) {
            let pa = along_x(x, point);
            let target = x.inverse_transform_xy(point.x, point.y, y).x;
            nearest_by_x(part.len(), |i| part[i].x, target, |i| (x.transform(part[i].x) - pa).abs(), distance)?
        } else {
            nearest_by_x(part.len(), |i| part[i].x, f64::NAN, |_| 0.0, distance)?
        };
        let i = i + r.start;
        let p = pts[i];
        Some(hit_result(ctx, xi, yi, p, x.transform_xy(p.x, p.y, y), i as f64, Some(i), tracker_text(c, x, y, p, &[])))
    }

    fn hit_test(&self, ctx: &PlotContext<'_>, args: &HitTestArguments) -> Option<ElementHit> {
        hit_within(self.get_nearest_point(ctx, args.point, false), args)
    }
}
