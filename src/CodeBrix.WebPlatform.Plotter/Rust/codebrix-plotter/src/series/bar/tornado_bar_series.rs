//! `TornadoBarSeries` and `TornadoBarItem` (C# `TornadoBarSeries`, `TornadoBarItem`): per
//! category a minimum bar and a maximum bar spreading from a base value (a sensitivity chart).
//! Observed in the .NET library (the observation program, sections bs4draw, bs4track,
//! bs4legend, bs4probe):
//!
//! - not stacked: each tornado series has a slot of its own on its category axis;
//! - per item, in order: the minimum bar (base to minimum), the maximum bar (base to maximum),
//!   the minimum label, the maximum label; the base is the item's `base_value`, else the
//!   series'; an item whose minimum or maximum is not a number draws nothing;
//! - fills: the item's minimum / maximum colour, else the series' minimum / maximum fill (fixed
//!   colours by default, not the model's cycle); stroke colour and thickness; the series' edge
//!   mode or PreferSharpness;
//! - labels (`{0}` the bar's value) as the bar series places them, each bar growing from the base
//!   towards its value;
//! - the value extent is the smallest minimum and the largest maximum;
//! - the tracker hits the maximum bar, else the minimum bar under the point (a point on the base
//!   between them is the maximum's); text `{0}` the title, `{1}` the category axis' title (else
//!   "Category"), `{2}` the category label, `{3}` the value axis' title (else "Value"), `{4}` the
//!   bar's value; data point (category index, value).
//!
//! DIFFERENCES FROM .NET (deliberate): a selected series fills its bars with the selection colour
//! (.NET drew a selected tornado series unchanged); an empty label draws nothing; a tornado series
//! beside bar series on one category axis has a slot of its own and the bars sit next to it (.NET
//! counted the tornado's width but drew the bars over it); as for the bar series, an item that
//! draws nothing keeps the later items in their own categories (.NET shifted them).

use std::any::Any;
use std::ops::{Deref, DerefMut};

use super::bar_family::{bar_label_may_show, contains, bar_geometry, draw_bar_label, selected_fill, title_or, BarGeometry, BarLabelStyle};
use super::bar_layout::{BarItemRequest, BarLayout, BarLayoutParticipant};
use super::bar_series::LabelPlacement;
use crate::axes::Axis;
use crate::model::{PlotContext, TrackerHitResult};
use crate::rendering::RenderContext;
use crate::series::tracking::format_item;
use crate::series::{DefaultValueCycle, Series, SeriesCommon};
use crate::utilities::{format_composite, FormatArgument};
use crate::{DataPoint, EdgeRenderingMode, PlotterColor, PlotterColors, PlotterError, PlotterRect, ScreenPoint};

/// The tracker format of a tornado bar series (C# `TornadoBarSeries.DefaultTrackerFormatString`):
/// title, category axis title, category label, value axis title, value.
pub const TORNADO_BAR_SERIES_DEFAULT_TRACKER_FORMAT_STRING: &str = "{0}\n{1}: {2}\n{3}: {4}";

/// The default minimum fill of a tornado series (C# `MinimumFillColor`, observed #FF548AD1).
pub const TORNADO_DEFAULT_MINIMUM_FILL: PlotterColor = PlotterColor::from_argb(0xFF, 0x54, 0x8A, 0xD1);

/// The default maximum fill of a tornado series (C# `MaximumFillColor`, observed #FFD85255).
pub const TORNADO_DEFAULT_MAXIMUM_FILL: PlotterColor = PlotterColor::from_argb(0xFF, 0xD8, 0x52, 0x55);

/// One category of a tornado chart (C# `TornadoBarItem`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TornadoBarItem {
    /// The minimum (C# `Minimum`, NaN).
    pub minimum: f64,
    /// The maximum (C# `Maximum`, NaN).
    pub maximum: f64,
    /// Where both bars start; NaN for the series' `base_value` (C# `BaseValue`, NaN).
    pub base_value: f64,
    /// The minimum bar's own fill; Automatic for the series' (C# `MinimumColor`).
    pub minimum_color: PlotterColor,
    /// The maximum bar's own fill; Automatic for the series' (C# `MaximumColor`).
    pub maximum_color: PlotterColor,
    /// The category (C# `CategoryIndex`); -1 (the default) for the item's position.
    pub category_index: i32,
}

impl Default for TornadoBarItem {
    fn default() -> TornadoBarItem {
        TornadoBarItem { minimum: f64::NAN, maximum: f64::NAN, base_value: f64::NAN, minimum_color: PlotterColors::AUTOMATIC, maximum_color: PlotterColors::AUTOMATIC, category_index: -1 }
    }
}

impl TornadoBarItem {
    /// A minimum and a maximum from the series' base value, in the category of its position.
    pub fn new(minimum: f64, maximum: f64) -> TornadoBarItem {
        TornadoBarItem { minimum, maximum, ..TornadoBarItem::default() }
    }

    /// A minimum and a maximum from a base value of their own.
    pub fn with_base(minimum: f64, maximum: f64, base_value: f64) -> TornadoBarItem {
        TornadoBarItem { minimum, maximum, base_value, ..TornadoBarItem::default() }
    }
}

/// Minimum and maximum bars from a base value (C# `TornadoBarSeries`), transposable like the bar
/// series: the categories on the Left for the classic tornado.
///
/// ```
/// use codebrix_plotter::axes::{AxisPosition, CategoryAxis};
/// use codebrix_plotter::series::{TornadoBarItem, TornadoBarSeries};
/// use codebrix_plotter::PlotModel;
///
/// let mut model = PlotModel::new();
/// model.axes.push(CategoryAxis::with_labels(AxisPosition::Left, ["Price", "Volume"]));
/// model.series.push(TornadoBarSeries { base_value: 7.5, items: vec![TornadoBarItem::new(3.0, 12.0), TornadoBarItem::new(4.5, 10.0)], ..Default::default() });
/// model.update(true);
/// assert_eq!((model.series[0].common().min_x(), model.series[0].common().max_x()), (3.0, 12.0));
/// ```
#[derive(Clone, Debug)]
pub struct TornadoBarSeries {
    /// The members every series has (the series dereferences to them). The tracker format
    /// defaults to [`TORNADO_BAR_SERIES_DEFAULT_TRACKER_FORMAT_STRING`].
    pub series: SeriesCommon,
    /// The items, in category order (C# `Items`).
    pub items: Vec<TornadoBarItem>,
    /// The bar width, relative to the other series on the category axis (C# `BarWidth`, 1).
    pub bar_width: f64,
    /// Where the bars of items without a base of their own start (C# `BaseValue`, 0).
    pub base_value: f64,
    /// The fill of the minimum bars; Automatic for the next colour of the model's cycle (C#
    /// `MinimumFillColor`, [`TORNADO_DEFAULT_MINIMUM_FILL`]).
    pub minimum_fill_color: PlotterColor,
    /// The fill of the maximum bars; Automatic for the next colour of the model's cycle (C#
    /// `MaximumFillColor`, [`TORNADO_DEFAULT_MAXIMUM_FILL`]).
    pub maximum_fill_color: PlotterColor,
    /// The outline colour (C# `StrokeColor`, black).
    pub stroke_color: PlotterColor,
    /// The outline thickness (C# `StrokeThickness`, 1).
    pub stroke_thickness: f64,
    /// The composite format of the minimum labels, `{0}` the minimum; empty for none (C#
    /// `MinimumLabelFormatString`, `"{0}"`).
    pub minimum_label_format_string: String,
    /// The composite format of the maximum labels, `{0}` the maximum; empty for none (C#
    /// `MaximumLabelFormatString`, `"{0}"`).
    pub maximum_label_format_string: String,
    /// Where the labels go (C# `LabelPlacement`, Outside).
    pub label_placement: LabelPlacement,
    /// Screen units between a label and the bar's end or base (C# `LabelMargin`, 4).
    pub label_margin: f64,
    /// The labels' rotation in degrees (C# `LabelAngle`, 0).
    pub label_angle: f64,
    /// The labels' colour; Undefined or Automatic for the series' text colour (C# `LabelColor`).
    pub label_color: PlotterColor,
    /// What the series computed (read it through the getters).
    pub computed: TornadoBarSeriesComputed,
}

/// What a tornado bar series computes: its actual fills and the bar layout.
#[derive(Clone, Debug)]
pub struct TornadoBarSeriesComputed {
    pub(crate) actual_minimum_fill_color: PlotterColor,
    pub(crate) actual_maximum_fill_color: PlotterColor,
    pub(crate) layout: BarLayout,
}

impl Default for TornadoBarSeriesComputed {
    fn default() -> TornadoBarSeriesComputed {
        TornadoBarSeriesComputed { actual_minimum_fill_color: TORNADO_DEFAULT_MINIMUM_FILL, actual_maximum_fill_color: TORNADO_DEFAULT_MAXIMUM_FILL, layout: BarLayout::default() }
    }
}

impl Default for TornadoBarSeries {
    fn default() -> TornadoBarSeries {
        TornadoBarSeries {
            series: SeriesCommon { tracker_format_string: TORNADO_BAR_SERIES_DEFAULT_TRACKER_FORMAT_STRING.to_string(), ..SeriesCommon::default() },
            items: Vec::new(),
            bar_width: 1.0,
            base_value: 0.0,
            minimum_fill_color: TORNADO_DEFAULT_MINIMUM_FILL,
            maximum_fill_color: TORNADO_DEFAULT_MAXIMUM_FILL,
            stroke_color: PlotterColors::BLACK,
            stroke_thickness: 1.0,
            minimum_label_format_string: "{0}".to_string(),
            maximum_label_format_string: "{0}".to_string(),
            label_placement: LabelPlacement::Outside,
            label_margin: 4.0,
            label_angle: 0.0,
            label_color: PlotterColors::UNDEFINED,
            computed: TornadoBarSeriesComputed::default(),
        }
    }
}

impl Deref for TornadoBarSeries {
    type Target = SeriesCommon;
    fn deref(&self) -> &SeriesCommon {
        &self.series
    }
}

impl DerefMut for TornadoBarSeries {
    fn deref_mut(&mut self) -> &mut SeriesCommon {
        &mut self.series
    }
}

/// The two bars of a tornado item.
struct TornadoGeometry {
    minimum: BarGeometry,
    maximum: BarGeometry,
}

impl TornadoBarSeries {
    /// A tornado series of (minimum, maximum) pairs from the base value 0, everything else
    /// default.
    pub fn from_pairs(pairs: impl IntoIterator<Item = (f64, f64)>) -> TornadoBarSeries {
        TornadoBarSeries { items: pairs.into_iter().map(|(a, b)| TornadoBarItem::new(a, b)).collect(), ..Default::default() }
    }

    /// The minimum fill drawn, after `update` (C# `ActualMinimumFillColor`).
    pub fn actual_minimum_fill_color(&self) -> PlotterColor {
        self.computed.actual_minimum_fill_color
    }

    /// The maximum fill drawn, after `update` (C# `ActualMaximumFillColor`).
    pub fn actual_maximum_fill_color(&self) -> PlotterColor {
        self.computed.actual_maximum_fill_color
    }

    /// The bar layout the model computed for the series.
    pub fn layout(&self) -> &BarLayout {
        &self.computed.layout
    }

    /// The base the bars of an item start at: its own, else the series'.
    pub fn item_base_value(&self, item: &TornadoBarItem) -> f64 {
        if item.base_value.is_nan() {
            self.base_value
        } else {
            item.base_value
        }
    }

    fn geometry(&self, index: usize, x: &dyn Axis, y: &dyn Axis) -> Option<TornadoGeometry> {
        let item = self.items.get(index)?;
        let p = self.computed.layout.placement(index)?;
        if !item.minimum.is_finite() || !item.maximum.is_finite() {
            return None;
        }
        let base = self.item_base_value(item);
        Some(TornadoGeometry { minimum: bar_geometry(x, y, p, base, item.minimum)?, maximum: bar_geometry(x, y, p, base, item.maximum)? })
    }

    /// The rectangles of item `index` on the screen (minimum bar, maximum bar), after layout.
    pub fn item_rectangles(&self, ctx: &PlotContext<'_>, index: usize) -> Option<(PlotterRect, PlotterRect)> {
        let (x, y) = (ctx.axis(self.series.computed.x_axis)?, ctx.axis(self.series.computed.y_axis)?);
        self.geometry(index, x, y).map(|g| (g.minimum.rect, g.maximum.rect))
    }
}

impl BarLayoutParticipant for TornadoBarSeries {
    fn bar_width(&self) -> f64 {
        self.bar_width
    }

    fn base_value(&self) -> f64 {
        self.base_value
    }

    fn bar_items(&self, out: &mut Vec<BarItemRequest>) {
        out.extend(self.items.iter().map(|it| BarItemRequest { category_index: it.category_index, stack_value: f64::NAN }));
    }

    fn bar_layout_mut(&mut self) -> &mut BarLayout {
        &mut self.computed.layout
    }
}

impl Series for TornadoBarSeries {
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

    /// The animation hook (`crate::animation`): every item's minimum and maximum.
    fn animated_values(&self) -> Option<crate::animation::AnimatedValues> {
        Some(crate::animation::AnimatedValues::of_list(crate::animation::series_hooks::list_of(&self.items, |b| [b.minimum, b.maximum])))
    }

    fn animated_values_into(&self, out: &mut crate::animation::AnimatedValues) -> bool {
        crate::animation::series_hooks::shape_into(out, &[], 1);
        crate::animation::series_hooks::list_into(&self.items, |b| [b.minimum, b.maximum], &mut out.lists[0]);
        true
    }

    fn set_animated_values(&mut self, values: &crate::animation::AnimatedValues) {
        crate::animation::series_hooks::write_list(values.lists.first(), 2, &mut self.items, |b, r| {
            b.minimum = r[0];
            b.maximum = r[1];
        });
    }

    /// The entrance: both bars of every item grow from its base.
    fn entrance_values(&self, values: &crate::animation::AnimatedValues) -> Option<crate::animation::AnimatedValues> {
        let base = |i: usize| self.items.get(i).map_or(self.base_value, |item| self.item_base_value(item));
        let start = crate::animation::series_hooks::with_field(values, 0, 0, |i, _| base(i));
        Some(crate::animation::series_hooks::with_field(&start, 0, 1, |i, _| base(i)))
    }

    fn as_bar_layout_participant(&self) -> Option<&dyn BarLayoutParticipant> {
        Some(self)
    }

    fn as_bar_layout_participant_mut(&mut self) -> Option<&mut dyn BarLayoutParticipant> {
        Some(self)
    }

    /// The value extent: the smallest minimum and the largest maximum (observed; the base is not
    /// included).
    fn update_max_min(&mut self) {
        let lo = self.items.iter().map(|it| it.minimum).filter(|v| v.is_finite()).fold(f64::NAN, f64::min);
        let hi = self.items.iter().map(|it| it.maximum).filter(|v| v.is_finite()).fold(f64::NAN, f64::max);
        self.series.set_data_extent(lo, hi, f64::NAN, f64::NAN);
    }

    fn set_default_values(&mut self, cycle: &mut DefaultValueCycle<'_>) {
        self.computed.actual_minimum_fill_color = if self.minimum_fill_color.is_automatic() { cycle.next_color() } else { self.minimum_fill_color };
        self.computed.actual_maximum_fill_color = if self.maximum_fill_color.is_automatic() { cycle.next_color() } else { self.maximum_fill_color };
    }

    fn render(&mut self, rc: &mut dyn RenderContext, ctx: &PlotContext<'_>) -> Result<(), PlotterError> {
        let (Some(x), Some(y)) = (ctx.axis(self.series.computed.x_axis), ctx.axis(self.series.computed.y_axis)) else {
            return Err(PlotterError::new("a tornado bar series was rendered without its axes; call model.update(true) after changing the model"));
        };
        let e = &self.series.element;
        let mode = e.edge_rendering_mode.get_actual(EdgeRenderingMode::PreferSharpness);
        let style = BarLabelStyle { placement: self.label_placement, margin: self.label_margin, angle: self.label_angle, color: self.label_color, element: e };
        let label_clip = ctx.clipping_rect(self.series.computed.x_axis, self.series.computed.y_axis);
        let label_size = self.series.element.actual_font_size(&ctx.defaults);
        let mut first_error = None;
        for i in 0..self.items.len() {
            let Some(g) = self.geometry(i, x, y) else { continue };
            let item = &self.items[i];
            let min_fill = if item.minimum_color.is_automatic() { self.computed.actual_minimum_fill_color } else { item.minimum_color };
            let max_fill = if item.maximum_color.is_automatic() { self.computed.actual_maximum_fill_color } else { item.maximum_color };
            rc.draw_rectangle(g.minimum.rect, selected_fill(e, min_fill, &ctx.defaults), self.stroke_color, self.stroke_thickness, mode);
            rc.draw_rectangle(g.maximum.rect, selected_fill(e, max_fill, &ctx.defaults), self.stroke_color, self.stroke_thickness, mode);
            for (format, bar) in [(&self.minimum_label_format_string, &g.minimum), (&self.maximum_label_format_string, &g.maximum)] {
                if format.is_empty() || !bar_label_may_show(&bar.rect, label_clip, label_size, self.label_margin) {
                    continue;
                }
                match format_composite(format, &[&bar.top]) {
                    Ok(text) => draw_bar_label(rc, &ctx.defaults, (x, y), bar, bar.top >= bar.base, &text, &style),
                    Err(err) => {
                        first_error.get_or_insert(err);
                    }
                }
            }
        }
        first_error.map_or(Ok(()), Err)
    }

    /// The square of the bar family, its left half in the minimum fill, its right half in the
    /// maximum fill (observed).
    fn render_legend(&self, rc: &mut dyn RenderContext, legend_box: PlotterRect, ctx: &PlotContext<'_>) {
        let e = &self.series.element;
        let side = legend_box.width.min(legend_box.height) * 0.8;
        let center = legend_box.center();
        let (left, top) = (center.x - side * 0.5, center.y - side * 0.5);
        rc.draw_rectangle(PlotterRect::new(left, top, side * 0.5, side), e.selectable_color(self.computed.actual_minimum_fill_color, &ctx.defaults), self.stroke_color, self.stroke_thickness, e.edge_rendering_mode);
        rc.draw_rectangle(PlotterRect::new(center.x, top, side * 0.5, side), e.selectable_color(self.computed.actual_maximum_fill_color, &ctx.defaults), self.stroke_color, self.stroke_thickness, e.edge_rendering_mode);
    }

    /// The maximum, else the minimum bar under the point (`interpolate` changes nothing).
    fn get_nearest_point(&self, ctx: &PlotContext<'_>, point: ScreenPoint, _interpolate: bool) -> Option<TrackerHitResult> {
        let c = &self.series.computed;
        let (x, y) = (ctx.axis(c.x_axis)?, ctx.axis(c.y_axis)?);
        for i in 0..self.items.len() {
            let Some(g) = self.geometry(i, x, y) else { continue };
            let item = &self.items[i];
            let value = if contains(&g.maximum.rect, point) {
                item.maximum
            } else if contains(&g.minimum.rect, point) {
                item.minimum
            } else {
                continue;
            };
            let category = self.computed.layout.placement(i).and_then(|p| p.category).unwrap_or(i);
            let label = y.format_value(category as f64);
            let args: [&dyn FormatArgument; 5] = [&self.series.title.as_str(), &title_or(y, "Category"), &label.as_str(), &title_or(x, "Value"), &value];
            let named: [(&str, &dyn FormatArgument); 3] = [("Minimum", &item.minimum), ("Maximum", &item.maximum), ("BaseValue", &item.base_value)];
            let text = format_item(&self.series.tracker_format_string, &args, &named).unwrap_or_else(|e| e.message().to_string());
            return Some(TrackerHitResult { series: None, data_point: DataPoint::new(category as f64, value), item: Some(i), index: i as f64, position: point, text, line_extents: PlotterRect::default(), x_axis: c.x_axis, y_axis: c.y_axis });
        }
        None
    }
}
