//! Catalogue group `series-financial`: high/low bars, candlesticks and volume over the catalogue's deterministic
//! random walk (60 bars from [`Lcg`] seed 51).

use codebrix_plotter::axes::{AxisPosition, DateTimeAxis, LinearAxis};
use codebrix_plotter::series::{CandleStickSeries, HighLowItem, HighLowSeries, OhlcvItem, VolumeSeries, VolumeStyle};
use codebrix_plotter::{PlotModel, PlotterColors};
use time::{Date, Duration, Month, PrimitiveDateTime, Time};

use super::{as_in_the_catalogue, GalleryPage, Lcg, PlotEntry};

/// The page.
pub const PAGE: GalleryPage = GalleryPage {
    slug: "series-financial",
    title: "Financial series",
    description: "Financial series: high/low bars, candlesticks, and volume in its three styles, over one deterministic random walk.",
    plots: &[
        PlotEntry { id: "highlow", description: "HighLowSeries (open/close ticks) over 60 bars of a deterministic random walk.", build: highlow },
        PlotEntry { id: "candlestick", description: "CandleStickSeries over the same walk; CandleWidth=0.6 (data units), green up, red down.", build: candlestick },
        PlotEntry { id: "candlestick-volume", description: "Candlesticks on a date axis with a volume pane underneath (VolumeStyle=PositiveNegative).", build: candlestick_volume },
        PlotEntry { id: "volume-styles", description: "VolumeSeries in three stacked panes: Combined, Stacked, PositiveNegative.", build: volume_styles },
    ],
};

/// One bar of the walk.
struct Bar {
    open: f64,
    high: f64,
    low: f64,
    close: f64,
    buy: f64,
    sell: f64,
}

/// The catalogue's walk: 60 bars, the draws in the catalogue's order.
fn walk() -> Vec<Bar> {
    let mut rng = Lcg(51);
    let mut close = 100.0;
    (0..60)
        .map(|_| {
            let open = close;
            close = open + 2.0 * rng.n();
            let high = open.max(close) + rng.n().abs();
            let low = open.min(close) - rng.n().abs();
            let buy = 1000.0 + 500.0 * rng.u();
            let sell = 1000.0 + 500.0 * rng.u();
            Bar { open, high, low, close, buy, sell }
        })
        .collect()
}

fn high_low_items(x: impl Fn(usize) -> f64) -> Vec<HighLowItem> {
    walk().iter().enumerate().map(|(i, b)| HighLowItem::new(x(i), b.high, b.low, b.open, b.close)).collect()
}

fn volume_items(x: impl Fn(usize) -> f64) -> Vec<OhlcvItem> {
    walk().iter().enumerate().map(|(i, b)| OhlcvItem::new(x(i), b.open, b.high, b.low, b.close, b.buy, b.sell)).collect()
}

fn xy(title: &str) -> PlotModel {
    let mut m = PlotModel { title: title.into(), ..Default::default() };
    m.axes.push(LinearAxis::new(AxisPosition::Bottom));
    m.axes.push(LinearAxis::new(AxisPosition::Left));
    m
}

/// A left axis with a key, a title and a start / end position (a pane).
fn pane(key: &str, start: f64, end: f64, title: &str) -> LinearAxis {
    let mut a = LinearAxis::new(AxisPosition::Left);
    a.key = key.into();
    a.start_position = start;
    a.end_position = end;
    a.title = title.into();
    a
}

fn highlow() -> PlotModel {
    let mut m = xy("High / low");
    let mut s = HighLowSeries::from_items(high_low_items(|i| i as f64));
    s.color = PlotterColors::BLACK;
    s.tick_length = 4.0;
    m.series.push(s);
    as_in_the_catalogue(m)
}

fn candlestick() -> PlotModel {
    let mut m = xy("Candlesticks");
    let mut s = CandleStickSeries::from_items(high_low_items(|i| i as f64));
    s.increasing_color = PlotterColors::DARK_GREEN;
    s.decreasing_color = PlotterColors::RED;
    s.candle_width = 0.6;
    m.series.push(s);
    as_in_the_catalogue(m)
}

fn candlestick_volume() -> PlotModel {
    let mut m = PlotModel { title: "OHLC with volume".into(), ..Default::default() };
    let mut t = DateTimeAxis::new(AxisPosition::Bottom);
    t.string_format = "MM-dd".into();
    t.key = "t".into();
    m.axes.push(t);
    m.axes.push(pane("price", 0.30, 1.0, "Price"));
    m.axes.push(pane("volume", 0.0, 0.25, "Volume"));
    // t(i) = ToDouble(date(2026,1,5) + i days).
    let start = PrimitiveDateTime::new(Date::from_calendar_date(2026, Month::January, 5).unwrap_or(Date::MIN), Time::MIDNIGHT);
    let t = move |i: usize| DateTimeAxis::to_double(start + Duration::days(i as i64));
    let mut c = CandleStickSeries::from_items(high_low_items(t));
    c.x_axis_key = "t".into();
    c.y_axis_key = "price".into();
    c.increasing_color = PlotterColors::DARK_GREEN;
    c.decreasing_color = PlotterColors::RED;
    m.series.push(c);
    let mut v = VolumeSeries::from_items(volume_items(t));
    v.x_axis_key = "t".into();
    v.y_axis_key = "volume".into();
    v.volume_style = VolumeStyle::PositiveNegative;
    m.series.push(v);
    as_in_the_catalogue(m)
}

fn volume_styles() -> PlotModel {
    let mut m = PlotModel { title: "Volume styles".into(), ..Default::default() };
    let mut x = LinearAxis::new(AxisPosition::Bottom);
    x.key = "x".into();
    m.axes.push(x);
    m.axes.push(pane("a", 0.68, 1.0, "Combined"));
    m.axes.push(pane("b", 0.34, 0.66, "Stacked"));
    m.axes.push(pane("c", 0.0, 0.32, "Pos/Neg"));
    for (key, style) in [("a", VolumeStyle::Combined), ("b", VolumeStyle::Stacked), ("c", VolumeStyle::PositiveNegative)] {
        let mut v = VolumeSeries::from_items(volume_items(|i| i as f64));
        v.x_axis_key = "x".into();
        v.y_axis_key = key.into();
        v.volume_style = style;
        m.series.push(v);
    }
    as_in_the_catalogue(m)
}
