//! Line series against the .NET library's draw records (observed,
//! `out_markers.txt`, `out_broken.txt`, `out_labels.txt`, `out_legendpos.txt`,
//! `out_cull.txt`, `out_decimator.txt`, `out_legendsym.txt`), and the window search.

use std::rc::Rc;

use super::tests_format::{compare, line_of, record};
use super::tests_observed_points::{OBSERVED_DECIMATE, OBSERVED_LEGEND_SYMBOLS, OBSERVED_SERIES_DRAWS};
use super::*;
use crate::axes::{AxisPosition, LinearAxis};
use crate::rendering::RecordingRenderContext;
use crate::{DataPoint, LineStyle, MarkerType, PlotModel, PlotterColor, PlotterColors, PlotterRect, ScreenPoint};

/// A model with fixed axes and the observation program's default font.
pub(super) fn fixed(x0: f64, x1: f64, y0: f64, y1: f64) -> PlotModel {
    let mut m = PlotModel { default_font: "Segoe UI".into(), ..Default::default() };
    m.axes.push(LinearAxis { axis: crate::axes::AxisCommon { position: AxisPosition::Bottom, minimum: x0, maximum: x1, ..Default::default() }, ..Default::default() });
    m.axes.push(LinearAxis { axis: crate::axes::AxisCommon { position: AxisPosition::Left, minimum: y0, maximum: y1, ..Default::default() }, ..Default::default() });
    m
}

/// A model with automatic axes and the observation program's default font.
pub(super) fn auto_axes() -> PlotModel {
    let mut m = PlotModel { default_font: "Segoe UI".into(), ..Default::default() };
    m.axes.push(LinearAxis::new(AxisPosition::Bottom));
    m.axes.push(LinearAxis::new(AxisPosition::Left));
    m
}

pub(super) fn line(xy: &[f64]) -> LineSeries {
    LineSeries::from_points(xy.chunks(2).map(|c| DataPoint::new(c[0], c[1])))
}

/// The series' calls: everything after the series' clip is pushed, before the plot area border,
/// without the clip calls (the .NET library pushes ONE clip for consecutive series with the same
/// clip rectangle - observed - while this crate pushes one per series).
pub(super) fn series_calls(calls: &[String]) -> Vec<String> {
    let mut out = Vec::new();
    let mut pushes = 0;
    for c in calls {
        if c.starts_with("PushClip") {
            pushes += 1;
            continue;
        }
        if pushes < 2 {
            continue;
        }
        if c.starts_with("Rectangle") && c.ends_with("stroke=#FF000000 t=1 PreferSharpness") {
            break;
        }
        if c != "PopClip" {
            out.push(c.clone());
        }
    }
    out
}

pub(super) fn observed_series(case: &str) -> Vec<String> {
    let (_, calls) = OBSERVED_SERIES_DRAWS.iter().find(|(k, _)| *k == case).unwrap_or_else(|| panic!("no observed case {case}"));
    calls.iter().filter(|c| !c.starts_with("PushClip") && **c != "PopClip").map(|c| c.to_string()).collect()
}

const TYPES: [MarkerType; 8] = [MarkerType::Circle, MarkerType::Square, MarkerType::Diamond, MarkerType::Triangle, MarkerType::Cross, MarkerType::Plus, MarkerType::Star, MarkerType::Custom];

pub(super) fn outline() -> Vec<ScreenPoint> {
    vec![ScreenPoint::new(-1.0, 1.0), ScreenPoint::new(1.0, 1.0), ScreenPoint::new(1.0, -0.2), ScreenPoint::new(0.0, -1.0), ScreenPoint::new(-1.0, -0.2)]
}

/// The model of an observed line case, with what the Rust library deliberately draws
/// differently: (from, to) replacements in the observed calls.
fn line_case(case: &str) -> Option<(PlotModel, Vec<(String, String)>)> {
    let mut fixes = Vec::new();
    let m = if let Some(rest) = case.strip_prefix("MARKER ") {
        let mut m = fixed(0.0, 2.0, 0.0, 1.0);
        let t = TYPES.iter().find(|t| rest == format!("{t:?} default") || rest == format!("{t:?} stroked"));
        if let Some(&t) = t {
            let mut s = line(&[0.0, 0.2, 1.0, 0.8, 2.0, 0.5]);
            s.marker_type = t;
            s.marker_size = 6.0;
            s.color = PlotterColors::STEEL_BLUE;
            if t == MarkerType::Custom {
                s.marker_outline = outline();
            }
            if rest.ends_with("stroked") {
                s.marker_stroke = PlotterColors::BLACK;
                s.marker_stroke_thickness = 1.5;
            } else if crate::rendering::is_stroke_only(t) {
                // A deliberate difference: the automatic stroke of Cross / Plus / Star is the line colour.
                fixes.push(("stroke=#00000001 t=1 PreferGeometricAccuracy".to_string(), "stroke=#FF4682B4 t=1 PreferGeometricAccuracy".to_string()));
            }
            m.series.push(s);
        } else {
            let _ = match rest {
                "Circle resolution 8" => m.series.push(LineSeries { marker_type: MarkerType::Circle, marker_size: 5.0, marker_resolution: 8, ..line(&[0.0, 0.2, 1.0, 0.8, 2.0, 0.5]) }),
                "Diamond no line" => m.series.push(LineSeries { marker_type: MarkerType::Diamond, marker_size: 7.0, marker_fill: PlotterColors::SEA_GREEN, line_style: LineStyle::None, ..line(&[0.0, 0.2, 1.0, 0.8, 2.0, 0.5]) }),
                "Square white red stroke, NaN point, one outside" => m.series.push(LineSeries {
                    marker_type: MarkerType::Square,
                    marker_size: 4.0,
                    marker_fill: PlotterColors::WHITE,
                    marker_stroke: PlotterColors::RED,
                    marker_stroke_thickness: 2.0,
                    ..line(&[0.0, 0.2, 1.0, 0.8, 1.5, f64::NAN, 2.0, 0.5, 3.0, 0.1])
                }),
                "Custom without outline" => m.series.push(LineSeries { marker_type: MarkerType::Custom, marker_size: 6.0, ..line(&[0.0, 0.2, 1.0, 0.8, 2.0, 0.5]) }),
                _ => return None,
            };
        }
        m
    } else if let Some(rest) = case.strip_prefix("BROKEN ") {
        let mut m = fixed(0.0, 6.0, 0.0, 2.0);
        let n = f64::NAN;
        let s = match rest {
            "gray dot 1" => LineSeries { broken_line_color: PlotterColors::GRAY, broken_line_style: LineStyle::Dot, broken_line_thickness: 1.0, ..line(&[0.0, 1.0, 1.0, 1.5, 2.0, n, 3.0, 0.5, 4.0, n, 5.0, n, 6.0, 1.0]) },
            "colour only (thickness 0)" => LineSeries { broken_line_color: PlotterColors::GRAY, ..line(&[0.0, 1.0, 1.0, 1.5, 2.0, n, 3.0, 0.5, 6.0, 1.0]) },
            "thickness only (colour undefined)" => LineSeries { broken_line_thickness: 2.0, broken_line_style: LineStyle::Dash, ..line(&[0.0, 1.0, 1.0, 1.5, 2.0, n, 3.0, 0.5, 6.0, 1.0]) },
            "leading and trailing NaN" => LineSeries { broken_line_color: PlotterColors::RED, broken_line_thickness: 1.0, ..line(&[n, n, 0.0, 1.0, 1.0, 1.5, 2.0, n, 3.0, 0.5, n, n]) },
            _ => return None,
        };
        m.series.push(s);
        m
    } else if let Some(rest) = case.strip_prefix("LABELS ") {
        let mut m = fixed(0.0, 3.0, -1.0, 2.0);
        if rest.starts_with("margin") {
            let mut s = LineSeries { label_format_string: "{1}".into(), label_margin: 10.0, ..line(&[0.0, 0.5, 1.0, 1.25, 2.0, f64::NAN, 3.0, 1.75]) };
            s.font_size = 9.0;
            s.text_color = PlotterColors::RED;
            m.series.push(s);
        } else {
            m.series.push(LineSeries { label_format_string: rest.into(), marker_type: MarkerType::Circle, marker_size: 4.0, ..line(&[0.0, 0.5, 1.0, 1.25, 2.0, -0.5, 3.0, 1.75]) });
        }
        m
    } else if let Some(rest) = case.strip_prefix("LINELEGEND ") {
        let pos = if rest == "End" { LineLegendPosition::End } else { LineLegendPosition::Start };
        let mut m = fixed(0.0, 4.0, 0.0, 4.0);
        let mut a = line(&[0.0, 1.0, 2.0, 3.0, 4.0, 2.0]);
        a.title = "first".into();
        a.line_legend_position = pos;
        let mut b = line(&[0.0, 0.5, 2.0, 1.0, 4.0, 3.9]);
        b.title = "second".into();
        b.line_legend_position = pos;
        b.font_size = 10.0;
        let n = f64::NAN;
        let mut c = line(&[n, n, 1.0, 2.0, 3.0, 2.5, n, n]);
        c.title = "third".into();
        c.line_legend_position = pos;
        m.series.push(a);
        m.series.push(b);
        m.series.push(c);
        // The title goes to the first / last VALID point (.NET: the undefined end point, NaN).
        let at = if pos == LineLegendPosition::End { "(226.85,71.975)" } else { "(87.75,90.9)" };
        fixes.push(("Text 'third' at (NaN,NaN)".into(), format!("Text 'third' at {at}")));
        m
    } else {
        let rest = case.strip_prefix("CULL ")?;
        let s_range = |xs: &[f64]| LineSeries::from_points(xs.iter().map(|&x| DataPoint::new(x, x)));
        let (mut m, s) = match rest {
            "monotonic 0..10 window 2..5" => (fixed(2.0, 5.0, 0.0, 10.0), LineSeries { marker_type: MarkerType::Circle, ..s_range(&(0..=10).map(f64::from).collect::<Vec<_>>()) }),
            "monotonic 0..10 window 2.5..5.5" => (fixed(2.5, 5.5, 0.0, 10.0), LineSeries { marker_type: MarkerType::Circle, ..s_range(&(0..=10).map(f64::from).collect::<Vec<_>>()) }),
            "non-monotonic window 2..5" => (fixed(2.0, 5.0, 0.0, 10.0), s_range(&[0.0, 3.0, 1.0, 4.0, 6.0, 2.0, 7.0])),
            "decreasing window 2..5" => (fixed(2.0, 5.0, 0.0, 10.0), s_range(&(0..=10).rev().map(f64::from).collect::<Vec<_>>())),
            "monotonic with NaN at 1 and 4 window 2..5" => {
                let pts = (0..=10).map(|i| if i == 1 || i == 4 { DataPoint::UNDEFINED } else { DataPoint::new(i as f64, i as f64) });
                (fixed(2.0, 5.0, 0.0, 10.0), LineSeries::from_points(pts))
            }
            "window right of all data" => (fixed(20.0, 30.0, 0.0, 10.0), s_range(&(0..=10).map(f64::from).collect::<Vec<_>>())),
            _ => return None,
        };
        m.series.push(s);
        m
    };
    Some((m, fixes))
}

#[test]
fn the_line_series_draws_what_the_dotnet_library_draws() {
    let mut failures = Vec::new();
    let mut compared = 0;
    let mut cases = 0;
    for (case, _) in OBSERVED_SERIES_DRAWS {
        let Some((mut m, fixes)) = line_case(case) else { continue };
        cases += 1;
        let got = series_calls(&record(&mut m, 300.0, 200.0));
        let mut want = observed_series(case);
        for (from, to) in &fixes {
            assert!(want.iter().any(|w| w.contains(from.as_str())), "{case}: the deliberate difference '{from}' is no longer in the observed record");
            for w in want.iter_mut() {
                *w = w.replace(from.as_str(), to.as_str());
            }
        }
        let want: Vec<&str> = want.iter().map(String::as_str).collect();
        compared += compare(case, &got, &want, &mut failures);
    }
    assert!(failures.is_empty(), "{} differences:\n{}", failures.len(), failures.join("\n"));
    assert_eq!(cases, 36, "every observed line case built");
    assert!(compared > 80);
}

#[test]
fn a_custom_marker_without_an_outline_is_reported() {
    let (mut m, _) = line_case("MARKER Custom without outline").unwrap();
    record(&mut m, 300.0, 200.0);
    assert!(m.get_last_plot_error().unwrap().message().contains("marker_outline"));
}

/// The points of an observed or recorded `Line n=.. (x,y) ... stroke=..` call.
fn line_points(call: &str) -> Vec<String> {
    let body = call.split(" stroke=").next().unwrap();
    body.split(' ').skip(2).map(str::to_string).collect()
}

#[test]
fn the_decimator_keeps_what_dotnet_keeps_and_the_last_point() {
    for (case, want) in OBSERVED_DECIMATE {
        let input: Vec<ScreenPoint> = match *case {
            "empty" => vec![],
            "one" => vec![ScreenPoint::new(1.5, 2.0)],
            "two same column" => vec![ScreenPoint::new(1.2, 2.0), ScreenPoint::new(1.7, 5.0)],
            "columns" => [(0.1, 5.0), (0.2, 1.0), (0.3, 9.0), (0.4, 4.0), (1.5, 3.0), (1.7, 2.0), (2.2, 8.0), (4.9, 7.0), (5.0, 6.0), (5.1, 6.5), (5.9, 2.0)].iter().map(|&(x, y)| ScreenPoint::new(x, y)).collect(),
            "negative x" => [(-1.5, 5.0), (-1.2, 1.0), (-0.5, 9.0), (-0.4, 3.0), (0.5, 4.0)].iter().map(|&(x, y)| ScreenPoint::new(x, y)).collect(),
            "backwards" => [(5.0, 5.0), (4.5, 1.0), (3.2, 9.0), (3.1, 4.0), (1.0, 3.0)].iter().map(|&(x, y)| ScreenPoint::new(x, y)).collect(),
            "equal y" => [(0.1, 5.0), (0.2, 5.0), (0.3, 5.0), (1.1, 5.0)].iter().map(|&(x, y)| ScreenPoint::new(x, y)).collect(),
            "min first then max" => [(0.1, 5.0), (0.2, 0.0), (0.3, 3.0), (0.4, 10.0), (0.5, 6.0), (1.1, 5.0)].iter().map(|&(x, y)| ScreenPoint::new(x, y)).collect(),
            "max first then min" => [(0.1, 5.0), (0.2, 10.0), (0.3, 3.0), (0.4, 0.0), (0.5, 6.0), (1.1, 5.0)].iter().map(|&(x, y)| ScreenPoint::new(x, y)).collect(),
            "sine 60 at quarter pixels" => (0..60).map(|i| ScreenPoint::new(i as f64 * 0.25, (i as f64 * 0.7).sin() * 10.0)).collect(),
            other => panic!("no input for {other}"),
        };
        let mut out = Vec::new();
        Decimator::decimate(&input, &mut out);
        let got = out.iter().map(|p| format!("({},{})", super::tests_format::f4(p.x), super::tests_format::f4(p.y))).collect::<Vec<_>>().join(" ");
        if *case == "negative x" {
            // DIFFERENCE FROM .NET: the final column's last point (0.5, 4) is kept.
            assert_eq!(got, format!("{want} (-0,4)"), "{case}");
        } else {
            assert_eq!(&got, want, "{case}");
        }
    }
}

#[test]
fn a_decimated_line_is_the_dotnet_line_plus_at_most_its_last_point() {
    for (case, minseg) in [("DECIMATED line 1001 points", 2.0), ("DECIMATED line 1001 points minseg 0", 0.0)] {
        let mut m = fixed(0.0, 100.0, -2.0, 2.0);
        m.series.push(LineSeries {
            decimator: Some(Rc::new(Decimator::decimate)),
            stroke_thickness: 1.0,
            minimum_segment_length: minseg,
            ..LineSeries::from_points((0..=1000).map(|i| DataPoint::new(i as f64 * 0.1, (i as f64 * 0.37).sin() + 0.5 * (i as f64 * 0.05).sin())))
        });
        let got = series_calls(&record(&mut m, 300.0, 200.0));
        let want = observed_series(case);
        assert_eq!(got.len(), 1);
        let (g, w) = (line_points(&got[0]), line_points(&want[0]));
        assert!(g.len() == w.len() || g.len() == w.len() + 1, "{case}: {} against {}", g.len(), w.len());
        assert_eq!(g[..w.len()], w[..], "{case}");
        assert_eq!(got[0].split(" stroke=").nth(1), want[0].split(" stroke=").nth(1));
    }
}

#[test]
fn the_legend_symbols_are_the_dotnet_librarys() {
    let mut failures = Vec::new();
    for (case, want) in OBSERVED_LEGEND_SYMBOLS {
        let mut m = fixed(0.0, 2.0, 0.0, 1.0);
        let mut want: Vec<String> = want.iter().map(|s| s.to_string()).collect();
        match *case {
            "line" => {
                m.series.push(line(&[0.0, 0.0, 1.0, 1.0]));
            }
            "line circle dashes" => {
                m.series.push(LineSeries { marker_type: MarkerType::Circle, marker_size: 4.0, dashes: Some(vec![3.0, 1.0]), ..line(&[0.0, 0.0, 1.0, 1.0]) });
            }
            "line cross none" => {
                m.series.push(LineSeries { marker_type: MarkerType::Cross, marker_stroke: PlotterColors::BLACK, line_style: LineStyle::None, ..line(&[0.0, 0.0, 1.0, 1.0]) });
                // DIFFERENCE FROM .NET: a line whose style is None shows no line in its legend.
                want.remove(0);
            }
            "line custom" => {
                m.series.push(LineSeries { marker_type: MarkerType::Custom, marker_outline: outline(), marker_size: 5.0, ..line(&[0.0, 0.0, 1.0, 1.0]) });
            }
            "area" => {
                m.series.push(AreaSeries::from_points([DataPoint::new(0.0, 0.5), DataPoint::new(1.0, 1.0)]));
            }
            "area colours square" => {
                m.series.push(AreaSeries {
                color: PlotterColors::STEEL_BLUE,
                color2: PlotterColors::DARK_ORANGE,
                fill: PlotterColor::from_argb(80, 70, 130, 180),
                marker_type: MarkerType::Square,
                points2: vec![DataPoint::new(0.0, 0.0)],
                ..AreaSeries::from_points([DataPoint::new(0.0, 0.5), DataPoint::new(1.0, 1.0)])
                });
            }
            "scatter" => {
                m.series.push(ScatterSeries::from_points([ScatterPoint::new(0.5, 0.5)]));
            }
            "scatter star" => {
                m.series.push(ScatterSeries { marker_type: MarkerType::Star, marker_size: 8.0, marker_stroke: PlotterColors::BLACK, ..ScatterSeries::from_points([ScatterPoint::new(0.5, 0.5)]) });
            }
            "scatter circle 12" => {
                m.series.push(ScatterSeries { marker_type: MarkerType::Circle, marker_size: 12.0, ..ScatterSeries::from_points([ScatterPoint::new(0.5, 0.5)]) });
            }
            other => panic!("no builder for legend case {other}"),
        }
        record(&mut m, 300.0, 200.0);
        let ctx = m.context();
        let mut rc = RecordingRenderContext::new();
        m.series[0].render_legend(&mut rc, PlotterRect::new(10.0, 20.0, 16.0, 10.0), &ctx);
        let got: Vec<String> = rc.calls.iter().map(line_of).collect();
        let want: Vec<&str> = want.iter().map(String::as_str).collect();
        compare(case, &got, &want, &mut failures);
    }
    assert!(failures.is_empty(), "{} differences:\n{}", failures.len(), failures.join("\n"));
}

#[test]
fn the_window_search_finds_the_last_point_left_of_the_target() {
    let xs = [0.0, 1.0, 2.0, 2.0, 3.0, 5.0, 8.0];
    let f = |x: &f64| *x;
    assert_eq!(find_window_start_index(&xs, f, 2.5, 0), 3);
    assert_eq!(find_window_start_index(&xs, f, 2.0, 6), 3);
    assert_eq!(find_window_start_index(&xs, f, -1.0, 3), 0);
    assert_eq!(find_window_start_index(&xs, f, 100.0, 0), 6);
    assert_eq!(find_window_start_index(&xs, f, 4.9, 2), 4);
    let with_nan = [0.0, f64::NAN, 2.0, f64::NAN, f64::NAN, 5.0, f64::NAN];
    for guess in 0..7 {
        assert_eq!(find_window_start_index(&with_nan, f, 4.0, guess), 2);
        assert_eq!(find_window_start_index(&with_nan, f, 6.0, guess), 5);
        assert_eq!(find_window_start_index(&with_nan, f, 1.0, guess), 0);
    }
    assert_eq!(find_window_start_index::<f64>(&[], f, 1.0, 0), 0);
}

#[test]
fn culling_follows_the_visible_window_while_panning_and_allocates_nothing_after_the_first_frame() {
    let mut m = fixed(0.0, 10.0, -1.0, 1.0);
    m.series.push(LineSeries { minimum_segment_length: 0.0, ..LineSeries::from_points((0..10_000).map(|i| DataPoint::new(i as f64 * 0.01, (i as f64 * 0.01).sin()))) });
    m.update(true);
    let mut rc = RecordingRenderContext::new();
    m.render(&mut rc, PlotterRect::new(0.0, 0.0, 600.0, 400.0));
    let n0 = rc.lines()[0].len();
    // x 0..10 at 0.01 steps, up to the first point beyond 10 (1000 * 0.01 is a hair above 10).
    assert!(n0 == 1001 || n0 == 1002, "{n0}");
    let capacity = m.series.get_as::<LineSeries>(0).unwrap().computed.run.capacity();
    for k in 1..20 {
        let x = m.axes.get_as_mut::<LinearAxis>(0).unwrap();
        x.minimum = k as f64 * 3.0;
        x.maximum = k as f64 * 3.0 + 10.0;
        m.update(false);
        rc.clear();
        m.render(&mut rc, PlotterRect::new(0.0, 0.0, 600.0, 400.0));
        let l = rc.lines()[0];
        assert!(l.len() <= 1003 && l.len() >= 1000, "{}", l.len());
    }
    assert_eq!(m.series.get_as::<LineSeries>(0).unwrap().computed.run.capacity(), capacity, "the run buffer did not grow again");
}

#[test]
fn markers_labels_and_the_line_legend_come_in_the_dotnet_order() {
    let mut m = fixed(0.0, 4.0, 0.0, 4.0);
    m.series.push(LineSeries {
        marker_type: MarkerType::Square,
        label_format_string: "{Y}".into(),
        line_legend_position: LineLegendPosition::End,
        series: SeriesCommon { title: "t".into(), ..Default::default() },
        broken_line_thickness: 1.0,
        broken_line_color: PlotterColors::GRAY,
        ..line(&[0.0, 1.0, 1.0, 2.0, 2.0, f64::NAN, 3.0, 3.0])
    });
    let calls = series_calls(&record(&mut m, 300.0, 200.0));
    let kinds: Vec<&str> = calls.iter().map(|c| c.split(' ').next().unwrap()).collect();
    assert_eq!(kinds, ["Line", "Rectangles", "LineSegments", "Line", "Rectangles", "Text", "Text", "Text", "Text"]);
    assert!(calls[5].starts_with("Text '1'") && calls[8].starts_with("Text 't'"));
}
