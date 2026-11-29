//! `TwoColorAreaSeries`: an area filled in one colour above a limit and another below it (C#
//! `TwoColorAreaSeries`), observed in the .NET library
//! (`out_twocolorarea.txt`, `out_extra.txt`, `out_tca2.txt`).

use std::any::Any;
use std::ops::{Deref, DerefMut};

use super::super::line_drawing::{process_run, LineBuffers, LineLook};
use super::super::tracking::{is_x_monotonic, visible_window};
use super::bands::{band_dashes, limit_position};
use super::support::{along_x, along_y, hit_within, nearest_on_points, oriented};
use crate::axes::Axis;
use crate::model::{ElementHit, HitTestArguments, PlotContext, TrackerHitResult};
use crate::rendering::{draw_markers, marker_stroke_for, reduce_points, MarkerBuffers, MarkerSizes, MarkerStyle, RenderContext};
use crate::series::{AreaSeries, AxisRangeSink, DefaultValueCycle, Series, SeriesCommon};
use crate::{DataPoint, LineJoin, LineStyle, MarkerType, PlotterColor, PlotterColors, PlotterError, PlotterRect, ScreenPoint};

/// An area between a line and its limit, filled with `fill` where the line is at or above
/// `limit` and with `fill2` below it (C# `TwoColorAreaSeries`, an `AreaSeries` there). It
/// holds an [`AreaSeries`] (`area`) and dereferences to it.
///
/// ```
/// use codebrix_plotter::series::TwoColorAreaSeries;
/// use codebrix_plotter::{DataPoint, PlotterColor, PlotterColors};
/// let mut s = TwoColorAreaSeries::from_points((0..=100).map(|i| { let x = 0.1 * i as f64; DataPoint::new(x, x.sin() * (-x / 10.0).exp()) }));
/// s.color = PlotterColors::TOMATO;
/// s.color2 = PlotterColors::LIGHT_BLUE;
/// s.fill = PlotterColor::from_argb(120, 255, 99, 71);
/// s.fill2 = PlotterColor::from_argb(120, 173, 216, 230);
/// # let _ = s;
/// ```
///
/// DRAWING (observed): the visible points are split into runs at undefined points, and each
/// run into CHUNKS where it crosses the limit (the crossing point ends one chunk and starts the
/// next). Every chunk above the limit, in order: its line (`color`, smoothed by the
/// `interpolation_algorithm`, then reduced by the minimum segment length), its fill (the
/// chunk closed at the limit: the limit under its last point, the limit under its first, then
/// the chunk). Then every chunk below the limit the same way in `color2` / `fill2`, each chunk
/// reversed first when `reverse2` is set (the default; without it the limit points are taken
/// first-then-last, which crosses the fill as in .NET). Then the markers of the points at or
/// above the limit (the line's marker colours) and of the points below it (`marker_fill2`,
/// `marker_stroke2` as they are: with their automatic defaults they draw nothing, as .NET).
///
/// WITH `points2` (observed): no split; each run of `points` is drawn in `color` and filled to
/// the limit, then each run of `points2` (reversed with `reverse2`) is drawn in `color2` and
/// filled to `constant_y2` with `fill2`. The data range is the area's: `points` and `points2`,
/// or `points` and `constant_y2` (the limit is not included). The tracker follows `points`
/// only (observed). Point labels, the line-legend title and broken-line segments are not drawn
/// (observed).
///
/// DIFFERENCES FROM .NET (deliberate): a line style of `None` (or `line_style2` of `None` for
/// the part below the limit) draws no line, as the area series does (.NET still draws it);
/// with smoothing, each chunk is smoothed through its crossing points, so the chunks meet
/// exactly at the limit; the chunks end at the visible window's last point (.NET adds a
/// stray crossing beyond it, outside the plot).
#[derive(Clone, Debug)]
pub struct TwoColorAreaSeries {
    /// The area (all the `AreaSeries` members; the series dereferences to it). Its default
    /// `color2` here is Blue.
    pub area: AreaSeries,
    /// The value that separates the two colours (C# `Limit`, 0).
    pub limit: f64,
    /// The fill below the limit; Automatic for `color2` at alpha 100 (C# `Fill2`).
    pub fill2: PlotterColor,
    /// The marker fill of the points below the limit (C# `MarkerFill2`, Automatic - drawn as
    /// it is, see the type's documentation).
    pub marker_fill2: PlotterColor,
    /// The marker outline of the points below the limit (C# `MarkerStroke2`, Automatic).
    pub marker_stroke2: PlotterColor,
    /// The dash style below the limit; Automatic for the area's (C# `LineStyle2`, Solid).
    pub line_style2: LineStyle,
    /// A dash pattern of its own below the limit (C# `Dashes2`, none).
    pub dashes2: Option<Vec<f64>>,
    /// What the series computed (read it through the getters).
    pub computed: TwoColorAreaSeriesComputed,
}

/// What a two-colour area computes: its second fill and style, and its drawing buffers.
#[derive(Clone, Debug, Default)]
pub struct TwoColorAreaSeriesComputed {
    pub(crate) actual_fill2: PlotterColor,
    pub(crate) actual_line_style2: LineStyle,
    x_monotonic: bool,
    window_start: usize,
    run: Vec<(DataPoint, ScreenPoint)>,
    above: Vec<ScreenPoint>,
    above_ranges: Vec<(usize, usize)>,
    below: Vec<ScreenPoint>,
    below_ranges: Vec<(usize, usize)>,
    chunk: Vec<ScreenPoint>,
    polygon: Vec<ScreenPoint>,
    reduced: Vec<ScreenPoint>,
    marks_above: Vec<ScreenPoint>,
    marks_below: Vec<ScreenPoint>,
    line: LineBuffers,
    markers: MarkerBuffers,
}

impl Default for TwoColorAreaSeries {
    fn default() -> TwoColorAreaSeries {
        TwoColorAreaSeries {
            area: AreaSeries { color2: PlotterColors::BLUE, ..Default::default() },
            limit: 0.0,
            fill2: PlotterColors::AUTOMATIC,
            marker_fill2: PlotterColors::AUTOMATIC,
            marker_stroke2: PlotterColors::AUTOMATIC,
            line_style2: LineStyle::Solid,
            dashes2: None,
            computed: TwoColorAreaSeriesComputed { actual_fill2: PlotterColor::from_a_color(100, PlotterColors::BLUE), actual_line_style2: LineStyle::Solid, ..Default::default() },
        }
    }
}

impl TwoColorAreaSeries {
    /// A two-colour area through points, everything else default (limit 0).
    pub fn from_points(points: impl IntoIterator<Item = DataPoint>) -> TwoColorAreaSeries {
        let mut s = TwoColorAreaSeries::default();
        s.area.points = points.into_iter().collect();
        s
    }

    /// The fill below the limit, after `update` (C# `ActualFill2`).
    pub fn actual_fill2(&self) -> PlotterColor {
        self.computed.actual_fill2
    }

    /// The dash style below the limit, after `update` (C# `ActualLineStyle2`).
    pub fn actual_line_style2(&self) -> LineStyle {
        self.computed.actual_line_style2
    }

    /// The dash pattern below the limit (C# `ActualDashArray2`).
    pub fn actual_dash_array2(&self) -> Option<&[f64]> {
        band_dashes(&self.dashes2, self.computed.actual_line_style2, self.area.actual_dash_array())
    }
}

impl Deref for TwoColorAreaSeries {
    type Target = AreaSeries;
    fn deref(&self) -> &AreaSeries {
        &self.area
    }
}

impl DerefMut for TwoColorAreaSeries {
    fn deref_mut(&mut self) -> &mut AreaSeries {
        &mut self.area
    }
}

/// Where a baseline value (the limit, `constant_y2`) is drawn along the y axis: its screen
/// position, or - for a value the axis cannot place, such as the default limit 0 on a
/// logarithmic axis - the axis' end on its side (else the fill would be lost).
fn baseline_position(y: &dyn Axis, value: f64) -> f64 {
    let s = y.transform(value);
    if s.is_finite() {
        s
    } else {
        limit_position(y, value)
    }
}

/// The point on the limit under a screen point (the limit's screen position along the y axis).
fn at_limit(x: &dyn Axis, s: ScreenPoint, limit_s: f64) -> ScreenPoint {
    oriented(x, along_x(x, s), limit_s)
}

/// Splits the valid screen points of a run into the chunks above and below the limit.
fn split_run(run: &[(DataPoint, ScreenPoint)], limit: f64, x: &dyn Axis, y: &dyn Axis, k: &mut TwoColorAreaSeriesComputed) {
    let Some(&(d0, s0)) = run.first() else { return };
    let mut above = d0.y >= limit;
    k.chunk.clear();
    k.chunk.push(s0);
    let emit = |chunk: &[ScreenPoint], above: bool, k_above: &mut Vec<ScreenPoint>, ka: &mut Vec<(usize, usize)>, k_below: &mut Vec<ScreenPoint>, kb: &mut Vec<(usize, usize)>| {
        let (list, ranges) = if above { (k_above, ka) } else { (k_below, kb) };
        let start = list.len();
        list.extend_from_slice(chunk);
        ranges.push((start, list.len()));
    };
    // On linear axes the crossing is found in data units (as .NET); on a logarithmic axis the
    // segment is straight on the SCREEN, not in data units, so it is found there.
    let on_screen = x.is_logarithmic() || y.is_logarithmic();
    let limit_s = baseline_position(y, limit);
    for w in run.windows(2) {
        let ((da, sa), (db, sb)) = (w[0], w[1]);
        if (db.y >= limit) != above {
            let c = if on_screen {
                let (ya, yb) = (along_y(x, sa), along_y(x, sb));
                let t = (limit_s - ya) / (yb - ya);
                let t = if t.is_finite() { t.clamp(0.0, 1.0) } else { 0.0 };
                ScreenPoint::new(sa.x + t * (sb.x - sa.x), sa.y + t * (sb.y - sa.y))
            } else {
                let cx = da.x + (limit - da.y) * (db.x - da.x) / (db.y - da.y);
                x.transform_xy(cx, limit, y)
            };
            k.chunk.push(c);
            emit(&k.chunk, above, &mut k.above, &mut k.above_ranges, &mut k.below, &mut k.below_ranges);
            k.chunk.clear();
            k.chunk.push(c);
            above = !above;
        }
        k.chunk.push(sb);
    }
    emit(&k.chunk, above, &mut k.above, &mut k.above_ranges, &mut k.below, &mut k.below_ranges);
}

/// How one side is drawn.
struct Side<'a> {
    look: LineLook<'a>,
    draw_line: bool,
    fill: PlotterColor,
    baseline: f64,
    reverse: bool,
}

/// Draws chunks (one side): line, then the chunk closed at its baseline as a fill.
#[allow(clippy::too_many_arguments)]
fn draw_chunks(rc: &mut dyn RenderContext, x: &dyn Axis, points: &mut [ScreenPoint], ranges: &[(usize, usize)], side: &Side<'_>, reverse2: bool, line: &mut LineBuffers, polygon: &mut Vec<ScreenPoint>, reduced: &mut Vec<ScreenPoint>) {
    for &(a, b) in ranges {
        let chunk = &mut points[a..b];
        if side.reverse {
            chunk.reverse();
        }
        process_run(chunk, &side.look, line);
        let processed = &line.reduced;
        if processed.is_empty() {
            continue;
        }
        if side.draw_line {
            rc.draw_line(processed, side.look.color, side.look.thickness, side.look.mode, side.look.dashes, side.look.join);
        }
        let (first, last) = (at_limit(x, processed[0], side.baseline), at_limit(x, processed[processed.len() - 1], side.baseline));
        polygon.clear();
        if reverse2 {
            polygon.extend_from_slice(&[last, first]);
        } else {
            polygon.extend_from_slice(&[first, last]);
        }
        polygon.extend_from_slice(processed);
        reduce_points(polygon, side.look.minimum_segment_length, reduced);
        rc.draw_polygon(reduced, side.fill, PlotterColors::UNDEFINED, 0.0, side.look.mode, None, LineJoin::Miter);
    }
}

impl Series for TwoColorAreaSeries {
    fn common(&self) -> &SeriesCommon {
        &self.area.series
    }
    fn common_mut(&mut self) -> &mut SeriesCommon {
        &mut self.area.series
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }

    /// The animation hook (`crate::animation`): the area's.
    fn animated_values(&self) -> Option<crate::animation::AnimatedValues> {
        self.area.animated_values()
    }

    fn animated_values_into(&self, out: &mut crate::animation::AnimatedValues) -> bool {
        self.area.animated_values_into(out)
    }

    fn set_animated_values(&mut self, values: &crate::animation::AnimatedValues) {
        self.area.set_animated_values(values);
    }

    fn entrance_values(&self, values: &crate::animation::AnimatedValues) -> Option<crate::animation::AnimatedValues> {
        self.area.entrance_values(values)
    }

    fn update_max_min(&mut self) {
        self.area.update_max_min();
        self.computed.x_monotonic = is_x_monotonic(&self.area.points, |p| p.x);
    }

    fn update_axis_max_min(&self, sink: &mut AxisRangeSink<'_>) {
        self.area.update_axis_max_min(sink);
    }

    fn set_default_values(&mut self, cycle: &mut DefaultValueCycle<'_>) {
        self.area.set_default_values(cycle);
        let color2 = self.area.actual_color2();
        self.computed.actual_fill2 = if self.fill2.is_automatic() { PlotterColor::from_a_color(100, color2) } else { self.fill2 };
        self.computed.actual_line_style2 = if self.line_style2 == LineStyle::Automatic { self.area.actual_line_style() } else { self.line_style2 };
    }

    fn render(&mut self, rc: &mut dyn RenderContext, ctx: &PlotContext<'_>) -> Result<(), PlotterError> {
        let c = &self.area.series;
        let (Some(x), Some(y)) = (ctx.axis(c.x_axis_index()), ctx.axis(c.y_axis_index())) else {
            return Err(PlotterError::new("a two-colour area series was rendered without its axes; call model.update(true) after changing the model"));
        };
        let a = &self.area;
        if a.marker_type == MarkerType::Custom && a.marker_outline.is_empty() {
            return Err(PlotterError::new("the marker type is Custom but marker_outline is empty: set marker_outline (points in units of the marker size), or choose another marker type"));
        }
        let mode = a.series.element.edge_rendering_mode;
        let main_dashes = a.actual_dash_array();
        let look = LineLook {
            color: a.actual_color(),
            thickness: a.stroke_thickness,
            dashes: main_dashes,
            join: a.line_join,
            mode,
            minimum_segment_length: a.minimum_segment_length,
            interpolation: a.interpolation_algorithm.as_deref(),
            decimator: None,
        };
        let look2 = LineLook { color: a.actual_color2(), dashes: band_dashes(&self.dashes2, self.computed.actual_line_style2, main_dashes), ..look };
        let draw1 = a.dashes.is_some() || a.actual_line_style() != LineStyle::None;
        let draw2 = draw1 && (self.dashes2.is_some() || self.computed.actual_line_style2 != LineStyle::None);
        let limit_s = baseline_position(y, self.limit);
        let first = Side { look, draw_line: draw1, fill: a.actual_fill(), baseline: limit_s, reverse: false };
        let second = Side { look: look2, draw_line: draw2, fill: self.computed.actual_fill2, baseline: limit_s, reverse: a.reverse2 };
        let reverse2 = a.reverse2;
        let k = &mut self.computed;
        for v in [&mut k.above, &mut k.below, &mut k.marks_above, &mut k.marks_below] {
            v.clear();
        }
        k.above_ranges.clear();
        k.below_ranges.clear();

        let (lo, hi) = (x.common().clip_minimum(), x.common().clip_maximum());
        let (start, end) = visible_window(&a.points, |p| p.x, k.x_monotonic, lo.min(hi), lo.max(hi), k.window_start);
        k.window_start = start;
        let split = a.points2.is_empty();
        // The runs of valid points: split at the limit, or (with points2) kept whole.
        k.run.clear();
        let flush = |k: &mut TwoColorAreaSeriesComputed| {
            if split {
                let run = std::mem::take(&mut k.run);
                split_run(&run, self.limit, x, y, k);
                k.run = run;
            } else {
                let s = k.above.len();
                k.above.extend(k.run.iter().map(|&(_, s)| s));
                k.above_ranges.push((s, k.above.len()));
            }
            k.run.clear();
        };
        for p in &a.points[start..end] {
            if x.is_valid_value(p.x) && y.is_valid_value(p.y) {
                let s = x.transform_xy(p.x, p.y, y);
                k.run.push((*p, s));
                if p.y >= self.limit { k.marks_above.push(s) } else { k.marks_below.push(s) }
            } else if !k.run.is_empty() {
                flush(k);
            }
        }
        if !k.run.is_empty() {
            flush(k);
        }
        let TwoColorAreaSeriesComputed { above, above_ranges, below, below_ranges, polygon, reduced, line, .. } = k;
        // Smoothing samples only what can be seen (rendering::clipping), as the area series does.
        line.set_visible(ctx.clipping_rect(a.series.computed.x_axis, a.series.computed.y_axis).unwrap_or(ctx.plot_bounds), ctx.plot_bounds, a.stroke_thickness);
        draw_chunks(rc, x, above, above_ranges, &first, reverse2, line, polygon, reduced);
        if split {
            draw_chunks(rc, x, below, below_ranges, &second, reverse2, line, polygon, reduced);
        } else {
            // The second line: each run of points2, filled to constant_y2.
            below.clear();
            below_ranges.clear();
            let mut s0 = 0;
            for p in &a.points2 {
                if x.is_valid_value(p.x) && y.is_valid_value(p.y) {
                    below.push(x.transform_xy(p.x, p.y, y));
                } else if below.len() > s0 {
                    below_ranges.push((s0, below.len()));
                    s0 = below.len();
                }
            }
            if below.len() > s0 {
                below_ranges.push((s0, below.len()));
            }
            let second = Side { baseline: baseline_position(y, a.constant_y2), ..second };
            draw_chunks(rc, x, below, below_ranges, &second, reverse2, line, polygon, reduced);
        }

        if a.marker_type != MarkerType::None {
            let style = MarkerStyle {
                marker_type: a.marker_type,
                outline: &a.marker_outline,
                fill: a.actual_marker_fill(),
                stroke: marker_stroke_for(a.marker_type, a.marker_stroke, a.actual_color()),
                stroke_thickness: a.marker_stroke_thickness,
                edge_rendering_mode: mode,
            };
            draw_markers(rc, &k.marks_above, MarkerSizes::Uniform(a.marker_size), &style, &mut k.markers);
            let style2 = MarkerStyle { fill: self.marker_fill2, stroke: self.marker_stroke2, ..style };
            draw_markers(rc, &k.marks_below, MarkerSizes::Uniform(a.marker_size), &style2, &mut k.markers);
        }
        Ok(())
    }

    fn render_legend(&self, rc: &mut dyn RenderContext, legend_box: PlotterRect, ctx: &PlotContext<'_>) {
        self.area.render_legend(rc, legend_box, ctx);
    }

    fn get_nearest_point(&self, ctx: &PlotContext<'_>, point: ScreenPoint, interpolate: bool) -> Option<TrackerHitResult> {
        nearest_on_points(&self.area.series, &self.area.points, self.area.can_tracker_interpolate_points, ctx, point, interpolate)
    }

    fn hit_test(&self, ctx: &PlotContext<'_>, args: &HitTestArguments) -> Option<ElementHit> {
        hit_within(self.get_nearest_point(ctx, args.point, self.area.can_tracker_interpolate_points), args)
    }
}
