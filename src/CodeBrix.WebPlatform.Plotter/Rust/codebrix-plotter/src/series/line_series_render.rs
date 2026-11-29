//! `LineSeries` as a [`Series`]: update, drawing, the legend symbol and the tracker (observed in
//! the .NET library: `out_markers.txt`, `out_broken.txt`,
//! `out_labels.txt`, `out_legendpos.txt`, `out_cull.txt`, `out_legendsym.txt`,
//! `out_tracker.txt`).

use std::any::Any;

use super::line_drawing::{process_run, LineLook};
use super::point_projector::PointProjector;
use super::tracking::{axis_title_or, can_search_by_x, defined_extent, format_item, hit_result, nearest_index, point_extent_and_monotonic, nearest_on_line, nearest_on_line_by_x, nearest_point_by_x, visible_window};
use super::{AxisRangeSink, DefaultValueCycle, LineLegendPosition, LineSeries, Series, SeriesCommon};
use crate::axes::Axis;
use crate::model::{ElementHit, HitTestArguments, PlotContext, TrackerHitResult};
use crate::rendering::{draw_marker, draw_markers, MarkerSizes, MarkerStyle, RenderContext};
use crate::utilities::FormatArgument;
use crate::{DataPoint, HorizontalAlignment, LineJoin, LineStyle, MarkerType, PlotterError, PlotterRect, ScreenPoint, VerticalAlignment};

/// Draws the processed line of one run (the hook of [`LineSeries::render_with`]).
pub(crate) type RunDrawer<'d> = dyn FnMut(&mut dyn RenderContext, &LineLook<'_>, &[ScreenPoint]) + 'd;

/// The gap between a line's end point and its line-legend title (observed).
const LINE_LEGEND_GAP: f64 = 4.0;

/// The error of a Custom marker without an outline (C# throws the same).
pub(crate) fn custom_outline_error() -> PlotterError {
    PlotterError::new("the marker type is Custom but marker_outline is empty: set marker_outline (points in units of the marker size), or choose another marker type")
}

/// Draws a point label (C#: the series' label text centred above the point, `margin` above it).
pub(crate) fn draw_point_label(rc: &mut dyn RenderContext, ctx: &PlotContext<'_>, series: &SeriesCommon, p: ScreenPoint, text: &str, margin: f64) {
    let d = &ctx.defaults;
    let e = &series.element;
    rc.draw_text(ScreenPoint::new(p.x, p.y - margin), text, e.actual_text_color(d), e.actual_font(d), e.actual_font_size(d), e.font_weight, 0.0, HorizontalAlignment::Center, VerticalAlignment::Bottom, None);
}

/// The tracker text of an XY point series (C# `XYAxisSeries.DefaultTrackerFormatString` with the
/// arguments title, x axis title or "X", x value, y axis title or "Y", y value; named `{X}`, `{Y}`
/// and the series' own item members).
pub(crate) fn tracker_text(series: &SeriesCommon, x: &dyn Axis, y: &dyn Axis, p: DataPoint, named: &[(&str, &dyn FormatArgument)]) -> String {
    let xv = x.get_value(p.x);
    let yv = y.get_value(p.y);
    let args: [&dyn FormatArgument; 5] = [&series.title, &axis_title_or(x, "X"), &*xv, &axis_title_or(y, "Y"), &*yv];
    let mut all: Vec<(&str, &dyn FormatArgument)> = vec![("X", &p.x), ("Y", &p.y)];
    all.extend_from_slice(named);
    format_item(&series.tracker_format_string, &args, &all).unwrap_or_else(|e| e.message().to_string())
}

impl LineSeries {
    /// The marker look of the series.
    pub(crate) fn marker_style(&self) -> MarkerStyle<'_> {
        MarkerStyle {
            marker_type: self.marker_type,
            outline: &self.marker_outline,
            fill: self.computed.actual_marker_fill,
            stroke: self.actual_marker_stroke(),
            stroke_thickness: self.marker_stroke_thickness,
            edge_rendering_mode: self.series.element.edge_rendering_mode,
        }
    }

    /// The nearest point (or point on the line) to a screen point; `None` without data.
    pub(crate) fn nearest(&self, ctx: &PlotContext<'_>, point: ScreenPoint, interpolate: bool) -> Option<TrackerHitResult> {
        let c = &self.series;
        let (xi, yi) = (c.x_axis_index(), c.y_axis_index());
        let (x, y) = (ctx.axis(xi)?, ctx.axis(yi)?);
        let valid = |p: &DataPoint| x.is_valid_value(p.x) && y.is_valid_value(p.y);
        // Sorted x on XY axes: search near the pointer only (same answer, no full pass).
        let sorted = can_search_by_x(self.computed.x_monotonic, x, y);
        let r = self.computed.defined.range(self.points.len());
        let part = &self.points[r.clone()];
        if interpolate {
            if !self.can_tracker_interpolate_points {
                return None;
            }
            let found = if sorted { nearest_on_line_by_x(part.len(), |i| part[i], x, y, point).map(|(i, t, q, d)| (i + r.start, t, q, d)) } else { nearest_on_line(&self.points, x, y, point) };
            if let Some((i, t, q, _)) = found {
                // The data point under the screen point (as .NET: the inverse transform, observed to the last digit).
                let dp = x.inverse_transform_xy(q.x, q.y, y);
                let index = i as f64 + t;
                let text = tracker_text(c, x, y, dp, &[]);
                return Some(hit_result(ctx, xi, yi, dp, q, index, Some(index.round() as usize), text));
            }
        }
        let (i, _) = if sorted {
            nearest_point_by_x(part.len(), |i| part[i], x, y, point).map(|(i, d)| (i + r.start, d))?
        } else {
            nearest_index(self.points.iter().enumerate().filter(|(_, p)| valid(p)).map(|(i, p)| (i, x.transform_xy(p.x, p.y, y))), point)?
        };
        let dp = self.points[i];
        let text = tracker_text(c, x, y, dp, &[]);
        Some(hit_result(ctx, xi, yi, dp, x.transform_xy(dp.x, dp.y, y), i as f64, Some(i), text))
    }

    /// The drawing of [`Series::render`], with the line of each processed run drawn by
    /// `draw_run` (the line family's hook: a two-colour line draws the run twice, each clipped
    /// to its band). Everything else - culling, broken-line segments, markers, labels, the
    /// line-legend title - is the line series' own.
    pub(crate) fn render_with(&mut self, rc: &mut dyn RenderContext, ctx: &PlotContext<'_>, draw_run: &mut RunDrawer<'_>) -> Result<(), PlotterError> {
        let (Some(x), Some(y)) = (ctx.axis(self.series.computed.x_axis), ctx.axis(self.series.computed.y_axis)) else {
            return Err(PlotterError::new("a line series was rendered without its axes; call model.update(true) after changing the model"));
        };
        // A Custom marker without an outline: the line is drawn, the markers are not, and the
        // render reports it (.NET draws the first run's line, then throws).
        let outline_missing = self.marker_type == MarkerType::Custom && self.marker_outline.is_empty();
        if self.points.is_empty() {
            return if outline_missing { Err(custom_outline_error()) } else { Ok(()) };
        }
        let (lo, hi) = (x.common().clip_minimum(), x.common().clip_maximum());
        // The window is searched among the points with a defined x only (an undefined tail of a
        // preallocated buffer costs nothing per frame).
        let (start, end) = if self.computed.x_monotonic {
            let r = self.computed.defined.range(self.points.len());
            let (s, e) = visible_window(&self.points[r.clone()], |p| p.x, true, lo.min(hi), lo.max(hi), self.computed.window_start.saturating_sub(r.start));
            (s + r.start, e + r.start)
        } else {
            (0, self.points.len())
        };
        self.computed.window_start = start;

        let line_visible = self.line_is_visible();
        let look = LineLook {
            color: self.computed.actual_color,
            thickness: self.stroke_thickness,
            dashes: match &self.dashes {
                Some(d) => Some(d.as_slice()),
                None => self.computed.actual_line_style.dash_array(),
            },
            join: self.line_join,
            mode: self.series.element.edge_rendering_mode,
            minimum_segment_length: self.minimum_segment_length,
            interpolation: self.interpolation_algorithm.as_deref(),
            decimator: self.decimator.as_ref(),
        };
        let broken = crate::foundation::is_positive(self.broken_line_thickness) && self.broken_line_style != LineStyle::None;
        let style = MarkerStyle {
            marker_type: self.marker_type,
            outline: &self.marker_outline,
            fill: self.computed.actual_marker_fill,
            stroke: crate::rendering::marker_stroke_for(self.marker_type, self.marker_stroke, self.computed.actual_color),
            stroke_thickness: self.marker_stroke_thickness,
            edge_rendering_mode: self.series.element.edge_rendering_mode,
        };
        let marker_size = self.marker_size;
        let draw_markers_now = self.marker_type != MarkerType::None && !outline_missing;
        let mode = self.series.element.edge_rendering_mode;
        let (broken_color, broken_thickness, broken_dashes, join) = (self.broken_line_color, self.broken_line_thickness, self.broken_line_style.dash_array(), self.line_join);

        let computed = &mut self.computed;
        // Smoothing samples only what can be seen (rendering::clipping).
        computed.line.set_visible(ctx.clipping_rect(self.series.computed.x_axis, self.series.computed.y_axis).unwrap_or(ctx.plot_bounds), ctx.plot_bounds, self.stroke_thickness);
        let run = &mut computed.run;
        run.clear();
        let mut previous_end: Option<ScreenPoint> = None;
        let mut flush = |run: &mut Vec<ScreenPoint>, rc: &mut dyn RenderContext, previous_end: &mut Option<ScreenPoint>| {
            if run.is_empty() {
                return;
            }
            if broken {
                if let Some(p) = *previous_end {
                    rc.draw_line_segments(&[p, run[0]], broken_color, broken_thickness, mode, broken_dashes, join);
                }
            }
            if line_visible {
                process_run(run, &look, &mut computed.line);
                if !computed.line.reduced.is_empty() {
                    draw_run(rc, &look, &computed.line.reduced);
                }
            }
            if draw_markers_now {
                draw_markers(rc, run, MarkerSizes::Uniform(marker_size), &style, &mut computed.markers);
            }
            *previous_end = run.last().copied();
            run.clear();
        };
        // Plain arithmetic on two linear axes, the axes' own members otherwise (the same points).
        let projector = PointProjector::new(x, y);
        projector.for_each(&self.points[start..end], |s| match s {
            Some(s) => run.push(s),
            None => flush(run, rc, &mut previous_end),
        });
        flush(run, rc, &mut previous_end);

        let mut result = if outline_missing { Err(custom_outline_error()) } else { Ok(()) };
        if !self.label_format_string.is_empty() {
            for p in &self.points[start..end] {
                if !(x.is_valid_value(p.x) && y.is_valid_value(p.y)) {
                    continue;
                }
                match format_item(&self.label_format_string, &[&p.x, &p.y], &[("X", &p.x), ("Y", &p.y)]) {
                    Ok(text) => draw_point_label(rc, ctx, &self.series, x.transform_xy(p.x, p.y, y), &text, self.label_margin),
                    Err(e) => {
                        result = Err(e);
                        break;
                    }
                }
            }
        }
        if self.line_legend_position != LineLegendPosition::None && !self.series.title.is_empty() {
            let valid = |p: &&DataPoint| x.is_valid_value(p.x) && y.is_valid_value(p.y);
            let (point, dx, ha) = match self.line_legend_position {
                LineLegendPosition::Start => (self.points.iter().find(valid), -LINE_LEGEND_GAP, HorizontalAlignment::Right),
                _ => (self.points.iter().rev().find(valid), LINE_LEGEND_GAP, HorizontalAlignment::Left),
            };
            if let Some(p) = point {
                let s = x.transform_xy(p.x, p.y, y);
                let d = &ctx.defaults;
                let e = &self.series.element;
                rc.draw_text(ScreenPoint::new(s.x + dx, s.y), &self.series.title, e.actual_text_color(d), e.actual_font(d), e.actual_font_size(d), e.font_weight, 0.0, ha, VerticalAlignment::Middle, None);
            }
        }
        result
    }

    /// The legend symbol of a line with its marker (also the line family's).
    pub(crate) fn render_line_legend(&self, rc: &mut dyn RenderContext, legend_box: PlotterRect) {
        let cy = legend_box.center().y;
        if self.line_is_visible() {
            let pts = [ScreenPoint::new(legend_box.left, cy), ScreenPoint::new(legend_box.right(), cy)];
            rc.draw_line(&pts, self.computed.actual_color, self.stroke_thickness, self.series.element.edge_rendering_mode, self.actual_dash_array(), LineJoin::Miter);
        }
        if self.marker_type != MarkerType::None {
            let mut buffers = crate::rendering::MarkerBuffers::default();
            draw_marker(rc, legend_box.center(), self.marker_size, &self.marker_style(), &mut buffers);
        }
    }
}

impl Series for LineSeries {
    fn common(&self) -> &SeriesCommon {
        &self.series
    }
    fn common_mut(&mut self) -> &mut SeriesCommon {
        &mut self.series
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }

    /// The animation hook (`crate::animation`): the points, as a path (a data transition eases them; the entrance draws the line on).
    fn animated_values(&self) -> Option<crate::animation::AnimatedValues> {
        Some(crate::animation::series_hooks::line_values(&self.points))
    }

    fn animated_values_into(&self, out: &mut crate::animation::AnimatedValues) -> bool {
        crate::animation::series_hooks::line_values_into(&self.points, out);
        true
    }

    fn set_animated_values(&mut self, values: &crate::animation::AnimatedValues) {
        crate::animation::series_hooks::set_line_values(values, &mut self.points);
    }

    fn update_max_min(&mut self) {
        let LineSeries { series, points, computed, .. } = self;
        // ONE pass for the data extent and the sortedness (the same values as
        // `set_data_extent_from_points` and `is_x_monotonic`; a live plot updates every frame).
        let extent = point_extent_and_monotonic(points);
        series.set_data_extent(extent.min_x, extent.max_x, extent.min_y, extent.max_y);
        computed.x_monotonic = extent.x_monotonic;
        computed.defined = defined_extent(points, |p| p.x);
        computed.extent_len = Some(points.len());
    }

    /// The points both axes accept (C#: a point a filter or a logarithmic axis rejects is not
    /// data and widens neither axis).
    fn update_axis_max_min(&self, sink: &mut AxisRangeSink<'_>) {
        let (xi, yi) = (self.series.computed.x_axis, self.series.computed.y_axis);
        // A live plot updates every frame: on linear axes without a filter function whose filter
        // ranges hold the whole data extent found by `update_max_min` (just before, for these
        // points), the points both axes accept ARE the points with a finite x and y, so their
        // range is that extent - no second pass over the points (the same values as the pass).
        if self.computed.extent_len == Some(self.points.len()) {
            let c = &self.series;
            let plain = match (xi.and_then(|i| sink.axes().get(i)), yi.and_then(|i| sink.axes().get(i))) {
                (Some(x), Some(y)) => PointProjector::new(x, y).plain_filter_ranges(),
                _ => None,
            };
            if let Some(((x0, x1), (y0, y1))) = plain {
                let inside = c.min_x().is_nan() || (c.min_x() > x0 && c.max_x() < x1 && c.min_y() > y0 && c.max_y() < y1);
                if inside {
                    sink.include_range(xi, c.min_x(), c.max_x());
                    sink.include_range(yi, c.min_y(), c.max_y());
                    return;
                }
            }
        }
        sink.include_points(xi, yi, self.points.iter());
    }

    fn set_default_values(&mut self, cycle: &mut DefaultValueCycle<'_>) {
        self.computed.actual_color = if self.color.is_automatic() { cycle.next_color() } else { self.color };
        self.computed.actual_line_style = if self.line_style == LineStyle::Automatic { cycle.current_line_style() } else { self.line_style };
        self.computed.actual_marker_fill = self.marker_fill.get_actual_color(self.computed.actual_color);
    }

    fn render(&mut self, rc: &mut dyn RenderContext, ctx: &PlotContext<'_>) -> Result<(), PlotterError> {
        self.render_with(rc, ctx, &mut |rc, look, points| rc.draw_line(points, look.color, look.thickness, look.mode, look.dashes, look.join))
    }

    fn render_legend(&self, rc: &mut dyn RenderContext, legend_box: PlotterRect, _ctx: &PlotContext<'_>) {
        self.render_line_legend(rc, legend_box);
    }

    fn get_nearest_point(&self, ctx: &PlotContext<'_>, point: ScreenPoint, interpolate: bool) -> Option<TrackerHitResult> {
        self.nearest(ctx, point, interpolate)
    }

    fn hit_test(&self, ctx: &PlotContext<'_>, args: &HitTestArguments) -> Option<ElementHit> {
        let hit = self.nearest(ctx, args.point, self.can_tracker_interpolate_points)?;
        (hit.position.distance_to(args.point) <= args.tolerance).then_some(ElementHit { nearest_hit_point: hit.position, item: hit.item, index: hit.index })
    }
}
