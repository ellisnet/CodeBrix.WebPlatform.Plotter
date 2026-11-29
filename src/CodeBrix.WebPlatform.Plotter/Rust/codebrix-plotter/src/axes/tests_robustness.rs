//! Robustness of the axes against inputs that once broke them: ranges collapsed by values a log axis cannot show, more ticks than the cap,
//! zooming out to the limits of a double, a huge logarithm base.

use super::{AxisPosition, CategoryAxis, LinearAxis, LogarithmicAxis};
use crate::rendering::RecordingRenderContext;
use crate::series::{AreaSeries, LineSeries, ScatterPoint, ScatterSeries};
use crate::{DataPoint, PlotModel, PlotterRect};

fn render(m: &mut PlotModel) -> RecordingRenderContext {
    m.update(true);
    let mut rc = RecordingRenderContext::new();
    m.render(&mut rc, PlotterRect::new(0.0, 0.0, 600.0, 400.0));
    rc
}

fn log_y_model() -> PlotModel {
    let mut m = PlotModel::new();
    m.axes.push(LinearAxis::new(AxisPosition::Bottom));
    m.axes.push(LogarithmicAxis::new(AxisPosition::Left));
    m
}

#[test]
fn points_a_log_axis_cannot_show_do_not_collapse_its_range() {
    // A 0 on a log axis used to widen nothing but drop the minimum, so the range
    // collapsed to the one value left; now the valid points span the range (as .NET).
    let mut m = log_y_model();
    m.series.push(LineSeries::from_points([DataPoint::new(1.0, 0.0), DataPoint::new(2.0, 10.0), DataPoint::new(3.0, 1000.0)]));
    render(&mut m);
    let y = m.axes[1].common();
    assert_eq!((y.data_minimum(), y.data_maximum()), (10.0, 1000.0));
    // An area series' base line (constant_y2 = 0) is not data on a log axis.
    let mut m = log_y_model();
    m.series.push(AreaSeries::from_points([DataPoint::new(1.0, 5.0), DataPoint::new(2.0, 10.0), DataPoint::new(3.0, 1000.0)]));
    render(&mut m);
    let y = m.axes[1].common();
    assert_eq!((y.data_minimum(), y.data_maximum()), (5.0, 1000.0));
    // A scatter series: each axis takes the values it accepts.
    let mut m = log_y_model();
    m.series.push(ScatterSeries::from_points([ScatterPoint::new(1.0, -1.0), ScatterPoint::new(2.0, 3.0), ScatterPoint::new(3.0, 300.0)]));
    render(&mut m);
    let (x, y) = (m.axes[0].common(), m.axes[1].common());
    assert_eq!((y.data_minimum(), y.data_maximum()), (3.0, 300.0));
    assert_eq!((x.data_minimum(), x.data_maximum()), (1.0, 3.0));
}

#[test]
fn a_category_axis_with_more_categories_than_the_tick_cap_is_labelled_to_its_end() {
    // The labels used to stop after the first 1000 categories.
    let mut m = PlotModel::new();
    let mut c = CategoryAxis::new(AxisPosition::Bottom);
    c.labels = (0..1500).map(|i| format!("c{i}")).collect();
    m.axes.push(c);
    m.axes.push(LinearAxis::new(AxisPosition::Left));
    let rc = render(&mut m);
    let texts = rc.texts();
    assert!(texts.len() < 1100, "{}", texts.len());
    let last = texts.iter().filter_map(|t| t.strip_prefix('c')).filter_map(|n| n.parse::<usize>().ok()).max().unwrap();
    assert!(last >= 1490, "the last label is c{last}");
}

#[test]
fn zooming_out_to_the_limits_of_a_double_stops_short_of_breaking_the_axis() {
    // 1100 zoom-outs reached [f64::MIN, f64::MAX] (an infinite width) and broke
    // the axis until a reset; now a zoom that cannot be shown is refused.
    let mut m = PlotModel::new();
    m.series.push(LineSeries::from_points([DataPoint::new(0.0, 0.0), DataPoint::new(10.0, 1.0)]));
    render(&mut m);
    for _ in 0..1100 {
        m.zoom_all_axes(0.5);
    }
    let x = m.axes[0].common();
    let width = x.actual_maximum() - x.actual_minimum();
    assert!(width.is_finite() && width > 0.0 && x.scale().is_finite() && x.scale() != 0.0, "{} .. {}", x.actual_minimum(), x.actual_maximum());
    render(&mut m);
    assert!(m.get_last_plot_error().is_none());
    // Zooming far IN stops at the resolution of a double too.
    for _ in 0..3000 {
        m.zoom_all_axes(2.0);
    }
    let x = m.axes[0].common();
    assert!(x.actual_maximum() > x.actual_minimum() && x.scale().is_finite());
    // Panning by an enormous distance is refused when it leaves the doubles.
    let before = (m.axes[0].common().actual_minimum(), m.axes[0].common().actual_maximum());
    m.axes[0].pan(f64::MAX);
    let after = (m.axes[0].common().actual_minimum(), m.axes[0].common().actual_maximum());
    assert!(after.0.is_finite() && after.1.is_finite(), "{before:?} -> {after:?}");
}

#[test]
fn a_huge_integer_log_base_lays_out_quickly() {
    // An integer base of a million looped over every integer mantissa (and
    // their tenths) of every decade.
    for base in [1000.0, 1e6, 1e9] {
        let mut m = log_y_model();
        if let Some(a) = m.axes.get_as_mut::<LogarithmicAxis>(1) {
            a.base = base;
        }
        m.series.push(LineSeries::from_points([DataPoint::new(1.0, 1.0), DataPoint::new(2.0, 1e12)]));
        let start = std::time::Instant::now();
        let rc = render(&mut m);
        assert!(start.elapsed().as_secs_f64() < 2.0, "base {base}: {:?}", start.elapsed());
        assert!(m.get_last_plot_error().is_none());
        assert!(rc.texts().contains(&"1") && rc.texts().len() > 7, "base {base}: {:?}", rc.texts());
    }
}
