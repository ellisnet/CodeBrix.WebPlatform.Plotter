//! The sorted-x searches of the line family's stair-step, stem, two- and three-colour lines and
//! the financial series (`tracking::DefinedExtent`, `nearest_by_x`, `nearest_point_by_x`,
//! `nearest_on_line_by_x`): every answer is the full search's answer, and an undefined head,
//! middle or tail draws nothing different.

use super::financial::{CandleStickSeries, HighLowItem, HighLowSeries, OhlcvItem, VolumeSeries};
use super::tracking::nearest_by_x;
use super::{Series, StairStepSeries, StemSeries, ThreeColorLineSeries, TwoColorAreaSeries, TwoColorLineSeries};
use crate::axes::{AxisPosition, LinearAxis};
use crate::rendering::RecordingRenderContext;
use crate::{DataPoint, PlotModel, PlotterRect, ScreenPoint};

const NAN: f64 = f64::NAN;

/// Sorted points with an undefined head, middle and tail, a repeated x and an undefined y.
fn points() -> Vec<DataPoint> {
    let xy = [(NAN, NAN), (NAN, 1.0), (0.0, 1.0), (0.5, 3.0), (0.5, -1.0), (1.0, 2.0), (NAN, 2.0), (2.0, NAN), (2.5, 0.5), (3.0, 4.0), (3.0, 2.0), (4.5, -2.0), (6.0, 1.5), (NAN, NAN), (NAN, 0.0)];
    xy.iter().map(|&(x, y)| DataPoint::new(x, y)).collect()
}

/// The same points without the undefined head and tail.
fn trimmed() -> Vec<DataPoint> {
    points()[2..13].to_vec()
}

/// Sorted high/low items with undefined head, middle and tail and a repeated x.
fn bars() -> Vec<HighLowItem> {
    let u = HighLowItem::UNDEFINED;
    vec![u, u, HighLowItem::new(0.0, 4.0, 1.0, 2.0, 3.0), HighLowItem::new(1.0, 5.0, 2.0, 4.5, 2.5), HighLowItem::new(1.0, 3.0, 0.0, 1.0, 2.0), u, HighLowItem::new(2.5, 6.0, 3.0, NAN, 5.0), HighLowItem::new(4.0, 2.0, -1.0, 0.0, 1.0), HighLowItem::new(6.0, 7.0, 4.0, 5.0, 6.5), u, u]
}

fn volumes() -> Vec<OhlcvItem> {
    let u = OhlcvItem::UNDEFINED;
    vec![u, u, OhlcvItem::new(0.0, 1.0, 2.0, 0.5, 1.5, 100.0, 40.0), OhlcvItem::new(1.0, 1.0, 2.0, 0.5, 1.5, 50.0, 70.0), OhlcvItem::new(2.5, 1.0, 2.0, 0.5, 1.5, 120.0, 10.0), OhlcvItem::new(4.0, 1.0, 2.0, 0.5, 1.5, 30.0, 60.0), OhlcvItem::new(6.0, 1.0, 2.0, 0.5, 1.5, 80.0, 20.0), u, u]
}

fn model(series: Box<dyn Series>, transposed: bool) -> PlotModel {
    let mut m = PlotModel::new();
    let (px, py) = if transposed { (AxisPosition::Left, AxisPosition::Bottom) } else { (AxisPosition::Bottom, AxisPosition::Left) };
    let mut x = LinearAxis::new(px);
    x.minimum = -1.0;
    x.maximum = 5.0;
    m.axes.push(x);
    m.axes.push(LinearAxis::new(py));
    m.series.push(series);
    m.update(true);
    m.render(&mut RecordingRenderContext::new(), PlotterRect::new(0.0, 0.0, 600.0, 400.0));
    m
}

/// The pointer positions asked: a grid over and beyond the plot.
fn pointers() -> impl Iterator<Item = ScreenPoint> {
    (-4..=34).flat_map(|i| (-4..=24).map(move |j| ScreenPoint::new(i as f64 * 20.0 - 7.0, j as f64 * 20.0 - 3.0)))
}

/// Asks the series in `m` (by-x search) and `full` (the same series told its x is unsorted, so
/// it searches everything) at every pointer, with and without interpolation.
fn assert_same_answers(name: &str, m: &PlotModel, full: &dyn Series) {
    let ctx = m.context();
    let mut asked = 0;
    let mut found = 0;
    for p in pointers() {
        for interpolate in [false, true] {
            let a = m.series[0].get_nearest_point(&ctx, p, interpolate);
            let b = full.get_nearest_point(&ctx, p, interpolate);
            assert_eq!(a, b, "{name}: pointer ({}, {}) interpolate {interpolate}", p.x, p.y);
            asked += 1;
            found += a.is_some() as usize;
        }
    }
    // (A stair-step answers within 16 units of a step only.)
    assert!(found >= 40, "{name}: only {found} of {asked} answered");
}

#[test]
fn the_sorted_searches_answer_as_the_full_search() {
    for transposed in [false, true] {
        let m = model(Box::new(StairStepSeries::from_points(points())), transposed);
        let mut full = m.series[0].as_any().downcast_ref::<StairStepSeries>().unwrap().clone();
        assert!(full.line.computed.x_monotonic);
        full.line.computed.x_monotonic = false;
        assert_same_answers("stair step", &m, &full);

        let m = model(Box::new(StemSeries { base: 0.5, ..StemSeries::from_points(points()) }), transposed);
        let mut full = m.series[0].as_any().downcast_ref::<StemSeries>().unwrap().clone();
        full.line.computed.x_monotonic = false;
        assert_same_answers("stem", &m, &full);

        let m = model(Box::new(StemSeries { base: NAN, ..StemSeries::from_points(points()) }), transposed);
        let mut full = m.series[0].as_any().downcast_ref::<StemSeries>().unwrap().clone();
        full.line.computed.x_monotonic = false;
        assert_same_answers("stem without a base", &m, &full);

        let m = model(Box::new(TwoColorLineSeries::from_points(points())), transposed);
        let mut full = m.series[0].as_any().downcast_ref::<TwoColorLineSeries>().unwrap().clone();
        full.line.computed.x_monotonic = false;
        assert_same_answers("two-colour line", &m, &full);

        let m = model(Box::new(ThreeColorLineSeries::from_points(points())), transposed);
        let mut full = m.series[0].as_any().downcast_ref::<ThreeColorLineSeries>().unwrap().clone();
        full.line.computed.x_monotonic = false;
        assert_same_answers("three-colour line", &m, &full);

        let m = model(Box::new(HighLowSeries::from_items(bars())), transposed);
        let mut full = m.series[0].as_any().downcast_ref::<HighLowSeries>().unwrap().clone();
        assert!(full.computed.x_monotonic);
        full.computed.x_monotonic = false;
        assert_same_answers("high/low", &m, &full);

        let m = model(Box::new(VolumeSeries::from_items(volumes())), transposed);
        let mut full = m.series[0].as_any().downcast_ref::<VolumeSeries>().unwrap().clone();
        assert!(full.computed.x_monotonic);
        full.computed.x_monotonic = false;
        assert_same_answers("volume", &m, &full);
    }
}

#[test]
fn an_undefined_head_and_tail_draw_nothing_different() {
    type Case = (&'static str, Box<dyn Series>, Box<dyn Series>);
    let cases: [Case; 7] = [
        ("stair step", Box::new(StairStepSeries::from_points(points())), Box::new(StairStepSeries::from_points(trimmed()))),
        ("stem", Box::new(StemSeries::from_points(points())), Box::new(StemSeries::from_points(trimmed()))),
        ("two-colour line", Box::new(TwoColorLineSeries::from_points(points())), Box::new(TwoColorLineSeries::from_points(trimmed()))),
        ("two-colour area", Box::new(TwoColorAreaSeries::from_points(points())), Box::new(TwoColorAreaSeries::from_points(trimmed()))),
        ("high/low", Box::new(HighLowSeries::from_items(bars())), Box::new(HighLowSeries::from_items(bars()[2..9].to_vec()))),
        ("candle", Box::new(CandleStickSeries::from_items(bars())), Box::new(CandleStickSeries::from_items(bars()[2..9].to_vec()))),
        ("volume", Box::new(VolumeSeries::from_items(volumes())), Box::new(VolumeSeries::from_items(volumes()[2..7].to_vec()))),
    ];
    for (name, with_undefined, without) in cases {
        let draw = |s: Box<dyn Series>| {
            let mut m = PlotModel::new();
            let mut x = LinearAxis::new(AxisPosition::Bottom);
            (x.minimum, x.maximum) = (0.8, 4.2);
            m.axes.push(x);
            m.axes.push(LinearAxis::new(AxisPosition::Left));
            m.series.push(s);
            let mut rc = RecordingRenderContext::new();
            m.render(&mut rc, PlotterRect::new(0.0, 0.0, 600.0, 400.0));
            assert!(m.get_last_plot_error().is_none(), "{name}: {:?}", m.get_last_plot_error());
            format!("{:?}", rc.calls)
        };
        assert_eq!(draw(with_undefined), draw(without), "{name}");
    }
}

#[test]
fn nearest_by_x_is_the_full_search_for_any_target() {
    let xs: [f64; 11] = [NAN, 0.0, 1.0, 1.0, 2.0, NAN, 3.5, 3.5, 3.5, 7.0, NAN];
    let ys: [f64; 11] = [0.0, 3.0, 1.0, 2.0, 0.0, 1.0, 4.0, 0.5, 4.0, 2.0, 0.0];
    for k in -20..=100 {
        let (tx, ty): (f64, f64) = (k as f64 * 0.1, 1.7);
        let distance = |i: usize| (!xs[i].is_nan() && i != 3).then(|| (xs[i] - tx).powi(2) + (ys[i] - ty).powi(2));
        let full = (0..xs.len()).filter_map(|i| distance(i).map(|d| (i, d))).fold(None, |b: Option<(usize, f64)>, (i, d)| if b.is_none_or(|b| d < b.1) { Some((i, d)) } else { b });
        assert_eq!(nearest_by_x(xs.len(), |i| xs[i], tx, |i| (xs[i] - tx).powi(2), distance), full, "target {tx}");
        assert_eq!(nearest_by_x(xs.len(), |i| xs[i], NAN, |_| 0.0, distance), full);
    }
}
