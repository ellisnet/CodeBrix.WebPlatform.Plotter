//! `RectangleBarSeries` and `RectangleBarItem` (C# `RectangleBarSeries`, `RectangleBarItem`):
//! rectangles in data space, NOT category-based (not a bar layout participant). Observed in the
//! .NET library (the observation program, sections bs4draw, bs4track, bs4legend,
//! bs4probe):
//!
//! - per item, in order: the rectangle between (x0, y0) and (x1, y1) (either corner first; the
//!   item's colour or the fill, the stroke colour and thickness, the series' edge mode or
//!   PreferSharpness), then its label at the rectangle's centre (alignment Center / Middle, the
//!   series' font and text colour): `{0}` x0, `{1}` x1, `{2}` y0, `{3}` y1, `{4}` the title;
//! - the fill is the model's next colour when Automatic; a selected series fills every rectangle
//!   with the selection colour;
//! - the tracker hits the first rectangle under the point; its text `{0}` the title, `{1}` the x
//!   axis' title (else "X"), `{2}` x0, `{3}` x1, `{4}` the y axis' title (else "Y"), `{5}` y0,
//!   `{6}` y1; the position is the point itself.
//!
//! DIFFERENCES FROM .NET (deliberate): an item with a coordinate that is not a number is left
//! out of the data extent and not drawn (.NET's extent became NaN, so the axes fell back to
//! 0..100); a coordinate the axis cannot show (0 on a logarithmic axis) is drawn at the axis'
//! clip minimum (.NET drew it at the screen coordinate -1); an empty label draws nothing; the
//! tracker's data point is the rectangle's centre and it names the series' axes (.NET reported
//! (item index, centre y) and no axes).

use std::any::Any;
use std::ops::{Deref, DerefMut};

use super::bar_family::{bar_label_may_show, contains, legend_square, selected_fill};
use crate::axes::Axis;
use crate::model::{PlotContext, TrackerHitResult};
use crate::rendering::RenderContext;
use crate::series::tracking::{axis_title_or, format_item};
use crate::series::{DefaultValueCycle, Series, SeriesCommon};
use crate::utilities::{format_composite, FormatArgument};
use crate::{DataPoint, EdgeRenderingMode, HorizontalAlignment, PlotterColor, PlotterColors, PlotterError, PlotterRect, ScreenPoint, VerticalAlignment};

/// The tracker format of a rectangle bar series (C#
/// `RectangleBarSeries.DefaultTrackerFormatString`): title, x axis title, x0, x1, y axis title,
/// y0, y1.
pub const RECTANGLE_BAR_SERIES_DEFAULT_TRACKER_FORMAT_STRING: &str = "{0}\n{1}: {2} {3}\n{4}: {5} {6}";

/// One rectangle (C# `RectangleBarItem`).
#[derive(Clone, Debug, PartialEq)]
pub struct RectangleBarItem {
    /// One x end (C# `X0`, 0).
    pub x0: f64,
    /// One y end (C# `Y0`, 0).
    pub y0: f64,
    /// The other x end (C# `X1`, 0).
    pub x1: f64,
    /// The other y end (C# `Y1`, 0).
    pub y1: f64,
    /// The rectangle's own fill; Automatic for the series' (C# `Color`).
    pub color: PlotterColor,
    /// The item's title (C# `Title`): `{4}` of the label format.
    pub title: String,
}

impl Default for RectangleBarItem {
    fn default() -> RectangleBarItem {
        RectangleBarItem { x0: 0.0, y0: 0.0, x1: 0.0, y1: 0.0, color: PlotterColors::AUTOMATIC, title: String::new() }
    }
}

impl RectangleBarItem {
    /// A rectangle between two corners (C# `new RectangleBarItem(x0, y0, x1, y1)`).
    pub fn new(x0: f64, y0: f64, x1: f64, y1: f64) -> RectangleBarItem {
        RectangleBarItem { x0, y0, x1, y1, ..RectangleBarItem::default() }
    }

    /// The rectangle with a title.
    pub fn with_title(mut self, title: impl Into<String>) -> RectangleBarItem {
        self.title = title.into();
        self
    }

    /// The rectangle with a fill of its own.
    pub fn with_color(mut self, color: PlotterColor) -> RectangleBarItem {
        self.color = color;
        self
    }

    fn is_defined(&self) -> bool {
        self.x0.is_finite() && self.x1.is_finite() && self.y0.is_finite() && self.y1.is_finite()
    }
}

/// Rectangles in data space (C# `RectangleBarSeries`).
///
/// ```
/// use codebrix_plotter::series::{RectangleBarItem, RectangleBarSeries};
/// use codebrix_plotter::PlotModel;
///
/// let mut model = PlotModel::new();
/// model.series.push(RectangleBarSeries::from_items([RectangleBarItem::new(0.0, 0.0, 2.0, 3.0).with_title("one")]));
/// model.update(true);
/// assert_eq!(model.series[0].common().max_y(), 3.0);
/// ```
#[derive(Clone, Debug)]
pub struct RectangleBarSeries {
    /// The members every series has (the series dereferences to them). The tracker format
    /// defaults to [`RECTANGLE_BAR_SERIES_DEFAULT_TRACKER_FORMAT_STRING`].
    pub series: SeriesCommon,
    /// The rectangles (C# `Items`).
    pub items: Vec<RectangleBarItem>,
    /// The fill; Automatic for the next colour of the model's cycle (C# `FillColor`).
    pub fill_color: PlotterColor,
    /// The outline colour (C# `StrokeColor`, black).
    pub stroke_color: PlotterColor,
    /// The outline thickness (C# `StrokeThickness`, 1).
    pub stroke_thickness: f64,
    /// The composite format of the labels: `{0}` x0, `{1}` x1, `{2}` y0, `{3}` y1, `{4}` the
    /// title; empty for no labels (C# `LabelFormatString`, `"{4}"`).
    pub label_format_string: String,
    /// What the series computed (read it through the getters).
    pub computed: RectangleBarSeriesComputed,
}

/// What a rectangle bar series computes: its actual fill.
#[derive(Clone, Debug)]
pub struct RectangleBarSeriesComputed {
    pub(crate) actual_fill_color: PlotterColor,
}

impl Default for RectangleBarSeriesComputed {
    fn default() -> RectangleBarSeriesComputed {
        RectangleBarSeriesComputed { actual_fill_color: PlotterColors::UNDEFINED }
    }
}

impl Default for RectangleBarSeries {
    fn default() -> RectangleBarSeries {
        RectangleBarSeries {
            series: SeriesCommon { tracker_format_string: RECTANGLE_BAR_SERIES_DEFAULT_TRACKER_FORMAT_STRING.to_string(), ..SeriesCommon::default() },
            items: Vec::new(),
            fill_color: PlotterColors::AUTOMATIC,
            stroke_color: PlotterColors::BLACK,
            stroke_thickness: 1.0,
            label_format_string: "{4}".to_string(),
            computed: RectangleBarSeriesComputed::default(),
        }
    }
}

impl Deref for RectangleBarSeries {
    type Target = SeriesCommon;
    fn deref(&self) -> &SeriesCommon {
        &self.series
    }
}

impl DerefMut for RectangleBarSeries {
    fn deref_mut(&mut self) -> &mut SeriesCommon {
        &mut self.series
    }
}

/// A coordinate the axis can show: itself, else (finite but not showable, e.g. 0 on a
/// logarithmic axis) the axis' clip minimum.
fn showable(axis: &dyn Axis, v: f64) -> f64 {
    if axis.is_valid_value(v) {
        v
    } else {
        axis.common().clip_minimum()
    }
}

impl RectangleBarSeries {
    /// A rectangle bar series of items, everything else default.
    pub fn from_items(items: impl IntoIterator<Item = RectangleBarItem>) -> RectangleBarSeries {
        RectangleBarSeries { items: items.into_iter().collect(), ..Default::default() }
    }

    /// The fill drawn, after `update` (C# `ActualFillColor`).
    pub fn actual_fill_color(&self) -> PlotterColor {
        self.computed.actual_fill_color
    }

    /// The fill of an item: its own colour, else the series' actual fill.
    pub fn item_fill_color(&self, item: &RectangleBarItem) -> PlotterColor {
        if item.color.is_automatic() {
            self.computed.actual_fill_color
        } else {
            item.color
        }
    }

    fn rect(item: &RectangleBarItem, x: &dyn Axis, y: &dyn Axis) -> Option<PlotterRect> {
        if !item.is_defined() {
            return None;
        }
        let p0 = x.transform_xy(showable(x, item.x0), showable(y, item.y0), y);
        let p1 = x.transform_xy(showable(x, item.x1), showable(y, item.y1), y);
        Some(PlotterRect::from_points(p0, p1))
    }

    /// The rectangle of item `index` on the screen, after layout (`None` when it draws nothing).
    pub fn item_rectangle(&self, ctx: &PlotContext<'_>, index: usize) -> Option<PlotterRect> {
        let (x, y) = (ctx.axis(self.series.computed.x_axis)?, ctx.axis(self.series.computed.y_axis)?);
        Self::rect(self.items.get(index)?, x, y)
    }
}

impl Series for RectangleBarSeries {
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

    /// The data extent: the rectangles' ends (items with a coordinate that is not a number are
    /// left out).
    fn update_max_min(&mut self) {
        let defined = || self.items.iter().filter(|it| it.is_defined());
        let min = |v: &mut dyn Iterator<Item = f64>| v.fold(f64::NAN, f64::min);
        let max = |v: &mut dyn Iterator<Item = f64>| v.fold(f64::NAN, f64::max);
        let (min_x, max_x) = (min(&mut defined().flat_map(|it| [it.x0, it.x1])), max(&mut defined().flat_map(|it| [it.x0, it.x1])));
        let (min_y, max_y) = (min(&mut defined().flat_map(|it| [it.y0, it.y1])), max(&mut defined().flat_map(|it| [it.y0, it.y1])));
        self.series.set_data_extent(min_x, max_x, min_y, max_y);
    }

    fn set_default_values(&mut self, cycle: &mut DefaultValueCycle<'_>) {
        self.computed.actual_fill_color = if self.fill_color.is_automatic() { cycle.next_color() } else { self.fill_color };
    }

    fn render(&mut self, rc: &mut dyn RenderContext, ctx: &PlotContext<'_>) -> Result<(), PlotterError> {
        let (Some(x), Some(y)) = (ctx.axis(self.series.computed.x_axis), ctx.axis(self.series.computed.y_axis)) else {
            return Err(PlotterError::new("a rectangle bar series was rendered without its axes; call model.update(true) after changing the model"));
        };
        let e = &self.series.element;
        let d = &ctx.defaults;
        let mode = e.edge_rendering_mode.get_actual(EdgeRenderingMode::PreferSharpness);
        let label_clip = ctx.clipping_rect(self.series.computed.x_axis, self.series.computed.y_axis);
        let label_size = self.series.element.actual_font_size(&ctx.defaults);
        let mut first_error = None;
        for item in &self.items {
            let Some(r) = Self::rect(item, x, y) else { continue };
            rc.draw_rectangle(r, selected_fill(e, self.item_fill_color(item), d), self.stroke_color, self.stroke_thickness, mode);
            if self.label_format_string.is_empty() || !bar_label_may_show(&r, label_clip, label_size, 0.0) {
                continue;
            }
            match format_composite(&self.label_format_string, &[&item.x0, &item.x1, &item.y0, &item.y1, &item.title.as_str()]) {
                Ok(text) if !text.is_empty() => {
                    rc.draw_text(r.center(), &text, e.actual_text_color(d), e.actual_font(d), e.actual_font_size(d), e.font_weight, 0.0, HorizontalAlignment::Center, VerticalAlignment::Middle, None);
                }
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

    /// The first rectangle under the point (`interpolate` changes nothing).
    fn get_nearest_point(&self, ctx: &PlotContext<'_>, point: ScreenPoint, _interpolate: bool) -> Option<TrackerHitResult> {
        let c = &self.series.computed;
        let (x, y) = (ctx.axis(c.x_axis)?, ctx.axis(c.y_axis)?);
        for (i, item) in self.items.iter().enumerate() {
            let Some(r) = Self::rect(item, x, y) else { continue };
            if !contains(&r, point) {
                continue;
            }
            let args: [&dyn FormatArgument; 7] = [&self.series.title.as_str(), &axis_title_or(x, "X"), &item.x0, &item.x1, &axis_title_or(y, "Y"), &item.y0, &item.y1];
            let named: [(&str, &dyn FormatArgument); 5] = [("X0", &item.x0), ("X1", &item.x1), ("Y0", &item.y0), ("Y1", &item.y1), ("Title", &item.title.as_str())];
            let text = format_item(&self.series.tracker_format_string, &args, &named).unwrap_or_else(|e| e.message().to_string());
            let center = DataPoint::new((item.x0 + item.x1) * 0.5, (item.y0 + item.y1) * 0.5);
            return Some(TrackerHitResult { series: None, data_point: center, item: Some(i), index: i as f64, position: point, text, line_extents: PlotterRect::default(), x_axis: c.x_axis, y_axis: c.y_axis });
        }
        None
    }
}
