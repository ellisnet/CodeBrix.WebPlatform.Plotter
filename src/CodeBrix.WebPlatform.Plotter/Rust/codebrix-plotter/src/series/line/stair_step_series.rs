//! `StairStepSeries`: a line that holds each value until the next point's x (C#
//! `StairStepSeries`), observed in the .NET library
//! (`out_stair.txt`, `out_extra.txt`, `out_stairprobe.txt`).

use std::any::Any;
use std::ops::{Deref, DerefMut};

use super::super::line_series_render::{custom_outline_error, draw_point_label};
use super::super::tracking::{axis_title_or, find_window_start_index, format_item, hit_result, visible_window};
use super::support::{along_x, along_y, hit_within, oriented};
use crate::model::{ElementHit, HitTestArguments, PlotContext, TrackerHitResult};
use crate::rendering::{draw_markers, MarkerSizes, RenderContext};
use crate::series::{AxisRangeSink, DefaultValueCycle, LineSeries, Series, SeriesCommon};
use crate::utilities::FormatArgument;
use crate::{DataPoint, EdgeRenderingMode, LineStyle, MarkerType, PlotterError, PlotterRect, ScreenPoint};

/// How far (in screen units) the stair tracker looks for a step (observed: 16, whatever the
/// series' thicknesses and marker size).
const STAIR_TRACKER_DISTANCE: f64 = 16.0;

/// A line of steps: from each point a horizontal segment to the next point's x, then a vertical
/// segment to the next point (C# `StairStepSeries`, a `LineSeries` there). It holds a
/// [`LineSeries`] (`line`) and dereferences to it.
///
/// ```
/// use codebrix_plotter::series::StairStepSeries;
/// use codebrix_plotter::{DataPoint, LineStyle, MarkerType};
/// let mut s = StairStepSeries::from_points([(0.0, 1.0), (1.0, 3.0), (2.0, 2.0), (3.0, 5.0)].map(|(x, y)| DataPoint::new(x, y)));
/// s.marker_type = MarkerType::Circle;
/// s.vertical_stroke_thickness = 1.0;
/// s.vertical_line_style = LineStyle::Dot;
/// # let _ = s;
/// ```
///
/// DRAWING (observed): per run of valid points, ONE `draw_line_segments` of the horizontal
/// segments (each point to the next point's x; the last point's segment, or one whose next x is
/// undefined, has no length), then ONE of the vertical segments (into every point but the
/// run's first), both with the edge mode's sharp default; then the run's markers. When the x
/// values never decrease, the drawing starts one point before the visible x-window and stops
/// at the first point right of it (whose x still ends the last horizontal segment). Then the
/// point labels. The smoothing, the decimator, the minimum segment length, the broken-line
/// segments and the line-legend title of the line are not used (observed).
///
/// The tracker (observed): the step under the cursor (of the last point at or left of the
/// cursor's x) when its horizontal segment passes within 16 units; the result is the point of
/// the segment nearest the cursor (the data x under it, the step's y) - or, when neither
/// `interpolate` nor `can_tracker_interpolate_points` is set, the step's data point if that too
/// lies within 16 units. `{X}` / `{Y}` in the tracker format name the step's data point, `{2}` /
/// `{4}` the tracked values.
///
/// DIFFERENCES FROM .NET (deliberate): a `vertical_line_style` of `None` draws no vertical
/// segments, and a line style of `None` no segments at all (.NET draws them solid).
#[derive(Clone, Debug)]
pub struct StairStepSeries {
    /// The line (all the `LineSeries` members; the series dereferences to it).
    pub line: LineSeries,
    /// The thickness of the vertical segments; NaN for the line's `stroke_thickness` (C#
    /// `VerticalStrokeThickness`, NaN).
    pub vertical_stroke_thickness: f64,
    /// The dash style of the vertical segments; Automatic draws them solid (C#
    /// `VerticalLineStyle`, Automatic).
    pub vertical_line_style: LineStyle,
    /// What the series computed (its drawing buffers).
    pub computed: StairStepSeriesComputed,
}

/// The buffers a stair-step series keeps between frames.
#[derive(Clone, Debug, Default)]
pub struct StairStepSeriesComputed {
    horizontal: Vec<ScreenPoint>,
    vertical: Vec<ScreenPoint>,
    run: Vec<ScreenPoint>,
}

impl Default for StairStepSeries {
    fn default() -> StairStepSeries {
        StairStepSeries { line: LineSeries::default(), vertical_stroke_thickness: f64::NAN, vertical_line_style: LineStyle::Automatic, computed: StairStepSeriesComputed::default() }
    }
}

impl StairStepSeries {
    /// A stair-step series through points, everything else default.
    pub fn from_points(points: impl IntoIterator<Item = DataPoint>) -> StairStepSeries {
        StairStepSeries { line: LineSeries::from_points(points), ..Default::default() }
    }

    /// The thickness the vertical segments are drawn with.
    pub fn actual_vertical_stroke_thickness(&self) -> f64 {
        if self.vertical_stroke_thickness.is_nan() {
            self.line.stroke_thickness
        } else {
            self.vertical_stroke_thickness
        }
    }

    fn nearest(&self, ctx: &PlotContext<'_>, point: ScreenPoint, interpolate: bool) -> Option<TrackerHitResult> {
        let c = &self.line.series;
        let (xi, yi) = (c.x_axis_index(), c.y_axis_index());
        let (x, y) = (ctx.axis(xi)?, ctx.axis(yi)?);
        let pts = &self.line.points;
        let valid = |p: &DataPoint| x.is_valid_value(p.x) && y.is_valid_value(p.y);
        // The step under the cursor: the last point at or left of the cursor's x (the first
        // point when there is none), observed.
        let mx = x.inverse_transform(along_x(x, point));
        // Sorted x: found by binary search among the points with a defined x (the same answer
        // as the scan of every point, without the full pass per pointer move).
        let last = if self.line.computed.x_monotonic && !mx.is_nan() {
            let r = self.line.computed.defined.range(pts.len());
            let part = &pts[r.clone()];
            let k = find_window_start_index(part, |p| p.x, mx, self.line.computed.window_start.saturating_sub(r.start));
            // part[..k] holds every point whose x is at most mx, part[k..] the points beyond.
            let k = if part.get(k).is_some_and(|p| p.x <= mx) { k + 1 } else { 0 };
            part[..k].iter().rposition(valid).or_else(|| part[k..].iter().position(valid).map(|i| i + k)).map(|i| i + r.start)
        } else {
            pts.iter().rposition(|p| valid(p) && p.x <= mx).or_else(|| pts.iter().position(valid))
        }?;
        let on_step = |i: usize| {
            let s = x.transform_xy(pts[i].x, pts[i].y, y);
            let (a, b) = (along_x(x, s), next_along_x(x, pts, i, along_x(x, s)));
            let q = oriented(x, along_x(x, point).max(a.min(b)).min(a.max(b)), along_y(x, s));
            (i, s, q, q.distance_to(point))
        };
        let mut found = on_step(last);
        // A cursor exactly on a point's x is also on the end of the step before (.NET finds
        // that one too, through the rounding of its inverse transform).
        if (mx - pts[last].x).abs() <= 1e-9 * pts[last].x.abs().max(1.0) {
            if let Some(j) = pts[..last].iter().rposition(valid) {
                let other = on_step(j);
                if other.3 < found.3 {
                    found = other;
                }
            }
        }
        let (i, s, q, d) = found;
        if d.is_nan() || d >= STAIR_TRACKER_DISTANCE {
            return None;
        }
        let item = pts[i];
        // Without interpolation the step's own point, when it lies within the distance too.
        let snap = !(interpolate || self.line.can_tracker_interpolate_points) && s.distance_to(point) < STAIR_TRACKER_DISTANCE;
        let (dp, pos) = if snap { (item, s) } else { (x.inverse_transform_xy(q.x, q.y, y), q) };
        let xv = x.get_value(dp.x);
        let yv = y.get_value(dp.y);
        let args: [&dyn FormatArgument; 5] = [&c.title, &axis_title_or(x, "X"), &*xv, &axis_title_or(y, "Y"), &*yv];
        let text = format_item(&c.tracker_format_string, &args, &[("X", &item.x), ("Y", &item.y)]).unwrap_or_else(|e| e.message().to_string());
        Some(hit_result(ctx, xi, yi, dp, pos, i as f64, Some(i), text))
    }
}

/// Where the horizontal segment of point `i` ends along the x direction: the next point's x
/// when it has one, else the point's own.
fn next_along_x(x: &dyn crate::axes::Axis, points: &[DataPoint], i: usize, own: f64) -> f64 {
    match points.get(i + 1) {
        Some(n) if x.is_valid_value(n.x) => {
            let v = x.transform(n.x);
            if v.is_finite() {
                v
            } else {
                own
            }
        }
        _ => own,
    }
}

impl Deref for StairStepSeries {
    type Target = LineSeries;
    fn deref(&self) -> &LineSeries {
        &self.line
    }
}

impl DerefMut for StairStepSeries {
    fn deref_mut(&mut self) -> &mut LineSeries {
        &mut self.line
    }
}

impl Series for StairStepSeries {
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

    /// The animation hook (`crate::animation`): the line's.
    fn animated_values(&self) -> Option<crate::animation::AnimatedValues> {
        self.line.animated_values()
    }

    fn animated_values_into(&self, out: &mut crate::animation::AnimatedValues) -> bool {
        self.line.animated_values_into(out)
    }

    fn set_animated_values(&mut self, values: &crate::animation::AnimatedValues) {
        self.line.set_animated_values(values);
    }

    fn entrance_values(&self, values: &crate::animation::AnimatedValues) -> Option<crate::animation::AnimatedValues> {
        self.line.entrance_values(values)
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
            return Err(PlotterError::new("a stair-step series was rendered without its axes; call model.update(true) after changing the model"));
        };
        let mut markers = std::mem::take(&mut self.line.computed.markers);
        let window_start = self.line.computed.window_start;
        let l = &self.line;
        let outline_missing = l.marker_type == MarkerType::Custom && l.marker_outline.is_empty();
        let pts = &l.points;
        let (lo, hi) = (x.common().clip_minimum(), x.common().clip_maximum());
        let monotonic = l.computed.x_monotonic;
        // The window is searched among the points with a defined x only (as the line series).
        let r = l.computed.defined.range(pts.len());
        let (start, end) = visible_window(&pts[r.clone()], |p| p.x, monotonic, lo.min(hi), lo.max(hi), window_start.saturating_sub(r.start));
        let (start, end) = (start + r.start, end + r.start);
        // The last point drawn is the last at or left of the axis' end (its actual maximum: the
        // clip maximum is the inverse of a screen position and can fall a hair short of it).
        let x_max = x.common().actual_minimum().max(x.common().actual_maximum());
        let mode = l.series.element.edge_rendering_mode.get_actual(EdgeRenderingMode::PreferSharpness);
        let (color, thickness, dashes, join) = (l.actual_color(), l.stroke_thickness, l.actual_dash_array(), l.line_join);
        let (v_thickness, v_dashes) = (self.actual_vertical_stroke_thickness(), self.vertical_line_style.dash_array());
        let line_visible = l.line_is_visible();
        let verticals = line_visible && self.vertical_line_style != LineStyle::None;
        let style = l.marker_style();
        let draw_marks = l.marker_type != MarkerType::None && !outline_missing;
        let marker_size = l.marker_size;
        let k = &mut self.computed;
        let mut flush = |k: &mut StairStepSeriesComputed, rc: &mut dyn RenderContext| {
            if k.run.is_empty() {
                return;
            }
            if line_visible {
                rc.draw_line_segments(&k.horizontal, color, thickness, mode, dashes, join);
            }
            if verticals {
                rc.draw_line_segments(&k.vertical, color, v_thickness, mode, v_dashes, join);
            }
            if draw_marks {
                draw_markers(rc, &k.run, MarkerSizes::Uniform(marker_size), &style, &mut markers);
            }
            k.horizontal.clear();
            k.vertical.clear();
            k.run.clear();
        };
        k.horizontal.clear();
        k.vertical.clear();
        k.run.clear();
        for i in start..end {
            let p = pts[i];
            if monotonic && p.x > x_max && i > start {
                break;
            }
            if x.is_valid_value(p.x) && y.is_valid_value(p.y) {
                let s = x.transform_xy(p.x, p.y, y);
                if let Some(&previous) = k.run.last() {
                    k.vertical.push(oriented(x, along_x(x, s), along_y(x, previous)));
                    k.vertical.push(s);
                }
                let next = next_along_x(x, pts, i, along_x(x, s));
                k.horizontal.push(s);
                k.horizontal.push(oriented(x, next, along_y(x, s)));
                k.run.push(s);
            } else {
                flush(k, rc);
            }
        }
        flush(k, rc);
        let mut result = if outline_missing { Err(custom_outline_error()) } else { Ok(()) };
        if !l.label_format_string.is_empty() {
            for p in &pts[start..end] {
                if !(x.is_valid_value(p.x) && y.is_valid_value(p.y)) {
                    continue;
                }
                match format_item(&l.label_format_string, &[&p.x, &p.y], &[("X", &p.x), ("Y", &p.y)]) {
                    Ok(text) => draw_point_label(rc, ctx, &l.series, x.transform_xy(p.x, p.y, y), &text, l.label_margin),
                    Err(e) => {
                        result = Err(e);
                        break;
                    }
                }
            }
        }
        self.line.computed.markers = markers;
        self.line.computed.window_start = start;
        result
    }

    fn render_legend(&self, rc: &mut dyn RenderContext, legend_box: PlotterRect, _ctx: &PlotContext<'_>) {
        self.line.render_line_legend(rc, legend_box);
    }

    fn get_nearest_point(&self, ctx: &PlotContext<'_>, point: ScreenPoint, interpolate: bool) -> Option<TrackerHitResult> {
        self.nearest(ctx, point, interpolate)
    }

    fn hit_test(&self, ctx: &PlotContext<'_>, args: &HitTestArguments) -> Option<ElementHit> {
        hit_within(self.nearest(ctx, args.point, true), args)
    }
}
