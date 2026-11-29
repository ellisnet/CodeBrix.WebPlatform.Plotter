//! `CandleStickSeries`: open/close bodies with high/low wicks (C# `CandleStickSeries`), as
//! observed in the .NET library (`out_candle.txt`,
//! `out_track.txt`, `out_scan.txt`).

use std::any::Any;
use std::ops::{Deref, DerefMut};

use super::common::{bar_window, draw_candle_symbol, high_low_tracker_text, min_x_step, AUTOMATIC_WIDTH_SHARE};
use super::high_low_series::{set_high_low_extent, HIGH_LOW_SERIES_DEFAULT_TRACKER_FORMAT_STRING};
use super::{HighLowItem, HighLowSeries};
use crate::axes::Axis;
use crate::model::{PlotContext, TrackerHitResult};
use crate::rendering::RenderContext;
use crate::series::tracking::{defined_extent, hit_result, is_x_monotonic, DefinedExtent};
use crate::series::{find_window_start_index, DefaultValueCycle, Series, SeriesCommon};
use crate::{DataPoint, LineJoin, LineStyle, PlotterColor, PlotterColors, PlotterError, PlotterRect, ScreenPoint};

/// The factor a candle's fill is darkened by for its outline and wicks (observed: 0.7).
const CANDLE_LINE_INTENSITY: f64 = 0.7;

/// Candlesticks (C# `CandleStickSeries`, a high/low series in .NET): per item a body from open
/// to close and wicks to the high and the low.
///
/// ```
/// use codebrix_plotter::series::{CandleStickSeries, HighLowItem};
/// use codebrix_plotter::PlotterColors;
/// let mut s = CandleStickSeries::from_items([HighLowItem::new(0.0, 10.0, 5.0, 6.0, 9.0), HighLowItem::new(1.0, 11.0, 7.0, 9.0, 8.0)]);
/// s.increasing_color = PlotterColors::DARK_GREEN;
/// s.decreasing_color = PlotterColors::RED;
/// s.candle_width = 0.6; // data units
/// ```
///
/// DRAWING (observed), per item: the upper wick (high to the body's top), the lower wick (the
/// body's bottom to the low) - lines in `stroke_thickness`, the dashes and `line_join` -, then
/// the body, a rectangle `candle_width` data units wide from open to close in the element's
/// edge mode. A candle whose close is above its open is filled with `increasing_color`, any
/// other with `decreasing_color`; its wicks and outline are that fill darkened (HSV value times
/// 0.7). `color` is the colour of the legend symbol's line and of the series in the cycle, not
/// of the candles (as .NET). A `candle_width` of 0 (the default) is 0.8 of the smallest x step
/// between items (1 for a single item). The whole series selected draws everything in the
/// selection colour. An item with a NaN x, high or low is skipped.
/// DIFFERENCES: an item with a NaN open or close is skipped (.NET draws it with NaN
/// coordinates); `dashes` is honoured; an explicit `line_style` is kept with an automatic
/// colour; for items sorted by x only the candles whose body can reach the visible range are
/// drawn (.NET also leaves out the last one whose body still reaches in).
///
/// TRACKER (observed): the bar at or left of the pointer's x and the one after it are compared
/// by the data distance from the pointer to the nearer of their high, low, open and close; the
/// result is the winner's close point. Nothing when the pointer is more than one x step outside
/// the bars.
#[derive(Clone, Debug)]
pub struct CandleStickSeries {
    /// The members every series has (the series dereferences to them).
    pub series: SeriesCommon,
    /// The bars (C# `Items`).
    pub items: Vec<HighLowItem>,
    /// The series' colour (legend symbol line, the cycle); Automatic for the next of the model's
    /// cycle (C# `Color`).
    pub color: PlotterColor,
    /// The fill of a candle that closes above its open (C# `IncreasingColor`, dark green).
    pub increasing_color: PlotterColor,
    /// The fill of any other candle (C# `DecreasingColor`, red).
    pub decreasing_color: PlotterColor,
    /// The body width in data units; 0 for 0.8 of the smallest x step (C# `CandleWidth`, 0).
    pub candle_width: f64,
    /// The wicks' dash style (C# `LineStyle`, Solid).
    pub line_style: LineStyle,
    /// How a line's segments meet (C# `LineJoin`, Miter).
    pub line_join: LineJoin,
    /// A dash pattern of its own for the wicks, in multiples of the thickness (C# `Dashes`, null).
    pub dashes: Option<Vec<f64>>,
    /// The thickness of wicks and outlines (C# `StrokeThickness`, 1).
    pub stroke_thickness: f64,
    /// Kept for parity (C# `TickLength`, 4): a candle draws no ticks.
    pub tick_length: f64,
    /// What the series computed (read it through the getters).
    pub computed: CandleStickSeriesComputed,
}

/// What a candlestick series computes: its actual colour, the automatic width and the culling
/// state.
#[derive(Clone, Debug, Default)]
pub struct CandleStickSeriesComputed {
    pub(crate) actual_color: PlotterColor,
    pub(crate) min_step: f64,
    pub(crate) x_monotonic: bool,
    pub(crate) defined: DefinedExtent,
    pub(crate) window_start: usize,
}

impl Default for CandleStickSeries {
    fn default() -> CandleStickSeries {
        CandleStickSeries {
            series: SeriesCommon { tracker_format_string: HIGH_LOW_SERIES_DEFAULT_TRACKER_FORMAT_STRING.to_string(), ..Default::default() },
            items: Vec::new(),
            color: PlotterColors::AUTOMATIC,
            increasing_color: PlotterColors::DARK_GREEN,
            decreasing_color: PlotterColors::RED,
            candle_width: 0.0,
            line_style: LineStyle::Solid,
            line_join: LineJoin::Miter,
            dashes: None,
            stroke_thickness: 1.0,
            tick_length: 4.0,
            computed: CandleStickSeriesComputed { actual_color: PlotterColors::UNDEFINED, min_step: 1.0, ..Default::default() },
        }
    }
}

impl Deref for CandleStickSeries {
    type Target = SeriesCommon;
    fn deref(&self) -> &SeriesCommon {
        &self.series
    }
}

impl DerefMut for CandleStickSeries {
    fn deref_mut(&mut self) -> &mut SeriesCommon {
        &mut self.series
    }
}

impl CandleStickSeries {
    /// A candlestick series of bars, everything else default.
    pub fn from_items(items: impl IntoIterator<Item = HighLowItem>) -> CandleStickSeries {
        CandleStickSeries { items: items.into_iter().collect(), ..Default::default() }
    }

    /// The series' colour, after `update` (C# `ActualColor`).
    pub fn actual_color(&self) -> PlotterColor {
        self.computed.actual_color
    }

    /// The body width drawn, in data units: `candle_width`, or 0.8 of the smallest x step.
    pub fn actual_candle_width(&self) -> f64 {
        if self.candle_width > 0.0 {
            self.candle_width
        } else {
            AUTOMATIC_WIDTH_SHARE * self.computed.min_step
        }
    }

    /// The index of the last item whose x is at most `x`, 0 when none is (C# `FindByX(x,
    /// startIndex)`); `start_index` is where the search looks first.
    pub fn find_by_x(&self, x: f64, start_index: usize) -> usize {
        find_window_start_index(&self.items, |i| i.x, x, start_index)
    }

    fn actual_dashes(&self) -> Option<&[f64]> {
        self.dashes.as_deref().or_else(|| self.line_style.dash_array())
    }

    fn can_draw(it: &HighLowItem, x: &dyn Axis, y: &dyn Axis) -> bool {
        HighLowSeries::is_valid_item(it, x, y) && it.open.is_finite() && it.close.is_finite() && y.is_valid_value(it.open) && y.is_valid_value(it.close)
    }
}

impl Series for CandleStickSeries {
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
        self.computed.min_step = min_x_step(&self.items, |i| i.x);
    }

    fn set_default_values(&mut self, cycle: &mut DefaultValueCycle<'_>) {
        self.computed.actual_color = if self.color.is_automatic() { cycle.next_color() } else { self.color };
    }

    fn render(&mut self, rc: &mut dyn RenderContext, ctx: &PlotContext<'_>) -> Result<(), PlotterError> {
        let (Some(x), Some(y)) = (ctx.axis(self.series.computed.x_axis), ctx.axis(self.series.computed.y_axis)) else {
            return Err(PlotterError::new("a candlestick series was rendered without its axes; call model.update(true) after changing the model"));
        };
        let half = self.actual_candle_width() / 2.0;
        let (start, end) = bar_window(&self.items, |i| i.x, self.computed.x_monotonic, &self.computed.defined, x, half, self.computed.window_start);
        self.computed.window_start = start;
        let e = &self.series.element;
        let (t, mode, join, dashes) = (self.stroke_thickness, e.edge_rendering_mode, self.line_join, self.actual_dashes());
        for it in &self.items[start..end] {
            if !CandleStickSeries::can_draw(it, x, y) {
                continue;
            }
            let fill = if it.close > it.open { self.increasing_color } else { self.decreasing_color };
            let line = e.selectable_color(fill.change_intensity(CANDLE_LINE_INTENSITY), &ctx.defaults);
            let fill = e.selectable_color(fill, &ctx.defaults);
            let (top, bottom) = (it.open.max(it.close), it.open.min(it.close));
            rc.draw_line(&[x.transform_xy(it.x, it.high, y), x.transform_xy(it.x, top, y)], line, t, mode, dashes, join);
            rc.draw_line(&[x.transform_xy(it.x, bottom, y), x.transform_xy(it.x, it.low, y)], line, t, mode, dashes, join);
            let body = PlotterRect::from_points(x.transform_xy(it.x - half, top, y), x.transform_xy(it.x + half, bottom, y));
            rc.draw_rectangle(body, fill, line, t, mode);
        }
        Ok(())
    }

    /// The legend symbol (observed): a line down the middle of the box in the series' colour and
    /// a body in `increasing_color` outlined in the series' colour.
    fn render_legend(&self, rc: &mut dyn RenderContext, legend_box: PlotterRect, ctx: &PlotContext<'_>) {
        draw_candle_symbol(rc, legend_box, self.computed.actual_color, self.increasing_color, self.stroke_thickness, ctx, &self.series);
    }

    fn get_nearest_point(&self, ctx: &PlotContext<'_>, point: ScreenPoint, interpolate: bool) -> Option<TrackerHitResult> {
        if interpolate || self.items.is_empty() {
            return None;
        }
        let c = &self.series;
        let (xi, yi) = (c.x_axis_index(), c.y_axis_index());
        let (x, y) = (ctx.axis(xi)?, ctx.axis(yi)?);
        let target = x.inverse_transform_xy(point.x, point.y, y);
        let (first, last) = (self.items.first()?.x, self.items.last()?.x);
        let step = self.computed.min_step;
        if target.x < first.min(last) - step || target.x > first.max(last) + step {
            return None;
        }
        let i = self.find_by_x(target.x, self.computed.window_start);
        let score = |it: &HighLowItem| {
            [it.high, it.low, it.open, it.close].iter().filter(|v| !v.is_nan()).map(|v| (it.x - target.x).powi(2) + (v - target.y).powi(2)).fold(f64::INFINITY, f64::min)
        };
        let mut best: Option<(usize, f64)> = None;
        for j in [i, i + 1] {
            let Some(it) = self.items.get(j) else { continue };
            if !CandleStickSeries::can_draw(it, x, y) {
                continue;
            }
            let s = score(it);
            // A tie (within rounding) goes to the bar at or left of the pointer (observed).
            if best.is_none_or(|b| s < b.1 - 1e-9 * (1.0 + b.1)) {
                best = Some((j, s));
            }
        }
        let (j, _) = best?;
        let it = &self.items[j];
        let text = high_low_tracker_text(c, x, it);
        Some(hit_result(ctx, xi, yi, DataPoint::new(it.x, it.close), x.transform_xy(it.x, it.close, y), j as f64, Some(j), text))
    }
}
