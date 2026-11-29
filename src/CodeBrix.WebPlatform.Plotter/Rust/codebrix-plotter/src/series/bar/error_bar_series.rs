//! `ErrorBarSeries` and `ErrorBarItem` (C# `ErrorBarSeries : BarSeries`, `ErrorBarItem : BarItem`):
//! bars with an error whisker at each bar's end, laid out and stacked by the bar layout manager
//! like the bar series. Observed in the .NET library (the observation program
//! sections bs4draw, bs4track, bs4legend, bs4probe):
//!
//! - per item, in order: the bar (as a bar series draws it), the error line along the value
//!   axis from `end - error` to `end + error` through the bar's middle (`end` = the value, or the
//!   stack's top for a stacked bar), the stop at `end - error`, the stop at `end + error` (each
//!   `error_width` times the bar's width long, across the bar), then the bar's label (placed as a
//!   bar series places it, at the bar's end, not the error's);
//! - the error lines in the stroke colour, `error_stroke_thickness` thick, solid, miter joined,
//!   in the series' edge mode or PreferSharpness; a selected series fills its bars with the
//!   selection colour, the error lines keep their colour;
//! - the value extent takes in 0 and each item's `value - error` and `value + error`;
//! - the tracker: the bar under the point (as a bar series), the text of the tracker format with
//!   `{0}` the title, `{1}` the category label, `{2}` the value, and the item's `{Error}` and
//!   `{Value}`.
//!
//! DIFFERENCES FROM .NET (deliberate): an item whose value or error is not a number leaves the
//! value extent alone (.NET's extent became NaN and the axis lost the bars) and an error that is
//! not a number draws no error lines (.NET drew lines through NaN points); a STACKED series' value
//! extent is the stack's extent with each bar's error around its stack top (.NET's extent of a
//! stacked error series was observed as roughly twice the stack's height: 11 for a single stack
//! of 5 with an error of 1); as for the bar series, a NaN item keeps the later items in their own
//! categories (.NET shifted them).

use std::any::Any;
use std::ops::{Deref, DerefMut};

use super::bar_family::{bar_label_may_show, contains, bar_geometry, draw_bar_label, legend_square, selected_fill, BarGeometry, BarLabelStyle};
use super::bar_layout::{BarItemRequest, BarLayout, BarLayoutParticipant, BarStacking};
use super::bar_series::LabelPlacement;
use crate::axes::Axis;
use crate::model::{PlotContext, TrackerHitResult};
use crate::rendering::RenderContext;
use crate::series::tracking::format_item;
use crate::series::{AxisRangeSink, DefaultValueCycle, Series, SeriesCommon};
use crate::utilities::FormatArgument;
use crate::{DataPoint, EdgeRenderingMode, LineJoin, PlotterColor, PlotterColors, PlotterError, PlotterRect, ScreenPoint};

/// The tracker format of an error bar series (C# `ErrorBarSeries.DefaultTrackerFormatString`):
/// title, category label, value and the item's error.
pub const ERROR_BAR_SERIES_DEFAULT_TRACKER_FORMAT_STRING: &str = "{0}\n{1}: {2}, Error: {Error:0.###}";

/// One bar with an error (C# `ErrorBarItem`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ErrorBarItem {
    /// The value (C# `Value`); NaN draws no bar.
    pub value: f64,
    /// The error drawn around the bar's end (C# `Error`, 0).
    pub error: f64,
    /// The category (C# `CategoryIndex`); -1 (the default) for the item's position.
    pub category_index: i32,
    /// The bar's own fill; Automatic for the series' (C# `Color`).
    pub color: PlotterColor,
}

impl Default for ErrorBarItem {
    fn default() -> ErrorBarItem {
        ErrorBarItem { value: f64::NAN, error: 0.0, category_index: -1, color: PlotterColors::AUTOMATIC }
    }
}

impl ErrorBarItem {
    /// A bar of a value with an error, in the category of its position (C# `new
    /// ErrorBarItem(value, error)`).
    pub fn new(value: f64, error: f64) -> ErrorBarItem {
        ErrorBarItem { value, error, ..ErrorBarItem::default() }
    }

    /// A bar of a value with an error in a given category (C# `new ErrorBarItem(value, error,
    /// categoryIndex)`).
    pub fn with_category(value: f64, error: f64, category_index: i32) -> ErrorBarItem {
        ErrorBarItem { value, error, category_index, ..ErrorBarItem::default() }
    }
}

/// Bars with error whiskers (C# `ErrorBarSeries`): a bar series whose items carry an error. Like
/// the bar series it is transposable (the axis positions decide) and stacks with the other
/// stacked series of its stack group.
///
/// ```
/// use codebrix_plotter::axes::{AxisPosition, CategoryAxis};
/// use codebrix_plotter::series::{ErrorBarItem, ErrorBarSeries};
/// use codebrix_plotter::PlotModel;
///
/// let mut model = PlotModel::new();
/// model.axes.push(CategoryAxis::with_labels(AxisPosition::Left, ["A", "B"]));
/// model.series.push(ErrorBarSeries::from_items([ErrorBarItem::new(5.0, 1.0), ErrorBarItem::new(7.0, 2.0)]));
/// model.update(true);
/// assert!(model.get_last_plot_error().is_none());
/// assert_eq!(model.series[0].common().max_x(), 9.0); // 7 + 2: the error is in the range
/// ```
#[derive(Clone, Debug)]
pub struct ErrorBarSeries {
    /// The members every series has (the series dereferences to them). The tracker format
    /// defaults to [`ERROR_BAR_SERIES_DEFAULT_TRACKER_FORMAT_STRING`].
    pub series: SeriesCommon,
    /// The bars, in category order (C# `Items`).
    pub items: Vec<ErrorBarItem>,
    /// The bar width, relative to the other series on the category axis (C# `BarWidth`, 1).
    pub bar_width: f64,
    /// The fill; Automatic for the next colour of the model's cycle (C# `FillColor`).
    pub fill_color: PlotterColor,
    /// The fill of bars with a negative value; Undefined for `fill_color` (C#
    /// `NegativeFillColor`).
    pub negative_fill_color: PlotterColor,
    /// The outline and error colour (C# `StrokeColor`, black).
    pub stroke_color: PlotterColor,
    /// The outline thickness (C# `StrokeThickness`, 0).
    pub stroke_thickness: f64,
    /// The thickness of the error lines (C# `ErrorStrokeThickness`, 1).
    pub error_stroke_thickness: f64,
    /// The length of the error stops, relative to the bar's width (C# `ErrorWidth`, 0.4).
    pub error_width: f64,
    /// Where the bars and the stacks start along the value axis (C# `BaseValue`, 0).
    pub base_value: f64,
    /// The base line included in the value axis' range; NaN for 0 (1 on a logarithmic value
    /// axis) (C# `BaseLine`).
    pub base_line: f64,
    /// True to stack with the other stacked series of the same `stack_group` (C# `IsStacked`,
    /// false).
    pub is_stacked: bool,
    /// The stack group (C# `StackGroup`, "").
    pub stack_group: String,
    /// True to share the group's slot without adding to its stacks (C# `OverlapsStack`, false).
    pub overlaps_stack: bool,
    /// The composite format of the labels, `{0}` the value (also `{Value}`, `{Error}`); empty
    /// for no labels (C# `LabelFormatString`).
    pub label_format_string: String,
    /// Where the labels go (C# `LabelPlacement`, Outside).
    pub label_placement: LabelPlacement,
    /// Screen units between a label and the bar's end or base (C# `LabelMargin`, 2).
    pub label_margin: f64,
    /// The labels' rotation in degrees (C# `LabelAngle`, 0).
    pub label_angle: f64,
    /// The labels' colour; Undefined or Automatic for the series' text colour (C# `LabelColor`;
    /// as for the bar series, a colour set here colours the labels).
    pub label_color: PlotterColor,
    /// What the series computed (read it through the getters).
    pub computed: ErrorBarSeriesComputed,
}

/// What an error bar series computes: its actual fill and base line and the bar layout.
#[derive(Clone, Debug)]
pub struct ErrorBarSeriesComputed {
    pub(crate) actual_fill_color: PlotterColor,
    pub(crate) actual_base_line: f64,
    pub(crate) layout: BarLayout,
}

impl Default for ErrorBarSeriesComputed {
    fn default() -> ErrorBarSeriesComputed {
        ErrorBarSeriesComputed { actual_fill_color: PlotterColors::UNDEFINED, actual_base_line: f64::NAN, layout: BarLayout::default() }
    }
}

impl Default for ErrorBarSeries {
    fn default() -> ErrorBarSeries {
        ErrorBarSeries {
            series: SeriesCommon { tracker_format_string: ERROR_BAR_SERIES_DEFAULT_TRACKER_FORMAT_STRING.to_string(), ..SeriesCommon::default() },
            items: Vec::new(),
            bar_width: 1.0,
            fill_color: PlotterColors::AUTOMATIC,
            negative_fill_color: PlotterColors::UNDEFINED,
            stroke_color: PlotterColors::BLACK,
            stroke_thickness: 0.0,
            error_stroke_thickness: 1.0,
            error_width: 0.4,
            base_value: 0.0,
            base_line: f64::NAN,
            is_stacked: false,
            stack_group: String::new(),
            overlaps_stack: false,
            label_format_string: String::new(),
            label_placement: LabelPlacement::Outside,
            label_margin: 2.0,
            label_angle: 0.0,
            label_color: PlotterColors::UNDEFINED,
            computed: ErrorBarSeriesComputed::default(),
        }
    }
}

impl Deref for ErrorBarSeries {
    type Target = SeriesCommon;
    fn deref(&self) -> &SeriesCommon {
        &self.series
    }
}

impl DerefMut for ErrorBarSeries {
    fn deref_mut(&mut self) -> &mut SeriesCommon {
        &mut self.series
    }
}

impl ErrorBarSeries {
    /// An error bar series of items, everything else default.
    pub fn from_items(items: impl IntoIterator<Item = ErrorBarItem>) -> ErrorBarSeries {
        ErrorBarSeries { items: items.into_iter().collect(), ..Default::default() }
    }

    /// The fill drawn, after `update` (C# `ActualFillColor`).
    pub fn actual_fill_color(&self) -> PlotterColor {
        self.computed.actual_fill_color
    }

    /// The base line included in the value axis' range, after `update` (C# `ActualBaseLine`).
    pub fn actual_base_line(&self) -> f64 {
        self.computed.actual_base_line
    }

    /// The bar layout the model computed for the series.
    pub fn layout(&self) -> &BarLayout {
        &self.computed.layout
    }

    /// The fill of an item: its own colour, else the negative fill for a negative value (when
    /// set), else the series' actual fill.
    pub fn item_fill_color(&self, item: &ErrorBarItem) -> PlotterColor {
        if !item.color.is_automatic() {
            item.color
        } else if item.value < 0.0 && !self.negative_fill_color.is_undefined() {
            self.negative_fill_color
        } else {
            self.computed.actual_fill_color
        }
    }

    fn stacked(&self) -> bool {
        self.is_stacked && !self.overlaps_stack
    }

    /// The bar of item `index` on the screen (its rectangle and ends), after layout.
    fn geometry(&self, index: usize, x: &dyn Axis, y: &dyn Axis) -> Option<BarGeometry> {
        let item = self.items.get(index)?;
        let p = self.computed.layout.placement(index)?;
        if !item.value.is_finite() {
            return None;
        }
        let (base, top) = if self.stacked() && p.stack_base.is_finite() { (p.stack_base, p.stack_base + item.value) } else { (self.base_value, item.value) };
        bar_geometry(x, y, p, base, top)
    }

    /// The rectangle of item `index` on the screen, after layout (`None` when it draws no bar).
    pub fn item_rectangle(&self, ctx: &PlotContext<'_>, index: usize) -> Option<PlotterRect> {
        let (x, y) = (ctx.axis(self.series.computed.x_axis)?, ctx.axis(self.series.computed.y_axis)?);
        self.geometry(index, x, y).map(|g| g.rect)
    }

    fn named(item: &ErrorBarItem) -> [(&'static str, &dyn FormatArgument); 2] {
        [("Value", &item.value), ("Error", &item.error)]
    }

    /// The value extent of a series that is not stacked: 0 and each item's value minus and plus
    /// its error.
    fn unstacked_extent(&self) -> (f64, f64) {
        let (mut lo, mut hi) = (0.0f64, 0.0f64);
        for it in self.items.iter().filter(|it| it.value.is_finite()) {
            let e = if it.error.is_finite() { it.error } else { 0.0 };
            lo = lo.min(it.value - e).min(it.value + e);
            hi = hi.max(it.value - e).max(it.value + e);
        }
        (lo, hi)
    }
}

impl BarLayoutParticipant for ErrorBarSeries {
    fn bar_width(&self) -> f64 {
        self.bar_width
    }

    fn stacking(&self) -> BarStacking<'_> {
        match (self.is_stacked, self.overlaps_stack) {
            (false, _) => BarStacking::None,
            (true, false) => BarStacking::Stacked(&self.stack_group),
            (true, true) => BarStacking::Overlapping(&self.stack_group),
        }
    }

    fn base_value(&self) -> f64 {
        self.base_value
    }

    fn bar_items(&self, out: &mut Vec<BarItemRequest>) {
        out.extend(self.items.iter().map(|it| BarItemRequest { category_index: it.category_index, stack_value: it.value }));
    }

    fn bar_layout_mut(&mut self) -> &mut BarLayout {
        &mut self.computed.layout
    }

    fn bar_layout_updated(&mut self, value_axis: Option<&dyn Axis>) {
        self.computed.actual_base_line = if !self.base_line.is_nan() {
            self.base_line
        } else if value_axis.is_none_or(|a| a.is_valid_value(0.0)) {
            0.0
        } else {
            1.0
        };
        if self.stacked() {
            let (mut lo, mut hi) = self.computed.layout.stacked_extent();
            for (p, it) in self.computed.layout.placements().iter().zip(&self.items) {
                if p.stack_base.is_finite() && it.value.is_finite() && it.error.is_finite() {
                    let top = p.stack_base + it.value;
                    lo = lo.min(top - it.error.abs());
                    hi = hi.max(top + it.error.abs());
                }
            }
            self.series.set_data_extent(lo, hi, f64::NAN, f64::NAN);
        }
    }
}

impl Series for ErrorBarSeries {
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

    /// The animation hook (`crate::animation`): every item's value and error.
    fn animated_values(&self) -> Option<crate::animation::AnimatedValues> {
        Some(crate::animation::AnimatedValues::of_list(crate::animation::series_hooks::list_of(&self.items, |b| [b.value, b.error])))
    }

    fn animated_values_into(&self, out: &mut crate::animation::AnimatedValues) -> bool {
        crate::animation::series_hooks::shape_into(out, &[], 1);
        crate::animation::series_hooks::list_into(&self.items, |b| [b.value, b.error], &mut out.lists[0]);
        true
    }

    fn set_animated_values(&mut self, values: &crate::animation::AnimatedValues) {
        crate::animation::series_hooks::write_list(values.lists.first(), 2, &mut self.items, |b, r| {
            b.value = r[0];
            b.error = r[1];
        });
    }

    /// The entrance: every bar grows from `base_value`, its error bar from nothing.
    fn entrance_values(&self, values: &crate::animation::AnimatedValues) -> Option<crate::animation::AnimatedValues> {
        let start = crate::animation::series_hooks::rise_from(values, 0, self.base_value);
        Some(crate::animation::series_hooks::rise_from(&start, 1, 0.0))
    }

    fn as_bar_layout_participant(&self) -> Option<&dyn BarLayoutParticipant> {
        Some(self)
    }

    fn as_bar_layout_participant_mut(&mut self) -> Option<&mut dyn BarLayoutParticipant> {
        Some(self)
    }

    /// The value extent (0 and the values plus and minus their errors); a stacked series' extent
    /// is set by the bar layout step that follows.
    fn update_max_min(&mut self) {
        let (lo, hi) = self.unstacked_extent();
        self.series.set_data_extent(lo, hi, f64::NAN, f64::NAN);
    }

    fn update_axis_max_min(&self, sink: &mut AxisRangeSink<'_>) {
        let c = &self.series;
        sink.include_range(c.computed.x_axis, c.computed.min_x, c.computed.max_x);
        sink.include(c.computed.x_axis, self.computed.actual_base_line);
    }

    fn set_default_values(&mut self, cycle: &mut DefaultValueCycle<'_>) {
        self.computed.actual_fill_color = if self.fill_color.is_automatic() { cycle.next_color() } else { self.fill_color };
    }

    fn render(&mut self, rc: &mut dyn RenderContext, ctx: &PlotContext<'_>) -> Result<(), PlotterError> {
        let (Some(x), Some(y)) = (ctx.axis(self.series.computed.x_axis), ctx.axis(self.series.computed.y_axis)) else {
            return Err(PlotterError::new("an error bar series was rendered without its axes; call model.update(true) after changing the model"));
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
            rc.draw_rectangle(g.rect, selected_fill(e, self.item_fill_color(item), &ctx.defaults), self.stroke_color, self.stroke_thickness, mode);
            if item.error.is_finite() {
                let width = self.computed.layout.placement(i).map_or(0.0, |p| p.width);
                let half = self.error_width * width * 0.5;
                let (lo, hi) = (g.top - item.error, g.top + item.error);
                let line = |rc: &mut dyn RenderContext, a: ScreenPoint, b: ScreenPoint| rc.draw_line(&[a, b], self.stroke_color, self.error_stroke_thickness, mode, None, LineJoin::Miter);
                line(rc, x.transform_xy(lo, g.center, y), x.transform_xy(hi, g.center, y));
                line(rc, x.transform_xy(lo, g.center - half, y), x.transform_xy(lo, g.center + half, y));
                line(rc, x.transform_xy(hi, g.center - half, y), x.transform_xy(hi, g.center + half, y));
            }
            if !self.label_format_string.is_empty() && bar_label_may_show(&g.rect, label_clip, label_size, self.label_margin) {
                match format_item(&self.label_format_string, &[&item.value], &Self::named(item)) {
                    Ok(text) => draw_bar_label(rc, &ctx.defaults, (x, y), &g, item.value >= 0.0, &text, &style),
                    Err(err) => {
                        first_error.get_or_insert(err);
                    }
                }
            }
        }
        first_error.map_or(Ok(()), Err)
    }

    /// A square of 0.8 of the box' smaller side, centred, in the fill and stroke (observed).
    fn render_legend(&self, rc: &mut dyn RenderContext, legend_box: PlotterRect, ctx: &PlotContext<'_>) {
        let e = &self.series.element;
        rc.draw_rectangle(legend_square(legend_box), e.selectable_color(self.computed.actual_fill_color, &ctx.defaults), self.stroke_color, self.stroke_thickness, e.edge_rendering_mode);
    }

    /// The bar under the point (inside or on its edge; `interpolate` changes nothing): the
    /// position is the point itself, the data point (category index, value) (observed).
    fn get_nearest_point(&self, ctx: &PlotContext<'_>, point: ScreenPoint, _interpolate: bool) -> Option<TrackerHitResult> {
        let c = &self.series.computed;
        let (x, y) = (ctx.axis(c.x_axis)?, ctx.axis(c.y_axis)?);
        for i in 0..self.items.len() {
            let Some(g) = self.geometry(i, x, y) else { continue };
            if !contains(&g.rect, point) {
                continue;
            }
            let item = &self.items[i];
            let category = self.computed.layout.placement(i).and_then(|p| p.category).unwrap_or(i);
            let label = y.format_value(category as f64);
            let text = format_item(&self.series.tracker_format_string, &[&self.series.title.as_str(), &label.as_str(), &item.value], &Self::named(item)).unwrap_or_else(|e| e.message().to_string());
            return Some(TrackerHitResult { series: None, data_point: DataPoint::new(category as f64, item.value), item: Some(i), index: i as f64, position: point, text, line_extents: PlotterRect::default(), x_axis: c.x_axis, y_axis: c.y_axis });
        }
        None
    }
}
