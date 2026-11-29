//! The tracker and hit-testing of the point series against the .NET library's
//! `GetNearestPoint` / `HitTest` results (observed,
//! `out_tracker.txt`).

use super::tests_line::{fixed, line};
use super::tests_observed_points::{OBSERVED_HITS, OBSERVED_TRACKER};
use super::*;
use crate::axes::{AxisPosition, LinearAxis, LinearColorAxis};
use crate::model::HitTestArguments;
use crate::rendering::RecordingRenderContext;
use crate::{DataPoint, PlotModel, PlotterPalettes, PlotterRect, ScreenPoint};

fn laid_out(mut m: PlotModel) -> PlotModel {
    m.update(true);
    m.render(&mut RecordingRenderContext::new(), PlotterRect::new(0.0, 0.0, 400.0, 300.0));
    m
}

fn line_model() -> PlotModel {
    let mut m = fixed(0.0, 3.0, 0.0, 4.0);
    m.axes.get_as_mut::<LinearAxis>(0).unwrap().title = "Time".into();
    let mut s = line(&[0.0, 0.0, 1.0, 2.0, 2.0, 1.0, 3.0, 3.0]);
    s.title = "S".into();
    let mut t = line(&[0.0, 3.0, 1.0, f64::NAN, 2.0, 3.5, 3.0, 2.5]);
    t.title = "T".into();
    t.can_tracker_interpolate_points = false;
    m.series.push(s);
    m.series.push(t);
    laid_out(m)
}

fn area_model() -> PlotModel {
    let mut m = fixed(0.0, 3.0, 0.0, 4.0);
    let pts = |v: &[(f64, f64)]| v.iter().map(|&(x, y)| DataPoint::new(x, y)).collect::<Vec<_>>();
    let mut a = AreaSeries { points: pts(&[(0.0, 1.0), (1.0, 2.0), (2.0, 1.5), (3.0, 3.0)]), points2: pts(&[(0.0, 0.5), (1.5, 0.2), (3.0, 1.0)]), ..Default::default() };
    a.title = "A".into();
    let mut b = AreaSeries { points: pts(&[(0.0, 3.5), (3.0, 3.8)]), constant_y2: 0.25, ..Default::default() };
    b.title = "B".into();
    m.series.push(a);
    m.series.push(b);
    laid_out(m)
}

fn scatter_model() -> PlotModel {
    let mut m = fixed(0.0, 3.0, 0.0, 4.0);
    let mut c = LinearColorAxis::new(AxisPosition::Right, PlotterPalettes::jet(5));
    c.key = "c".into();
    c.title = "v".into();
    m.axes.push(c);
    let mut p = ScatterSeries::from_points([ScatterPoint::new(0.5, 1.0).with_size(4.0).with_value(10.0), ScatterPoint::new(1.5, 2.5), ScatterPoint::new(2.5, 0.5).with_value(3.0)]);
    p.title = "P".into();
    let mut q = ScatterSeries { color_axis_key: "c".into(), ..ScatterSeries::from_points([ScatterPoint::new(1.0, 1.0).with_value(2.0), ScatterPoint::new(2.0, 3.0).with_value(8.0)]) };
    q.title = "Q".into();
    m.series.push(p);
    m.series.push(q);
    laid_out(m)
}

fn index_of(model: &str, series: &str) -> usize {
    match (model, series) {
        ("line model", "S") | ("area", "A") | ("scatter", "P") => 0,
        _ => 1,
    }
}

#[test]
fn the_nearest_points_and_the_tracker_texts_are_the_dotnet_librarys() {
    let models = [("line model", line_model()), ("area", area_model()), ("scatter", scatter_model())];
    let mut checked = 0;
    for (model, series, px, py, interpolate, want) in OBSERVED_TRACKER {
        let m = &models.iter().find(|(k, _)| k == model).unwrap().1;
        let i = index_of(model, series);
        let ctx = m.context();
        let got = m.series[i].get_nearest_point(&ctx, ScreenPoint::new(*px, *py), *interpolate);
        let what = format!("{model} {series} ({px},{py}) {interpolate}");
        match (got, want) {
            (None, None) => {}
            (Some(g), Some((dx, dy, sx, sy, index, text))) => {
                let near = |a: f64, b: f64| (a - b).abs() < 1e-9;
                assert!(near(g.data_point.x, *dx) && near(g.data_point.y, *dy), "{what}: data point {:?} against ({dx}, {dy})", g.data_point);
                assert!(near(g.position.x, *sx) && near(g.position.y, *sy), "{what}: position {:?} against ({sx}, {sy})", g.position);
                assert!(near(g.index, *index), "{what}: index {} against {index}", g.index);
                assert!(same_text(&g.text.replace('\n', "\\n"), text), "{what}: {:?} against {text:?}", g.text);
                assert_eq!(g.item, Some(index.round() as usize), "{what}: the item is the nearest point (as .NET)");
                assert_eq!((g.x_axis, g.y_axis), (Some(0), Some(1)));
                assert_eq!(g.line_extents, ctx.clipping_rect(Some(0), Some(1)).unwrap(), "{what}: the series' clipping rectangle");
            }
            (g, w) => panic!("{what}: got {g:?}, .NET {w:?}"),
        }
        checked += 1;
    }
    assert_eq!(checked, 56);
}

#[test]
fn hit_tests_use_the_nearest_point_within_the_tolerance() {
    let models = [("line model", line_model()), ("scatter", scatter_model())];
    for (model, series, px, py, tol, want) in OBSERVED_HITS {
        let m = &models.iter().find(|(k, _)| k == model).unwrap().1;
        let ctx = m.context();
        let got = m.series[index_of(model, series)].hit_test(&ctx, &HitTestArguments::new(ScreenPoint::new(*px, *py), *tol));
        match (got, want) {
            (None, None) => {}
            (Some(g), Some((x, y, index))) => assert!((g.nearest_hit_point.x - x).abs() < 1e-9 && (g.nearest_hit_point.y - y).abs() < 1e-9 && (g.index - index).abs() < 1e-9, "{model} {series}: {g:?}"),
            (g, w) => panic!("{model} {series} ({px},{py}) tol {tol}: got {g:?}, .NET {w:?}"),
        }
    }
    // The model picks the nearest series within the limit (observed: S at (100,100) within 100, none within 20).
    let m = line_model();
    assert_eq!(m.get_series_from_point(ScreenPoint::new(100.0, 100.0), 100.0), Some(0));
    assert_eq!(m.get_series_from_point(ScreenPoint::new(100.0, 100.0), 20.0), None);
    assert_eq!(m.get_series_from_point(ScreenPoint::new(200.0, 150.0), 20.0), Some(0));
    assert_eq!(m.get_series_from_point(ScreenPoint::new(-50.0, 500.0), 100.0), None);
    let hits = m.hit_test(&HitTestArguments::new(ScreenPoint::new(200.0, 150.0), 30.0));
    assert!(hits.iter().any(|h| h.element == crate::model::ElementRef::Series(0)));
}

#[test]
fn tracker_formats_take_numbers_axis_titles_and_item_names() {
    let ctx_text = |fmt: &str| {
        let mut m2 = line_model();
        m2.series.get_as_mut::<LineSeries>(0).unwrap().tracker_format_string = fmt.into();
        let ctx = m2.context();
        m2.series[0].get_nearest_point(&ctx, ScreenPoint::new(100.0, 100.0), false).unwrap().text
    };
    assert_eq!(ctx_text("{0}|{1}|{2}|{3}|{4}"), "S|Time|1|Y|2");
    assert_eq!(ctx_text("{2:0.000} {4:0.0}"), "1.000 2.0");
    assert_eq!(ctx_text("x={X} y={Y}"), "x=1 y=2");
    // .NET throws for an argument it does not have; here the text says what is wrong.
    assert!(!ctx_text("{5}").is_empty());
    // The axis' title only (no unit), "X" for an untitled axis, and the raw value (not the axis' format).
    let mut m2 = fixed(0.0, 3.0, 0.0, 4.0);
    m2.axes.get_as_mut::<LinearAxis>(0).unwrap().string_format = "0.000".into();
    let y = m2.axes.get_as_mut::<LinearAxis>(1).unwrap();
    y.title = "Volts".into();
    y.unit = "V".into();
    m2.series.push(line(&[0.0, 0.0, 1.0, 2.0, 2.0, 1.0, 3.0, 3.0]));
    let m = laid_out(m2);
    let ctx = m.context();
    let hit = m.series[0].get_nearest_point(&ctx, ScreenPoint::new(100.0, 100.0), true).unwrap();
    assert_eq!(hit.text, "\nX: 0.9701330352344677\nVolts: 1.9402660704689354");
}

/// Texts equal but for the last digits of their numbers (an interpolated value can differ from
/// .NET's in the last bit).
fn same_text(a: &str, b: &str) -> bool {
    let split = |s: &str| -> (String, Vec<f64>) {
        let mut text = String::new();
        let mut nums = Vec::new();
        let mut cur = String::new();
        for ch in s.chars().chain(std::iter::once(' ')) {
            if ch.is_ascii_digit() || ch == '.' || (ch == '-' && cur.is_empty()) {
                cur.push(ch);
            } else {
                if let Ok(v) = cur.parse::<f64>() {
                    nums.push(v);
                    text.push('#');
                } else {
                    text.push_str(&cur);
                }
                cur.clear();
                text.push(ch);
            }
        }
        (text, nums)
    };
    let ((ta, na), (tb, nb)) = (split(a), split(b));
    ta == tb && na.len() == nb.len() && na.iter().zip(&nb).all(|(x, y)| (x - y).abs() <= 1e-12 * x.abs().max(1.0))
}
