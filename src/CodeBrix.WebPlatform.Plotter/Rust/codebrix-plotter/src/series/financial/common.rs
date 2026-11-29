//! What the financial series share: the automatic bar width, the visible window of bars, the
//! tracker text of a high/low bar and the legend symbol of a candle.

use super::HighLowItem;
use crate::axes::Axis;
use crate::model::PlotContext;
use crate::rendering::RenderContext;
use crate::series::tracking::{axis_title_or, format_item, visible_window, DefinedExtent};
use crate::series::SeriesCommon;
use crate::{PlotterColor, PlotterRect, ScreenPoint};

/// The share of the smallest x step an automatic candle or volume bar takes (observed: 0.8).
pub(super) const AUTOMATIC_WIDTH_SHARE: f64 = 0.8;

/// The smallest positive x step between consecutive items (1 when there is none: one item, or
/// all at one x - observed for a single candle).
pub(super) fn min_x_step<T>(items: &[T], x_of: impl Fn(&T) -> f64) -> f64 {
    let mut best = f64::INFINITY;
    let mut last = f64::NAN;
    for it in items {
        let x = x_of(it);
        if x.is_nan() {
            continue;
        }
        let d = (x - last).abs();
        if d > 0.0 && d < best {
            best = d;
        }
        last = x;
    }
    if best.is_finite() {
        best
    } else {
        1.0
    }
}

/// The range of items to draw: for items sorted by x, those whose bar (`half_width` data units
/// to each side of its x) can reach the x axis' visible range (with one item to spare at each
/// end); everything for unsorted items. DIFFERENCE: .NET's candles leave out the last bar whose
/// x is beyond the visible range even when its body reaches in, and draws every high/low bar.
/// The window is searched among the items with a defined x only (`defined`, kept from the
/// series' update), so an undefined head or tail costs nothing per frame.
#[allow(clippy::too_many_arguments)]
pub(super) fn bar_window<T>(items: &[T], x_of: impl Fn(&T) -> f64, monotonic: bool, defined: &DefinedExtent, x: &dyn Axis, half_width: f64, guess: usize) -> (usize, usize) {
    let (lo, hi) = (x.common().clip_minimum(), x.common().clip_maximum());
    let h = if half_width.is_finite() { half_width.abs() } else { 0.0 };
    let r = defined.range(items.len());
    let (s, e) = visible_window(&items[r.clone()], x_of, monotonic, lo.min(hi) - h, lo.max(hi) + h, guess.saturating_sub(r.start));
    (s + r.start, e + r.start)
}

/// The tracker text of a high/low or candlestick bar (C#: `{0}` title, `{1}` x axis title (or
/// "X"), `{2}` x, `{3}` high, `{4}` low, `{5}` open, `{6}` close; named `{X}`, `{High}`, `{Low}`,
/// `{Open}`, `{Close}`).
pub(super) fn high_low_tracker_text(series: &SeriesCommon, x: &dyn Axis, item: &HighLowItem) -> String {
    let xv = x.get_value(item.x);
    let title = axis_title_or(x, "X");
    let args: [&dyn crate::utilities::FormatArgument; 7] = [&series.title, &title, &*xv, &item.high, &item.low, &item.open, &item.close];
    let named: [(&str, &dyn crate::utilities::FormatArgument); 5] = [("X", &item.x), ("High", &item.high), ("Low", &item.low), ("Open", &item.open), ("Close", &item.close)];
    format_item(&series.tracker_format_string, &args, &named).unwrap_or_else(|e| e.message().to_string())
}

/// The legend symbol of a candlestick or volume series (observed): a vertical line through the
/// middle of the symbol box in `line`, and a body three quarters of the box wide about its middle
/// from 30 % to 70 % of its height, filled with `fill` and outlined in `line`.
pub(super) fn draw_candle_symbol(rc: &mut dyn RenderContext, legend_box: PlotterRect, line: PlotterColor, fill: PlotterColor, thickness: f64, ctx: &PlotContext<'_>, series: &SeriesCommon) {
    let e = &series.element;
    let cx = legend_box.left + legend_box.width / 2.0;
    let (top, bottom) = (legend_box.top, legend_box.bottom());
    let line = e.selectable_color(line, &ctx.defaults);
    let fill = e.selectable_color(fill, &ctx.defaults);
    rc.draw_line(&[ScreenPoint::new(cx, top), ScreenPoint::new(cx, bottom)], line, thickness, e.edge_rendering_mode, None, crate::LineJoin::Miter);
    let w = legend_box.width * 0.75;
    let body = PlotterRect::new(cx - w / 2.0, top + legend_box.height * 0.3, w, legend_box.height * 0.4);
    rc.draw_rectangle(body, fill, line, thickness, e.edge_rendering_mode);
}
