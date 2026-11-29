//! Every model of the reference catalogue's group `series-financial`
//! (`CATALOGUE.md`), built with this crate's API exactly as the
//! catalogue defines it, rendered at 800 x 500 without an error. The pictures
//! are compared by eye with the .NET reference pictures; nothing here is an image oracle.
//! `catalogue_model(id)` is what the demo can mirror.

use super::*;
use crate::axes::{AxisPosition, DateTimeAxis, LinearAxis};
use crate::rendering::{DrawCall, RecordingRenderContext};
use crate::{PlotModel, PlotterColors, PlotterRect};

/// The ids of the group, in catalogue order.
pub(crate) const SERIES_FINANCIAL_IDS: [&str; 4] = ["highlow", "candlestick", "candlestick-volume", "volume-styles"];

/// The catalogue's pseudo-random source: a 32-bit linear congruential generator.
struct Lcg(u32);

impl Lcg {
    fn u(&mut self) -> f64 {
        self.0 = self.0.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        self.0 as f64 / 4_294_967_296.0
    }
    fn n(&mut self) -> f64 {
        (0..12).map(|_| self.u()).sum::<f64>() - 6.0
    }
}

/// One bar of the catalogue's walk: open, high, low, close, buy, sell.
struct Bar {
    open: f64,
    high: f64,
    low: f64,
    close: f64,
    buy: f64,
    sell: f64,
}

/// The catalogue's walk: 60 bars from LCG(seed 51), the draws in the catalogue's order.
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

fn model(title: &str) -> PlotModel {
    PlotModel { title: title.into(), background: PlotterColors::WHITE, default_font: "Roboto".into(), ..Default::default() }
}

fn xy(title: &str) -> PlotModel {
    let mut m = model(title);
    m.axes.push(LinearAxis::new(AxisPosition::Bottom));
    m.axes.push(LinearAxis::new(AxisPosition::Left));
    m
}

fn high_low_items(bars: &[Bar], x: impl Fn(usize) -> f64) -> Vec<HighLowItem> {
    bars.iter().enumerate().map(|(i, b)| HighLowItem::new(x(i), b.high, b.low, b.open, b.close)).collect()
}

fn volume_items(bars: &[Bar], x: impl Fn(usize) -> f64) -> Vec<OhlcvItem> {
    bars.iter().enumerate().map(|(i, b)| OhlcvItem::new(x(i), b.open, b.high, b.low, b.close, b.buy, b.sell)).collect()
}

fn keyed_axis(position: AxisPosition, key: &str, start: f64, end: f64, title: &str) -> LinearAxis {
    let mut a = LinearAxis::new(position);
    a.key = key.into();
    a.start_position = start;
    a.end_position = end;
    a.title = title.into();
    a
}

/// The models of the group, by catalogue id.
pub(crate) fn catalogue_model(id: &str) -> Option<PlotModel> {
    let bars = walk();
    let m = match id {
        "highlow" => {
            let mut m = xy("High / low");
            let mut s = HighLowSeries::from_items(high_low_items(&bars, |i| i as f64));
            (s.color, s.tick_length) = (PlotterColors::BLACK, 4.0);
            m.series.push(s);
            m
        }
        "candlestick" => {
            let mut m = xy("Candlesticks");
            let mut s = CandleStickSeries::from_items(high_low_items(&bars, |i| i as f64));
            (s.increasing_color, s.decreasing_color, s.candle_width) = (PlotterColors::DARK_GREEN, PlotterColors::RED, 0.6);
            m.series.push(s);
            m
        }
        "candlestick-volume" => {
            let mut m = model("OHLC with volume");
            let mut t = DateTimeAxis::new(AxisPosition::Bottom);
            t.string_format = "MM-dd".into();
            t.key = "t".into();
            m.axes.push(t);
            m.axes.push(keyed_axis(AxisPosition::Left, "price", 0.30, 1.0, "Price"));
            m.axes.push(keyed_axis(AxisPosition::Left, "volume", 0.0, 0.25, "Volume"));
            // t(i) = ToDouble(date(2026,1,5) + i days): date(2026,1,1) is 46023 (observed).
            let t = |i: usize| 46_027.0 + i as f64;
            let mut c = CandleStickSeries::from_items(high_low_items(&bars, t));
            (c.x_axis_key, c.y_axis_key) = ("t".into(), "price".into());
            (c.increasing_color, c.decreasing_color) = (PlotterColors::DARK_GREEN, PlotterColors::RED);
            m.series.push(c);
            let mut v = VolumeSeries::from_items(volume_items(&bars, t));
            (v.x_axis_key, v.y_axis_key, v.volume_style) = ("t".into(), "volume".into(), VolumeStyle::PositiveNegative);
            m.series.push(v);
            m
        }
        "volume-styles" => {
            let mut m = model("Volume styles");
            let mut x = LinearAxis::new(AxisPosition::Bottom);
            x.key = "x".into();
            m.axes.push(x);
            m.axes.push(keyed_axis(AxisPosition::Left, "a", 0.68, 1.0, "Combined"));
            m.axes.push(keyed_axis(AxisPosition::Left, "b", 0.34, 0.66, "Stacked"));
            m.axes.push(keyed_axis(AxisPosition::Left, "c", 0.0, 0.32, "Pos/Neg"));
            for (key, style) in [("a", VolumeStyle::Combined), ("b", VolumeStyle::Stacked), ("c", VolumeStyle::PositiveNegative)] {
                let mut v = VolumeSeries::from_items(volume_items(&bars, |i| i as f64));
                (v.x_axis_key, v.y_axis_key, v.volume_style) = ("x".into(), key.into(), style);
                m.series.push(v);
            }
            m
        }
        _ => return None,
    };
    Some(m)
}

#[test]
fn every_catalogue_model_of_the_group_renders_without_an_error() {
    for id in SERIES_FINANCIAL_IDS {
        let mut m = catalogue_model(id).expect(id);
        m.update(true);
        let mut rc = RecordingRenderContext::new();
        m.render(&mut rc, PlotterRect::new(0.0, 0.0, 800.0, 500.0));
        assert!(m.get_last_plot_error().is_none(), "{id}: {:?}", m.get_last_plot_error());
        let shapes = rc.calls.iter().filter(|c| matches!(c, DrawCall::Line { .. } | DrawCall::Rectangle { .. })).count();
        assert!(shapes >= 60, "{id}: only {shapes} lines and rectangles");
    }
    // The walk's first draws (seed 51), as the catalogue defines them.
    let bars = walk();
    assert_eq!(bars.len(), 60);
    assert!(bars.iter().all(|b| b.high >= b.open.max(b.close) && b.low <= b.open.min(b.close) && (1000.0..1500.0).contains(&b.buy)));
    assert!(catalogue_model("no-such-model").is_none());
}
