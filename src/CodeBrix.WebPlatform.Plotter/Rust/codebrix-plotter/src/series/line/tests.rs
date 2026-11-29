//! Unit tests of the line family against what the .NET library was observed doing
//! (the observation program): defaults, actual values, the function sampling, the data
//! ranges, the trackers and hit tests.

use super::super::bar::tests_observed::same_line;
use super::tests_observed::{auto, dp, fixed};
use super::tests_observed_data::{OBSERVED_FUNCTION_POINTS, OBSERVED_TRACKER};
use super::*;
use crate::axes::{AxisPosition, LinearAxis, LogarithmicAxis};
use crate::model::HitTestArguments;
use crate::rendering::RecordingRenderContext;
use crate::series::{LineSeries, Series};
use crate::{DataPoint, DataRange, LineStyle, PlotModel, PlotterColor, PlotterColors, PlotterRect, ScreenPoint};

const ZIG: [f64; 10] = [0.0, 1.0, 1.0, -1.0, 2.0, 1.5, 3.0, -0.5, 4.0, 0.5];
const CYCLE_0: PlotterColor = PlotterColor::from_argb(0xFF, 0x4E, 0x9A, 0x06);
const CYCLE_1: PlotterColor = PlotterColor::from_argb(0xFF, 0xC8, 0x8D, 0x00);

#[test]
fn the_defaults_are_the_dotnet_libraries() {
    let t = TwoColorLineSeries::default();
    assert_eq!((t.limit, t.color2, t.line_style2, t.dashes2.is_none()), (0.0, PlotterColors::BLUE, LineStyle::Solid, true));
    assert_eq!((t.actual_color2(), t.actual_line_style2(), t.line.stroke_thickness, t.line.line_style), (PlotterColors::BLUE, LineStyle::Solid, 2.0, LineStyle::Automatic));
    let a = TwoColorAreaSeries::default();
    assert_eq!((a.limit, a.area.color2, a.fill2, a.marker_fill2, a.marker_stroke2, a.line_style2, a.area.reverse2, a.area.constant_y2), (0.0, PlotterColors::BLUE, PlotterColors::AUTOMATIC, PlotterColors::AUTOMATIC, PlotterColors::AUTOMATIC, LineStyle::Solid, true, 0.0));
    assert_eq!(a.actual_fill2(), PlotterColor::from_argb(0x64, 0, 0, 0xFF));
    let h = ThreeColorLineSeries::default();
    assert_eq!((h.limit_lo, h.limit_hi, h.color_lo, h.color_hi, h.line_style_lo, h.line_style_hi), (-5.0, 5.0, PlotterColors::BLUE, PlotterColors::RED, LineStyle::Solid, LineStyle::Solid));
    let e = ExtrapolationLineSeries::default();
    assert_eq!((e.line.line_style, e.extrapolation_color, e.extrapolation_line_style, e.ignore_extraplotation_for_scaling, e.intervals.len()), (LineStyle::Dot, PlotterColors::BLACK, LineStyle::Solid, false, 0));
    let s = StairStepSeries::default();
    assert!(s.vertical_stroke_thickness.is_nan());
    assert_eq!(s.vertical_line_style, LineStyle::Automatic);
    assert_eq!(StemSeries::default().base, 0.0);
    let b = LinearBarSeries::default();
    assert_eq!((b.bar_width, b.base_value, b.fill_color, b.stroke_color, b.negative_fill_color, b.negative_stroke_color, b.stroke_thickness, b.can_tracker_interpolate_points), (5.0, 0.0, PlotterColors::AUTOMATIC, PlotterColors::BLACK, PlotterColors::UNDEFINED, PlotterColors::UNDEFINED, 0.0, false));
    assert!(b.base_line.is_nan() && b.actual_base_line().is_nan());
    let f = FunctionSeries::default();
    assert!(f.points.is_empty() && f.definition.is_none() && f.title.is_empty());
}

#[test]
fn the_actual_values_after_update_are_the_dotnet_libraries() {
    let mut m = auto();
    m.series.push(TwoColorLineSeries::from_points(dp(&[0.0, 1.0, 1.0, -1.0])));
    m.series.push(TwoColorLineSeries { color2: PlotterColors::AUTOMATIC, ..TwoColorLineSeries::from_points(dp(&[0.0, 2.0, 1.0, -2.0])) });
    m.update(true);
    let a = m.series.get_as::<TwoColorLineSeries>(0).unwrap();
    assert_eq!((a.actual_color(), a.actual_color2()), (CYCLE_0, PlotterColors::BLUE));
    let b = m.series.get_as::<TwoColorLineSeries>(1).unwrap();
    assert_eq!(b.actual_color(), CYCLE_1);

    let mut m = auto();
    m.series.push(TwoColorAreaSeries::from_points(dp(&[0.0, 1.0, 1.0, -1.0])));
    m.series.push(ExtrapolationLineSeries::from_points(dp(&[0.0, 1.0, 1.0, -1.0])));
    m.series.push(LinearBarSeries::from_points(dp(&[0.0, 2.0, 1.0, -2.0])));
    m.series.push(FunctionSeries::new(f64::sin, 0.0, 1.0, 0.5, "f"));
    m.update(true);
    let a = m.series.get_as::<TwoColorAreaSeries>(0).unwrap();
    assert_eq!((a.actual_color(), a.actual_color2(), a.actual_fill(), a.actual_fill2()), (CYCLE_0, PlotterColors::BLUE, PlotterColor::from_a_color(0x64, CYCLE_0), PlotterColor::from_a_color(0x64, PlotterColors::BLUE)));
    let e = m.series.get_as::<ExtrapolationLineSeries>(1).unwrap();
    assert_eq!((e.actual_color(), e.actual_extrapolation_color(), e.actual_extrapolation_line_style()), (CYCLE_1, PlotterColors::BLACK, LineStyle::Solid));
    let b = m.series.get_as::<LinearBarSeries>(2).unwrap();
    assert_eq!(b.actual_base_line(), 0.0);
    assert_ne!(b.actual_color(), PlotterColors::AUTOMATIC);
    // Automatic extrapolation colour and style (observed: Black with a black line, Dash).
    let mut m = auto();
    m.series.push(ExtrapolationLineSeries { extrapolation_color: PlotterColors::AUTOMATIC, extrapolation_line_style: LineStyle::Automatic, ..ExtrapolationLineSeries::from_points(dp(&[0.0, 1.0, 1.0, 2.0])) });
    m.series.get_as_mut::<ExtrapolationLineSeries>(0).unwrap().color = PlotterColors::BLACK;
    m.update(true);
    let e = m.series.get_as::<ExtrapolationLineSeries>(0).unwrap();
    assert_eq!((e.actual_extrapolation_color(), e.actual_extrapolation_line_style()), (PlotterColors::BLACK, LineStyle::Dash));
}

#[test]
fn a_function_is_sampled_as_the_dotnet_library_samples_it() {
    let make = |case: &str| -> Option<FunctionSeries> {
        let id = |x: f64| x;
        Some(match case {
            "sin -10 10 dx 0.05" => FunctionSeries::new(f64::sin, -10.0, 10.0, 0.05, ""),
            "x 0 1 dx 0.3" => FunctionSeries::new(id, 0.0, 1.0, 0.3, ""),
            "x 0 1 dx 0.25" => FunctionSeries::new(id, 0.0, 1.0, 0.25, ""),
            "x 0 1 dx 0.1" => FunctionSeries::new(id, 0.0, 1.0, 0.1, ""),
            "x 0 0.7 dx 0.1" => FunctionSeries::new(id, 0.0, 0.7, 0.1, ""),
            "x 1 0 dx -0.25" => FunctionSeries::new(id, 1.0, 0.0, -0.25, ""),
            "x 1 0 dx 0.25" => FunctionSeries::new(id, 1.0, 0.0, 0.25, ""),
            "x 0 1 dx 2" => FunctionSeries::new(id, 0.0, 1.0, 2.0, ""),
            "x 0 0 dx 0.5" => FunctionSeries::new(id, 0.0, 0.0, 0.5, ""),
            "x 0 1 n 5" => FunctionSeries::with_count(id, 0.0, 1.0, 5, ""),
            "x 0 1 n 2" => FunctionSeries::with_count(id, 0.0, 1.0, 2, ""),
            "x 1 0 n 5" => FunctionSeries::with_count(id, 1.0, 0.0, 5, ""),
            "x 0 0.7 n 8" => FunctionSeries::with_count(id, 0.0, 0.7, 8, ""),
            "x 0 1 n 11" => FunctionSeries::with_count(id, 0.0, 1.0, 11, ""),
            "x 0 1 n 4" => FunctionSeries::with_count(id, 0.0, 1.0, 4, ""),
            "x 0 1e-17 n 3" => FunctionSeries::with_count(id, 0.0, 1e-17, 3, ""),
            "param 0 0.7 n 8" => FunctionSeries::parametric_with_count(id, |t| -t, 0.0, 0.7, 8, ""),
            "param 0 0.7 dt 0.1" => FunctionSeries::parametric(id, |t| -t, 0.0, 0.7, 0.1, ""),
            "sqrt -1 1 n 5" => FunctionSeries::with_count(f64::sqrt, -1.0, 1.0, 5, ""),
            "1/x -1 1 n 5" => FunctionSeries::with_count(|x| 1.0 / x, -1.0, 1.0, 5, ""),
            "param circle 0 2pi n 9" => FunctionSeries::parametric_with_count(|t| 3.0 * t.cos(), |t| 3.0 * t.sin(), 0.0, 2.0 * std::f64::consts::PI, 9, ""),
            "param 0 1 dt 0.3" => FunctionSeries::parametric(id, |t| t * t, 0.0, 1.0, 0.3, ""),
            "param 0 1 dt 0.25" => FunctionSeries::parametric(id, |t| t * t, 0.0, 1.0, 0.25, ""),
            "param 1 0 dt -0.25" => FunctionSeries::parametric(id, |t| t * t, 1.0, 0.0, -0.25, ""),
            "param 0 1 n 2" => FunctionSeries::parametric_with_count(id, |t| t * t, 0.0, 1.0, 2, ""),
            _ => return None,
        })
    };
    for (case, n, observed) in OBSERVED_FUNCTION_POINTS {
        let s = make(case).unwrap_or_else(|| panic!("no builder for {case}"));
        assert_eq!(s.points.len(), *n, "{case}");
        let got: Vec<DataPoint> = if *n <= 40 { s.points.clone() } else { s.points[..3].iter().chain(&s.points[n - 3..]).copied().collect() };
        for (g, &(x, y)) in got.iter().zip(observed.iter()) {
            // Exactly the same doubles: the accumulated steps round as in .NET.
            assert!((g.x == x || g.x.is_nan() && x.is_nan()) && (g.y == y || g.y.is_nan() && y.is_nan() || (g.y - y).abs() < 1e-15), "{case}: {g:?} vs ({x}, {y})");
        }
    }
    assert_eq!(FunctionSeries::new(f64::sin, 0.0, 1.0, 0.5, "titled").title, "titled");
    // What hangs .NET ends here: a count of 1 samples the start, 0 nothing, a zero step the start.
    assert_eq!(FunctionSeries::with_count(|x| x, 2.0, 5.0, 1, "").points, vec![DataPoint::new(2.0, 2.0)]);
    assert!(FunctionSeries::with_count(|x| x, 2.0, 5.0, 0, "").points.is_empty());
    assert_eq!(FunctionSeries::new(|x| x, 2.0, 5.0, 0.0, "").points.len(), 1);
    assert_eq!(FunctionSeries::new(|x| x, 2.0, 5.0, -1.0, "").points.len(), 1);
    assert!(FunctionSeries::new(|x| x, 2.0, 5.0, f64::NAN, "").points.is_empty());
    // Resampling after a change of the definition.
    let mut s = FunctionSeries::new(|x| x, 0.0, 1.0, 0.5, "");
    if let Some(FunctionDefinition::Explicit { dx, .. }) = &mut s.definition {
        *dx = 0.25;
    }
    s.resample();
    assert_eq!(s.points.len(), 5);
}

/// (intervals, ignore them for scaling, the expected x and y data ranges).
type RangeCase = (&'static [(f64, f64)], bool, (f64, f64, f64, f64));

fn range(m: &PlotModel, i: usize) -> (f64, f64) {
    let c = m.axes[i].common();
    (c.data_minimum(), c.data_maximum())
}

#[test]
fn the_data_ranges_are_the_dotnet_libraries() {
    // Extrapolation: the points inside the intervals left out of the ranges (observed).
    let curve: Vec<DataPoint> = (0..=10).map(|i| DataPoint::new(i as f64, [3.0, 2.1, 1.4, 0.9, 0.6, 0.5, 0.6, 0.9, 1.4, 2.1, 3.0][i])).collect();
    let cases: [RangeCase; 4] =
        [(&[(0.0, 2.0), (8.0, 10.0)], true, (3.0, 7.0, 0.5, 0.9)), (&[(4.0, 6.0)], true, (0.0, 10.0, 0.9, 3.0)), (&[(-1.0, 0.5), (4.5, 5.5)], true, (1.0, 10.0, 0.6, 3.0)), (&[(4.0, 6.0)], false, (0.0, 10.0, 0.5, 3.0))];
    for (intervals, ignore, (x0, x1, y0, y1)) in cases {
        let mut m = auto();
        let mut s = ExtrapolationLineSeries::from_points(curve.clone());
        s.intervals = intervals.iter().map(|&(a, b)| DataRange::new(a, b)).collect();
        s.ignore_extraplotation_for_scaling = ignore;
        m.series.push(s);
        m.update(true);
        assert_eq!((range(&m, 0), range(&m, 1)), ((x0, x1), (y0, y1)), "{intervals:?} {ignore}");
        let s = m.series.get_as::<ExtrapolationLineSeries>(0).unwrap();
        assert_eq!((s.min_x(), s.max_x(), s.min_y(), s.max_y()), (x0, x1, y0, y1));
    }
    // Linear bars: the actual base line joins the y range, the base value does not.
    let pos = dp(&[0.0, 1.0, 1.0, 2.5, 2.0, 1.5, 3.0, 3.0]);
    for (base_line, base_value, expected, actual) in [(f64::NAN, 0.0, (0.0, 3.0), 0.0), (f64::NAN, 5.0, (0.0, 3.0), 0.0), (-2.0, 0.0, (-2.0, 3.0), -2.0), (4.0, 0.5, (1.0, 4.0), 4.0)] {
        let mut m = auto();
        m.series.push(LinearBarSeries { base_line, base_value, ..LinearBarSeries::from_points(pos.clone()) });
        m.update(true);
        assert_eq!(range(&m, 1), expected);
        assert_eq!(m.series.get_as::<LinearBarSeries>(0).unwrap().actual_base_line(), actual);
    }
    for (points, base_line, base_value, actual) in [(dp(&[0.0, 5.0, 1.0, 50.0, 2.0, 500.0]), f64::NAN, 0.0, 0.5), (dp(&[0.0, 0.02, 1.0, 3.0, 2.0, 0.5]), f64::NAN, 0.0, 0.002), (dp(&[0.0, 5.0, 1.0, 50.0, 2.0, 500.0]), 3.0, 0.0, 3.0), (dp(&[0.0, 5.0, 1.0, 50.0, 2.0, 500.0]), f64::NAN, 10.0, 10.0)] {
        let mut m = PlotModel::new();
        m.axes.push(LinearAxis::new(AxisPosition::Bottom));
        m.axes.push(LogarithmicAxis::new(AxisPosition::Left));
        m.series.push(LinearBarSeries { base_line, base_value, ..LinearBarSeries::from_points(points) });
        m.update(true);
        assert!((m.series.get_as::<LinearBarSeries>(0).unwrap().actual_base_line() - actual).abs() < 1e-15);
    }
    // Two-colour area: the area's range (points and constant_y2, or points and points2); not the limit.
    for (p2, constant, limit, expected) in [(vec![], 0.0, 0.0, (0.0, 2.0)), (vec![], 0.0, 1.2, (0.0, 2.0)), (vec![], 0.5, 0.0, (0.5, 2.0)), (dp(&[0.0, 3.0, 2.0, 4.0]), 0.0, 0.0, (1.0, 4.0))] {
        let mut m = auto();
        let mut s = TwoColorAreaSeries::from_points(dp(&[0.0, 1.0, 1.0, 2.0, 2.0, 1.5]));
        s.points2 = p2;
        s.constant_y2 = constant;
        s.limit = limit;
        m.series.push(s);
        m.update(true);
        assert_eq!(range(&m, 1), expected);
    }
    // Neither the limits of the banded lines nor a stem's base widen the y axis.
    for s in [Box::new(TwoColorLineSeries { limit: 5.0, ..TwoColorLineSeries::from_points(dp(&[0.0, 1.0, 1.0, 2.0])) }) as Box<dyn Series>, Box::new(StemSeries { base: 5.0, ..StemSeries::from_points(dp(&[0.0, 1.0, 1.0, 2.0])) })] {
        let mut m = auto();
        m.series.push(s);
        m.update(true);
        assert_eq!(range(&m, 1), (1.0, 2.0));
    }
}

/// The model and series of an observed tracker case (drawn at 400 x 300 first, as observed).
fn tracker_model(name: &str) -> PlotModel {
    let z = dp(&ZIG);
    let mut m = fixed(0.0, 4.0, -2.0, 2.0);
    let titled = |t: &str| t.to_string();
    let s: Box<dyn Series> = match name {
        "twocolor" => {
            m.axes[0].common_mut().title = "T".into();
            let mut s = TwoColorLineSeries::from_points(z);
            s.title = titled("tc");
            Box::new(s)
        }
        "twocolorarea" | "twocolorarea points2" => {
            let mut s = TwoColorAreaSeries::from_points(z);
            if name.ends_with("points2") {
                s.title = titled("tca2");
                s.points2 = dp(&[0.0, -1.5, 4.0, -1.8]);
            } else {
                s.title = titled("tca");
            }
            Box::new(s)
        }
        "threecolor" => {
            let mut s = ThreeColorLineSeries::from_points(z);
            s.title = titled("3c");
            Box::new(s)
        }
        "extrap" => {
            let mut s = ExtrapolationLineSeries::from_points(z);
            s.title = titled("ex");
            s.intervals.push(DataRange::new(0.0, 1.0));
            Box::new(s)
        }
        "stair" | "stair probes" | "stairprobe" | "stair probes no interp" | "stair probes format" => {
            m.axes[1].common_mut().title = "V".into();
            let mut s = StairStepSeries::from_points(z);
            s.title = titled("st");
            if name.ends_with("no interp") || name.ends_with("format") {
                s.can_tracker_interpolate_points = false;
            }
            if name.ends_with("format") {
                s.tracker_format_string = "{0}|{1}|{2}|{3}|{4}|{X}|{Y}".into();
            }
            Box::new(s)
        }
        "stair nan no interp" => {
            let mut s = StairStepSeries::from_points(dp(&[0.0, 1.0, 1.0, -1.0, 2.0, f64::NAN, 3.0, -0.5, 4.0, 0.5]));
            s.title = titled("st2");
            s.can_tracker_interpolate_points = false;
            Box::new(s)
        }
        "stem" | "stem no interp" => {
            let mut s = StemSeries::from_points(z);
            s.title = titled("sm");
            s.base = -0.5;
            s.can_tracker_interpolate_points = !name.ends_with("no interp");
            Box::new(s)
        }
        "linearbar" | "linearbar probes" => {
            let mut s = LinearBarSeries::from_points(z);
            s.title = titled("lb");
            Box::new(s)
        }
        "linearbar base 1 wide" => {
            let mut s = LinearBarSeries { base_value: 1.0, bar_width: 30.0, ..LinearBarSeries::from_points(z) };
            s.title = titled("lbb");
            s.tracker_format_string = "{0} {2} {4} {X} {Y}".into();
            Box::new(s)
        }
        "function" => {
            m = fixed(-3.0, 3.0, -1.5, 1.5);
            Box::new(FunctionSeries::new(f64::sin, -3.0, 3.0, 0.5, "fs"))
        }
        other => panic!("no tracker model {other}"),
    };
    m.series.push(s);
    m.update(true);
    m.render(&mut RecordingRenderContext::new(), PlotterRect::new(0.0, 0.0, 400.0, 300.0));
    m
}

fn point_text(p: DataPoint) -> String {
    format!("({},{})", p.x, p.y)
}

#[test]
fn the_trackers_and_hit_tests_are_the_dotnet_libraries() {
    let mut failures = Vec::new();
    for (case, px, py, interpolate, observed) in OBSERVED_TRACKER {
        let (name, hit) = match case.strip_suffix(" hit") {
            Some(n) => (n, true),
            None => (*case, false),
        };
        let m = tracker_model(name);
        let ctx = m.context();
        let point = ScreenPoint::new(*px, *py);
        let s = &m.series[0];
        let points: Vec<DataPoint> = if let Some(l) = s.downcast_ref::<LinearBarSeries>() { l.points.clone() } else { line_points(s) };
        let got = if hit {
            match s.hit_test(&ctx, &HitTestArguments::new(point, 10.0)) {
                None => "null".to_string(),
                Some(h) => format!("nearest=({},{}) index={} item={}", h.nearest_hit_point.x, h.nearest_hit_point.y, h.index, h.item.map(|i| format!("{} {}", points[i].x, points[i].y)).unwrap_or_default()),
            }
        } else {
            match s.get_nearest_point(&ctx, point, *interpolate) {
                None => "null".to_string(),
                Some(r) => format!(
                    "dp={} pos=({},{}) index={} item=DataPoint{} text='{}'",
                    point_text(r.data_point),
                    r.position.x,
                    r.position.y,
                    r.index,
                    r.item.map(|i| point_text(points[i])).unwrap_or_default(),
                    r.text.replace('\n', "\\n")
                ),
            }
        };
        if !same_line(observed, &got) {
            failures.push(format!("{case} ({px},{py}) {interpolate}:\n  .NET: {observed}\n  ours: {got}"));
        }
    }
    assert!(failures.is_empty(), "{} of {} differ:\n{}", failures.len(), OBSERVED_TRACKER.len(), failures.join("\n"));
}

/// The points of a line-family series.
fn line_points(s: &dyn Series) -> Vec<DataPoint> {
    if let Some(l) = s.downcast_ref::<TwoColorLineSeries>() {
        return l.points.clone();
    }
    if let Some(l) = s.downcast_ref::<TwoColorAreaSeries>() {
        return l.points.clone();
    }
    if let Some(l) = s.downcast_ref::<ThreeColorLineSeries>() {
        return l.points.clone();
    }
    if let Some(l) = s.downcast_ref::<ExtrapolationLineSeries>() {
        return l.points.clone();
    }
    if let Some(l) = s.downcast_ref::<StairStepSeries>() {
        return l.points.clone();
    }
    if let Some(l) = s.downcast_ref::<StemSeries>() {
        return l.points.clone();
    }
    if let Some(l) = s.downcast_ref::<FunctionSeries>() {
        return l.points.clone();
    }
    s.downcast_ref::<LineSeries>().map(|l| l.points.clone()).unwrap_or_default()
}
