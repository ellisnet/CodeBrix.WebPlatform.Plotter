//! Line series tests: the point reduction, broken lines, the style cycle and the legend symbol,
//! against the .NET library where it was observed (`out_reduce.txt`,
//! `out_pz2.txt`).

use super::*;
use crate::axes::{AxisPosition, LinearAxis};
use crate::rendering::{DrawCall, RecordingRenderContext};
use crate::{DataPoint, PlotModel, PlotterRect};

fn sine_model(n: usize, minimum_segment_length: f64) -> PlotModel {
    let mut m = PlotModel::new();
    m.axes.push(LinearAxis::new(AxisPosition::Bottom));
    m.axes.push(LinearAxis::new(AxisPosition::Left));
    let xs = (0..n).map(|i| i as f64 / (n - 1) as f64);
    m.series.push(LineSeries { points: xs.map(|x| DataPoint::new(x, (x * 6.0).sin())).collect(), minimum_segment_length, ..Default::default() });
    m.update(true);
    m
}

fn drawn(m: &mut PlotModel) -> Vec<Vec<crate::ScreenPoint>> {
    let mut rc = RecordingRenderContext::new();
    m.render(&mut rc, PlotterRect::new(0.0, 0.0, 600.0, 400.0));
    rc.lines().iter().map(|l| l.to_vec()).collect()
}

#[test]
fn the_minimum_segment_length_reduces_like_the_dotnet_library() {
    // (points, minimum segment length, points drawn) observed in .NET.
    for (n, len, want) in [(11, 2.0, 11), (1001, 2.0, 370), (1001, 0.0, 1001), (1001, 10.0, 84), (201, 2.0, 201)] {
        let mut m = sine_model(n, len);
        let lines = drawn(&mut m);
        assert_eq!(lines.len(), 1);
        assert_eq!(lines[0].len(), want, "{n} points, minimum segment {len}");
    }
    let mut m = sine_model(1001, 2.0);
    let line = &drawn(&mut m)[0];
    let first = [(53.029411764705884, 190.90018338270528), (54.07529411764706, 188.83317047031665), (55.12117647058824, 186.76645520421562)];
    for (p, (x, y)) in line.iter().zip(first) {
        assert!((p.x - x).abs() < 1e-9 && (p.y - y).abs() < 1e-9, "{p:?} against ({x}, {y})");
    }
    let last = line.last().unwrap();
    assert!((last.x - 575.9705882352941).abs() < 1e-9 && (last.y - 239.03095873788672).abs() < 1e-9);
}

#[test]
fn undefined_points_break_the_line_into_runs() {
    let mut m = PlotModel::new();
    m.series.push(LineSeries::from_points([DataPoint::new(0.0, 0.0), DataPoint::new(1.0, 3.0), DataPoint::UNDEFINED, DataPoint::new(3.0, 1.0), DataPoint::new(f64::INFINITY, 1.0), DataPoint::new(4.0, 2.0), DataPoint::new(5.0, 2.5)]));
    m.update(true);
    let lines = drawn(&mut m);
    assert_eq!(lines.iter().map(|l| l.len()).collect::<Vec<_>>(), vec![2, 1, 2]);
    // The undefined and infinite points are not data: x 0..5, y 0..3.
    assert_eq!((m.series[0].common().min_x(), m.series[0].common().max_x()), (0.0, 5.0));
}

#[test]
fn twenty_five_series_cycle_colours_and_then_dash_styles() {
    let mut m = PlotModel::new();
    for i in 0..25 {
        m.series.push(LineSeries::from_points([DataPoint::new(0.0, i as f64), DataPoint::new(1.0, i as f64)]));
    }
    m.update(true);
    let mut rc = RecordingRenderContext::new();
    m.render(&mut rc, PlotterRect::new(0.0, 0.0, 600.0, 400.0));
    let dashes: Vec<Option<Vec<f64>>> = rc.calls.iter().filter_map(|c| match c {
        DrawCall::Line { dash_array, .. } => Some(dash_array.clone()),
        _ => None,
    }).collect();
    assert_eq!(dashes.len(), 25);
    // Observed: 11 solid, 11 dashed [4,1], then dotted [1,1].
    assert!(dashes[..11].iter().all(|d| d.is_none()));
    assert!(dashes[11..22].iter().all(|d| d.as_deref() == Some(&[4.0, 1.0][..])));
    assert!(dashes[22..].iter().all(|d| d.as_deref() == Some(&[1.0, 1.0][..])));
    let s0 = m.series.get_as::<LineSeries>(0).unwrap();
    let s11 = m.series.get_as::<LineSeries>(11).unwrap();
    assert_eq!(s0.actual_color(), s11.actual_color());
    assert_eq!(s11.actual_line_style(), crate::LineStyle::Dash);
}

#[test]
fn explicit_dashes_and_invisible_strokes() {
    let mut m = PlotModel::new();
    m.series.push(LineSeries { points: vec![DataPoint::new(0.0, 0.0), DataPoint::new(1.0, 1.0)], dashes: Some(vec![2.0, 2.0]), ..Default::default() });
    m.series.push(LineSeries { points: vec![DataPoint::new(0.0, 0.0), DataPoint::new(1.0, 1.0)], stroke_thickness: 0.0, ..Default::default() });
    m.series.push(LineSeries { points: vec![DataPoint::new(0.0, 0.0), DataPoint::new(1.0, 1.0)], color: crate::PlotterColors::TRANSPARENT, ..Default::default() });
    m.update(true);
    let mut rc = RecordingRenderContext::new();
    m.render(&mut rc, PlotterRect::new(0.0, 0.0, 300.0, 200.0));
    let lines: Vec<&DrawCall> = rc.calls.iter().filter(|c| matches!(c, DrawCall::Line { .. })).collect();
    assert_eq!(lines.len(), 1);
    assert!(matches!(lines[0], DrawCall::Line { dash_array: Some(d), line_join, .. } if d == &vec![2.0, 2.0] && *line_join == crate::LineJoin::Bevel));
}

#[test]
fn the_legend_symbol_is_a_line_through_the_box() {
    let mut m = PlotModel::new();
    m.series.push(LineSeries::from_points([DataPoint::new(0.0, 0.0), DataPoint::new(1.0, 1.0)]));
    m.update(true);
    let ctx = m.context();
    let mut rc = RecordingRenderContext::new();
    m.series[0].render_legend(&mut rc, PlotterRect::new(10.0, 20.0, 16.0, 10.0), &ctx);
    assert_eq!(rc.lines(), vec![&[crate::ScreenPoint::new(10.0, 25.0), crate::ScreenPoint::new(26.0, 25.0)][..]]);
}

#[test]
fn the_cycle_helper_counts_and_wraps() {
    let colors = [crate::PlotterColors::RED, crate::PlotterColors::BLUE];
    let mut c = DefaultValueCycle::new(&colors);
    assert_eq!(c.next_color(), crate::PlotterColors::RED);
    assert_eq!(c.current_line_style(), crate::LineStyle::Solid);
    c.next_color();
    c.next_color();
    assert_eq!(c.current_line_style(), crate::LineStyle::Dash);
    assert_eq!(c.taken(), 3);
    let mut none = DefaultValueCycle::new(&[]);
    assert_eq!(none.next_color(), crate::PlotterColors::BLACK);
}
