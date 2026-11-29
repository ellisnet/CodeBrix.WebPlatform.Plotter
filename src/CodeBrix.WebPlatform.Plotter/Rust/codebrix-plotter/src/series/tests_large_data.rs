//! The large-data fast paths give the SAME
//! output as the general paths: `Axis::linear_transform` / `PointProjector` (the line series' points
//! transformed by plain arithmetic), the one-pass data extent and sortedness
//! (`tracking::point_extent_and_monotonic`), the line series' axis range from its data extent
//! (no second pass), and the WebGPU context's point count. Each model is drawn twice - once on
//! `LinearAxis`, which takes the fast paths, once on an axis of "an application's own" that is the
//! base linear axis but does not offer `linear_transform` (the general paths) - and every draw call,
//! data range and actual range must be equal to the last bit.

use std::any::Any;
use std::rc::Rc;

use super::point_projector::PointProjector;
use super::tracking::{is_x_monotonic, point_extent_and_monotonic};
use super::{Decimator, LineSeries, Series, SeriesCommon};
use crate::axes::{Axis, AxisCommon, AxisPosition, LinearAxis};
use crate::rendering::{DrawCall, RecordingRenderContext};
use crate::{DataPoint, PlotModel, PlotterRect};

/// The base linear axis WITHOUT the fast path (an axis of an application's own: only the
/// required members).
struct PlainAxis {
    axis: AxisCommon,
}

impl Axis for PlainAxis {
    fn common(&self) -> &AxisCommon {
        &self.axis
    }
    fn common_mut(&mut self) -> &mut AxisCommon {
        &mut self.axis
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }
}

/// A deterministic mess of points: sorted x with NaN, infinite and huge values sprinkled in.
fn messy_points(n: usize, sorted: bool) -> Vec<DataPoint> {
    let mut state = 0x1234_5678_u32;
    let mut u = move || {
        state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        state as f64 / 4_294_967_296.0
    };
    (0..n)
        .map(|i| {
            let x = if sorted { i as f64 * 0.01 } else { u() * 100.0 };
            let y = (i as f64 * 0.37).sin() * 5.0 + u();
            match i % 97 {
                13 => DataPoint::new(f64::NAN, y),
                29 => DataPoint::new(x, f64::NAN),
                41 => DataPoint::new(x, f64::INFINITY),
                53 => DataPoint::new(x, 1.0e12),
                _ => DataPoint::new(x, y),
            }
        })
        .collect()
}

/// A model of one line series over two axes made by `axis` (Bottom / Left, or transposed).
fn model(points: Vec<DataPoint>, transposed: bool, decimate: bool, setup: &dyn Fn(&mut AxisCommon), fast: bool) -> PlotModel {
    let mut m = PlotModel::new();
    let (px, py) = if transposed { (AxisPosition::Left, AxisPosition::Bottom) } else { (AxisPosition::Bottom, AxisPosition::Left) };
    for (position, key) in [(px, "x"), (py, "y")] {
        let mut c = AxisCommon { position, key: key.into(), ..Default::default() };
        setup(&mut c);
        if fast {
            m.axes.push(LinearAxis { axis: c, ..Default::default() });
        } else {
            m.axes.push(PlainAxis { axis: c });
        }
    }
    let mut s = LineSeries { series: SeriesCommon { x_axis_key: "x".into(), y_axis_key: "y".into(), ..Default::default() }, points, stroke_thickness: 1.0, ..Default::default() };
    if decimate {
        s.decimator = Some(Rc::new(Decimator::decimate));
    }
    m.series.push(s);
    m
}

/// What a model shows: every draw call, and each axis' data and actual range (as bits).
fn drawn(mut m: PlotModel) -> (Vec<DrawCall>, Vec<[u64; 4]>) {
    m.update(true);
    let mut rc = RecordingRenderContext::new();
    m.render(&mut rc, PlotterRect::new(0.0, 0.0, 640.0, 400.0));
    assert!(m.get_last_plot_error().is_none(), "{:?}", m.get_last_plot_error());
    let ranges = m.axes.iter().map(|a| [a.common().data_minimum(), a.common().data_maximum(), a.common().actual_minimum(), a.common().actual_maximum()].map(f64::to_bits)).collect();
    (rc.calls, ranges)
}

#[test]
fn linear_axes_offer_the_fast_path_and_other_axes_do_not() {
    let m = model(vec![], false, false, &|_| {}, true);
    assert!(m.axes[0].linear_transform().is_some());
    assert!(PointProjector::new(&m.axes[0], &m.axes[1]).is_linear());
    let p = model(vec![], false, false, &|_| {}, false);
    assert!(p.axes[0].linear_transform().is_none());
    assert!(!PointProjector::new(&p.axes[0], &p.axes[1]).is_linear());
    let log = crate::axes::LogarithmicAxis::new(AxisPosition::Left);
    assert!(log.linear_transform().is_none(), "a logarithmic axis transforms otherwise");
}

#[test]
fn a_line_on_linear_axes_draws_exactly_what_the_general_path_draws() {
    type Setup = Box<dyn Fn(&mut AxisCommon)>;
    let setups: Vec<(&str, Setup)> = vec![
        ("automatic", Box::new(|_| {})),
        ("explicit limits", Box::new(|c| {
            c.minimum = 3.0;
            c.maximum = 9.5;
        })),
        ("filter range", Box::new(|c| {
            c.filter_min_value = -2.0;
            c.filter_max_value = 7.0;
        })),
        ("filter function", Box::new(|c| c.filter_function = Some(Rc::new(|v: f64| v.fract().abs() < 0.9)))),
        ("reversed", Box::new(|c| {
            c.start_position = 1.0;
            c.end_position = 0.0;
        })),
    ];
    for (name, setup) in &setups {
        for sorted in [true, false] {
            for transposed in [false, true] {
                for decimate in [false, true] {
                    let points = messy_points(3000, sorted);
                    let fast = drawn(model(points.clone(), transposed, decimate, setup.as_ref(), true));
                    let general = drawn(model(points, transposed, decimate, setup.as_ref(), false));
                    assert_eq!(fast.1, general.1, "{name}: ranges differ (sorted {sorted}, transposed {transposed}, decimate {decimate})");
                    assert_eq!(fast.0.len(), general.0.len(), "{name}: call counts differ");
                    assert!(fast.0 == general.0, "{name}: draw calls differ (sorted {sorted}, transposed {transposed}, decimate {decimate})");
                    assert!(fast.0.iter().any(|c| matches!(c, DrawCall::Line { .. })), "{name}: a line is drawn");
                }
            }
        }
    }
}

#[test]
fn the_projector_gives_the_axes_screen_points_to_the_last_bit() {
    let mut m = model(messy_points(500, true), true, false, &|_| {}, true);
    m.update(true);
    let mut rc = RecordingRenderContext::new();
    m.render(&mut rc, PlotterRect::new(0.0, 0.0, 300.0, 200.0));
    let (x, y) = (&m.axes[0], &m.axes[1]);
    let fast = PointProjector::new(x, y);
    let general = PointProjector::General { x, y };
    let points = messy_points(500, false);
    let mut a = Vec::new();
    let mut b = Vec::new();
    fast.for_each(&points, |s| a.push(s.map(|s| (s.x.to_bits(), s.y.to_bits()))));
    general.for_each(&points, |s| b.push(s.map(|s| (s.x.to_bits(), s.y.to_bits()))));
    assert_eq!(a, b);
    for p in &points {
        let expect = (x.is_valid_value(p.x) && y.is_valid_value(p.y)).then(|| x.transform_xy(p.x, p.y, y));
        assert_eq!(fast.project(*p).map(|s| (s.x.to_bits(), s.y.to_bits())), expect.map(|s| (s.x.to_bits(), s.y.to_bits())));
    }
}

#[test]
fn the_one_pass_extent_equals_the_two_passes() {
    for sorted in [true, false] {
        for n in [0, 1, 2, 97, 2000] {
            let points = messy_points(n, sorted);
            let one = point_extent_and_monotonic(&points);
            let mut c = SeriesCommon::default();
            c.set_data_extent_from_points(points.iter());
            assert_eq!([one.min_x, one.max_x, one.min_y, one.max_y].map(f64::to_bits), [c.min_x(), c.max_x(), c.min_y(), c.max_y()].map(f64::to_bits), "n {n} sorted {sorted}");
            assert_eq!(one.x_monotonic, is_x_monotonic(&points, |p| p.x), "n {n} sorted {sorted}");
        }
    }
    // Only undefined points: no extent.
    let undefined = point_extent_and_monotonic(&[DataPoint::new(f64::NAN, 1.0), DataPoint::new(2.0, f64::NAN)]);
    assert!(undefined.min_x.is_nan() && undefined.max_y.is_nan() && undefined.x_monotonic);
}

#[test]
fn the_line_series_axis_range_without_a_second_pass_is_the_passes_range() {
    // Points beyond the filter range make the series fall back to the pass; inside it, the extent is used.
    for (name, lo, hi) in [("inside", f64::MIN, f64::MAX), ("cuts the data", -1.0, 4.0), ("open ends", f64::NEG_INFINITY, f64::INFINITY)] {
        let setup = move |c: &mut AxisCommon| {
            c.filter_min_value = lo;
            c.filter_max_value = hi;
        };
        let fast = drawn(model(messy_points(1000, true), false, false, &setup, true));
        let general = drawn(model(messy_points(1000, true), false, false, &setup, false));
        assert_eq!(fast.1, general.1, "{name}");
    }
    // After the points change, the next update finds the new range.
    let plain: Vec<DataPoint> = (0..100).map(|i| DataPoint::new(i as f64, (i % 10) as f64)).collect();
    let mut m = model(plain, false, false, &|_| {}, true);
    m.update(true);
    assert_eq!((m.axes[0].common().data_maximum(), m.axes[1].common().data_maximum()), (99.0, 9.0));
    m.series.get_as_mut::<LineSeries>(0).unwrap().points.push(DataPoint::new(500.0, 77.0));
    m.update(true);
    assert_eq!((m.axes[0].common().data_maximum(), m.axes[1].common().data_maximum()), (500.0, 77.0));
}

#[test]
fn the_webgpu_context_counts_the_points_it_records() {
    use crate::rendering::{RenderContext, WebGpuRenderContext};
    use crate::{EdgeRenderingMode, LineJoin, PlotterColors, ScreenPoint};
    let mut ctx = WebGpuRenderContext::new(codebrix_webgpu_animation::text::FontRegistry::new());
    ctx.begin(2.0);
    let line: Vec<ScreenPoint> = (0..50).map(|i| ScreenPoint::new(i as f64, (i % 7) as f64)).collect();
    ctx.draw_line(&line, PlotterColors::BLACK, 1.0, EdgeRenderingMode::Automatic, None, LineJoin::Bevel);
    ctx.draw_line(&line, PlotterColors::BLACK, 1.0, EdgeRenderingMode::Automatic, Some(&[4.0, 2.0]), LineJoin::Bevel);
    ctx.draw_line_segments(&line[..10], PlotterColors::BLACK, 1.0, EdgeRenderingMode::Automatic, None, LineJoin::Bevel);
    ctx.draw_polygon(&line[..5], PlotterColors::RED, PlotterColors::UNDEFINED, 0.0, EdgeRenderingMode::Automatic, None, LineJoin::Bevel);
    let stats = ctx.stats();
    assert_eq!(stats.points, 50 + 50 + 10 + 5);
    assert_eq!((stats.strokes, stats.fills), (3, 1));
    ctx.begin(2.0);
    assert_eq!(ctx.stats().points, 0);
}

#[test]
fn a_live_window_of_a_million_points_draws_a_few_thousand_after_culling_and_decimation() {
    // One million sorted points; the x axis shows 1 % of them: the line draws only that window.
    let n = 1_000_000;
    let points: Vec<DataPoint> = (0..n).map(|i| DataPoint::new(i as f64 * 1e-6, ((i % 5000) as f64 * 0.01).sin())).collect();
    let setup = |c: &mut AxisCommon| {
        if c.key == "x" {
            c.minimum = 0.99;
            c.maximum = 1.0;
        } else {
            c.minimum = -1.5;
            c.maximum = 1.5;
        }
    };
    let (calls, _) = drawn(model(points, false, true, &setup, true));
    let drawn_points: usize = calls.iter().map(|c| if let DrawCall::Line { points, .. } = c { points.len() } else { 0 }).sum::<usize>();
    // ~10,000 points in view over a plot area of ~600 px: the decimator keeps at most four per column (plus the axes).
    assert!(drawn_points < 4 * 700, "{drawn_points}");
}

#[test]
fn a_line_series_extent_is_found_again_when_its_point_count_changes() {
    let mut s = LineSeries::from_points(messy_points(10, true));
    s.update_max_min();
    assert_eq!(s.computed.extent_len, Some(10));
    s.points.truncate(5);
    s.update_max_min();
    assert_eq!(s.computed.extent_len, Some(5));
}
