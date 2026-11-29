//! `HistogramSeries` and `HistogramItem` (C# `HistogramSeries`, `HistogramItem`): one bar per bin,
//! as wide as the bin and as high as its density (area / width). Observed in the .NET library on
//! (the observation program, sections bs4defaults, bs4draw, bs4track, bs4legend,
//! bs4probe):
//!
//! - per item, in order: the rectangle from (start, `base_value`) to (end, height)
//!   (`draw_rectangle`: the colour mapping's colour - by default the item's colour, else the
//!   negative fill for a negative height when set, else the fill; the negative stroke for a
//!   negative height when set, else the stroke colour; the stroke thickness; the series' edge mode
//!   or PreferSharpness), then its label;
//! - labels (`{0}` the height, `{1}` the start, `{2}` the end, `{3}` the area, `{4}` the count),
//!   centred across the bar and ALIGNED (not offset) along it, the series' font and text colour:
//!   Outside `label_margin` beyond the bar's end, aligned away from the base; Inside `label_margin`
//!   inside the end, aligned towards the base; Middle in the middle, moved `label_margin` towards
//!   the base; Base `label_margin` from the base, aligned away from it;
//! - the data extent: x the smallest start and largest end, y the heights and 0; the actual base
//!   line (`base_line`, else 0 - 1 where the axis cannot show 0) joins the y axis' range;
//! - the tracker hits the first item that contains the point's data point
//!   ([`HistogramItem::contains`]); text `{0}` the title, `{1}` the x axis' title (else "X"), `{2}`
//!   x, `{3}` the y axis' title (else "Y"), `{4}` y, `{5}` start, `{6}` end, `{7}` height, `{8}`
//!   area, `{9}` count; the position is the point itself.
//!
//! DIFFERENCES FROM .NET (deliberate): an item with a start, end or area that is not a number,
//! or of zero width, is left out of the extents and not drawn (.NET drew NaN and infinite
//! rectangles and its extent became NaN / infinite); a selected series fills its bars with the
//! selection colour (.NET: unchanged); the tracker result names the series' axes (.NET: none);
//! with no items `min_value` / `max_value` are NaN (.NET: 0).

use std::any::Any;
use std::fmt;
use std::ops::{Deref, DerefMut};
use std::rc::Rc;

use crate::axes::Axis;
use crate::model::{PlotContext, TrackerHitResult};
use crate::rendering::RenderContext;
use crate::series::bar::{bar_label_may_show, legend_square, selected_fill};
use crate::series::tracking::axis_title_or;
use crate::series::{AxisRangeSink, DefaultValueCycle, LabelPlacement, Series, SeriesCommon};
use crate::utilities::{format_composite, FormatArgument};
use crate::{DataPoint, EdgeRenderingMode, HorizontalAlignment, PlotterColor, PlotterColors, PlotterError, PlotterRect, ScreenPoint, VerticalAlignment};

/// The tracker format of a histogram series (C# `HistogramSeries.DefaultTrackerFormatString`):
/// start, end, height, area and count.
pub const HISTOGRAM_SERIES_DEFAULT_TRACKER_FORMAT_STRING: &str = "Start: {5}\nEnd: {6}\nValue: {7}\nArea: {8}\nCount: {9}";

/// One bin of a histogram (C# `HistogramItem`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HistogramItem {
    /// Where the bin starts (C# `RangeStart`).
    pub range_start: f64,
    /// Where the bin ends (C# `RangeEnd`).
    pub range_end: f64,
    /// The bin's area (C# `Area`): its height is the area divided by the width.
    pub area: f64,
    /// The number of samples in the bin (C# `Count`).
    pub count: i32,
    /// The bin's own fill; Automatic for the series' (C# `Color`).
    pub color: PlotterColor,
}

impl HistogramItem {
    /// A bin (C# `new HistogramItem(rangeStart, rangeEnd, area, count)`).
    pub fn new(range_start: f64, range_end: f64, area: f64, count: i32) -> HistogramItem {
        HistogramItem { range_start, range_end, area, count, color: PlotterColors::AUTOMATIC }
    }

    /// A bin with a fill of its own (C# `new HistogramItem(rangeStart, rangeEnd, area, count,
    /// color)`).
    pub fn with_color(range_start: f64, range_end: f64, area: f64, count: i32, color: PlotterColor) -> HistogramItem {
        HistogramItem { range_start, range_end, area, count, color }
    }

    /// The width, `range_end - range_start` (C# `Width`).
    pub fn width(&self) -> f64 {
        self.range_end - self.range_start
    }

    /// The height, `area / width` (C# `Height`; infinite for a zero width, as C#).
    pub fn height(&self) -> f64 {
        self.area / self.width()
    }

    /// The value, the height (C# `Value`).
    pub fn value(&self) -> f64 {
        self.height()
    }

    /// The middle of the bin (C# `RangeCenter`).
    pub fn range_center(&self) -> f64 {
        self.range_start + self.width() * 0.5
    }

    /// True when the point is in the bin (C# `Contains`, observed): x between the bin's ends and
    /// y between 0 and the height, the ends included.
    pub fn contains(&self, p: DataPoint) -> bool {
        let (x0, x1) = (self.range_start.min(self.range_end), self.range_start.max(self.range_end));
        let h = self.height();
        let (y0, y1) = (h.min(0.0), h.max(0.0));
        p.x >= x0 && p.x <= x1 && p.y >= y0 && p.y <= y1
    }

    fn is_drawable(&self) -> bool {
        self.range_start.is_finite() && self.range_end.is_finite() && self.area.is_finite() && self.width() != 0.0
    }
}

impl fmt::Display for HistogramItem {
    /// `start end area count` (C# `ToString()`, observed "1 3 -4 5").
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} {} {} {}", self.range_start, self.range_end, self.area, self.count)
    }
}

/// The colour mapping of a histogram (C# `Func<HistogramItem, PlotterColor> ColorMapping`).
pub type HistogramColorMapping = Rc<dyn Fn(&HistogramItem) -> PlotterColor>;

/// A histogram (C# `HistogramSeries`): fill `items`, for example from
/// [`HistogramHelpers::collect`](super::HistogramHelpers::collect).
///
/// ```
/// use codebrix_plotter::series::{BinningOptions, HistogramHelpers, HistogramSeries};
/// use codebrix_plotter::PlotModel;
///
/// let samples = [1.0, 2.0, 2.5, 3.0, 3.5, 3.7, 4.2];
/// let breaks = HistogramHelpers::create_uniform_bins(0.0, 5.0, 5).unwrap();
/// let mut model = PlotModel::new();
/// model.series.push(HistogramSeries::from_items(HistogramHelpers::collect(samples, breaks, &BinningOptions::default()).unwrap()));
/// model.update(true);
/// assert!(model.get_last_plot_error().is_none());
/// ```
///
/// C# `ItemsSource` + `Mapping` (reflection binding) are replaced by filling `items`.
#[derive(Clone)]
pub struct HistogramSeries {
    /// The members every series has (the series dereferences to them). The tracker format
    /// defaults to [`HISTOGRAM_SERIES_DEFAULT_TRACKER_FORMAT_STRING`].
    pub series: SeriesCommon,
    /// The bins (C# `Items`).
    pub items: Vec<HistogramItem>,
    /// The fill; Automatic for the next colour of the model's cycle (C# `FillColor`).
    pub fill_color: PlotterColor,
    /// The outline colour (C# `StrokeColor`, black).
    pub stroke_color: PlotterColor,
    /// The outline thickness (C# `StrokeThickness`, 0).
    pub stroke_thickness: f64,
    /// The fill of bins with a negative height; Undefined for the fill (C# `NegativeFillColor`).
    pub negative_fill_color: PlotterColor,
    /// The outline of bins with a negative height; Undefined for the stroke colour (C#
    /// `NegativeStrokeColor`).
    pub negative_stroke_color: PlotterColor,
    /// Where the bars start along the y axis (C# `BaseValue`, 0).
    pub base_value: f64,
    /// The base line included in the y axis' range; NaN for 0 (C# `BaseLine`).
    pub base_line: f64,
    /// The colour of each bin; `None` for the default (the item's colour, else the negative fill
    /// for a negative height when set, else the fill) (C# `ColorMapping`).
    pub color_mapping: Option<HistogramColorMapping>,
    /// The composite format of the labels: `{0}` the height, `{1}` the start, `{2}` the end,
    /// `{3}` the area, `{4}` the count; empty for no labels (C# `LabelFormatString`).
    pub label_format_string: String,
    /// Screen units between a label and the bar (C# `LabelMargin`, 0).
    pub label_margin: f64,
    /// Where the labels go (C# `LabelPlacement`, Outside).
    pub label_placement: LabelPlacement,
    /// What the series computed (read it through the getters).
    pub computed: HistogramSeriesComputed,
}

/// What a histogram series computes: its actual fill and base line and the value range.
#[derive(Clone, Debug)]
pub struct HistogramSeriesComputed {
    pub(crate) actual_fill_color: PlotterColor,
    pub(crate) actual_base_line: f64,
    pub(crate) min_value: f64,
    pub(crate) max_value: f64,
}

impl Default for HistogramSeriesComputed {
    fn default() -> HistogramSeriesComputed {
        HistogramSeriesComputed { actual_fill_color: PlotterColors::UNDEFINED, actual_base_line: f64::NAN, min_value: f64::NAN, max_value: f64::NAN }
    }
}

impl Default for HistogramSeries {
    fn default() -> HistogramSeries {
        HistogramSeries {
            series: SeriesCommon { tracker_format_string: HISTOGRAM_SERIES_DEFAULT_TRACKER_FORMAT_STRING.to_string(), ..SeriesCommon::default() },
            items: Vec::new(),
            fill_color: PlotterColors::AUTOMATIC,
            stroke_color: PlotterColors::BLACK,
            stroke_thickness: 0.0,
            negative_fill_color: PlotterColors::UNDEFINED,
            negative_stroke_color: PlotterColors::UNDEFINED,
            base_value: 0.0,
            base_line: f64::NAN,
            color_mapping: None,
            label_format_string: String::new(),
            label_margin: 0.0,
            label_placement: LabelPlacement::Outside,
            computed: HistogramSeriesComputed::default(),
        }
    }
}

impl fmt::Debug for HistogramSeries {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("HistogramSeries")
            .field("series", &self.series)
            .field("items", &self.items.len())
            .field("fill_color", &self.fill_color)
            .field("color_mapping", &self.color_mapping.is_some())
            .field("label_format_string", &self.label_format_string)
            .finish_non_exhaustive()
    }
}

impl Deref for HistogramSeries {
    type Target = SeriesCommon;
    fn deref(&self) -> &SeriesCommon {
        &self.series
    }
}

impl DerefMut for HistogramSeries {
    fn deref_mut(&mut self) -> &mut SeriesCommon {
        &mut self.series
    }
}

impl HistogramSeries {
    /// A histogram of items, everything else default.
    pub fn from_items(items: impl IntoIterator<Item = HistogramItem>) -> HistogramSeries {
        HistogramSeries { items: items.into_iter().collect(), ..Default::default() }
    }

    /// The fill drawn, after `update` (C# `ActualFillColor`).
    pub fn actual_fill_color(&self) -> PlotterColor {
        self.computed.actual_fill_color
    }

    /// The base line included in the y axis' range, after `update` (C# `ActualBaseLine`).
    pub fn actual_base_line(&self) -> f64 {
        self.computed.actual_base_line
    }

    /// The smallest height, NaN for none (C# `MinValue`).
    pub fn min_value(&self) -> f64 {
        self.computed.min_value
    }

    /// The largest height, NaN for none (C# `MaxValue`).
    pub fn max_value(&self) -> f64 {
        self.computed.max_value
    }

    /// The fill of an item (the colour mapping, else the default mapping).
    pub fn item_fill_color(&self, item: &HistogramItem) -> PlotterColor {
        if let Some(map) = &self.color_mapping {
            return map(item);
        }
        if !item.color.is_automatic() {
            item.color
        } else if item.height() < 0.0 && !self.negative_fill_color.is_undefined() {
            self.negative_fill_color
        } else {
            self.computed.actual_fill_color
        }
    }

    /// The stroke of an item.
    pub fn item_stroke_color(&self, item: &HistogramItem) -> PlotterColor {
        if item.height() < 0.0 && !self.negative_stroke_color.is_undefined() {
            self.negative_stroke_color
        } else {
            self.stroke_color
        }
    }

    fn rect(&self, item: &HistogramItem, x: &dyn Axis, y: &dyn Axis) -> Option<PlotterRect> {
        if !item.is_drawable() {
            return None;
        }
        Some(PlotterRect::from_points(x.transform_xy(item.range_start, self.base_value, y), x.transform_xy(item.range_end, item.height(), y)))
    }

    /// The rectangle of item `index` on the screen, after layout (`None` when it draws nothing).
    pub fn item_rectangle(&self, ctx: &PlotContext<'_>, index: usize) -> Option<PlotterRect> {
        let (x, y) = (ctx.axis(self.series.computed.x_axis)?, ctx.axis(self.series.computed.y_axis)?);
        self.rect(self.items.get(index)?, x, y)
    }

    /// Draws one label (module notes).
    fn render_label(&self, rc: &mut dyn RenderContext, ctx: &PlotContext<'_>, x: &dyn Axis, y: &dyn Axis, item: &HistogramItem, text: &str) {
        let center = item.range_center();
        let (b, t) = (x.transform_xy(center, self.base_value, y), x.transform_xy(center, item.height(), y));
        let along_y = !x.common().is_vertical();
        let (s_base, s_top) = if along_y { (b.y, t.y) } else { (b.x, t.x) };
        let d = s_top - s_base;
        let sign = if d != 0.0 {
            d.signum()
        } else {
            if y.common().scale() < 0.0 {
                -1.0
            } else {
                1.0
            }
        };
        let m = self.label_margin;
        // `away`: aligned away from the base (true) or towards it (false); None: centred.
        let (along, away) = match self.label_placement {
            LabelPlacement::Outside => (s_top + sign * m, Some(true)),
            LabelPlacement::Inside => (s_top - sign * m, Some(false)),
            LabelPlacement::Middle => ((s_base + s_top) * 0.5 - sign * m, None),
            LabelPlacement::Base => (s_base + sign * m, Some(true)),
        };
        let forward = away.map(|a| if a { sign > 0.0 } else { sign < 0.0 });
        let (p, ha, va) = if along_y {
            let va = match forward {
                None => VerticalAlignment::Middle,
                Some(true) => VerticalAlignment::Top,
                Some(false) => VerticalAlignment::Bottom,
            };
            (ScreenPoint::new(t.x, along), HorizontalAlignment::Center, va)
        } else {
            let ha = match forward {
                None => HorizontalAlignment::Center,
                Some(true) => HorizontalAlignment::Left,
                Some(false) => HorizontalAlignment::Right,
            };
            (ScreenPoint::new(along, t.y), ha, VerticalAlignment::Middle)
        };
        let e = &self.series.element;
        let dd = &ctx.defaults;
        rc.draw_text(p, text, e.actual_text_color(dd), e.actual_font(dd), e.actual_font_size(dd), e.font_weight, 0.0, ha, va, None);
    }
}

impl Series for HistogramSeries {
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

    /// The animation hook (`crate::animation`): every bin's range and area.
    fn animated_values(&self) -> Option<crate::animation::AnimatedValues> {
        Some(crate::animation::AnimatedValues::of_list(crate::animation::series_hooks::list_of(&self.items, |b| [b.range_start, b.range_end, b.area])))
    }

    fn animated_values_into(&self, out: &mut crate::animation::AnimatedValues) -> bool {
        crate::animation::series_hooks::shape_into(out, &[], 1);
        crate::animation::series_hooks::list_into(&self.items, |b| [b.range_start, b.range_end, b.area], &mut out.lists[0]);
        true
    }

    fn set_animated_values(&mut self, values: &crate::animation::AnimatedValues) {
        crate::animation::series_hooks::write_list(values.lists.first(), 3, &mut self.items, |b, r| {
            b.range_start = r[0];
            b.range_end = r[1];
            b.area = r[2];
        });
    }

    /// The entrance: every bin grows from nothing.
    fn entrance_values(&self, values: &crate::animation::AnimatedValues) -> Option<crate::animation::AnimatedValues> {
        Some(crate::animation::series_hooks::rise_from(values, 2, 0.0))
    }

    /// The data extent (x: the bins' ends; y: the heights and 0) and the value range.
    fn update_max_min(&mut self) {
        let drawable = || self.items.iter().filter(|it| it.is_drawable());
        let min_x = drawable().flat_map(|it| [it.range_start, it.range_end]).fold(f64::NAN, f64::min);
        let max_x = drawable().flat_map(|it| [it.range_start, it.range_end]).fold(f64::NAN, f64::max);
        let min_v = drawable().map(|it| it.height()).fold(f64::NAN, f64::min);
        let max_v = drawable().map(|it| it.height()).fold(f64::NAN, f64::max);
        let (min_y, max_y) = if min_v.is_nan() { (f64::NAN, f64::NAN) } else { (min_v.min(0.0), max_v.max(0.0)) };
        self.computed.min_value = min_v;
        self.computed.max_value = max_v;
        self.series.set_data_extent(min_x, max_x, min_y, max_y);
    }

    /// The data extent and the actual base line into the axes.
    fn update_axis_max_min(&self, sink: &mut AxisRangeSink<'_>) {
        let c = &self.series.computed;
        sink.include_range(c.x_axis, c.min_x, c.max_x);
        sink.include_range(c.y_axis, c.min_y, c.max_y);
        let base = if !self.base_line.is_nan() {
            self.base_line
        } else if sink.axis(c.y_axis).is_none_or(|a| a.is_valid_value(0.0)) {
            0.0
        } else {
            1.0
        };
        sink.include(c.y_axis, base);
    }

    fn set_default_values(&mut self, cycle: &mut DefaultValueCycle<'_>) {
        self.computed.actual_fill_color = if self.fill_color.is_automatic() { cycle.next_color() } else { self.fill_color };
        self.computed.actual_base_line = if !self.base_line.is_nan() { self.base_line } else { 0.0 };
    }

    fn render(&mut self, rc: &mut dyn RenderContext, ctx: &PlotContext<'_>) -> Result<(), PlotterError> {
        let (Some(x), Some(y)) = (ctx.axis(self.series.computed.x_axis), ctx.axis(self.series.computed.y_axis)) else {
            return Err(PlotterError::new("a histogram series was rendered without its axes; call model.update(true) after changing the model"));
        };
        let e = &self.series.element;
        let mode = e.edge_rendering_mode.get_actual(EdgeRenderingMode::PreferSharpness);
        let label_clip = ctx.clipping_rect(self.series.computed.x_axis, self.series.computed.y_axis);
        let label_size = self.series.element.actual_font_size(&ctx.defaults);
        let mut first_error = None;
        for item in &self.items {
            let Some(r) = self.rect(item, x, y) else { continue };
            rc.draw_rectangle(r, selected_fill(e, self.item_fill_color(item), &ctx.defaults), self.item_stroke_color(item), self.stroke_thickness, mode);
            if self.label_format_string.is_empty() || !bar_label_may_show(&r, label_clip, label_size, self.label_margin) {
                continue;
            }
            match format_composite(&self.label_format_string, &[&item.height(), &item.range_start, &item.range_end, &item.area, &item.count]) {
                Ok(text) if !text.is_empty() => self.render_label(rc, ctx, x, y, item, &text),
                Ok(_) => {}
                Err(err) => {
                    first_error.get_or_insert(err);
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

    /// The first bin that contains the point's data point (`interpolate` changes nothing).
    fn get_nearest_point(&self, ctx: &PlotContext<'_>, point: ScreenPoint, _interpolate: bool) -> Option<TrackerHitResult> {
        let c = &self.series.computed;
        let (x, y) = (ctx.axis(c.x_axis)?, ctx.axis(c.y_axis)?);
        let dp = x.inverse_transform_xy(point.x, point.y, y);
        // The ends included, allowing for the last bits of rounding of the inverse transform.
        let near = |it: &HistogramItem| {
            let (e, h) = (1e-9, it.height());
            let (x0, x1) = (it.range_start.min(it.range_end), it.range_start.max(it.range_end));
            let (y0, y1) = (h.min(0.0), h.max(0.0));
            dp.x >= x0 - e * (1.0 + x0.abs()) && dp.x <= x1 + e * (1.0 + x1.abs()) && dp.y >= y0 - e * (1.0 + y0.abs()) && dp.y <= y1 + e * (1.0 + y1.abs())
        };
        let (i, item) = self.items.iter().enumerate().find(|(_, it)| it.is_drawable() && near(it))?;
        let h = item.height();
        let args: [&dyn FormatArgument; 10] = [&self.series.title.as_str(), &axis_title_or(x, "X"), &dp.x, &axis_title_or(y, "Y"), &dp.y, &item.range_start, &item.range_end, &h, &item.area, &item.count];
        let text = format_composite(&self.series.tracker_format_string, &args).unwrap_or_else(|e| e.message().to_string());
        Some(TrackerHitResult { series: None, data_point: dp, item: Some(i), index: i as f64, position: point, text, line_extents: PlotterRect::default(), x_axis: c.x_axis, y_axis: c.y_axis })
    }
}
