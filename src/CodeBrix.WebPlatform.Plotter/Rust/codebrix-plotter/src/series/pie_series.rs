//! `PieSeries` and `PieSlice` (C# `PieSeries`, `PieSlice`): a pie or donut chart. NOT an XY
//! series: it needs no axes, the model creates none for it, and it is drawn in the plot area
//! (the whole plot-and-axis area when the model has no axes), unclipped.
//!
//! THE GEOMETRY, as observed in the .NET library (`out_pie3draw.txt`,
//! `out_pie3track.txt`, `out_bar3extra.txt`):
//! - centre: the plot area's centre; `R` = half the plot area's smaller side; outer radius
//!   `R * (diameter - exploded_distance)` (whether or not a slice is exploded), inner radius
//!   `R * inner_diameter`; an exploded slice moves `R * exploded_distance` out along its middle
//!   angle (its labels with it);
//! - angles in degrees, clockwise on the screen from the positive x direction; slices follow each
//!   other from `start_angle`, each taking `value / total * angle_span` (total: the sum of the
//!   values; a total of 0 draws nothing);
//! - each slice is ONE polygon: the outer arc at `start, start + angle_increment, ...` (while
//!   below the slice's end) and the end, then the inner arc back through the same angles - or,
//!   for a pie (inner radius 0) slice that is not exploded, the centre alone - and the first
//!   point again; filled with the slice colour, stroked with `stroke` / `stroke_thickness`;
//! - after each slice its outside label: a tick line from `outer + tick_distance` along the
//!   middle angle, `tick_radial_length` further out, then `tick_horizontal_length` sideways
//!   (right on the right half, left on the left), drawn in the text colour 1 unit thick, and the
//!   text `tick_label_distance` beyond it, aligned Left / Right and Middle; then its inside label
//!   at `inner + (outer - inner) * inside_label_position` along the middle angle, Center /
//!   Middle, rotated by the middle angle when `are_inside_labels_angled` (plus 180 degrees on the
//!   left half, so that it reads upright);
//! - label formats: `{0}` the value, `{1}` the label, `{2}` the percentage; an empty format
//!   draws no label (and no tick line). DIFFERENCE: C# distinguishes a null format (nothing) from
//!   an empty one (an empty text and its tick line); here both are "nothing";
//! - the tracker hits the slice the point lies in (between the radii, within the slice's angles,
//!   around its own - exploded - centre): text from `{0}` the series title, `{1}` the label, `{2}`
//!   the value, `{3}` the fraction; the position is the point;
//! - the legend shows the series' title with no symbol (observed: `render_legend` draws nothing
//!   and `legend_format` has no effect in the .NET library).

use std::any::Any;
use std::ops::{Deref, DerefMut};

use crate::model::{PlotContext, TrackerHitResult};
use crate::rendering::RenderContext;
use crate::series::{AxisRangeSink, DefaultValueCycle, Series, SeriesCommon};
use crate::utilities::format_composite;
use crate::{DataPoint, HorizontalAlignment, LineJoin, PlotterColor, PlotterColors, PlotterError, PlotterRect, ScreenPoint, VerticalAlignment};

/// The most steps one slice's arc is drawn in (a smaller `angle_increment` is raised to keep it).
const MAX_ARC_STEPS: usize = 36_000;

/// The tracker format of a pie (C# `PieSeries.DefaultTrackerFormatString`): label, value,
/// fraction as a percentage.
pub const PIE_SERIES_DEFAULT_TRACKER_FORMAT_STRING: &str = "{1}: {2:0.###} ({3:P1})";

/// One slice of a pie (C# `PieSlice`).
#[derive(Clone, Debug, PartialEq)]
pub struct PieSlice {
    /// The label (C# `Label`).
    pub label: String,
    /// The value (C# `Value`).
    pub value: f64,
    /// The fill; Automatic for the next colour of the model's cycle (C# `Fill`).
    pub fill: PlotterColor,
    /// True to move the slice out of the pie by the series' `exploded_distance` (C#
    /// `IsExploded`).
    pub is_exploded: bool,
    /// What the series computed for the slice.
    pub computed: PieSliceComputed,
}

/// What a pie series computes for a slice: its actual fill.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PieSliceComputed {
    pub(crate) actual_fill_color: PlotterColor,
}

impl Default for PieSliceComputed {
    fn default() -> PieSliceComputed {
        PieSliceComputed { actual_fill_color: PlotterColors::UNDEFINED }
    }
}

impl Default for PieSlice {
    fn default() -> PieSlice {
        PieSlice { label: String::new(), value: f64::NAN, fill: PlotterColors::AUTOMATIC, is_exploded: false, computed: PieSliceComputed::default() }
    }
}

impl PieSlice {
    /// A slice of a value (C# `new PieSlice(label, value)`).
    pub fn new(label: impl Into<String>, value: f64) -> PieSlice {
        PieSlice { label: label.into(), value, ..PieSlice::default() }
    }

    /// The fill drawn, after `update` (C# `ActualFillColor`).
    pub fn actual_fill_color(&self) -> PlotterColor {
        self.computed.actual_fill_color
    }
}

/// A pie or donut (C# `PieSeries`): fill `slices`.
///
/// ```
/// use codebrix_plotter::rendering::RecordingRenderContext;
/// use codebrix_plotter::series::{PieSeries, PieSlice};
/// use codebrix_plotter::{PlotModel, PlotterRect};
///
/// let mut model = PlotModel { title: "Population".into(), ..Default::default() };
/// model.series.push(PieSeries {
///     slices: vec![PieSlice::new("Africa", 1030.0), PieSlice::new("Asia", 4157.0), PieSlice::new("Europe", 739.0)],
///     inner_diameter: 0.5, // a donut
///     ..Default::default()
/// });
/// model.update(true);
/// let mut rc = RecordingRenderContext::new();
/// model.render(&mut rc, PlotterRect::new(0.0, 0.0, 600.0, 400.0));
/// assert!(model.axes.is_empty()); // a pie needs no axes
/// assert!(rc.texts().contains(&"Asia") && rc.texts().contains(&"70 %"));
/// ```
///
/// C# `ItemsSource` + `LabelField` / `ValueField` / `ColorField` / `IsExplodedField`
/// (reflection binding) are replaced by filling `slices` from your own data.
#[derive(Clone, Debug)]
pub struct PieSeries {
    /// The members every series has (the series dereferences to them). Its font size defaults
    /// to 12 (C#'s pie default; other series take the model's), its tracker format to
    /// [`PIE_SERIES_DEFAULT_TRACKER_FORMAT_STRING`].
    pub series: SeriesCommon,
    /// The slices, in drawing order (C# `Slices`).
    pub slices: Vec<PieSlice>,
    /// Where the first slice starts, in degrees clockwise from the positive x direction (C#
    /// `StartAngle`, 0).
    pub start_angle: f64,
    /// The degrees all slices together take (C# `AngleSpan`, 360); a negative span lays the
    /// slices out counter-clockwise (DIFFERENCE: .NET draws nothing visible then).
    pub angle_span: f64,
    /// The angle between the points of an arc, in degrees (C# `AngleIncrement`, 1).
    pub angle_increment: f64,
    /// The pie's diameter as a fraction of the plot area's smaller side (C# `Diameter`, 1).
    pub diameter: f64,
    /// The hole's diameter, the same way; 0 for a pie, above for a donut (C# `InnerDiameter`,
    /// 0).
    pub inner_diameter: f64,
    /// How far exploded slices move out, the same way (C# `ExplodedDistance`, 0); the pie
    /// shrinks by it.
    pub exploded_distance: f64,
    /// The slices' outline colour (C# `Stroke`, white).
    pub stroke: PlotterColor,
    /// The slices' outline thickness (C# `StrokeThickness`, 1).
    pub stroke_thickness: f64,
    /// The inside labels' colour; Automatic for the text colour (C# `InsideLabelColor`).
    pub inside_label_color: PlotterColor,
    /// The inside labels' composite format (`{0}` value, `{1}` label, `{2}` percentage); empty for
    /// none (C# `InsideLabelFormat`, "{1}").
    pub inside_label_format: String,
    /// The outside labels' composite format, the same arguments; empty for none (C#
    /// `OutsideLabelFormat`, "{2:0} %").
    pub outside_label_format: String,
    /// A legend format (C# `LegendFormat`): kept for parity; observed without effect in the .NET
    /// library (its legend shows the series title), and so here.
    pub legend_format: String,
    /// Where the inside labels sit between the inner and the outer radius, 0..1 (C#
    /// `InsideLabelPosition`, 0.5).
    pub inside_label_position: f64,
    /// True to rotate the inside labels along the slices' middle angles (C#
    /// `AreInsideLabelsAngled`, false).
    pub are_inside_labels_angled: bool,
    /// The gap between the pie and the tick lines (C# `TickDistance`, 0).
    pub tick_distance: f64,
    /// The tick lines' radial length (C# `TickRadialLength`, 6).
    pub tick_radial_length: f64,
    /// The tick lines' horizontal length (C# `TickHorizontalLength`, 8).
    pub tick_horizontal_length: f64,
    /// The gap between a tick line and its label (C# `TickLabelDistance`, 4).
    pub tick_label_distance: f64,
    /// What the series computed (its point buffer).
    pub computed: PieSeriesComputed,
}

/// What a pie keeps between frames: the polygon buffer (so drawing allocates nothing once it has
/// grown).
#[derive(Clone, Debug, Default)]
pub struct PieSeriesComputed {
    points: Vec<ScreenPoint>,
    angles: Vec<f64>,
}

impl Default for PieSeries {
    fn default() -> PieSeries {
        let mut series = SeriesCommon { tracker_format_string: PIE_SERIES_DEFAULT_TRACKER_FORMAT_STRING.to_string(), ..SeriesCommon::default() };
        series.element.font_size = 12.0;
        PieSeries {
            series,
            slices: Vec::new(),
            start_angle: 0.0,
            angle_span: 360.0,
            angle_increment: 1.0,
            diameter: 1.0,
            inner_diameter: 0.0,
            exploded_distance: 0.0,
            stroke: PlotterColors::WHITE,
            stroke_thickness: 1.0,
            inside_label_color: PlotterColors::AUTOMATIC,
            inside_label_format: "{1}".to_string(),
            outside_label_format: "{2:0} %".to_string(),
            legend_format: String::new(),
            inside_label_position: 0.5,
            are_inside_labels_angled: false,
            tick_distance: 0.0,
            tick_radial_length: 6.0,
            tick_horizontal_length: 8.0,
            tick_label_distance: 4.0,
            computed: PieSeriesComputed::default(),
        }
    }
}

/// The pie's frame: centre, the radii, the explode distance and the total.
#[derive(Clone, Copy, Debug)]
struct PieFrame {
    center: ScreenPoint,
    outer: f64,
    inner: f64,
    explode: f64,
    total: f64,
}

/// One slice's angles and centre.
#[derive(Clone, Copy, Debug)]
struct SliceAngles {
    start: f64,
    end: f64,
    mid: f64,
    center: ScreenPoint,
}

/// The point at `radius` along `degrees` from a centre.
fn polar(center: ScreenPoint, radius: f64, degrees: f64) -> ScreenPoint {
    let (s, c) = degrees.to_radians().sin_cos();
    ScreenPoint::new(center.x + radius * c, center.y + radius * s)
}

/// The text of a label format for a slice (`{0}` value, `{1}` label, `{2}` percentage).
fn label_text(format: &str, slice: &PieSlice, total: f64) -> Result<String, PlotterError> {
    let percent = slice.value / total * 100.0;
    format_composite(format, &[&slice.value, &slice.label.as_str(), &percent])
}

impl PieSeries {
    /// A pie of (label, value) slices, everything else default.
    pub fn from_slices<S: Into<String>>(slices: impl IntoIterator<Item = (S, f64)>) -> PieSeries {
        PieSeries { slices: slices.into_iter().map(|(l, v)| PieSlice::new(l, v)).collect(), ..Default::default() }
    }

    /// The frame in a plot area; `None` when nothing is drawn (no slices, a total of 0 or NaN).
    fn frame(&self, plot_area: PlotterRect) -> Option<PieFrame> {
        let total: f64 = self.slices.iter().map(|s| s.value).sum();
        if total == 0.0 || !total.is_finite() {
            return None;
        }
        let r = plot_area.width.min(plot_area.height) * 0.5;
        Some(PieFrame { center: plot_area.center(), outer: r * (self.diameter - self.exploded_distance), inner: r * self.inner_diameter, explode: r * self.exploded_distance, total })
    }

    /// Each slice's angles and centre, in order.
    fn slice_angles(&self, frame: &PieFrame) -> impl Iterator<Item = SliceAngles> + '_ {
        let mut angle = self.start_angle;
        let frame = *frame;
        self.slices.iter().map(move |s| {
            let span = s.value / frame.total * self.angle_span;
            let (start, end) = (angle, angle + span);
            angle = end;
            let mid = (start + end) * 0.5;
            let center = if s.is_exploded { polar(frame.center, frame.explode, mid) } else { frame.center };
            SliceAngles { start, end, mid, center }
        })
    }

    /// +1 when the slices go clockwise (`angle_span` >= 0), -1 when they go counter-clockwise.
    fn direction(&self) -> f64 {
        if self.angle_span < 0.0 {
            -1.0
        } else {
            1.0
        }
    }

    /// The angles of a slice's arc from `start` towards `end` into `angles` (cleared first): every
    /// `increment` degrees and the end. DIFFERENCES FROM .NET (deliberate, observed
    /// in `out_fixseries.txt`): with a NEGATIVE `angle_span` the arc goes
    /// counter-clockwise (.NET draws every slice as a line to the centre); an arc never sweeps more
    /// than 360 degrees (a slice of values that nearly cancel - [1, -0.9999] - took 3,600,004
    /// points in .NET and draws the full circle here) and never has more than
    /// [`MAX_ARC_STEPS`] steps. A slice that would sweep against the direction (a negative value)
    /// is only its end point, as in .NET.
    fn arc_angles(&self, start: f64, end: f64, increment: f64, angles: &mut Vec<f64>) {
        angles.clear();
        let d = self.direction();
        let sweep = (end - start) * d;
        if sweep > 0.0 && start.is_finite() {
            let clamped = sweep.min(360.0);
            let stop = if clamped < sweep { start + d * clamped } else { end };
            let increment = increment.max(clamped / MAX_ARC_STEPS as f64);
            // The angle is accumulated (as the .NET points come out of an accumulating loop) and
            // the loop is also bounded by its step count.
            let mut remaining = (clamped / increment).ceil() as usize + 1;
            let mut a = start;
            while remaining > 0 && if d > 0.0 { a < stop } else { a > stop } {
                angles.push(a);
                a += d * increment;
                remaining -= 1;
            }
            angles.push(stop);
        } else {
            angles.push(end);
        }
    }

    /// The index of the slice under a point, after layout.
    pub fn slice_at(&self, plot_area: PlotterRect, point: ScreenPoint) -> Option<usize> {
        let frame = self.frame(plot_area)?;
        for (i, a) in self.slice_angles(&frame).enumerate() {
            let d = point.distance_to(a.center);
            if d < frame.inner || d > frame.outer {
                continue;
            }
            let theta = (point.y - a.center.y).atan2(point.x - a.center.x).to_degrees();
            // A slice sweeps in the direction of `angle_span`; one that would sweep the other way
            // (a negative value) is not drawn and not hit (as .NET).
            let span = (a.end - a.start) * self.direction();
            if span <= 0.0 || span.is_nan() {
                continue;
            }
            let from_start = if self.direction() > 0.0 { theta - a.start } else { a.start - theta };
            if span >= 360.0 || from_start.rem_euclid(360.0) <= span {
                return Some(i);
            }
        }
        None
    }
}

impl Deref for PieSeries {
    type Target = SeriesCommon;
    fn deref(&self) -> &SeriesCommon {
        &self.series
    }
}

impl DerefMut for PieSeries {
    fn deref_mut(&mut self) -> &mut SeriesCommon {
        &mut self.series
    }
}

impl Series for PieSeries {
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

    /// The animation hook (`crate::animation`): the angle span and every slice's value (a transition re-apportions the slices).
    fn animated_values(&self) -> Option<crate::animation::AnimatedValues> {
        Some(crate::animation::AnimatedValues::new(vec![self.angle_span], vec![crate::animation::series_hooks::list_of(&self.slices, |s| [s.value])]))
    }

    fn animated_values_into(&self, out: &mut crate::animation::AnimatedValues) -> bool {
        crate::animation::series_hooks::shape_into(out, &[self.angle_span], 1);
        crate::animation::series_hooks::list_into(&self.slices, |s| [s.value], &mut out.lists[0]);
        true
    }

    fn set_animated_values(&mut self, values: &crate::animation::AnimatedValues) {
        if let Some(&span) = values.scalars.first() {
            self.angle_span = span;
        }
        crate::animation::series_hooks::write_list(values.lists.first(), 1, &mut self.slices, |s, r| s.value = r[0]);
    }

    /// The entrance: the slices sweep open from an angle span of 0.
    fn entrance_values(&self, values: &crate::animation::AnimatedValues) -> Option<crate::animation::AnimatedValues> {
        let mut start = values.clone();
        if let Some(span) = start.scalars.first_mut() {
            *span = 0.0;
        }
        Some(start)
    }

    /// A pie is not an XY series: no axes are resolved or created for it.
    fn is_xy_series(&self) -> bool {
        false
    }

    /// A pie puts nothing into axes.
    fn update_axis_max_min(&self, _sink: &mut AxisRangeSink<'_>) {}

    /// Each slice with an automatic fill takes the next colour of the cycle, in order.
    fn set_default_values(&mut self, cycle: &mut DefaultValueCycle<'_>) {
        for s in &mut self.slices {
            s.computed.actual_fill_color = if s.fill.is_automatic() { cycle.next_color() } else { s.fill };
        }
    }

    /// A pie is not clipped (observed).
    fn clipping_rect(&self, _ctx: &PlotContext<'_>) -> Option<PlotterRect> {
        None
    }

    fn render(&mut self, rc: &mut dyn RenderContext, ctx: &PlotContext<'_>) -> Result<(), PlotterError> {
        let Some(frame) = self.frame(ctx.plot_area) else { return Ok(()) };
        let d = &ctx.defaults;
        let e = &self.series.element;
        let font = e.actual_font(d);
        let size = e.actual_font_size(d);
        let text_color = e.actual_text_color(d);
        let mode = e.edge_rendering_mode;
        let increment = if self.angle_increment.is_finite() && self.angle_increment > 0.0 { self.angle_increment } else { 1.0 };
        let mut first_error = None;
        let mut points = std::mem::take(&mut self.computed.points);
        let mut angles = std::mem::take(&mut self.computed.angles);
        for (s, a) in self.slices.iter().zip(self.slice_angles(&frame)) {
            let SliceAngles { start, end, mid, center: c } = a;
            self.arc_angles(start, end, increment, &mut angles);
            points.clear();
            points.extend(angles.iter().map(|&a| polar(c, frame.outer, a)));
            if frame.inner == 0.0 && !s.is_exploded {
                points.push(c);
            } else {
                points.extend(angles.iter().rev().map(|&a| polar(c, frame.inner, a)));
            }
            points.push(points[0]);
            rc.draw_polygon(&points, s.computed.actual_fill_color, self.stroke, self.stroke_thickness, mode, None, LineJoin::Bevel);

            if !self.outside_label_format.is_empty() {
                match label_text(&self.outside_label_format, s, frame.total) {
                    Ok(text) => {
                        let p1 = polar(c, frame.outer + self.tick_distance, mid);
                        let p2 = polar(c, frame.outer + self.tick_distance + self.tick_radial_length, mid);
                        let right = p2.x > c.x;
                        let sign = if right { 1.0 } else { -1.0 };
                        let p3 = ScreenPoint::new(p2.x + sign * self.tick_horizontal_length, p2.y);
                        rc.draw_line(&[p1, p2, p3], text_color, 1.0, mode, None, LineJoin::Bevel);
                        let tp = ScreenPoint::new(p3.x + sign * self.tick_label_distance, p3.y);
                        let ha = if right { HorizontalAlignment::Left } else { HorizontalAlignment::Right };
                        rc.draw_text(tp, &text, text_color, font, size, e.font_weight, 0.0, ha, VerticalAlignment::Middle, None);
                    }
                    Err(err) => {
                        first_error.get_or_insert(err);
                    }
                }
            }
            if !self.inside_label_format.is_empty() {
                match label_text(&self.inside_label_format, s, frame.total) {
                    Ok(text) => {
                        let r = frame.inner + (frame.outer - frame.inner) * self.inside_label_position;
                        let p = polar(c, r, mid);
                        let rotation = if self.are_inside_labels_angled {
                            let m = mid.rem_euclid(360.0);
                            if m > 90.0 && m < 270.0 {
                                mid + 180.0
                            } else {
                                mid
                            }
                        } else {
                            0.0
                        };
                        let color = self.inside_label_color.get_actual_color(text_color);
                        rc.draw_text(p, &text, color, font, size, e.font_weight, rotation, HorizontalAlignment::Center, VerticalAlignment::Middle, None);
                    }
                    Err(err) => {
                        first_error.get_or_insert(err);
                    }
                }
            }
        }
        self.computed.points = points;
        self.computed.angles = angles;
        first_error.map_or(Ok(()), Err)
    }

    /// Nothing (observed: the legend shows a pie's title without a symbol).
    fn render_legend(&self, _rc: &mut dyn RenderContext, _legend_box: PlotterRect, _ctx: &PlotContext<'_>) {}

    /// The slice under the point (`interpolate` changes nothing): the position is the point, the
    /// item and index the slice's, the text the tracker format with `{0}` the series title, `{1}`
    /// the label, `{2}` the value, `{3}` the fraction.
    fn get_nearest_point(&self, ctx: &PlotContext<'_>, point: ScreenPoint, _interpolate: bool) -> Option<TrackerHitResult> {
        let i = self.slice_at(ctx.plot_area, point)?;
        let frame = self.frame(ctx.plot_area)?;
        let s = &self.slices[i];
        let fraction = s.value / frame.total;
        let text = format_composite(&self.series.tracker_format_string, &[&self.series.title.as_str(), &s.label.as_str(), &s.value, &fraction]).unwrap_or_else(|e| e.message().to_string());
        Some(TrackerHitResult { series: None, data_point: DataPoint::new(0.0, 0.0), item: Some(i), index: i as f64, position: point, text, line_extents: PlotterRect::default(), x_axis: None, y_axis: None })
    }
}
