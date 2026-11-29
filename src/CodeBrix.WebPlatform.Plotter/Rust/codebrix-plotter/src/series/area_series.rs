//! `AreaSeries`: the area between a line and a second line or a constant baseline (C#
//! `AreaSeries`), as observed in the .NET library (`out_area.txt`,
//! `out_legendsym.txt`, `out_tracker.txt`).

use std::any::Any;
use std::fmt;
use std::ops::{Deref, DerefMut};

use super::line_drawing::{draw_processed, process_run, LineBuffers, LineLook};
use super::line_series_render::{custom_outline_error, tracker_text};
use super::tracking::{hit_result, nearest_index, nearest_on_line, nearest_on_line_of};
use super::{AxisRangeSink, DefaultValueCycle, InterpolationAlgorithmRef, Series, SeriesCommon};
use crate::axes::Axis;
use crate::model::{ElementHit, HitTestArguments, PlotContext, TrackerHitResult};
use crate::rendering::{draw_markers, marker_stroke_for, reduce_points, MarkerBuffers, MarkerSizes, MarkerStyle, RenderContext};
use crate::{DataPoint, LineJoin, LineStyle, MarkerType, PlotterColor, PlotterColors, PlotterError, PlotterRect, ScreenPoint};

/// The area between `points` and `points2` - or, when `points2` is empty, between `points` and
/// the constant `constant_y2` (C# `AreaSeries`, a `LineSeries` there).
///
/// ```
/// use codebrix_plotter::series::{AreaSeries, SeriesCommon};
/// use codebrix_plotter::{DataPoint, PlotterColor, PlotterColors};
/// let band = AreaSeries {
///     series: SeriesCommon { title: "band".into(), ..Default::default() },
///     points: (0..=40).map(|i| { let x = 0.25 * i as f64; DataPoint::new(x, x.sin() + 1.5) }).collect(),
///     points2: (0..=40).map(|i| { let x = 0.25 * i as f64; DataPoint::new(x, x.sin() - 0.5) }).collect(),
///     color: PlotterColors::STEEL_BLUE,
///     color2: PlotterColors::DARK_ORANGE,
///     fill: PlotterColor::from_argb(80, 70, 130, 180),
///     ..Default::default()
/// };
/// # let _ = band;
/// ```
///
/// DRAWING (observed): the first line (`color`), the second line (`color2`; with `reverse2`, the
/// default, each run of it from its last point to its first; the constant baseline runs between
/// the first and the last valid point's x), the fill (the second line followed by the first, as
/// one polygon, `fill`), the markers of the first line, then markers at the second line's points
/// in the RAW `marker_fill` / `marker_stroke` (so with the automatic defaults they draw nothing,
/// as .NET). Both lines are smoothed by `interpolation_algorithm`.
///
/// C#'s `AreaSeries` inherits every `LineSeries` member; the .NET area draws no point labels, no
/// line legend, no broken-line segments and no decimation (observed or not drawn by its area),
/// so those members are not offered here.
///
/// DIFFERENCE FROM .NET (deliberate): an area whose lines are broken by undefined points is
/// filled run by run (a constant baseline under each run of the first line; an explicit second
/// line run against run when both have as many runs); .NET leaves a broken area unfilled.
#[derive(Clone)]
pub struct AreaSeries {
    /// The members every series has (the series dereferences to them).
    pub series: SeriesCommon,
    /// The first line's points (C# `Points`).
    pub points: Vec<DataPoint>,
    /// The second line's points; empty for the constant baseline (C# `Points2`).
    pub points2: Vec<DataPoint>,
    /// The baseline's y when `points2` is empty (C# `ConstantY2`, 0).
    pub constant_y2: f64,
    /// True to draw the second line from its last point back to its first, which closes the
    /// fill polygon the natural way (C# `Reverse2`, true).
    pub reverse2: bool,
    /// The first line's colour; Automatic for the next colour of the model's cycle (C# `Color`).
    pub color: PlotterColor,
    /// The second line's colour; Automatic for `color` (C# `Color2`).
    pub color2: PlotterColor,
    /// The fill; Automatic for the line colour at alpha 100 (C# `Fill`).
    pub fill: PlotterColor,
    /// The lines' thickness (C# `StrokeThickness`, 2).
    pub stroke_thickness: f64,
    /// The lines' dash style; Automatic for the cycle's style (C# `LineStyle`).
    pub line_style: LineStyle,
    /// A dash pattern of its own, in multiples of the thickness (C# `Dashes`).
    pub dashes: Option<Vec<f64>>,
    /// How segments meet (C# `LineJoin`, Bevel).
    pub line_join: LineJoin,
    /// The marker shape (C# `MarkerType`, None).
    pub marker_type: MarkerType,
    /// The outline of a Custom marker (C# `MarkerOutline`).
    pub marker_outline: Vec<ScreenPoint>,
    /// The marker size (C# `MarkerSize`, 3).
    pub marker_size: f64,
    /// The marker fill; Automatic for the line colour on the first line (C# `MarkerFill`).
    pub marker_fill: PlotterColor,
    /// The marker outline colour (C# `MarkerStroke`, Automatic; see `LineSeries`).
    pub marker_stroke: PlotterColor,
    /// The marker outline thickness (C# `MarkerStrokeThickness`, 1).
    pub marker_stroke_thickness: f64,
    /// Points closer than this to the last point drawn are skipped (C# `MinimumSegmentLength`,
    /// 2).
    pub minimum_segment_length: f64,
    /// Smooths both lines (C# `InterpolationAlgorithm`, none).
    pub interpolation_algorithm: Option<InterpolationAlgorithmRef>,
    /// True to let the tracker move along the lines (C# `CanTrackerInterpolatePoints`, true).
    pub can_tracker_interpolate_points: bool,
    /// What the series computed (read it through the getters).
    pub computed: AreaSeriesComputed,
}

/// What an area series computes: its actual colours and its drawing buffers.
#[derive(Clone, Debug, Default)]
pub struct AreaSeriesComputed {
    actual_color: PlotterColor,
    actual_color2: PlotterColor,
    actual_fill: PlotterColor,
    actual_marker_fill: PlotterColor,
    actual_line_style: LineStyle,
    screen1: Vec<ScreenPoint>,
    runs1: Vec<(usize, usize)>,
    screen2: Vec<ScreenPoint>,
    runs2: Vec<(usize, usize)>,
    processed1: Vec<ScreenPoint>,
    pruns1: Vec<(usize, usize)>,
    processed2: Vec<ScreenPoint>,
    pruns2: Vec<(usize, usize)>,
    polygon: Vec<ScreenPoint>,
    reduced: Vec<ScreenPoint>,
    line: LineBuffers,
    markers: MarkerBuffers,
}

impl Default for AreaSeries {
    fn default() -> AreaSeries {
        AreaSeries {
            series: SeriesCommon::default(),
            points: Vec::new(),
            points2: Vec::new(),
            constant_y2: 0.0,
            reverse2: true,
            color: PlotterColors::AUTOMATIC,
            color2: PlotterColors::AUTOMATIC,
            fill: PlotterColors::AUTOMATIC,
            stroke_thickness: 2.0,
            line_style: LineStyle::Automatic,
            dashes: None,
            line_join: LineJoin::Bevel,
            marker_type: MarkerType::None,
            marker_outline: Vec::new(),
            marker_size: 3.0,
            marker_fill: PlotterColors::AUTOMATIC,
            marker_stroke: PlotterColors::AUTOMATIC,
            marker_stroke_thickness: 1.0,
            minimum_segment_length: 2.0,
            interpolation_algorithm: None,
            can_tracker_interpolate_points: true,
            computed: AreaSeriesComputed::default(),
        }
    }
}

impl fmt::Debug for AreaSeries {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("AreaSeries")
            .field("series", &self.series)
            .field("points", &self.points.len())
            .field("points2", &self.points2.len())
            .field("constant_y2", &self.constant_y2)
            .field("color", &self.color)
            .field("color2", &self.color2)
            .field("fill", &self.fill)
            .finish_non_exhaustive()
    }
}

impl Deref for AreaSeries {
    type Target = SeriesCommon;
    fn deref(&self) -> &SeriesCommon {
        &self.series
    }
}

impl DerefMut for AreaSeries {
    fn deref_mut(&mut self) -> &mut SeriesCommon {
        &mut self.series
    }
}

/// Splits the valid points into runs: screen points into `screen`, (start, end) into `runs`.
fn runs_of(points: &[DataPoint], x: &dyn Axis, y: &dyn Axis, screen: &mut Vec<ScreenPoint>, runs: &mut Vec<(usize, usize)>) {
    screen.clear();
    runs.clear();
    let mut start = 0;
    for p in points {
        if x.is_valid_value(p.x) && y.is_valid_value(p.y) {
            screen.push(x.transform_xy(p.x, p.y, y));
        } else if screen.len() > start {
            runs.push((start, screen.len()));
            start = screen.len();
        }
    }
    if screen.len() > start {
        runs.push((start, screen.len()));
    }
}

impl AreaSeries {
    /// An area series over the constant baseline 0, everything else default.
    pub fn from_points(points: impl IntoIterator<Item = DataPoint>) -> AreaSeries {
        AreaSeries { points: points.into_iter().collect(), ..Default::default() }
    }

    /// The first line's colour, after `update` (C# `ActualColor`).
    pub fn actual_color(&self) -> PlotterColor {
        self.computed.actual_color
    }

    /// The second line's colour, after `update` (C# `ActualColor2`).
    pub fn actual_color2(&self) -> PlotterColor {
        self.computed.actual_color2
    }

    /// The fill, after `update` (C# `ActualFill`).
    pub fn actual_fill(&self) -> PlotterColor {
        self.computed.actual_fill
    }

    /// The first line's marker fill, after `update` (C# `ActualMarkerFill`).
    pub fn actual_marker_fill(&self) -> PlotterColor {
        self.computed.actual_marker_fill
    }

    /// The dash style drawn, after `update` (C# `ActualLineStyle`).
    pub fn actual_line_style(&self) -> LineStyle {
        self.computed.actual_line_style
    }

    /// The dash pattern drawn (C# `ActualDashArray`).
    pub fn actual_dash_array(&self) -> Option<&[f64]> {
        match &self.dashes {
            Some(d) => Some(d.as_slice()),
            None => self.computed.actual_line_style.dash_array(),
        }
    }

    /// The second line's point `i`: `points2[i]`, or the constant baseline under point `i`.
    fn second_point(&self, i: usize) -> DataPoint {
        if self.points2.is_empty() {
            DataPoint::new(self.points[i].x, self.constant_y2)
        } else {
            self.points2[i]
        }
    }

    /// The second line's point count.
    fn second_len(&self) -> usize {
        if self.points2.is_empty() {
            self.points.len()
        } else {
            self.points2.len()
        }
    }

    /// The nearest point of a line read through `at` (n points): (index, squared distance).
    fn nearest_of(n: usize, at: impl Fn(usize) -> DataPoint, x: &dyn crate::axes::Axis, y: &dyn crate::axes::Axis, point: ScreenPoint) -> Option<(usize, f64)> {
        nearest_index((0..n).map(&at).enumerate().filter(|(_, p)| x.is_valid_value(p.x) && y.is_valid_value(p.y)).map(|(i, p)| (i, x.transform_xy(p.x, p.y, y))), point)
    }

    fn nearest(&self, ctx: &PlotContext<'_>, point: ScreenPoint, interpolate: bool) -> Option<TrackerHitResult> {
        let c = &self.series;
        let (xi, yi) = (c.x_axis_index(), c.y_axis_index());
        let (x, y) = (ctx.axis(xi)?, ctx.axis(yi)?);
        // The second line is read in place (no copy of it per tracker move).
        let (n2, second) = (self.second_len(), |i: usize| self.second_point(i));
        if interpolate {
            if !self.can_tracker_interpolate_points {
                return None;
            }
            let best = match (nearest_on_line(&self.points, x, y, point), nearest_on_line_of(n2, second, x, y, point)) {
                (Some(a), Some(b)) => Some(if b.3 < a.3 { b } else { a }),
                (a, b) => a.or(b),
            };
            if let Some((i, t, q, _)) = best {
                let dp = x.inverse_transform_xy(q.x, q.y, y);
                let index = i as f64 + t;
                return Some(hit_result(ctx, xi, yi, dp, q, index, Some(index.round() as usize), tracker_text(c, x, y, dp, &[])));
            }
        }
        let first = Self::nearest_of(self.points.len(), |i| self.points[i], x, y, point);
        let other = Self::nearest_of(n2, second, x, y, point);
        let dp = match (first, other) {
            (Some(a), Some(b)) if b.1 < a.1 => (b.0, self.second_point(b.0)),
            (Some(a), _) => (a.0, self.points[a.0]),
            (None, Some(b)) => (b.0, self.second_point(b.0)),
            (None, None) => return None,
        };
        let (i, dp) = dp;
        Some(hit_result(ctx, xi, yi, dp, x.transform_xy(dp.x, dp.y, y), i as f64, Some(i), tracker_text(c, x, y, dp, &[])))
    }
}

impl Series for AreaSeries {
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

    /// The animation hook (`crate::animation`): both lines' points.
    fn animated_values(&self) -> Option<crate::animation::AnimatedValues> {
        Some(crate::animation::series_hooks::area_values(&self.points, &self.points2))
    }

    fn animated_values_into(&self, out: &mut crate::animation::AnimatedValues) -> bool {
        crate::animation::series_hooks::area_values_into(&self.points, &self.points2, out);
        true
    }

    fn set_animated_values(&mut self, values: &crate::animation::AnimatedValues) {
        crate::animation::series_hooks::set_area_values(values, &mut self.points, &mut self.points2);
    }

    /// The entrance: the area rises from its baseline (the second line, else `constant_y2`).
    fn entrance_values(&self, values: &crate::animation::AnimatedValues) -> Option<crate::animation::AnimatedValues> {
        Some(crate::animation::series_hooks::area_entrance(values, self.constant_y2))
    }

    fn update_max_min(&mut self) {
        let AreaSeries { series, points, points2, constant_y2, .. } = self;
        let finite = |p: &&DataPoint| p.x.is_finite() && p.y.is_finite();
        if points2.is_empty() {
            // No list of base points is made (a data transition calls this at every frame).
            let base = points.iter().filter(finite).map(|p| (p.x, *constant_y2));
            series.set_data_extent_from_xy(points.iter().map(|p| (p.x, p.y)).chain(base));
        } else {
            series.set_data_extent_from_points(points.iter().chain(points2.iter()));
        }
    }

    /// The points (and the second line, or the base line at `constant_y2`) that both axes
    /// accept (C#: a rejected point is not data).
    fn update_axis_max_min(&self, sink: &mut AxisRangeSink<'_>) {
        let (x, y) = (self.series.computed.x_axis, self.series.computed.y_axis);
        sink.include_points(x, y, self.points.iter());
        if self.points2.is_empty() {
            sink.include_xy(x, y, self.points.iter().filter(|p| p.x.is_finite() && p.y.is_finite()).map(|p| (p.x, self.constant_y2)));
        } else {
            sink.include_points(x, y, self.points2.iter());
        }
    }

    fn set_default_values(&mut self, cycle: &mut DefaultValueCycle<'_>) {
        let c = &mut self.computed;
        c.actual_color = if self.color.is_automatic() { cycle.next_color() } else { self.color };
        c.actual_line_style = if self.line_style == LineStyle::Automatic { cycle.current_line_style() } else { self.line_style };
        c.actual_color2 = self.color2.get_actual_color(c.actual_color);
        c.actual_fill = if self.fill.is_automatic() { PlotterColor::from_a_color(100, c.actual_color) } else { self.fill };
        c.actual_marker_fill = self.marker_fill.get_actual_color(c.actual_color);
    }

    fn render(&mut self, rc: &mut dyn RenderContext, ctx: &PlotContext<'_>) -> Result<(), PlotterError> {
        let (Some(x), Some(y)) = (ctx.axis(self.series.computed.x_axis), ctx.axis(self.series.computed.y_axis)) else {
            return Err(PlotterError::new("an area series was rendered without its axes; call model.update(true) after changing the model"));
        };
        if self.marker_type == MarkerType::Custom && self.marker_outline.is_empty() {
            return Err(custom_outline_error());
        }
        if self.points.is_empty() {
            return Ok(());
        }
        let mode = self.series.element.edge_rendering_mode;
        let c = &mut self.computed;
        let look = LineLook {
            color: c.actual_color,
            thickness: self.stroke_thickness,
            dashes: match &self.dashes {
                Some(d) => Some(d.as_slice()),
                None => c.actual_line_style.dash_array(),
            },
            join: self.line_join,
            mode,
            minimum_segment_length: self.minimum_segment_length,
            interpolation: self.interpolation_algorithm.as_deref(),
            decimator: None,
        };
        let look2 = LineLook { color: c.actual_color2, ..look };
        let lines_drawn = self.dashes.is_some() || c.actual_line_style != LineStyle::None;

        // Smoothing samples only what can be seen (rendering::clipping).
        c.line.set_visible(ctx.clipping_rect(self.series.computed.x_axis, self.series.computed.y_axis).unwrap_or(ctx.plot_bounds), ctx.plot_bounds, self.stroke_thickness);
        // The first line, run by run.
        runs_of(&self.points, x, y, &mut c.screen1, &mut c.runs1);
        c.processed1.clear();
        c.pruns1.clear();
        for &(a, b) in &c.runs1 {
            process_run(&c.screen1[a..b], &look, &mut c.line);
            if lines_drawn {
                draw_processed(rc, &look, &c.line);
            }
            let s = c.processed1.len();
            c.processed1.extend_from_slice(&c.line.reduced);
            c.pruns1.push((s, c.processed1.len()));
        }

        // The second line: points2's runs, or the constant baseline between the first and the
        // last valid point; each run reversed with reverse2.
        let constant = self.points2.is_empty();
        if constant {
            c.screen2.clear();
            c.runs2.clear();
            let valid = |p: &&DataPoint| x.is_valid_value(p.x) && y.is_valid_value(p.y);
            if let (Some(f), Some(l)) = (self.points.iter().find(valid), self.points.iter().rev().find(valid)) {
                c.screen2.push(x.transform_xy(f.x, self.constant_y2, y));
                c.screen2.push(x.transform_xy(l.x, self.constant_y2, y));
                c.runs2.push((0, 2));
            }
        } else {
            runs_of(&self.points2, x, y, &mut c.screen2, &mut c.runs2);
        }
        if self.reverse2 {
            for &(a, b) in &c.runs2 {
                c.screen2[a..b].reverse();
            }
        }
        c.processed2.clear();
        c.pruns2.clear();
        for &(a, b) in &c.runs2 {
            process_run(&c.screen2[a..b], &look2, &mut c.line);
            if lines_drawn {
                draw_processed(rc, &look2, &c.line);
            }
            let s = c.processed2.len();
            c.processed2.extend_from_slice(&c.line.reduced);
            c.pruns2.push((s, c.processed2.len()));
        }

        // The fill.
        let fill = c.actual_fill;
        let none = PlotterColors::UNDEFINED;
        let fill_polygon = |rc: &mut dyn RenderContext, second: &[ScreenPoint], first: &[ScreenPoint], polygon: &mut Vec<ScreenPoint>, reduced: &mut Vec<ScreenPoint>| {
            polygon.clear();
            polygon.extend_from_slice(second);
            polygon.extend_from_slice(first);
            reduce_points(polygon, self.minimum_segment_length, reduced);
            if reduced.len() > 2 {
                rc.draw_polygon(reduced, fill, none, 0.0, mode, None, LineJoin::Miter);
            }
        };
        if c.pruns1.len() == 1 && c.pruns2.len() == 1 {
            let (a1, b1) = c.pruns1[0];
            let (a2, b2) = c.pruns2[0];
            fill_polygon(rc, &c.processed2[a2..b2], &c.processed1[a1..b1], &mut c.polygon, &mut c.reduced);
        } else if constant && c.pruns1.len() > 1 {
            // One baseline per run of the first line (see the type's differences from .NET).
            for (k, &(a1, b1)) in c.pruns1.iter().enumerate() {
                let (ra, rb) = c.runs1[k];
                let (f, l) = (c.screen1[ra], c.screen1[rb - 1]);
                let (fd, ld) = (x.inverse_transform_xy(f.x, f.y, y), x.inverse_transform_xy(l.x, l.y, y));
                let (p, q) = (x.transform_xy(fd.x, self.constant_y2, y), x.transform_xy(ld.x, self.constant_y2, y));
                let base = if self.reverse2 { [q, p] } else { [p, q] };
                fill_polygon(rc, &base, &c.processed1[a1..b1], &mut c.polygon, &mut c.reduced);
            }
        } else if c.pruns1.len() == c.pruns2.len() {
            for k in 0..c.pruns1.len() {
                let (a1, b1) = c.pruns1[k];
                let (a2, b2) = c.pruns2[k];
                fill_polygon(rc, &c.processed2[a2..b2], &c.processed1[a1..b1], &mut c.polygon, &mut c.reduced);
            }
        }

        // The markers: the first line's, then the second line's in the raw marker colours.
        if self.marker_type != MarkerType::None {
            let style = MarkerStyle {
                marker_type: self.marker_type,
                outline: &self.marker_outline,
                fill: c.actual_marker_fill,
                stroke: marker_stroke_for(self.marker_type, self.marker_stroke, c.actual_color),
                stroke_thickness: self.marker_stroke_thickness,
                edge_rendering_mode: mode,
            };
            draw_markers(rc, &c.screen1, MarkerSizes::Uniform(self.marker_size), &style, &mut c.markers);
            let style2 = MarkerStyle { fill: self.marker_fill, stroke: self.marker_stroke, ..style };
            draw_markers(rc, &c.screen2, MarkerSizes::Uniform(self.marker_size), &style2, &mut c.markers);
        }
        Ok(())
    }

    fn render_legend(&self, rc: &mut dyn RenderContext, legend_box: PlotterRect, _ctx: &PlotContext<'_>) {
        let (l, r, t, h) = (legend_box.left, legend_box.right(), legend_box.top, legend_box.height);
        let mode = self.series.element.edge_rendering_mode;
        let dashes = self.actual_dash_array();
        let first = [ScreenPoint::new(l, t + h * 0.8), ScreenPoint::new(r, t + h * 0.8)];
        let second = [ScreenPoint::new(r, t + h * 0.2), ScreenPoint::new(l, t + h * 0.6)];
        rc.draw_line(&first, self.computed.actual_color, self.stroke_thickness, mode, dashes, LineJoin::Miter);
        rc.draw_line(&second, self.computed.actual_color2, self.stroke_thickness, mode, dashes, LineJoin::Miter);
        let polygon = [first[0], first[1], second[0], second[1]];
        rc.draw_polygon(&polygon, self.computed.actual_fill, PlotterColors::UNDEFINED, 0.0, mode, None, LineJoin::Miter);
    }

    fn get_nearest_point(&self, ctx: &PlotContext<'_>, point: ScreenPoint, interpolate: bool) -> Option<TrackerHitResult> {
        self.nearest(ctx, point, interpolate)
    }

    fn hit_test(&self, ctx: &PlotContext<'_>, args: &HitTestArguments) -> Option<ElementHit> {
        let hit = self.nearest(ctx, args.point, self.can_tracker_interpolate_points)?;
        (hit.position.distance_to(args.point) <= args.tolerance).then_some(ElementHit { nearest_hit_point: hit.position, item: hit.item, index: hit.index })
    }
}
