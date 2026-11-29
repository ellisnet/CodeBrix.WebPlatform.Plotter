//! TimeSpanAxis: conversions, the step list, the label formats and format errors.

use time::Duration;

use super::*;
use crate::rendering::RecordingRenderContext;
use crate::series::LineSeries;
use crate::{DataPoint, PlotModel, PlotterRect};

fn model(xs: impl Iterator<Item = f64>, configure: impl FnOnce(&mut TimeSpanAxis)) -> PlotModel {
    let mut m = PlotModel::new();
    let mut x = TimeSpanAxis::new(AxisPosition::Bottom);
    configure(&mut x);
    m.axes.push(x);
    m.axes.push(LinearAxis::new(AxisPosition::Left));
    m.series.push(LineSeries::from_points(xs.enumerate().map(|(i, x)| DataPoint::new(x, (i % 2) as f64))));
    m.update(true);
    let mut rc = RecordingRenderContext::new();
    m.render(&mut rc, PlotterRect::new(0.0, 0.0, 600.0, 400.0));
    m
}

fn labels(m: &PlotModel) -> Vec<String> {
    let a = m.axes.get(0).unwrap();
    let (mut l, mut j, mut n) = (Vec::new(), Vec::new(), Vec::new());
    a.get_tick_values(&mut l, &mut j, &mut n);
    l.iter().map(|v| a.format_value(*v)).collect()
}

#[test]
fn conversions_are_seconds_as_in_dotnet() {
    assert_eq!(TimeSpanAxis::to_double(Duration::hours(1)), 3600.0);
    assert_eq!(TimeSpanAxis::to_double(Duration::microseconds(1500)), 0.0015);
    assert_eq!(TimeSpanAxis::to_time_span(1.5), Some(Duration::milliseconds(1500)));
    assert_eq!(TimeSpanAxis::to_time_span(f64::NAN), None);
    assert_eq!(TimeSpanAxis::default().get_value(90.0), Some(Duration::seconds(90)));
    assert_eq!(TimeSpanAxis::default().position, AxisPosition::Left);
}

#[test]
fn the_default_labels_are_the_constant_format_and_steps_come_from_the_time_list() {
    let m = model((0..=90).map(|i| i as f64), |_| {});
    // Observed at 600 x 400: a 30 s step (the list skips 15 and 20 s).
    assert_eq!(labels(&m), ["00:00:00", "00:00:30", "00:01:00", "00:01:30"]);
    assert_eq!(m.axes.get(0).unwrap().common().actual_minor_step(), 6.0);
    let hours = model((0..=120).map(|i| 60.0 * i as f64), |a| a.string_format = "h:mm".into());
    assert_eq!(labels(&hours), ["0:00", "0:20", "0:40", "1:00", "1:20", "1:40", "2:00"]);
    let days = model((0..=10).map(|i| 86400.0 * i as f64), |_| {});
    assert_eq!(labels(&days)[1], "1.08:00:00");
}

#[test]
fn custom_formats_make_colons_and_dots_literal_and_write_no_sign() {
    assert_eq!(TimeSpanAxis::format_span(90061.0078125, "").unwrap(), "1.01:01:01.0078125");
    assert_eq!(TimeSpanAxis::format_span(-3661.25, "").unwrap(), "-01:01:01.2500000");
    assert_eq!(TimeSpanAxis::format_span(-3661.25, "h:mm").unwrap(), "1:01");
    assert_eq!(TimeSpanAxis::format_span(61.5, "mm:ss.fff").unwrap(), "01:01.500");
    assert_eq!(TimeSpanAxis::format_span(61.5, "hh\\:mm").unwrap(), "00:01");
    assert_eq!(TimeSpanAxis::format_span(61.5, "%s").unwrap(), "1");
    assert!(TimeSpanAxis::format_span(1.0, "x").is_err());
}

#[test]
fn a_bad_time_span_format_is_reported_and_the_labels_fall_back() {
    let m = model((0..=90).map(|i| i as f64), |a| a.string_format = "hhh".into());
    assert!(m.get_last_plot_error().expect("format error").to_string().contains("hhh"));
    assert_eq!(labels(&m)[1], "00:00:30");
}
