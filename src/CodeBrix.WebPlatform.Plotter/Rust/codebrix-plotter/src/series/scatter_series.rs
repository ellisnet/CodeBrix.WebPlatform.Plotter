//! `ScatterSeries` and `ScatterPoint`: markers at points, sized per point and coloured by value
//! through a colour axis (C# `ScatterSeries`, `ScatterSeries<T>`, `ScatterPoint`), as observed in
//! the .NET library (`out_scatter.txt`, `out_tracker.txt`,
//! `out_legendsym.txt`).

use std::any::Any;
use std::collections::HashSet;
use std::fmt;
use std::ops::{Deref, DerefMut};

use super::line_series_render::{custom_outline_error, draw_point_label};
use super::tracking::{axis_title_or, format_item, hit_result, nearest_index};
use super::{AxisRangeSink, DefaultValueCycle, Series, SeriesCommon};
use crate::axes::find_color_axis;
use crate::model::{ElementTag, PlotContext, TrackerHitResult};
use crate::rendering::{draw_marker, draw_markers, marker_stroke_for, MarkerBuffers, MarkerSizes, MarkerStyle, RenderContext};
use crate::utilities::FormatArgument;
use crate::{DataPoint, MarkerType, PlotterColor, PlotterColors, PlotterError, PlotterRect, ScreenPoint};

/// A point of a scatter series (C# `ScatterPoint`): a position, a marker size, a value for the
/// colour axis and an application tag.
///
/// ```
/// use codebrix_plotter::series::ScatterPoint;
/// let p = ScatterPoint::new(1.0, 2.0).with_size(6.0).with_value(0.2);
/// assert_eq!((p.x, p.y, p.size, p.value), (1.0, 2.0, 6.0, 0.2));
/// ```
#[derive(Clone, Debug)]
pub struct ScatterPoint {
    /// The x value (C# `X`).
    pub x: f64,
    /// The y value (C# `Y`).
    pub y: f64,
    /// The marker size of this point; NaN for the series' `marker_size` (C# `Size`).
    pub size: f64,
    /// The value the colour axis maps to the marker's colour; NaN for the series' marker fill (C#
    /// `Value`).
    pub value: f64,
    /// The application's own value (C# `Tag`).
    pub tag: Option<ElementTag>,
}

impl ScatterPoint {
    /// A point at (x, y) with the series' marker size and fill (C# `new ScatterPoint(x, y)`).
    pub fn new(x: f64, y: f64) -> ScatterPoint {
        ScatterPoint { x, y, size: f64::NAN, value: f64::NAN, tag: None }
    }

    /// The point with a marker size of its own (C# `size` argument).
    pub fn with_size(mut self, size: f64) -> ScatterPoint {
        self.size = size;
        self
    }

    /// The point with a value for the colour axis (C# `value` argument).
    pub fn with_value(mut self, value: f64) -> ScatterPoint {
        self.value = value;
        self
    }

    /// The point with an application tag (C# `tag` argument).
    pub fn with_tag(mut self, tag: ElementTag) -> ScatterPoint {
        self.tag = Some(tag);
        self
    }
}

/// Markers at points (C# `ScatterSeries`).
///
/// ```
/// use codebrix_plotter::axes::{AxisPosition, LinearAxis, LinearColorAxis};
/// use codebrix_plotter::series::{ScatterPoint, ScatterSeries};
/// use codebrix_plotter::{MarkerType, PlotModel, PlotterPalettes};
/// let mut model = PlotModel::new();
/// model.axes.push(LinearAxis::new(AxisPosition::Bottom));
/// model.axes.push(LinearAxis::new(AxisPosition::Left));
/// let mut colors = LinearColorAxis::new(AxisPosition::Right, PlotterPalettes::viridis(256));
/// colors.key = "colors".into();
/// model.axes.push(colors);
/// model.series.push(ScatterSeries {
///     marker_type: MarkerType::Circle,
///     color_axis_key: "colors".into(),
///     points: vec![ScatterPoint::new(1.0, 2.0).with_size(6.0).with_value(0.2), ScatterPoint::new(2.0, 4.0).with_size(12.0).with_value(0.9)],
///     ..Default::default()
/// });
/// model.update(true);
/// ```
///
/// DRAWING (observed): one batched marker call per colour - with a colour axis (`color_axis_key`,
/// or with an empty key the model's first colour axis) the points are grouped by palette colour
/// in palette order, each group in data order; without one, all points in the series' marker
/// fill. A point whose x or y its axis cannot show is skipped. With `bin_size` > 0, of the points
/// of one colour that fall into the same screen cell of `bin_size` units only the first is drawn
/// (the cells start at the top left corner of the data's screen rectangle). Then the point
/// labels (`{0}` x, `{1}` y; also `{X}`, `{Y}`, `{Size}`, `{Value}`), each only when its anchor -
/// `label_margin` above the point - lies inside the series' clip (as .NET). The tracker text takes
/// `{0}` the title, `{1}` / `{3}` the axis titles (else "X" / "Y"), `{2}` / `{4}` x and y, `{5}`
/// the colour axis' title (else "Value") and `{6}` the point's value (empty without one).
/// SELECTION (observed): a selected series draws all its markers, a series with selected points
/// (`select_item`) those points, in the model's selection colour (fill and stroke), after the
/// others.
///
/// DIFFERENCES FROM .NET (deliberate): a point WITHOUT a value (NaN) is drawn in the series'
/// marker fill even when a colour axis is used, as the .NET documentation describes (.NET was
/// observed to leave such points out); infinite coordinates do not count in the data extent;
/// Cross, Plus and Star markers with the automatic stroke are drawn in the marker colour
/// (a deliberate difference).
#[derive(Clone)]
pub struct ScatterSeries {
    /// The members every series has (the series dereferences to them).
    pub series: SeriesCommon,
    /// The points (C# `Points`).
    pub points: Vec<ScatterPoint>,
    /// The marker shape (C# `MarkerType`, Square).
    pub marker_type: MarkerType,
    /// The outline of a Custom marker (C# `MarkerOutline`).
    pub marker_outline: Vec<ScreenPoint>,
    /// The marker size of points without one (C# `MarkerSize`, 5).
    pub marker_size: f64,
    /// The marker fill; Automatic for the next colour of the model's cycle (C# `MarkerFill`).
    pub marker_fill: PlotterColor,
    /// The marker outline colour (C# `MarkerStroke`, Automatic: none on filled markers, the
    /// marker colour on Cross, Plus and Star).
    pub marker_stroke: PlotterColor,
    /// The marker outline thickness (C# `MarkerStrokeThickness`, 1).
    pub marker_stroke_thickness: f64,
    /// The key of the colour axis that colours the points by value; empty for the model's first
    /// colour axis, if any (C# `ColorAxisKey`).
    pub color_axis_key: String,
    /// The screen cell size of the binning; 0 (the default) draws every point (C# `BinSize`).
    pub bin_size: i32,
    /// The composite format of the point labels; empty for none (C# `LabelFormatString`).
    pub label_format_string: String,
    /// The distance between a point and its label (C# `LabelMargin`, 6).
    pub label_margin: f64,
    /// What the series computed (read it through the getters).
    pub computed: ScatterSeriesComputed,
}

/// What a scatter series computes: its actual fill, its value range, its colour axis and its
/// drawing buffers.
#[derive(Clone, Debug, Default)]
pub struct ScatterSeriesComputed {
    actual_marker_fill_color: PlotterColor,
    min_value: f64,
    max_value: f64,
    color_axis: Option<usize>,
    entries: Vec<(i64, usize, ScreenPoint, f64)>,
    ranks: std::collections::HashMap<i64, i64>,
    groups: Vec<i64>,
    bins: HashSet<(i64, i64, i64)>,
    points: Vec<ScreenPoint>,
    sizes: Vec<f64>,
    markers: MarkerBuffers,
}

impl Default for ScatterSeries {
    fn default() -> ScatterSeries {
        ScatterSeries {
            series: SeriesCommon::default(),
            points: Vec::new(),
            marker_type: MarkerType::Square,
            marker_outline: Vec::new(),
            marker_size: 5.0,
            marker_fill: PlotterColors::AUTOMATIC,
            marker_stroke: PlotterColors::AUTOMATIC,
            marker_stroke_thickness: 1.0,
            color_axis_key: String::new(),
            bin_size: 0,
            label_format_string: String::new(),
            label_margin: 6.0,
            computed: ScatterSeriesComputed { min_value: f64::NAN, max_value: f64::NAN, ..Default::default() },
        }
    }
}

impl fmt::Debug for ScatterSeries {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ScatterSeries")
            .field("series", &self.series)
            .field("points", &self.points.len())
            .field("marker_type", &self.marker_type)
            .field("marker_size", &self.marker_size)
            .field("color_axis_key", &self.color_axis_key)
            .field("bin_size", &self.bin_size)
            .finish_non_exhaustive()
    }
}

impl Deref for ScatterSeries {
    type Target = SeriesCommon;
    fn deref(&self) -> &SeriesCommon {
        &self.series
    }
}

impl DerefMut for ScatterSeries {
    fn deref_mut(&mut self) -> &mut SeriesCommon {
        &mut self.series
    }
}

/// The group of points that have no colour from the colour axis.
const PLAIN_GROUP: i64 = i64::MIN;

/// The group of the selected points (drawn last, in the selection colour).
const SELECTED_GROUP: i64 = i64::MAX;

impl ScatterSeries {
    /// A scatter series of points, everything else default.
    pub fn from_points(points: impl IntoIterator<Item = ScatterPoint>) -> ScatterSeries {
        ScatterSeries { points: points.into_iter().collect(), ..Default::default() }
    }

    /// The marker fill drawn, after `update` (C# `ActualMarkerFillColor`).
    pub fn actual_marker_fill_color(&self) -> PlotterColor {
        self.computed.actual_marker_fill_color
    }

    /// The smallest value of the points, NaN for none (C# `MinValue`).
    pub fn min_value(&self) -> f64 {
        self.computed.min_value
    }

    /// The largest value of the points, NaN for none (C# `MaxValue`).
    pub fn max_value(&self) -> f64 {
        self.computed.max_value
    }

    /// The colour axis used at the last render (index into `model.axes`) (C# `ColorAxis`).
    pub fn color_axis_index(&self) -> Option<usize> {
        self.computed.color_axis
    }

    fn named(p: &ScatterPoint) -> [(&'static str, &dyn FormatArgument); 4] {
        [("X", &p.x), ("Y", &p.y), ("Size", &p.size), ("Value", &p.value)]
    }
}

impl Series for ScatterSeries {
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

    /// The animation hook (`crate::animation`): the marker size and every point's x, y, size and value.
    fn animated_values(&self) -> Option<crate::animation::AnimatedValues> {
        Some(crate::animation::AnimatedValues::new(vec![self.marker_size], vec![crate::animation::series_hooks::list_of(&self.points, |p| [p.x, p.y, p.size, p.value])]))
    }

    fn animated_values_into(&self, out: &mut crate::animation::AnimatedValues) -> bool {
        crate::animation::series_hooks::shape_into(out, &[self.marker_size], 1);
        crate::animation::series_hooks::list_into(&self.points, |p| [p.x, p.y, p.size, p.value], &mut out.lists[0]);
        true
    }

    fn set_animated_values(&mut self, values: &crate::animation::AnimatedValues) {
        if let Some(&size) = values.scalars.first() {
            self.marker_size = size;
        }
        crate::animation::series_hooks::write_list(values.lists.first(), 4, &mut self.points, |p, r| {
            p.x = r[0];
            p.y = r[1];
            p.size = r[2];
            p.value = r[3];
        });
    }

    /// The entrance: every marker grows from size 0.
    fn entrance_values(&self, values: &crate::animation::AnimatedValues) -> Option<crate::animation::AnimatedValues> {
        let mut start = crate::animation::series_hooks::with_field(values, 0, 2, |_, r| if r[2].is_finite() { 0.0 } else { r[2] });
        start.scalars = vec![0.0; values.scalars.len()];
        Some(start)
    }

    fn update_max_min(&mut self) {
        // No list of points is made (a data transition calls this at every frame).
        self.series.set_data_extent_from_xy(self.points.iter().map(|p| (p.x, p.y)));
        let (mut lo, mut hi) = (f64::NAN, f64::NAN);
        for p in self.points.iter().filter(|p| p.value.is_finite()) {
            lo = if lo.is_nan() { p.value } else { lo.min(p.value) };
            hi = if hi.is_nan() { p.value } else { hi.max(p.value) };
        }
        self.computed.min_value = lo;
        self.computed.max_value = hi;
    }

    fn update_axis_max_min(&self, sink: &mut AxisRangeSink<'_>) {
        let c = &self.series;
        // Each axis takes the values IT accepts (observed in .NET: a scatter point whose y a
        // filter rejects still widens the x axis - unlike a line series' point).
        sink.include_values(c.x_axis_index(), self.points.iter().map(|p| p.x));
        sink.include_values(c.y_axis_index(), self.points.iter().map(|p| p.y));
        if let Ok(Some(ci)) = find_color_axis(sink.axes(), &self.color_axis_key) {
            sink.include_range(Some(ci), self.computed.min_value, self.computed.max_value);
        }
    }

    fn set_default_values(&mut self, cycle: &mut DefaultValueCycle<'_>) {
        self.computed.actual_marker_fill_color = if self.marker_fill.is_automatic() { cycle.next_color() } else { self.marker_fill };
    }

    fn render(&mut self, rc: &mut dyn RenderContext, ctx: &PlotContext<'_>) -> Result<(), PlotterError> {
        let (Some(x), Some(y)) = (ctx.axis(self.series.computed.x_axis), ctx.axis(self.series.computed.y_axis)) else {
            return Err(PlotterError::new("a scatter series was rendered without its axes; call model.update(true) after changing the model"));
        };
        if self.marker_type == MarkerType::Custom && self.marker_outline.is_empty() {
            return Err(custom_outline_error());
        }
        let color_axis_index = find_color_axis(ctx.axes, &self.color_axis_key)?;
        self.computed.color_axis = color_axis_index;
        let color_axis = color_axis_index.and_then(|i| ctx.axis(Some(i))).and_then(|a| a.as_color_axis());
        let c = &mut self.computed;
        c.entries.clear();
        for (i, p) in self.points.iter().enumerate() {
            if !(x.is_valid_value(p.x) && y.is_valid_value(p.y)) {
                continue;
            }
            let group = match color_axis {
                Some(ca) if !p.value.is_nan() => ca.get_palette_index(p.value) as i64,
                _ => PLAIN_GROUP,
            };
            let size = if p.size.is_nan() { self.marker_size } else { p.size };
            c.entries.push((group, i, x.transform_xy(p.x, p.y, y), size));
        }
        if color_axis.is_some() {
            // One marker call per colour, the colours in the order they first appear in the
            // data (observed), each group's points in data order.
            c.ranks.clear();
            for e in c.entries.iter_mut() {
                let next = c.ranks.len() as i64;
                let rank = *c.ranks.entry(e.0).or_insert(next);
                e.0 = rank;
            }
            c.groups.clear();
            c.groups.resize(c.ranks.len(), 0);
            for (&g, &r) in &c.ranks {
                c.groups[r as usize] = g;
            }
            c.entries.sort_unstable_by_key(|e| (e.0, e.1));
        }
        // Selection (observed): a selected series draws all its markers, a series with selected
        // points those points, in the selection colour (fill and stroke), after the others.
        let selection_color = ctx.defaults.selection_color;
        if self.series.element.is_selected() {
            for e in c.entries.iter_mut() {
                if self.series.element.is_item_selected(e.1) {
                    e.0 = SELECTED_GROUP;
                }
            }
            c.entries.sort_by_key(|e| e.0 == SELECTED_GROUP);
        }
        let bin = self.bin_size as f64;
        let origin = {
            let s = &self.series;
            let (a, b) = (x.transform_xy(s.min_x(), s.min_y(), y), x.transform_xy(s.max_x(), s.max_y(), y));
            ScreenPoint::new(a.x.min(b.x), a.y.min(b.y))
        };
        c.bins.clear();
        let groups = &c.groups;
        let fill_of = |rank: i64| match color_axis.map(|ca| (ca, groups[rank as usize])) {
            Some((ca, g)) if g != PLAIN_GROUP => ca.get_color_by_index(g as i32),
            _ => c.actual_marker_fill_color,
        };
        let mut k = 0;
        while k < c.entries.len() {
            let group = c.entries[k].0;
            c.points.clear();
            c.sizes.clear();
            while k < c.entries.len() && c.entries[k].0 == group {
                let (_, _, p, s) = c.entries[k];
                k += 1;
                if self.bin_size > 0 && origin.x.is_finite() && origin.y.is_finite() {
                    let cell = (group, ((p.x - origin.x) / bin).floor() as i64, ((p.y - origin.y) / bin).floor() as i64);
                    if !c.bins.insert(cell) {
                        continue;
                    }
                }
                c.points.push(p);
                c.sizes.push(s);
            }
            let fill = if group == SELECTED_GROUP { selection_color } else { fill_of(group) };
            let style = MarkerStyle {
                marker_type: self.marker_type,
                outline: &self.marker_outline,
                fill,
                stroke: if group == SELECTED_GROUP { selection_color } else { marker_stroke_for(self.marker_type, self.marker_stroke, fill) },
                stroke_thickness: self.marker_stroke_thickness,
                edge_rendering_mode: self.series.element.edge_rendering_mode,
            };
            draw_markers(rc, &c.points, MarkerSizes::PerMarker(&c.sizes), &style, &mut c.markers);
        }
        if !self.label_format_string.is_empty() {
            // A label is drawn only when its anchor (the point moved up by the label margin) lies
            // inside the series' clip (observed, out_scatter.txt).
            let clip = ctx.clipping_rect(self.series.computed.x_axis, self.series.computed.y_axis);
            for p in &self.points {
                if !(x.is_valid_value(p.x) && y.is_valid_value(p.y)) {
                    continue;
                }
                let s = x.transform_xy(p.x, p.y, y);
                if clip.is_some_and(|r| !r.contains(s.x, s.y - self.label_margin)) {
                    continue;
                }
                let text = format_item(&self.label_format_string, &[&p.x, &p.y], &Self::named(p))?;
                draw_point_label(rc, ctx, &self.series, s, &text, self.label_margin);
            }
        }
        Ok(())
    }

    fn render_legend(&self, rc: &mut dyn RenderContext, legend_box: PlotterRect, _ctx: &PlotContext<'_>) {
        if self.marker_type == MarkerType::None {
            return;
        }
        let fill = self.computed.actual_marker_fill_color;
        let style = MarkerStyle {
            marker_type: self.marker_type,
            outline: &self.marker_outline,
            fill,
            stroke: marker_stroke_for(self.marker_type, self.marker_stroke, fill),
            stroke_thickness: self.marker_stroke_thickness,
            edge_rendering_mode: self.series.element.edge_rendering_mode,
        };
        draw_marker(rc, legend_box.center(), self.marker_size, &style, &mut MarkerBuffers::default());
    }

    /// The nearest point (C# `ScatterSeries.GetNearestPoint`): scatter points are never
    /// interpolated, so `interpolate` gives `None` (observed).
    fn get_nearest_point(&self, ctx: &PlotContext<'_>, point: ScreenPoint, interpolate: bool) -> Option<TrackerHitResult> {
        if interpolate {
            return None;
        }
        let c = &self.series;
        let (xi, yi) = (c.x_axis_index(), c.y_axis_index());
        let (x, y) = (ctx.axis(xi)?, ctx.axis(yi)?);
        let candidates = self.points.iter().enumerate().filter(|(_, p)| x.is_valid_value(p.x) && y.is_valid_value(p.y)).map(|(i, p)| (i, x.transform_xy(p.x, p.y, y)));
        let (i, _) = nearest_index(candidates, point)?;
        let p = &self.points[i];
        let dp = DataPoint::new(p.x, p.y);
        // {0} title, {1} x axis title or "X", {2} x, {3} y axis title or "Y", {4} y, {5} the colour
        // axis' title or "Value", {6} the value (empty without one) - observed
        // (out_scatter.txt).
        let color_title = find_color_axis(ctx.axes, &self.color_axis_key).ok().flatten().and_then(|ci| ctx.axis(Some(ci))).map_or("Value", |a| axis_title_or(a, "Value"));
        let (xv, yv) = (x.get_value(p.x), y.get_value(p.y));
        let value: &dyn FormatArgument = if p.value.is_nan() { &"" } else { &p.value };
        let args: [&dyn FormatArgument; 7] = [&c.title.as_str(), &axis_title_or(x, "X"), &*xv, &axis_title_or(y, "Y"), &*yv, &color_title, value];
        let named: [(&str, &dyn FormatArgument); 4] = [("X", &p.x), ("Y", &p.y), ("Size", &p.size), ("Value", &p.value)];
        let text = format_item(&c.tracker_format_string, &args, &named).unwrap_or_else(|e| e.message().to_string());
        Some(hit_result(ctx, xi, yi, dp, x.transform_xy(p.x, p.y, y), i as f64, Some(i), text))
    }
}
