//! LogarithmicAxis: defaults (observed `new LogarithmicAxis()`), validity, the transform, the
//! range rules, pan and zoom in log space, and the model's use of it.

use super::*;
use crate::rendering::RecordingRenderContext;
use crate::series::LineSeries;
use crate::{DataPoint, PlotModel, PlotterRect, ScreenPoint};

fn model(xs: &[f64], configure: impl FnOnce(&mut LogarithmicAxis)) -> PlotModel {
    let mut m = PlotModel::new();
    let mut x = LogarithmicAxis::new(AxisPosition::Bottom);
    configure(&mut x);
    m.axes.push(x);
    m.axes.push(LinearAxis::new(AxisPosition::Left));
    m.series.push(LineSeries::from_points(xs.iter().enumerate().map(|(i, &x)| DataPoint::new(x, (i % 2) as f64))));
    m.update(true);
    let mut rc = RecordingRenderContext::new();
    m.render(&mut rc, PlotterRect::new(0.0, 0.0, 600.0, 400.0));
    m
}

fn log_axis(m: &PlotModel) -> &LogarithmicAxis {
    m.axes.get_as::<LogarithmicAxis>(0).expect("log axis")
}

#[test]
fn a_new_logarithmic_axis_has_the_dotnet_defaults() {
    let a = LogarithmicAxis::default();
    assert_eq!(a.base, 10.0);
    assert!(a.power_padding);
    assert_eq!(a.filter_min_value, 0.0);
    assert_eq!(a.position, AxisPosition::Left);
    assert_eq!(a.minimum_padding, 0.01);
    assert_eq!(a.interval_length, 60.0);
    assert!(Axis::is_logarithmic(&a));
    assert_eq!(LOWEST_VALID_ROUNDTRIP_VALUE, 2.22507385850726E-308);
    assert_eq!(LogarithmicAxis::with_base(AxisPosition::Top, 2.0).base, 2.0);
    assert_eq!(LogarithmicAxis { base: 0.5, ..Default::default() }.actual_base(), 10.0);
}

#[test]
fn only_positive_finite_values_are_valid_as_in_dotnet() {
    let a = LogarithmicAxis::default();
    for (v, ok) in [(-1.0, false), (0.0, false), (1e-320, true), (2.2250738585072014E-308, true), (1.0, true), (f64::NAN, false), (f64::INFINITY, false), (1e308, true)] {
        assert_eq!(a.is_valid_value(v), ok, "{v}");
    }
}

#[test]
fn the_transform_is_linear_in_powers_and_round_trips() {
    let m = model(&[1.0, 100000.0], |_| {});
    let a = log_axis(&m);
    // Observed: 1..1e5 at 600 x 400 is [10^-0.05, 10^5.05], 103.88 units per power.
    assert!((a.scale() - 103.88235294117646).abs() < 1e-9);
    let s10 = a.transform(10.0);
    let s100 = a.transform(100.0);
    assert!(((s100 - s10) - a.scale()).abs() < 1e-9);
    for v in [0.9, 1.0, 37.0, 1e4] {
        assert!((a.inverse_transform(a.transform(v)) / v - 1.0).abs() < 1e-12);
    }
    assert!(a.transform(0.0).is_nan() && a.transform(-3.0).is_nan());
}

#[test]
fn the_range_rules_follow_the_observed_cases() {
    // Data <= 0 is not data; no data is 1..100; an explicit minimum <= 0 becomes 1; an inverted
    // explicit range becomes [minimum, 100 * minimum].
    let only_invalid = model(&[-5.0, 0.0], |_| {});
    assert_eq!((log_axis(&only_invalid).actual_minimum(), log_axis(&only_invalid).actual_maximum()), (1.0, 100.0));
    let zero_min = model(&[2.0, 800.0], |a| a.minimum = 0.0);
    assert_eq!(log_axis(&zero_min).actual_minimum(), 1.0);
    assert!((log_axis(&zero_min).actual_maximum() - 849.3967342839829).abs() < 1e-9);
    let inverted = model(&[2.0, 800.0], |a| {
        a.minimum = 100.0;
        a.maximum = 10.0;
    });
    assert_eq!((log_axis(&inverted).actual_minimum(), log_axis(&inverted).actual_maximum()), (100.0, 10000.0));
    let single = model(&[3.0], |_| {});
    assert!((log_axis(&single).actual_minimum() - 1.4837128276517448).abs() < 1e-12);
    assert!((log_axis(&single).actual_maximum() - 4.518282970349654).abs() < 1e-12);
    // A minimum range that takes the minimum to 0 or below makes it 0.1 (observed).
    let ranged = model(&[10.0, 11.0], |a| a.minimum_range = 100.0);
    assert_eq!(log_axis(&ranged).actual_minimum(), 0.1);
}

#[test]
fn pan_moves_the_range_in_powers_and_respects_the_limits() {
    let mut m = model(&[1.0, 100000.0], |_| {});
    let (l0, l1) = (log_axis(&m).log(log_axis(&m).actual_minimum()), log_axis(&m).log(log_axis(&m).actual_maximum()));
    let scale = log_axis(&m).scale();
    m.axes.get_mut(0).unwrap().pan(-scale); // one power to the right
    let a = log_axis(&m);
    assert!((a.log(a.actual_minimum()) - (l0 + 1.0)).abs() < 1e-9 && (a.log(a.actual_maximum()) - (l1 + 1.0)).abs() < 1e-9);
    m.axes.get_mut(0).unwrap().pan_points(ScreenPoint::new(300.0, 10.0), ScreenPoint::new(300.0 + scale, 10.0));
    let a = log_axis(&m);
    assert!((a.log(a.actual_minimum()) - l0).abs() < 1e-9);
    // Limits: a range at its absolute limits does not move.
    let mut limited = model(&[1.0, 100000.0], |a| {
        a.absolute_minimum = 1.0;
        a.absolute_maximum = 100000.0;
    });
    limited.axes.get_mut(0).unwrap().pan(200.0);
    assert_eq!((log_axis(&limited).actual_minimum(), log_axis(&limited).actual_maximum()), (1.0, 100000.0));
    limited.axes.get_mut(0).unwrap().zoom_at_center(0.1);
    assert_eq!((log_axis(&limited).actual_minimum(), log_axis(&limited).actual_maximum()), (1.0, 100000.0));
}

#[test]
fn zooms_work_in_powers_as_observed() {
    let mut m = model(&[1.0, 100000.0], |_| {});
    m.axes.get_mut(0).unwrap().zoom_at(2.0, 100.0);
    let a = log_axis(&m);
    assert!((a.actual_minimum() - 9.440608762859236).abs() < 1e-9 && (a.actual_maximum() - 3349.654391578276).abs() < 1e-6);
    m.axes.get_mut(0).unwrap().reset();
    m.axes.get_mut(0).unwrap().zoom_at_center(2.0);
    let a = log_axis(&m);
    assert!((a.actual_minimum() - 16.788040181225607).abs() < 1e-9 && (a.actual_maximum() - 5956.621435290103).abs() < 1e-6);
    m.axes.get_mut(0).unwrap().zoom_range(5000.0, 2.0);
    assert_eq!((log_axis(&m).actual_minimum(), log_axis(&m).actual_maximum()), (2.0, 5000.0));
    m.axes.get_mut(0).unwrap().zoom_range(-1.0, 10.0);
    assert_eq!((log_axis(&m).actual_minimum(), log_axis(&m).actual_maximum()), (1.0, 10.0));
    // Meaningless zooms are ignored.
    m.axes.get_mut(0).unwrap().zoom_range(-5.0, -1.0);
    m.axes.get_mut(0).unwrap().zoom(-50.0);
    m.axes.get_mut(0).unwrap().zoom_at(2.0, 0.0);
    assert_eq!((log_axis(&m).actual_minimum(), log_axis(&m).actual_maximum()), (1.0, 10.0));
    m.axes.get_mut(0).unwrap().reset();
    assert!((log_axis(&m).actual_minimum() - 0.8912509381337456).abs() < 1e-12);
}

#[test]
fn tick_regimes_cover_many_decades_subdivisions_and_linear_ranges() {
    let decades = model(&[1e-20, 1e20], |_| {});
    let labels = |m: &PlotModel| {
        let a = m.axes.get(0).unwrap();
        let (mut l, mut j, mut n) = (Vec::new(), Vec::new(), Vec::new());
        a.get_tick_values(&mut l, &mut j, &mut n);
        l.iter().map(|v| a.format_value(*v)).collect::<Vec<_>>()
    };
    assert_eq!(labels(&decades), ["1e-20", "1e-12", "0.0001", "10000", "1e+12", "1e+20"]);
    assert_eq!(labels(&model(&[5.0, 500.0], |_| {})), ["6", "10", "20", "30", "60", "100", "200", "300"]);
    assert_eq!(labels(&model(&[1.0, 2.0], |_| {})), ["1", "1.2", "1.4", "1.6", "1.8", "2"]);
    assert_eq!(labels(&model(&[1.0, 1000.0], |a| a.base = std::f64::consts::E)), ["1", "2.71828", "7.38906", "20.0855", "54.5982", "148.413", "403.429"]);
    assert_eq!(labels(&model(&[1.0, 1024.0], |a| a.base = 2.0)), ["1", "2", "4", "8", "16", "32", "64", "128", "256", "512", "1024"]);
}

#[test]
fn a_log_axis_with_a_bad_number_format_reports_it_and_still_draws() {
    let m = model(&[1.0, 1000.0], |a| a.string_format = "{0}".into());
    let e = m.get_last_plot_error().expect("format error").to_string();
    assert!(e.contains("{0}"), "{e}");
}
