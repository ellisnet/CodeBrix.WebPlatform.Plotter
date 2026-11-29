//! `VectorSeries` and `VectorItem`: a field of arrows, each coloured by value (C#
//! `VectorSeries`, `VectorItem`), as observed in the .NET library
//! (`out_vector.txt`).

use std::any::Any;
use std::fmt;
use std::ops::{Deref, DerefMut};

use super::grid_common::{color_axis_of, color_axis_title, overlaps, value_tracker_text, LABEL_REACH_EMS};
use crate::model::{PlotContext, TrackerHitResult};
use crate::rendering::RenderContext;
use crate::series::{AxisRangeSink, DefaultValueCycle, Series, SeriesCommon};
use crate::utilities::{format_number, FormatArgument};
use crate::{DataPoint, DataVector, HorizontalAlignment, LineJoin, LineStyle, PlotterColor, PlotterColors, PlotterError, PlotterRect, ScreenPoint, VerticalAlignment};

/// The tracker format of a vector series (C# `VectorSeries.DefaultTrackerFormatString`): title,
/// x axis title, x, y axis title, y, colour axis title (or "Value"), value, then the direction's
/// x (`{7}`) and y (`{8}`).
pub const VECTOR_SERIES_DEFAULT_TRACKER_FORMAT_STRING: &str = "{0}\n{1}: {2}\n{3}: {4}\n{5}: {6}\nΔ{1}: {7}\nΔ{3}: {8}";

/// An arrow of a vector series (C# `VectorItem`): where it starts, its direction and length in
/// data units, and a value for the colour axis.
///
/// ```
/// use codebrix_plotter::series::VectorItem;
/// use codebrix_plotter::{DataPoint, DataVector};
/// let v = VectorItem::new(DataPoint::new(1.0, 2.0), DataVector::new(3.0, 4.0), 5.0);
/// assert!(v.is_defined() && !VectorItem::UNDEFINED.is_defined());
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VectorItem {
    /// Where the vector starts (C# `Origin`).
    pub origin: DataPoint,
    /// The vector (C# `Direction`).
    pub direction: DataVector,
    /// The value for the colour axis (C# `Value`).
    pub value: f64,
}

impl VectorItem {
    /// The undefined item: every member NaN (C# `VectorItem.Undefined`).
    pub const UNDEFINED: VectorItem = VectorItem { origin: DataPoint { x: f64::NAN, y: f64::NAN }, direction: DataVector { x: f64::NAN, y: f64::NAN }, value: f64::NAN };

    /// An item (C# `new VectorItem(origin, direction, value)`).
    pub fn new(origin: DataPoint, direction: DataVector, value: f64) -> VectorItem {
        VectorItem { origin, direction, value }
    }

    /// True when no member is NaN (C# `IsDefined()`; observed: a NaN value makes the item
    /// undefined, though it is still drawn, in the invalid colour).
    pub fn is_defined(&self) -> bool {
        !(self.origin.x.is_nan() || self.origin.y.is_nan() || self.direction.x.is_nan() || self.direction.y.is_nan() || self.value.is_nan())
    }

    fn finite(&self) -> bool {
        self.origin.x.is_finite() && self.origin.y.is_finite() && self.direction.x.is_finite() && self.direction.y.is_finite()
    }
}

/// A field of arrows (C# `VectorSeries`).
///
/// ```
/// use codebrix_plotter::series::{VectorItem, VectorSeries};
/// use codebrix_plotter::{DataPoint, DataVector, PlotModel};
/// let mut model = PlotModel::new();
/// model.series.push(VectorSeries::from_items((0..5).map(|i| VectorItem::new(DataPoint::new(i as f64, 0.0), DataVector::new(0.5, 0.2 * i as f64), i as f64))));
/// model.update(true);
/// assert!(model.get_last_plot_error().is_none());
/// ```
///
/// THE ARROW (observed): the shaft runs from `origin - arrow_start_position * direction` to
/// `origin + (1 - arrow_start_position) * direction` (so 0 starts at the origin, 1 ends there,
/// 0.5 centres the arrow on it). The head is a filled polygon: its tip lies
/// `(1 - arrow_head_position) * arrow_head_length * stroke_thickness` screen units beyond the
/// shaft's end, it is `arrow_head_length * stroke_thickness` long and `2 * arrow_head_width *
/// stroke_thickness` wide, and `arrow_veeness * stroke_thickness` pulls its back corners
/// further back (a "V"); the shaft stops where the head starts (a vector shorter than its head draws an empty shaft and the whole head, observed). Drawn per item: the shaft
/// (`draw_line`, the series' style, thickness and join), the head (`draw_polygon`), then the
/// label (`label_font_size` > 0: the value in `label_format_string`, a .NET number format, at
/// `arrow_label_position` of the way along the shaft, in the series' text colour, font size
/// `label_font_size`).
///
/// COLOURS: through the colour axis (`color_axis_key`, else the model's first colour axis) when
/// the model has one (a NaN value takes its invalid colour), else the series' `color` (Automatic:
/// the next colour of the model's cycle). A selected series is drawn in the selection colour.
/// `start_point` and `minimum_segment_length` are kept as members; they had no visible effect in
/// .NET and have none here.
///
/// DIFFERENCES FROM .NET (deliberate): with `arrow_head_position` < 1 the shaft ends at the
/// head (.NET sometimes runs it to the end and back); items with a coordinate that is not finite,
/// or with no length on screen, are not drawn; a NaN value does not make `min_value` NaN; the
/// tracker's result names the item (.NET: none, index -1).
#[derive(Clone)]
pub struct VectorSeries {
    /// The members every series has (the series dereferences to them).
    pub series: SeriesCommon,
    /// The arrows (C# `Items`; `ItemsSource` + `Mapping` are replaced by filling this).
    pub items: Vec<VectorItem>,
    /// The arrows' colour without a colour axis; Automatic for the next colour of the model's
    /// cycle (C# `Color`).
    pub color: PlotterColor,
    /// The shaft's thickness, also the unit of the head's size (C# `StrokeThickness`, 2).
    pub stroke_thickness: f64,
    /// Kept for parity; no effect (C# `MinimumSegmentLength`, 2).
    pub minimum_segment_length: f64,
    /// The shaft's line style; Automatic for the cycle's style (C# `LineStyle`, Solid).
    pub line_style: LineStyle,
    /// The shaft's line join (C# `LineJoin`, Miter).
    pub line_join: LineJoin,
    /// The head's length in units of the stroke thickness (C# `ArrowHeadLength`, 3).
    pub arrow_head_length: f64,
    /// The head's half width in units of the stroke thickness (C# `ArrowHeadWidth`, 2).
    pub arrow_head_width: f64,
    /// Where the head sits at the vector's end: 1 puts the tip on the end, 0 puts the head's back
    /// there (the tip one head length beyond); in between the tip lies `(1 - position)` head
    /// lengths beyond the end (C# `ArrowHeadPosition`, 1).
    pub arrow_head_position: f64,
    /// How far the head's back corners are pulled back, in units of the stroke thickness (C#
    /// `ArrowVeeness`, 0).
    pub arrow_veeness: f64,
    /// Where the arrow starts relative to the origin, as a fraction of the vector (C#
    /// `ArrowStartPosition`, 0).
    pub arrow_start_position: f64,
    /// Where the label sits along the shaft, 0 at its start, 1 at its end (C#
    /// `ArrowLabelPosition`, 0).
    pub arrow_label_position: f64,
    /// Kept for parity; no effect (C# `StartPoint`, (0, 0)).
    pub start_point: DataPoint,
    /// The key of the colour axis; empty for the model's first colour axis (C# `ColorAxisKey`).
    pub color_axis_key: String,
    /// The .NET number format of the labels (C# `LabelFormatString`, "0.00").
    pub label_format_string: String,
    /// The labels' font size; 0 for none (C# `LabelFontSize`, 0).
    pub label_font_size: f64,
    /// Kept for parity: the tracker always reports the nearest origin (C#
    /// `CanTrackerInterpolatePoints`, false).
    pub can_tracker_interpolate_points: bool,
    /// What the series computed (read it through the getters).
    pub computed: VectorSeriesComputed,
}

/// What a vector series computes: its actual colour and line style, its value range and its
/// colour axis.
#[derive(Clone, Debug, Default)]
pub struct VectorSeriesComputed {
    pub(crate) actual_color: PlotterColor,
    pub(crate) actual_line_style: LineStyle,
    pub(crate) min_value: f64,
    pub(crate) max_value: f64,
    pub(crate) color_axis: Option<usize>,
    points: Vec<ScreenPoint>,
}

impl Default for VectorSeries {
    fn default() -> VectorSeries {
        VectorSeries {
            series: SeriesCommon { tracker_format_string: VECTOR_SERIES_DEFAULT_TRACKER_FORMAT_STRING.into(), ..SeriesCommon::default() },
            items: Vec::new(),
            color: PlotterColors::AUTOMATIC,
            stroke_thickness: 2.0,
            minimum_segment_length: 2.0,
            line_style: LineStyle::Solid,
            line_join: LineJoin::Miter,
            arrow_head_length: 3.0,
            arrow_head_width: 2.0,
            arrow_head_position: 1.0,
            arrow_veeness: 0.0,
            arrow_start_position: 0.0,
            arrow_label_position: 0.0,
            start_point: DataPoint::new(0.0, 0.0),
            color_axis_key: String::new(),
            label_format_string: "0.00".into(),
            label_font_size: 0.0,
            can_tracker_interpolate_points: false,
            computed: VectorSeriesComputed { min_value: f64::NAN, max_value: f64::NAN, ..Default::default() },
        }
    }
}

impl fmt::Debug for VectorSeries {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("VectorSeries").field("series", &self.series).field("items", &self.items.len()).field("color", &self.color).field("color_axis_key", &self.color_axis_key).finish_non_exhaustive()
    }
}

impl Deref for VectorSeries {
    type Target = SeriesCommon;
    fn deref(&self) -> &SeriesCommon {
        &self.series
    }
}

impl DerefMut for VectorSeries {
    fn deref_mut(&mut self) -> &mut SeriesCommon {
        &mut self.series
    }
}

impl VectorSeries {
    /// A vector series of items, everything else default.
    pub fn from_items(items: impl IntoIterator<Item = VectorItem>) -> VectorSeries {
        VectorSeries { items: items.into_iter().collect(), ..Default::default() }
    }

    /// The colour drawn without a colour axis, after `update` (the C# series keeps it hidden).
    pub fn actual_color(&self) -> PlotterColor {
        self.computed.actual_color
    }

    /// The line style drawn, after `update` (C# `ActualLineStyle`).
    pub fn actual_line_style(&self) -> LineStyle {
        self.computed.actual_line_style
    }

    /// The smallest finite value of the items (C# `MinValue`), after `update`.
    pub fn min_value(&self) -> f64 {
        self.computed.min_value
    }

    /// The largest finite value of the items (C# `MaxValue`), after `update`.
    pub fn max_value(&self) -> f64 {
        self.computed.max_value
    }

    /// The colour axis used at the last render (index into `model.axes`) (C# `ColorAxis`).
    pub fn color_axis_index(&self) -> Option<usize> {
        self.computed.color_axis
    }

    /// The start and end of an item's shaft in data units.
    fn ends(&self, v: &VectorItem) -> (DataPoint, DataPoint) {
        let s = self.arrow_start_position;
        let (o, d) = (v.origin, v.direction);
        (DataPoint::new(o.x - s * d.x, o.y - s * d.y), DataPoint::new(o.x + (1.0 - s) * d.x, o.y + (1.0 - s) * d.y))
    }
}

impl Series for VectorSeries {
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

    fn update_max_min(&mut self) {
        let pts: Vec<DataPoint> = self.items.iter().filter(|v| v.finite()).flat_map(|v| {
            let (a, b) = self.ends(v);
            [a, b]
        }).collect();
        self.series.set_data_extent_from_points(pts.iter());
        let (mut lo, mut hi) = (f64::NAN, f64::NAN);
        for v in self.items.iter().map(|v| v.value).filter(|v| v.is_finite()) {
            lo = if lo.is_nan() { v } else { lo.min(v) };
            hi = if hi.is_nan() { v } else { hi.max(v) };
        }
        self.computed.min_value = lo;
        self.computed.max_value = hi;
    }

    fn update_axis_max_min(&self, sink: &mut AxisRangeSink<'_>) {
        let c = &self.series;
        for v in self.items.iter().filter(|v| v.finite()) {
            let (a, b) = self.ends(v);
            for p in [a, b] {
                sink.include(c.x_axis_index(), p.x);
                sink.include(c.y_axis_index(), p.y);
            }
        }
        if let Ok(Some(ci)) = crate::axes::find_color_axis(sink.axes(), &self.color_axis_key) {
            sink.include_range(Some(ci), self.computed.min_value, self.computed.max_value);
        }
    }

    /// Takes the automatic colour (and line style) from the cycle (observed: every vector series
    /// takes one colour, with or without a colour axis).
    fn set_default_values(&mut self, cycle: &mut DefaultValueCycle<'_>) {
        self.computed.actual_color = if self.color.is_automatic() { cycle.next_color() } else { self.color };
        self.computed.actual_line_style = if self.line_style == LineStyle::Automatic { cycle.current_line_style() } else { self.line_style };
    }

    fn render(&mut self, rc: &mut dyn RenderContext, ctx: &PlotContext<'_>) -> Result<(), PlotterError> {
        let (Some(x), Some(y)) = (ctx.axis(self.series.x_axis_index()), ctx.axis(self.series.y_axis_index())) else {
            return Err(PlotterError::new("a vector series was rendered without its axes; call model.update(true) after changing the model"));
        };
        let color_axis = color_axis_of(ctx, &self.color_axis_key)?;
        self.computed.color_axis = color_axis.map(|(i, _, _)| i);
        let d = &ctx.defaults;
        let e = &self.series.element;
        let t = self.stroke_thickness;
        let dash = self.computed.actual_line_style.dash_array();
        let mode = e.edge_rendering_mode;
        let (head_length, half_width, vee) = (self.arrow_head_length * t, self.arrow_head_width * t, self.arrow_veeness * t);
        let mut error = None;
        let mut points = std::mem::take(&mut self.computed.points);
        // Bounded work: an arrow that cannot reach the clip is not drawn, a label whose anchor is
        // far outside it is not formatted (both would be invisible).
        let clip = ctx.clipping_rect(self.series.x_axis_index(), self.series.y_axis_index());
        let head_reach = head_length.abs() + vee.abs() + half_width.abs() + t.abs() + 1.0;
        let label_reach = self.label_font_size.abs() * LABEL_REACH_EMS + 1.0;
        for v in &self.items {
            if !v.finite() {
                continue;
            }
            let (a, b) = self.ends(v);
            if !(x.is_valid_value(a.x) && x.is_valid_value(b.x) && y.is_valid_value(a.y) && y.is_valid_value(b.y)) {
                continue;
            }
            let (ps, pe) = (x.transform_xy(a.x, a.y, y), x.transform_xy(b.x, b.y, y));
            let (dx, dy) = (pe.x - ps.x, pe.y - ps.y);
            let length = (dx * dx + dy * dy).sqrt();
            if length.is_nan() || length <= 0.0 || !length.is_finite() {
                continue;
            }
            if clip.is_some_and(|c| !overlaps(&c.inflate(head_reach, head_reach), &PlotterRect::from_points(ps, pe))) {
                continue;
            }
            let (ux, uy) = (dx / length, dy / length);
            let (nx, ny) = (-uy, ux);
            let base = color_axis.map_or(self.computed.actual_color, |(_, _, c)| c.get_color(v.value));
            let color = e.selectable_color(base, d);
            let back = (1.0 - self.arrow_head_position) * head_length;
            let tip = ScreenPoint::new(pe.x + back * ux, pe.y + back * uy);
            let inner = ScreenPoint::new(tip.x - head_length * ux, tip.y - head_length * uy);
            let corner = |s: f64| ScreenPoint::new(tip.x - (head_length + vee) * ux + s * half_width * nx, tip.y - (head_length + vee) * uy + s * half_width * ny);
            points.clear();
            // A vector shorter than its head has no shaft: the head still ends at the tip
            // (observed: .NET draws an empty line, the shaft would point backwards).
            if (inner.x - ps.x) * ux + (inner.y - ps.y) * uy >= 0.0 {
                points.extend_from_slice(&[ps, inner]);
            }
            rc.draw_line(&points, color, t, mode, dash, self.line_join);
            points.clear();
            points.extend_from_slice(&[corner(1.0), tip, corner(-1.0), inner]);
            rc.draw_polygon(&points, color, PlotterColors::UNDEFINED, 0.0, mode, None, LineJoin::Miter);
            let label_at = ScreenPoint::new(ps.x + self.arrow_label_position * dx, ps.y + self.arrow_label_position * dy);
            if self.label_font_size > 0.0 && clip.is_none_or(|c| c.inflate(label_reach, label_reach).contains(label_at.x, label_at.y)) {
                let text = match format_number(v.value, &self.label_format_string) {
                    Ok(s) => s,
                    Err(err) => {
                        error.get_or_insert(err);
                        format_number(v.value, "").unwrap_or_default()
                    }
                };
                rc.draw_text(label_at, &text, e.actual_text_color(d), e.actual_font(d), self.label_font_size, e.font_weight, 0.0, HorizontalAlignment::Center, VerticalAlignment::Middle, None);
            }
        }
        self.computed.points = points;
        match error {
            Some(e) => Err(PlotterError::new(format!("vector series label_format_string: {}", e.message()))),
            None => Ok(()),
        }
    }

    /// The item whose origin is nearest the point on screen (C# `GetNearestPoint`; observed:
    /// the origin, whether interpolating or not).
    fn get_nearest_point(&self, ctx: &PlotContext<'_>, point: ScreenPoint, _interpolate: bool) -> Option<TrackerHitResult> {
        let c = &self.series;
        let (xi, yi) = (c.x_axis_index(), c.y_axis_index());
        let (x, y) = (ctx.axis(xi)?, ctx.axis(yi)?);
        let candidates = self.items.iter().enumerate().filter(|(_, v)| v.finite() && x.is_valid_value(v.origin.x) && y.is_valid_value(v.origin.y)).map(|(i, v)| (i, x.transform_xy(v.origin.x, v.origin.y, y)));
        let (i, _) = super::super::tracking::nearest_index(candidates, point)?;
        let v = &self.items[i];
        let color_axis = crate::axes::find_color_axis(ctx.axes, &self.color_axis_key).ok().flatten().and_then(|k| ctx.axis(Some(k)));
        let extra: [&dyn FormatArgument; 2] = [&v.direction.x, &v.direction.y];
        let text = value_tracker_text(c, x, y, color_axis_title(color_axis), v.origin, v.value, &extra);
        Some(TrackerHitResult { series: None, data_point: v.origin, item: Some(i), index: i as f64, position: x.transform_xy(v.origin.x, v.origin.y, y), text, line_extents: PlotterRect::default(), x_axis: xi, y_axis: yi })
    }
}
