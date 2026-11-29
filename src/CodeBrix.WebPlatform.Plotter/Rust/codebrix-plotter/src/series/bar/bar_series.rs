//! `BarSeries` and `BarItem` (C# `BarSeriesBase<BarItem>` + `BarSeries`), with the C# defaults
//! observed from the .NET library (`out_bar3defaults.txt`).

use std::any::Any;
use std::ops::{Deref, DerefMut};

use super::bar_layout::{BarItemRequest, BarLayout, BarLayoutParticipant, BarStacking};
use crate::axes::Axis;
use crate::model::{PlotContext, TrackerHitResult};
use crate::rendering::RenderContext;
use crate::series::{AxisRangeSink, DefaultValueCycle, Series, SeriesCommon};
use crate::{PlotterColor, PlotterColors, PlotterError, PlotterRect, ScreenPoint};

/// The tracker format of a bar series (C# `BarSeries.DefaultTrackerFormatString`): series title,
/// category label, value.
pub const BAR_SERIES_DEFAULT_TRACKER_FORMAT_STRING: &str = "{0}\n{1}: {2}";

/// Where a bar's label goes (C# `LabelPlacement`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum LabelPlacement {
    /// Beyond the bar's end, `label_margin` away (the default).
    #[default]
    Outside = 0,
    /// Inside the bar, `label_margin` from its end.
    Inside = 1,
    /// In the middle of the bar.
    Middle = 2,
    /// Inside the bar, `label_margin` from its base.
    Base = 3,
}

/// One bar (C# `BarItem`): a value in a category.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BarItem {
    /// The value (C# `Value`); NaN draws no bar.
    pub value: f64,
    /// The category (C# `CategoryIndex`); -1 (the default) for the item's position in the
    /// series' items.
    pub category_index: i32,
    /// The bar's own fill; Automatic for the series' (C# `Color`).
    pub color: PlotterColor,
}

impl Default for BarItem {
    fn default() -> BarItem {
        BarItem { value: f64::NAN, category_index: -1, color: PlotterColors::AUTOMATIC }
    }
}

impl BarItem {
    /// A bar of a value, in the category of its position (C# `new BarItem(value)`).
    pub fn new(value: f64) -> BarItem {
        BarItem { value, ..BarItem::default() }
    }

    /// A bar of a value in a given category (C# `new BarItem(value, categoryIndex)`).
    pub fn with_category(value: f64, category_index: i32) -> BarItem {
        BarItem { value, category_index, ..BarItem::default() }
    }
}

/// Bars or columns (C# `BarSeries`): ONE transposable series; the axis positions decide (module
/// notes, [`super`]). Fill `items`, one per category.
///
/// ```
/// use codebrix_plotter::axes::{AxisCommon, AxisPosition, CategoryAxis, LinearAxis};
/// use codebrix_plotter::series::{BarItem, BarSeries, LabelPlacement, SeriesCommon};
/// use codebrix_plotter::PlotModel;
///
/// // Vertical columns: categories at the bottom, values on the left; the series names them.
/// let mut model = PlotModel::new();
/// let mut categories = CategoryAxis::with_labels(AxisPosition::Bottom, ["Q1", "Q2", "Q3"]);
/// categories.key = "c".into();
/// model.axes.push(categories);
/// model.axes.push(LinearAxis { axis: AxisCommon { position: AxisPosition::Left, key: "v".into(), ..Default::default() }, ..Default::default() });
/// model.series.push(BarSeries {
///     series: SeriesCommon { title: "2026".into(), x_axis_key: "v".into(), y_axis_key: "c".into(), ..Default::default() },
///     items: vec![BarItem::new(5.0), BarItem::new(7.0), BarItem::new(6.0)],
///     is_stacked: true,
///     label_format_string: "{0}".into(),
///     label_placement: LabelPlacement::Inside,
///     ..Default::default()
/// });
/// model.update(true);
/// assert!(model.get_last_plot_error().is_none());
/// ```
///
/// C# `ItemsSource` + `ValueField` / `ColorField` (reflection binding) are replaced by filling
/// `items` from your own data (`data.iter().map(|d| BarItem::new(d.amount)).collect()`); C#
/// `ActualItems` is `items`.
#[derive(Clone, Debug)]
pub struct BarSeries {
    /// The members every series has (the series dereferences to them). The tracker format
    /// defaults to [`BAR_SERIES_DEFAULT_TRACKER_FORMAT_STRING`]: `{0}` the title, `{1}` the
    /// category label, `{2}` the value.
    pub series: SeriesCommon,
    /// The bars, in category order (C# `Items`).
    pub items: Vec<BarItem>,
    /// The bar width, relative to the other series on the category axis (C# `BarWidth`, 1).
    pub bar_width: f64,
    /// The fill; Automatic for the next colour of the model's cycle (C# `FillColor`).
    pub fill_color: PlotterColor,
    /// The fill of bars with a negative value; Undefined for `fill_color` (C#
    /// `NegativeFillColor`).
    pub negative_fill_color: PlotterColor,
    /// The outline colour (C# `StrokeColor`, black).
    pub stroke_color: PlotterColor,
    /// The outline thickness (C# `StrokeThickness`, 0).
    pub stroke_thickness: f64,
    /// Where the bars start along the value axis, and where the stacks start (C# `BaseValue`,
    /// 0).
    pub base_value: f64,
    /// The base line included in the value axis' range; NaN for 0 (1 on a logarithmic value
    /// axis) (C# `BaseLine`). Observed: it does not move the bars - `base_value` does.
    pub base_line: f64,
    /// True to stack the bars on the other stacked series of the same `stack_group` (C#
    /// `IsStacked`, false).
    pub is_stacked: bool,
    /// The stack group; stacked series of one group (on one category axis) stack together (C#
    /// `StackGroup`, "").
    pub stack_group: String,
    /// True to share the group's slot without adding to its stacks (C# `OverlapsStack`, false).
    pub overlaps_stack: bool,
    /// The composite format of the labels, `{0}` the value; empty for no labels (C#
    /// `LabelFormatString`).
    pub label_format_string: String,
    /// Where the labels go (C# `LabelPlacement`, Outside).
    pub label_placement: LabelPlacement,
    /// Screen units between a label and the bar's end or base (C# `LabelMargin`, 2).
    pub label_margin: f64,
    /// The labels' rotation in degrees (C# `LabelAngle`, 0).
    pub label_angle: f64,
    /// The labels' colour; Undefined or Automatic for the series' text colour (C#
    /// `LabelColor`). DIFFERENCE: in the .NET library this member had no visible effect (the
    /// labels took the text colour); here a colour set here colours the labels.
    pub label_color: PlotterColor,
    /// What the series computed (read it through the getters).
    pub computed: BarSeriesComputed,
}

/// What a bar series computes: its actual fill, base line and the bar layout (and the buffers it
/// keeps between frames).
#[derive(Clone, Debug)]
pub struct BarSeriesComputed {
    pub(crate) actual_fill_color: PlotterColor,
    pub(crate) actual_base_line: f64,
    pub(crate) layout: BarLayout,
}

impl Default for BarSeriesComputed {
    fn default() -> BarSeriesComputed {
        BarSeriesComputed { actual_fill_color: PlotterColors::UNDEFINED, actual_base_line: f64::NAN, layout: BarLayout::default() }
    }
}

impl Default for BarSeries {
    fn default() -> BarSeries {
        BarSeries {
            series: SeriesCommon { tracker_format_string: BAR_SERIES_DEFAULT_TRACKER_FORMAT_STRING.to_string(), ..SeriesCommon::default() },
            items: Vec::new(),
            bar_width: 1.0,
            fill_color: PlotterColors::AUTOMATIC,
            negative_fill_color: PlotterColors::UNDEFINED,
            stroke_color: PlotterColors::BLACK,
            stroke_thickness: 0.0,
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
            computed: BarSeriesComputed::default(),
        }
    }
}

impl BarSeries {
    /// A bar series of values, one per category in order, everything else default.
    pub fn from_values(values: impl IntoIterator<Item = f64>) -> BarSeries {
        BarSeries { items: values.into_iter().map(BarItem::new).collect(), ..Default::default() }
    }

    /// The fill drawn, after `update` (C# `ActualFillColor`).
    pub fn actual_fill_color(&self) -> PlotterColor {
        self.computed.actual_fill_color
    }

    /// The base line included in the value axis' range, after `update` (C# `ActualBaseLine`):
    /// `base_line`, else 0 - or 1 where 0 is not a valid value (a logarithmic value axis).
    pub fn actual_base_line(&self) -> f64 {
        self.computed.actual_base_line
    }

    /// The items drawn (C# `ActualItems`): the `items`.
    pub fn actual_items(&self) -> &[BarItem] {
        &self.items
    }

    /// The bar layout the model computed for the series (placements per item, stacks).
    pub fn layout(&self) -> &BarLayout {
        &self.computed.layout
    }

    /// The fill of an item: its own colour, else the negative fill for a negative value (when
    /// set), else the series' actual fill.
    pub fn item_fill_color(&self, item: &BarItem) -> PlotterColor {
        if !item.color.is_automatic() {
            item.color
        } else if item.value < 0.0 && !self.negative_fill_color.is_undefined() {
            self.negative_fill_color
        } else {
            self.computed.actual_fill_color
        }
    }

    /// The value extent of a series that is not stacked: its values and 0 (observed: 0 is
    /// always in, whatever `base_value` and `base_line` are).
    fn unstacked_extent(&self) -> (f64, f64) {
        let (mut lo, mut hi) = (0.0f64, 0.0f64);
        for it in &self.items {
            if it.value.is_finite() {
                lo = lo.min(it.value);
                hi = hi.max(it.value);
            }
        }
        (lo, hi)
    }
}

impl Deref for BarSeries {
    type Target = SeriesCommon;
    fn deref(&self) -> &SeriesCommon {
        &self.series
    }
}

impl DerefMut for BarSeries {
    fn deref_mut(&mut self) -> &mut SeriesCommon {
        &mut self.series
    }
}

impl BarLayoutParticipant for BarSeries {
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
        if self.is_stacked && !self.overlaps_stack {
            let (lo, hi) = self.computed.layout.stacked_extent();
            self.series.set_data_extent(lo, hi, f64::NAN, f64::NAN);
        }
    }
}

impl Series for BarSeries {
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

    /// The animation hook (`crate::animation`): every item's value.
    fn animated_values(&self) -> Option<crate::animation::AnimatedValues> {
        Some(crate::animation::AnimatedValues::of_list(crate::animation::series_hooks::list_of(&self.items, |b| [b.value])))
    }

    fn animated_values_into(&self, out: &mut crate::animation::AnimatedValues) -> bool {
        crate::animation::series_hooks::shape_into(out, &[], 1);
        crate::animation::series_hooks::list_into(&self.items, |b| [b.value], &mut out.lists[0]);
        true
    }

    fn set_animated_values(&mut self, values: &crate::animation::AnimatedValues) {
        crate::animation::series_hooks::write_list(values.lists.first(), 1, &mut self.items, |b, r| b.value = r[0]);
    }

    /// The entrance: every bar grows from `base_value`.
    fn entrance_values(&self, values: &crate::animation::AnimatedValues) -> Option<crate::animation::AnimatedValues> {
        Some(crate::animation::series_hooks::rise_from(values, 0, self.base_value))
    }

    fn as_bar_layout_participant(&self) -> Option<&dyn BarLayoutParticipant> {
        Some(self)
    }

    fn as_bar_layout_participant_mut(&mut self) -> Option<&mut dyn BarLayoutParticipant> {
        Some(self)
    }

    /// The value extent (the x extent: the values and 0); a stacked series' extent is set by
    /// the bar layout step that follows.
    fn update_max_min(&mut self) {
        let (lo, hi) = self.unstacked_extent();
        self.series.set_data_extent(lo, hi, f64::NAN, f64::NAN);
    }

    /// The value extent and the actual base line into the value (x) axis; the category axis
    /// takes in its categories by itself.
    fn update_axis_max_min(&self, sink: &mut AxisRangeSink<'_>) {
        let c = &self.series;
        if self.is_stacked {
            sink.include_range(c.computed.x_axis, c.computed.min_x, c.computed.max_x);
        } else {
            // The values the value axis accepts, and 0 (C#: a value a filter or a logarithmic
            // axis rejects widens nothing).
            sink.include_values(c.computed.x_axis, self.items.iter().map(|it| it.value).chain([0.0]));
        }
        sink.include(c.computed.x_axis, self.computed.actual_base_line);
    }

    fn set_default_values(&mut self, cycle: &mut DefaultValueCycle<'_>) {
        self.computed.actual_fill_color = if self.fill_color.is_automatic() { cycle.next_color() } else { self.fill_color };
    }

    fn render(&mut self, rc: &mut dyn RenderContext, ctx: &PlotContext<'_>) -> Result<(), PlotterError> {
        self.render_bars(rc, ctx)
    }

    /// A square of 0.8 of the box' smaller side, centred, in the fill and stroke (observed).
    fn render_legend(&self, rc: &mut dyn RenderContext, legend_box: PlotterRect, _ctx: &PlotContext<'_>) {
        let side = legend_box.width.min(legend_box.height) * 0.8;
        let center = legend_box.center();
        let r = PlotterRect::new(center.x - side * 0.5, center.y - side * 0.5, side, side);
        rc.draw_rectangle(r, self.computed.actual_fill_color, self.stroke_color, self.stroke_thickness, self.series.element.edge_rendering_mode);
    }

    /// The bar under the point (inside or on its edge; `interpolate` changes nothing): the
    /// result's position is the point itself, its data point (category index, value) (observed).
    fn get_nearest_point(&self, ctx: &PlotContext<'_>, point: ScreenPoint, _interpolate: bool) -> Option<TrackerHitResult> {
        self.bar_under(ctx, point)
    }
}
