//! `HighLowSeries`: a vertical line from low to high per bar, with ticks for open and close (C#
//! `HighLowSeries`), as observed in the .NET library
//! (`out_highlow.txt`, `out_track.txt`, `out_scan.txt`).

use std::any::Any;
use std::ops::{Deref, DerefMut};

use super::common::{bar_window, high_low_tracker_text};
use super::HighLowItem;
use crate::axes::Axis;
use crate::annotations::textual::orientate_vector;
use crate::model::{PlotContext, TrackerHitResult};
use crate::rendering::RenderContext;
use crate::series::tracking::{can_search_by_x, defined_extent, hit_result, is_x_monotonic, nearest_by_x, DefinedExtent};
use crate::series::{DefaultValueCycle, Series, SeriesCommon};
use crate::{DataPoint, LineJoin, LineStyle, PlotterColor, PlotterColors, PlotterError, PlotterRect, ScreenPoint, ScreenVector};

/// The tracker format of high/low and candlestick series (C#
/// `HighLowSeries.DefaultTrackerFormatString`): title, x axis title, x, high, low, open, close.
pub const HIGH_LOW_SERIES_DEFAULT_TRACKER_FORMAT_STRING: &str = "{0}\n{1}: {2}\nHigh: {3:0.###}\nLow: {4:0.###}\nOpen: {5:0.###}\nClose: {6:0.###}";

/// High/low bars (C# `HighLowSeries`): per item a line from its low to its high, a tick to the
/// left at its open and a tick to the right at its close.
///
/// ```
/// use codebrix_plotter::series::{HighLowItem, HighLowSeries};
/// use codebrix_plotter::PlotterColors;
/// let mut s = HighLowSeries::from_items([HighLowItem::new(0.0, 10.0, 5.0, 6.0, 9.0), HighLowItem::new(1.0, 11.0, 7.0, 9.0, 8.0)]);
/// s.color = PlotterColors::BLACK;
/// s.tick_length = 4.0;
/// ```
///
/// DRAWING (observed): one `draw_line` per stroke - low to high, then the open tick (from the
/// open price `tick_length` screen units to the left; turned with transposed axes), then the
/// close tick (to the right) -, each in the actual colour (the selection colour while the whole
/// series is selected), `stroke_thickness`, the dashes and `line_join`; an item with a NaN x,
/// high or low (or one its axes cannot show) is skipped, a NaN open or close leaves out that
/// tick. The data extent is the items' x and their lows and highs.
/// DIFFERENCES: `dashes` is honoured (.NET ignores it); an explicit `line_style` is kept when the
/// colour is automatic (.NET then replaces it with the model's automatic line style, so a dashed
/// high/low series of automatic colour is drawn solid); for items sorted by x only the bars that
/// can reach the visible range are drawn (.NET draws them all).
///
/// TRACKER (observed): the nearest of every bar's high, low, open and close points on the screen
/// (`interpolate` gives nothing); the text from the tracker format string (title, x axis title,
/// x, high, low, open, close; `{High}` ... `{Close}`, `{X}` by name).
#[derive(Clone, Debug)]
pub struct HighLowSeries {
    /// The members every series has (the series dereferences to them).
    pub series: SeriesCommon,
    /// The bars (C# `Items`).
    pub items: Vec<HighLowItem>,
    /// The colour; Automatic for the next of the model's cycle (C# `Color`).
    pub color: PlotterColor,
    /// The dash style (C# `LineStyle`, Solid).
    pub line_style: LineStyle,
    /// How a line's segments meet (C# `LineJoin`, Miter).
    pub line_join: LineJoin,
    /// A dash pattern of its own, in multiples of the thickness, used instead of `line_style`'s;
    /// `None` for the line style's (C# `Dashes`, null).
    pub dashes: Option<Vec<f64>>,
    /// The line thickness (C# `StrokeThickness`, 1).
    pub stroke_thickness: f64,
    /// The length of the open and close ticks, in screen units (C# `TickLength`, 4).
    pub tick_length: f64,
    /// What the series computed (read it through the getters).
    pub computed: HighLowSeriesComputed,
}

/// What a high/low series computes: its actual colour and the culling state.
#[derive(Clone, Debug, Default)]
pub struct HighLowSeriesComputed {
    pub(crate) actual_color: PlotterColor,
    pub(crate) x_monotonic: bool,
    pub(crate) defined: DefinedExtent,
    pub(crate) window_start: usize,
}

impl Default for HighLowSeries {
    fn default() -> HighLowSeries {
        HighLowSeries {
            series: SeriesCommon { tracker_format_string: HIGH_LOW_SERIES_DEFAULT_TRACKER_FORMAT_STRING.to_string(), ..Default::default() },
            items: Vec::new(),
            color: PlotterColors::AUTOMATIC,
            line_style: LineStyle::Solid,
            line_join: LineJoin::Miter,
            dashes: None,
            stroke_thickness: 1.0,
            tick_length: 4.0,
            computed: HighLowSeriesComputed { actual_color: PlotterColors::UNDEFINED, ..Default::default() },
        }
    }
}

impl Deref for HighLowSeries {
    type Target = SeriesCommon;
    fn deref(&self) -> &SeriesCommon {
        &self.series
    }
}

impl DerefMut for HighLowSeries {
    fn deref_mut(&mut self) -> &mut SeriesCommon {
        &mut self.series
    }
}

impl HighLowSeries {
    /// A high/low series of bars, everything else default.
    pub fn from_items(items: impl IntoIterator<Item = HighLowItem>) -> HighLowSeries {
        HighLowSeries { items: items.into_iter().collect(), ..Default::default() }
    }

    /// The colour drawn, after `update` (C# `ActualColor`).
    pub fn actual_color(&self) -> PlotterColor {
        self.computed.actual_color
    }

    /// True when an item can be drawn on these axes: x, high and low numbers the axes can show
    /// (C# `IsValidItem(item, xaxis, yaxis)`).
    pub fn is_valid_item(item: &HighLowItem, x: &dyn Axis, y: &dyn Axis) -> bool {
        !item.x.is_nan() && !item.high.is_nan() && !item.low.is_nan() && x.is_valid_value(item.x) && y.is_valid_value(item.high) && y.is_valid_value(item.low)
    }

    /// The dash array drawn: `dashes` when set, else the line style's.
    pub(crate) fn actual_dashes(&self) -> Option<&[f64]> {
        self.dashes.as_deref().or_else(|| self.line_style.dash_array())
    }
}

/// The extent of high/low bars (x, and their lows and highs) into a series' data extent.
pub(super) fn set_high_low_extent(series: &mut SeriesCommon, items: &[HighLowItem]) {
    let (mut x0, mut x1, mut y0, mut y1) = (f64::NAN, f64::NAN, f64::NAN, f64::NAN);
    for it in items {
        if !it.x.is_finite() || !it.high.is_finite() || !it.low.is_finite() {
            continue;
        }
        x0 = if x0.is_nan() { it.x } else { x0.min(it.x) };
        x1 = if x1.is_nan() { it.x } else { x1.max(it.x) };
        let (lo, hi) = (it.low.min(it.high), it.low.max(it.high));
        y0 = if y0.is_nan() { lo } else { y0.min(lo) };
        y1 = if y1.is_nan() { hi } else { y1.max(hi) };
    }
    series.set_data_extent(x0, x1, y0, y1);
}

impl Series for HighLowSeries {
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
        set_high_low_extent(&mut self.series, &self.items);
        self.computed.x_monotonic = is_x_monotonic(&self.items, |i| i.x);
        self.computed.defined = defined_extent(&self.items, |i| i.x);
    }

    fn set_default_values(&mut self, cycle: &mut DefaultValueCycle<'_>) {
        self.computed.actual_color = if self.color.is_automatic() { cycle.next_color() } else { self.color };
    }

    fn render(&mut self, rc: &mut dyn RenderContext, ctx: &PlotContext<'_>) -> Result<(), PlotterError> {
        let (Some(x), Some(y)) = (ctx.axis(self.series.computed.x_axis), ctx.axis(self.series.computed.y_axis)) else {
            return Err(PlotterError::new("a high/low series was rendered without its axes; call model.update(true) after changing the model"));
        };
        let (start, end) = bar_window(&self.items, |i| i.x, self.computed.x_monotonic, &self.computed.defined, x, 0.0, self.computed.window_start);
        self.computed.window_start = start;
        let e = &self.series.element;
        let color = e.selectable_color(self.computed.actual_color, &ctx.defaults);
        let (t, mode, join) = (self.stroke_thickness, e.edge_rendering_mode, self.line_join);
        let dashes = self.actual_dashes();
        let transposed = x.common().is_vertical();
        let open_tick = orientate_vector(transposed, ScreenVector::new(-self.tick_length, 0.0));
        let close_tick = orientate_vector(transposed, ScreenVector::new(self.tick_length, 0.0));
        for it in &self.items[start..end] {
            if !HighLowSeries::is_valid_item(it, x, y) {
                continue;
            }
            rc.draw_line(&[x.transform_xy(it.x, it.low, y), x.transform_xy(it.x, it.high, y)], color, t, mode, dashes, join);
            if !it.open.is_nan() {
                let p = x.transform_xy(it.x, it.open, y);
                rc.draw_line(&[p, p + open_tick], color, t, mode, dashes, join);
            }
            if !it.close.is_nan() {
                let p = x.transform_xy(it.x, it.close, y);
                rc.draw_line(&[p, p + close_tick], color, t, mode, dashes, join);
            }
        }
        Ok(())
    }

    /// The legend symbol (observed): a line down the middle of the box, the open tick to the left
    /// at 70 % of its height, the close tick to the right at 30 %, each `tick_length` long.
    fn render_legend(&self, rc: &mut dyn RenderContext, legend_box: PlotterRect, ctx: &PlotContext<'_>) {
        let e = &self.series.element;
        let color = e.selectable_color(self.computed.actual_color, &ctx.defaults);
        let (t, mode, join, dashes) = (self.stroke_thickness, e.edge_rendering_mode, self.line_join, self.actual_dashes());
        let cx = legend_box.left + legend_box.width / 2.0;
        let (top, h) = (legend_box.top, legend_box.height);
        rc.draw_line(&[ScreenPoint::new(cx, top), ScreenPoint::new(cx, legend_box.bottom())], color, t, mode, dashes, join);
        let (yo, yc) = (top + h * 0.7, top + h * 0.3);
        rc.draw_line(&[ScreenPoint::new(cx - self.tick_length, yo), ScreenPoint::new(cx, yo)], color, t, mode, dashes, join);
        rc.draw_line(&[ScreenPoint::new(cx + self.tick_length, yc), ScreenPoint::new(cx, yc)], color, t, mode, dashes, join);
    }

    fn get_nearest_point(&self, ctx: &PlotContext<'_>, point: ScreenPoint, interpolate: bool) -> Option<TrackerHitResult> {
        if interpolate {
            return None;
        }
        let c = &self.series;
        let (xi, yi) = (c.x_axis_index(), c.y_axis_index());
        let (x, y) = (ctx.axis(xi)?, ctx.axis(yi)?);
        // The nearest of an item's four values (value, screen point, squared distance).
        let of_item = |it: &HighLowItem| {
            let mut best: Option<(f64, ScreenPoint, f64)> = None;
            if HighLowSeries::is_valid_item(it, x, y) {
                for v in [it.high, it.low, it.open, it.close] {
                    if v.is_nan() || !y.is_valid_value(v) {
                        continue;
                    }
                    let s = x.transform_xy(it.x, v, y);
                    let d = s.distance_to_squared(point);
                    if d.is_finite() && best.is_none_or(|b| d < b.2) {
                        best = Some((v, s, d));
                    }
                }
            }
            best
        };
        // Items sorted by x on XY axes: searched near the pointer only (the same answer as the
        // full search - tracking::nearest_by_x with the distance along the x axis as the bound).
        let r = self.computed.defined.range(self.items.len());
        let part = &self.items[r.clone()];
        let distance = |i: usize| of_item(&part[i]).map(|b| b.2);
        let (i, _) = if can_search_by_x(self.computed.x_monotonic, x, y) {
            let pa = if x.common().is_vertical() { point.y } else { point.x };
            let target = x.inverse_transform_xy(point.x, point.y, y).x;
            nearest_by_x(part.len(), |i| part[i].x, target, |i| (x.transform(part[i].x) - pa).powi(2), distance)?
        } else {
            nearest_by_x(part.len(), |i| part[i].x, f64::NAN, |_| 0.0, distance)?
        };
        let i = i + r.start;
        let (v, s, _) = of_item(&self.items[i])?;
        let it = &self.items[i];
        let text = high_low_tracker_text(c, x, it);
        Some(hit_result(ctx, xi, yi, DataPoint::new(it.x, v), s, i as f64, Some(i), text))
    }
}
