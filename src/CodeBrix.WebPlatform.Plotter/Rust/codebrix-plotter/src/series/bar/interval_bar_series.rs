//! `IntervalBarSeries` and `IntervalBarItem` (C# `IntervalBarSeries`, `IntervalBarItem`): bars
//! that span from a start to an end value (a Gantt chart), laid out by the bar layout manager.
//! Observed in the .NET library (the observation program, sections bs4draw, bs4track,
//! bs4legend, bs4probe):
//!
//! - the series always stacks OVERLAPPING in the stack group "" (C# `IsStacked`, `OverlapsStack`
//!   true, `StackGroup` ""): every interval series on a category axis shares one slot with the
//!   stacked series of the group "", and adds nothing to the stacks;
//! - per item, in order: the bar from `start` to `end` (`draw_rectangle` with the item's colour
//!   or the fill, the stroke colour and thickness, the series' edge mode or PreferSharpness), then
//!   its label; an item whose start or end is not a number draws nothing;
//! - labels as the bar series places them, the bar growing from `start` towards `end`;
//! - the value extent is the smallest and largest start or end;
//! - the tracker hits the bar under the point and reports the point, the data point (category
//!   index, middle of the interval), the item; text `{0}` the title, `{1}` the category axis'
//!   title (else "Category"), `{2}` the category label, `{3}` the value axis' title (else
//!   "Value"), `{4}` the start, `{5}` the end.
//!
//! DIFFERENCE FROM .NET (deliberate): the default label format is `"{2}"`, and here `{2}` is the
//! item's title, so that by default each bar shows its title (in .NET the labels had only `{0}`
//! and `{1}`, and the default format threw on the first bar, which stopped the whole plot from
//! drawing). An empty label draws nothing.

use std::any::Any;
use std::ops::{Deref, DerefMut};

use super::bar_family::{bar_label_may_show, contains, bar_geometry, draw_bar_label, legend_square, selected_fill, title_or, BarGeometry, BarLabelStyle};
use super::bar_layout::{BarItemRequest, BarLayout, BarLayoutParticipant, BarStacking};
use super::bar_series::LabelPlacement;
use crate::axes::Axis;
use crate::model::{PlotContext, TrackerHitResult};
use crate::rendering::RenderContext;
use crate::series::tracking::format_item;
use crate::series::{DefaultValueCycle, Series, SeriesCommon};
use crate::utilities::{format_composite, FormatArgument};
use crate::{DataPoint, EdgeRenderingMode, PlotterColor, PlotterColors, PlotterError, PlotterRect, ScreenPoint};

/// The tracker format of an interval bar series (C#
/// `IntervalBarSeries.DefaultTrackerFormatString`): title, category axis title, category label,
/// value axis title, start (`{5}` is the end).
pub const INTERVAL_BAR_SERIES_DEFAULT_TRACKER_FORMAT_STRING: &str = "{0}\n{1}: {2}\n{3}: {4}";

/// One interval (C# `IntervalBarItem`).
#[derive(Clone, Debug, PartialEq)]
pub struct IntervalBarItem {
    /// Where the bar starts (C# `Start`, 0).
    pub start: f64,
    /// Where the bar ends (C# `End`, 0).
    pub end: f64,
    /// The item's title (C# `Title`): the default label shows it.
    pub title: String,
    /// The bar's own fill; Automatic for the series' (C# `Color`).
    pub color: PlotterColor,
    /// The category (C# `CategoryIndex`); -1 (the default) for the item's position.
    pub category_index: i32,
}

impl Default for IntervalBarItem {
    fn default() -> IntervalBarItem {
        IntervalBarItem { start: 0.0, end: 0.0, title: String::new(), color: PlotterColors::AUTOMATIC, category_index: -1 }
    }
}

impl IntervalBarItem {
    /// An interval, in the category of its position (C# `new IntervalBarItem(start, end)`).
    pub fn new(start: f64, end: f64) -> IntervalBarItem {
        IntervalBarItem { start, end, ..IntervalBarItem::default() }
    }

    /// An interval with a title (C# `new IntervalBarItem(start, end, title)`).
    pub fn with_title(start: f64, end: f64, title: impl Into<String>) -> IntervalBarItem {
        IntervalBarItem { start, end, title: title.into(), ..IntervalBarItem::default() }
    }
}

/// Bars from a start to an end value (C# `IntervalBarSeries`), transposable like the bar series:
/// the categories on the Left for a Gantt chart.
///
/// ```
/// use codebrix_plotter::axes::{AxisPosition, CategoryAxis};
/// use codebrix_plotter::series::{IntervalBarItem, IntervalBarSeries};
/// use codebrix_plotter::PlotModel;
///
/// let mut model = PlotModel::new();
/// model.axes.push(CategoryAxis::with_labels(AxisPosition::Left, ["Design", "Build"]));
/// model.series.push(IntervalBarSeries::from_items([IntervalBarItem::with_title(0.0, 4.0, "spec"), IntervalBarItem::new(3.0, 12.0)]));
/// model.update(true);
/// assert_eq!((model.series[0].common().min_x(), model.series[0].common().max_x()), (0.0, 12.0));
/// ```
#[derive(Clone, Debug)]
pub struct IntervalBarSeries {
    /// The members every series has (the series dereferences to them). The tracker format
    /// defaults to [`INTERVAL_BAR_SERIES_DEFAULT_TRACKER_FORMAT_STRING`].
    pub series: SeriesCommon,
    /// The intervals, in category order (C# `Items`).
    pub items: Vec<IntervalBarItem>,
    /// The bar width, relative to the other series on the category axis (C# `BarWidth`, 1).
    pub bar_width: f64,
    /// The fill; Automatic for the next colour of the model's cycle (C# `FillColor`).
    pub fill_color: PlotterColor,
    /// The outline colour (C# `StrokeColor`, black).
    pub stroke_color: PlotterColor,
    /// The outline thickness (C# `StrokeThickness`, 1).
    pub stroke_thickness: f64,
    /// The composite format of the labels: `{0}` the start, `{1}` the end, `{2}` the item's
    /// title; empty for no labels (C# `LabelFormatString`, `"{2}"`).
    pub label_format_string: String,
    /// Where the labels go (C# `LabelPlacement`, Middle).
    pub label_placement: LabelPlacement,
    /// Screen units between a label and the bar's end or start (C# `LabelMargin`, 4).
    pub label_margin: f64,
    /// The labels' rotation in degrees (C# `LabelAngle`, 0).
    pub label_angle: f64,
    /// The labels' colour; Undefined or Automatic for the series' text colour (C# `LabelColor`).
    pub label_color: PlotterColor,
    /// What the series computed (read it through the getters).
    pub computed: IntervalBarSeriesComputed,
}

/// What an interval bar series computes: its actual fill and the bar layout.
#[derive(Clone, Debug)]
pub struct IntervalBarSeriesComputed {
    pub(crate) actual_fill_color: PlotterColor,
    pub(crate) layout: BarLayout,
}

impl Default for IntervalBarSeriesComputed {
    fn default() -> IntervalBarSeriesComputed {
        IntervalBarSeriesComputed { actual_fill_color: PlotterColors::UNDEFINED, layout: BarLayout::default() }
    }
}

impl Default for IntervalBarSeries {
    fn default() -> IntervalBarSeries {
        IntervalBarSeries {
            series: SeriesCommon { tracker_format_string: INTERVAL_BAR_SERIES_DEFAULT_TRACKER_FORMAT_STRING.to_string(), ..SeriesCommon::default() },
            items: Vec::new(),
            bar_width: 1.0,
            fill_color: PlotterColors::AUTOMATIC,
            stroke_color: PlotterColors::BLACK,
            stroke_thickness: 1.0,
            label_format_string: "{2}".to_string(),
            label_placement: LabelPlacement::Middle,
            label_margin: 4.0,
            label_angle: 0.0,
            label_color: PlotterColors::UNDEFINED,
            computed: IntervalBarSeriesComputed::default(),
        }
    }
}

impl Deref for IntervalBarSeries {
    type Target = SeriesCommon;
    fn deref(&self) -> &SeriesCommon {
        &self.series
    }
}

impl DerefMut for IntervalBarSeries {
    fn deref_mut(&mut self) -> &mut SeriesCommon {
        &mut self.series
    }
}

impl IntervalBarSeries {
    /// An interval bar series of items, everything else default.
    pub fn from_items(items: impl IntoIterator<Item = IntervalBarItem>) -> IntervalBarSeries {
        IntervalBarSeries { items: items.into_iter().collect(), ..Default::default() }
    }

    /// The fill drawn, after `update` (C# `ActualFillColor`).
    pub fn actual_fill_color(&self) -> PlotterColor {
        self.computed.actual_fill_color
    }

    /// Always true (C# `IsStacked`): interval bars share the slot of the stack group "".
    pub fn is_stacked(&self) -> bool {
        true
    }

    /// Always true (C# `OverlapsStack`): interval bars add nothing to the stacks.
    pub fn overlaps_stack(&self) -> bool {
        true
    }

    /// Always "" (C# `StackGroup`).
    pub fn stack_group(&self) -> &str {
        ""
    }

    /// The bar layout the model computed for the series.
    pub fn layout(&self) -> &BarLayout {
        &self.computed.layout
    }

    /// The fill of an item: its own colour, else the series' actual fill.
    pub fn item_fill_color(&self, item: &IntervalBarItem) -> PlotterColor {
        if item.color.is_automatic() {
            self.computed.actual_fill_color
        } else {
            item.color
        }
    }

    fn geometry(&self, index: usize, x: &dyn Axis, y: &dyn Axis) -> Option<BarGeometry> {
        let item = self.items.get(index)?;
        let p = self.computed.layout.placement(index)?;
        if !x.is_valid_value(item.start) {
            return None;
        }
        bar_geometry(x, y, p, item.start, item.end)
    }

    /// The rectangle of item `index` on the screen, after layout (`None` when it draws no bar).
    pub fn item_rectangle(&self, ctx: &PlotContext<'_>, index: usize) -> Option<PlotterRect> {
        let (x, y) = (ctx.axis(self.series.computed.x_axis)?, ctx.axis(self.series.computed.y_axis)?);
        self.geometry(index, x, y).map(|g| g.rect)
    }
}

impl BarLayoutParticipant for IntervalBarSeries {
    fn bar_width(&self) -> f64 {
        self.bar_width
    }

    fn stacking(&self) -> BarStacking<'_> {
        BarStacking::Overlapping("")
    }

    fn bar_items(&self, out: &mut Vec<BarItemRequest>) {
        out.extend(self.items.iter().map(|it| BarItemRequest { category_index: it.category_index, stack_value: f64::NAN }));
    }

    fn bar_layout_mut(&mut self) -> &mut BarLayout {
        &mut self.computed.layout
    }
}

impl Series for IntervalBarSeries {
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

    /// The animation hook (`crate::animation`): every item's start and end.
    fn animated_values(&self) -> Option<crate::animation::AnimatedValues> {
        Some(crate::animation::AnimatedValues::of_list(crate::animation::series_hooks::list_of(&self.items, |b| [b.start, b.end])))
    }

    fn animated_values_into(&self, out: &mut crate::animation::AnimatedValues) -> bool {
        crate::animation::series_hooks::shape_into(out, &[], 1);
        crate::animation::series_hooks::list_into(&self.items, |b| [b.start, b.end], &mut out.lists[0]);
        true
    }

    fn set_animated_values(&mut self, values: &crate::animation::AnimatedValues) {
        crate::animation::series_hooks::write_list(values.lists.first(), 2, &mut self.items, |b, r| {
            b.start = r[0];
            b.end = r[1];
        });
    }

    /// The entrance: every bar grows from its start.
    fn entrance_values(&self, values: &crate::animation::AnimatedValues) -> Option<crate::animation::AnimatedValues> {
        Some(crate::animation::series_hooks::with_field(values, 0, 1, |_, r| r[0]))
    }

    fn as_bar_layout_participant(&self) -> Option<&dyn BarLayoutParticipant> {
        Some(self)
    }

    fn as_bar_layout_participant_mut(&mut self) -> Option<&mut dyn BarLayoutParticipant> {
        Some(self)
    }

    /// The value extent: the smallest and largest start or end (numbers only).
    fn update_max_min(&mut self) {
        let (mut lo, mut hi) = (f64::NAN, f64::NAN);
        for v in self.items.iter().flat_map(|it| [it.start, it.end]).filter(|v| v.is_finite()) {
            lo = if lo.is_nan() { v } else { lo.min(v) };
            hi = if hi.is_nan() { v } else { hi.max(v) };
        }
        self.series.set_data_extent(lo, hi, f64::NAN, f64::NAN);
    }

    fn set_default_values(&mut self, cycle: &mut DefaultValueCycle<'_>) {
        self.computed.actual_fill_color = if self.fill_color.is_automatic() { cycle.next_color() } else { self.fill_color };
    }

    fn render(&mut self, rc: &mut dyn RenderContext, ctx: &PlotContext<'_>) -> Result<(), PlotterError> {
        let (Some(x), Some(y)) = (ctx.axis(self.series.computed.x_axis), ctx.axis(self.series.computed.y_axis)) else {
            return Err(PlotterError::new("an interval bar series was rendered without its axes; call model.update(true) after changing the model"));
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
            if !self.label_format_string.is_empty() && bar_label_may_show(&g.rect, label_clip, label_size, self.label_margin) {
                match format_composite(&self.label_format_string, &[&item.start, &item.end, &item.title.as_str()]) {
                    Ok(text) => draw_bar_label(rc, &ctx.defaults, (x, y), &g, item.end >= item.start, &text, &style),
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

    /// The bar under the point (`interpolate` changes nothing; observed).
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
            let args: [&dyn FormatArgument; 6] = [&self.series.title.as_str(), &title_or(y, "Category"), &label.as_str(), &title_or(x, "Value"), &item.start, &item.end];
            let named: [(&str, &dyn FormatArgument); 3] = [("Start", &item.start), ("End", &item.end), ("Title", &item.title.as_str())];
            let text = format_item(&self.series.tracker_format_string, &args, &named).unwrap_or_else(|e| e.message().to_string());
            return Some(TrackerHitResult {
                series: None,
                data_point: DataPoint::new(category as f64, (item.start + item.end) * 0.5),
                item: Some(i),
                index: i as f64,
                position: point,
                text,
                line_extents: PlotterRect::default(),
                x_axis: c.x_axis,
                y_axis: c.y_axis,
            });
        }
        None
    }
}
