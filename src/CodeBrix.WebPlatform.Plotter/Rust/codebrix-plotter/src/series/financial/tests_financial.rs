//! Tests of the financial series: every observed .NET case rebuilt with this
//! crate's API and compared call for call with numbers to 1e-9 (`tests_observed_financial.rs`),
//! the observed axis ranges, trackers and hit tests, the volume statistics, the culling to the
//! visible window, and the deliberate differences.

use super::tests_observed_financial::OBSERVED_FINANCIAL;
use super::tests_observed_financial_trackers::OBSERVED_FINANCIAL_TRACKERS;
use super::*;
use crate::annotations::tests_exact_support::{exact_lines, first_difference, lines_agree};
use crate::axes::{AxisPosition, LinearAxis};
use crate::legends::Legend;
use crate::model::HitTestArguments;
use crate::rendering::{DrawCall, RecordingRenderContext};
use crate::series::Series;
use crate::{ElementRef, LineJoin, LineStyle, PlotModel, PlotterColor, PlotterColors, PlotterRect, ScreenPoint, SelectionMode};

fn hl_items() -> Vec<HighLowItem> {
    vec![
        HighLowItem::new(0.0, 10.0, 5.0, 6.0, 9.0),
        HighLowItem::new(1.0, 11.0, 7.0, 9.0, 8.0),
        HighLowItem::new(2.0, 9.0, 6.0, 8.0, 8.0),
        HighLowItem::new(3.0, 12.0, 8.0, 8.5, 11.5),
        HighLowItem::new(4.0, 13.0, 10.0, 12.0, 10.5),
        HighLowItem::new(5.0, 12.5, 9.0, 10.0, 12.0),
    ]
}

fn v_items() -> Vec<OhlcvItem> {
    vec![
        OhlcvItem::new(0.0, 6.0, 10.0, 5.0, 9.0, 100.0, 40.0),
        OhlcvItem::new(1.0, 9.0, 11.0, 7.0, 8.0, 30.0, 90.0),
        OhlcvItem::new(2.0, 8.0, 9.0, 6.0, 8.0, 50.0, 50.0),
        OhlcvItem::new(3.0, 8.5, 12.0, 8.0, 11.5, 120.0, 10.0),
        OhlcvItem::new(4.0, 12.0, 13.0, 10.0, 10.5, 20.0, 60.0),
        OhlcvItem::new(5.0, 10.0, 12.5, 9.0, 12.0, 70.0, 20.0),
    ]
}

/// The observation program's deterministic walk (closed forms).
fn walk(n: usize) -> Vec<HighLowItem> {
    let mut v = Vec::with_capacity(n);
    let mut close = 100.0;
    for i in 0..n {
        let fi = i as f64;
        let open = close;
        close = open + 3.0 * (fi * 0.7).sin() + (fi * 1.3).cos();
        v.push(HighLowItem::new(fi, open.max(close) + 1.0 + 0.5 * fi.sin(), open.min(close) - 1.0 - 0.5 * fi.cos(), open, close));
    }
    v
}

/// The observation program's `XY`: a bottom and a left linear axis, the x range optionally fixed.
fn xy(x_range: Option<(f64, f64)>) -> PlotModel {
    let mut m = PlotModel { default_font: "Segoe UI".into(), ..Default::default() };
    let mut x = LinearAxis::new(AxisPosition::Bottom);
    if let Some((a, b)) = x_range {
        (x.minimum, x.maximum) = (a, b);
    }
    m.axes.push(x);
    m.axes.push(LinearAxis::new(AxisPosition::Left));
    m
}

/// A model whose series' x axis "x" is the left axis and y axis "y" the bottom axis.
fn transposed_model() -> PlotModel {
    let mut m = PlotModel { default_font: "Segoe UI".into(), ..Default::default() };
    let mut x = LinearAxis::new(AxisPosition::Left);
    x.key = "x".into();
    let mut y = LinearAxis::new(AxisPosition::Bottom);
    y.key = "y".into();
    m.axes.push(x);
    m.axes.push(y);
    m
}

fn with(mut m: PlotModel, s: impl crate::model::IntoElement<dyn Series>) -> PlotModel {
    m.series.push(s);
    m
}

fn hl(f: impl FnOnce(&mut HighLowSeries)) -> HighLowSeries {
    let mut s = HighLowSeries::from_items(hl_items());
    f(&mut s);
    s
}

fn cs(f: impl FnOnce(&mut CandleStickSeries)) -> CandleStickSeries {
    let mut s = CandleStickSeries::from_items(hl_items());
    f(&mut s);
    s
}

fn vs(f: impl FnOnce(&mut VolumeSeries)) -> VolumeSeries {
    let mut s = VolumeSeries::from_items(v_items());
    f(&mut s);
    s
}

fn style(name: &str) -> VolumeStyle {
    match name {
        "None" => VolumeStyle::None,
        "Combined" => VolumeStyle::Combined,
        "Stacked" => VolumeStyle::Stacked,
        _ => VolumeStyle::PositiveNegative,
    }
}

fn selected(mut m: PlotModel, mut s: impl Series + 'static) -> PlotModel {
    s.common_mut().element.select();
    m.selection_color = PlotterColors::MAGENTA;
    m.series.push(s);
    m
}

fn item_selected(mut m: PlotModel, mut s: impl Series + 'static, i: usize) -> PlotModel {
    let e = &mut s.common_mut().element;
    e.selection_mode = SelectionMode::Single;
    e.select_item(i);
    m.selection_color = PlotterColors::MAGENTA;
    m.series.push(s);
    m
}

/// The model of an observed case (the observation program's code, in Rust), or `None`.
fn case(label: &str) -> Option<PlotModel> {
    if let Some(st) = label.strip_prefix("volume hollow ") {
        return Some(with(xy(None), vs(|s| {
            s.volume_style = style(st);
            s.positive_hollow = true;
            s.negative_hollow = true;
        })));
    }
    let m = match label {
        "highlow basic" => with(xy(None), hl(|s| s.color = PlotterColors::BLACK)),
        "highlow automatic" => with(xy(None), hl(|_| {})),
        "highlow styled" => with(xy(None), hl(|s| {
            s.color = PlotterColors::RED;
            s.stroke_thickness = 2.0;
            s.tick_length = 8.0;
            s.line_style = LineStyle::Dash;
            s.line_join = LineJoin::Round;
        })),
        "highlow tick 0" => with(xy(None), hl(|s| s.tick_length = 0.0)),
        "highlow nan open close" => with(xy(None), HighLowSeries::from_items([HighLowItem::high_low(0.0, 10.0, 5.0), HighLowItem::new(1.0, 11.0, 7.0, 9.0, f64::NAN), HighLowItem::new(2.0, 9.0, 6.0, f64::NAN, 7.0), HighLowItem::new(3.0, 12.0, 8.0, 9.0, 10.0)])),
        "highlow nan item" => with(xy(None), HighLowSeries::from_items([HighLowItem::new(0.0, 10.0, 5.0, 6.0, 9.0), HighLowItem::new(1.0, f64::NAN, 7.0, 8.0, 8.0), HighLowItem::UNDEFINED, HighLowItem::new(3.0, 12.0, 8.0, 9.0, 10.0)])),
        "highlow unsorted" => {
            let w = walk(8);
            with(xy(Some((2.0, 6.5))), HighLowSeries::from_items([w[3], w[1], w[6], w[0], w[7]]))
        }
        "highlow transposed" => with(transposed_model(), hl(|s| {
            s.x_axis_key = "x".into();
            s.y_axis_key = "y".into();
        })),
        "highlow selected" => selected(xy(None), hl(|_| {})),
        "highlow item selected" => item_selected(xy(None), hl(|_| {}), 2),
        "candle basic" => with(xy(None), cs(|_| {})),
        "candle width 0.6" => with(xy(None), cs(|s| {
            s.candle_width = 0.6;
            s.increasing_color = PlotterColors::DARK_GREEN;
            s.decreasing_color = PlotterColors::RED;
        })),
        "candle color" => with(xy(None), cs(|s| {
            s.color = PlotterColors::BLACK;
            s.stroke_thickness = 2.0;
            s.increasing_color = PlotterColors::WHITE;
            s.decreasing_color = PlotterColors::BLACK;
            s.candle_width = 0.5;
        })),
        "candle uneven" => with(xy(None), CandleStickSeries::from_items([HighLowItem::new(0.0, 10.0, 5.0, 6.0, 9.0), HighLowItem::new(0.5, 11.0, 7.0, 9.0, 8.0), HighLowItem::new(3.0, 12.0, 8.0, 9.0, 11.0), HighLowItem::new(3.25, 13.0, 9.0, 12.0, 10.0)])),
        "candle single" => with(xy(None), CandleStickSeries::from_items([HighLowItem::new(2.0, 10.0, 5.0, 6.0, 9.0)])),
        "candle transposed" => with(transposed_model(), cs(|s| {
            s.x_axis_key = "x".into();
            s.y_axis_key = "y".into();
            s.candle_width = 0.5;
        })),
        "candle selected" => selected(xy(None), cs(|_| {})),
        "candle item selected" => item_selected(xy(None), cs(|_| {}), 1),
        "candle reversed x" => {
            let mut m = xy(None);
            let x = m.axes[0].common_mut();
            (x.start_position, x.end_position) = (1.0, 0.0);
            with(m, cs(|s| s.candle_width = 0.5))
        }
        "volume None" | "volume Combined" | "volume Stacked" | "volume PositiveNegative" => with(xy(None), vs(|s| s.volume_style = style(&label[7..]))),
        "volume colours" => with(xy(None), vs(|s| {
            s.volume_style = VolumeStyle::Stacked;
            s.positive_color = PlotterColors::BLUE;
            s.negative_color = PlotterColors::ORANGE;
            s.stroke_thickness = 2.0;
            s.stroke_intensity = 0.5;
            s.bar_width = 0.5;
            s.negative_hollow = true;
        })),
        "volume intercept" => with(xy(None), vs(|s| {
            s.volume_style = VolumeStyle::PositiveNegative;
            s.intercept_color = PlotterColors::RED;
            s.intercept_stroke_thickness = 3.0;
            s.intercept_line_style = LineStyle::Dash;
        })),
        "volume intercept none" => with(xy(None), vs(|s| {
            s.volume_style = VolumeStyle::PositiveNegative;
            s.intercept_line_style = LineStyle::None;
        })),
        "volume combined bar width" => with(xy(None), vs(|s| {
            s.volume_style = VolumeStyle::Combined;
            s.bar_width = 0.3;
        })),
        "volume uneven" => with(xy(None), {
            let mut s = VolumeSeries::from_items([OhlcvItem::new(0.0, 1.0, 2.0, 0.0, 1.5, 10.0, 5.0), OhlcvItem::new(0.5, 1.0, 2.0, 0.0, 0.5, 4.0, 8.0), OhlcvItem::new(3.0, 1.0, 2.0, 0.0, 1.5, 6.0, 6.0)]);
            s.volume_style = VolumeStyle::Stacked;
            s
        }),
        "volume selected" => selected(xy(None), vs(|s| s.volume_style = VolumeStyle::Stacked)),
        "volume legend" => {
            let mut m = xy(None);
            for st in ["None", "Combined", "Stacked", "PositiveNegative"] {
                m.series.push(vs(|s| {
                    s.volume_style = style(st);
                    s.title = st.into();
                }));
            }
            m.legends.push(Legend::default());
            m
        }
        "volume transposed" => with(transposed_model(), vs(|s| {
            s.x_axis_key = "x".into();
            s.y_axis_key = "y".into();
            s.volume_style = VolumeStyle::Stacked;
        })),
        "volume reversed y" => {
            let mut m = xy(None);
            let y = m.axes[1].common_mut();
            (y.start_position, y.end_position) = (1.0, 0.0);
            with(m, vs(|s| s.volume_style = VolumeStyle::PositiveNegative))
        }
        _ => return None,
    };
    Some(m)
}

fn render(m: &mut PlotModel) -> RecordingRenderContext {
    m.update(true);
    let mut rc = RecordingRenderContext::new();
    m.render(&mut rc, PlotterRect::new(0.0, 0.0, 600.0, 400.0));
    rc
}

/// The axes' ranges in the observation program's format.
fn axis_lines(m: &PlotModel) -> Vec<String> {
    m.axes
        .iter()
        .map(|a| {
            let c = a.common();
            let name = if c.key.is_empty() { format!("{:?}", c.position) } else { c.key.clone() };
            format!("Axis {name} min={} max={}", c.actual_minimum(), c.actual_maximum())
        })
        .collect()
}

#[test]
fn every_observed_financial_case_is_drawn_call_for_call_as_dotnet_draws_it() {
    let mut failures = Vec::new();
    for (label, calls, axes) in OBSERVED_FINANCIAL {
        let Some(mut m) = case(label) else {
            failures.push(format!("{label}: no Rust model for this case"));
            continue;
        };
        let rc = render(&mut m);
        if let Some(e) = m.get_last_plot_error() {
            failures.push(format!("{label}: error {}", e.message()));
        }
        for (g, w) in axis_lines(&m).iter().zip(axes.iter()) {
            if !lines_agree(g, w) {
                failures.push(format!("{label}: {g}, .NET {w}"));
            }
        }
        if let Some(d) = first_difference(label, &exact_lines(&rc.calls), calls) {
            failures.push(d);
        }
    }
    assert!(failures.is_empty(), "{} of {} cases differ:\n{}", failures.len(), OBSERVED_FINANCIAL.len(), failures.join("\n"));
}

/// The observation program's tracker models.
fn track_model(label: &str) -> PlotModel {
    let mut m = xy(None);
    match label {
        "TRACK HL" => {
            m.axes[0].common_mut().title = "Time".into();
            let _ = m.series.push(hl(|s| s.title = "HL".into()));
        }
        "TRACK CS" => {
            let _ = m.series.push(cs(|s| s.title = "CS".into()));
        }
        "TRACK VS" => {
            let _ = m.series.push(vs(|s| {
                s.title = "VS".into();
                s.volume_style = VolumeStyle::Stacked;
            }));
        }
        "TRACK VC" => {
            let _ = m.series.push(vs(|s| {
                s.title = "VC".into();
                s.volume_style = VolumeStyle::Combined;
            }));
        }
        "TRACK VP" => {
            let _ = m.series.push(vs(|s| {
                s.title = "VP".into();
                s.volume_style = VolumeStyle::PositiveNegative;
            }));
        }
        _ => panic!("{label}"),
    }
    render(&mut m);
    m
}

#[test]
fn trackers_and_hit_tests_answer_as_the_dotnet_library_does() {
    let mut failures = Vec::new();
    let mut models: Vec<(&str, PlotModel)> = Vec::new();
    for (label, x, y, what, want) in OBSERVED_FINANCIAL_TRACKERS {
        if !models.iter().any(|(l, _)| l == label) {
            models.push((label, track_model(label)));
        }
        let m = &models.iter().find(|(l, _)| l == label).unwrap().1;
        let volume = label.starts_with("TRACK V");
        let p = ScreenPoint::new(*x, *y);
        if let Some(interp) = what.strip_prefix("nearest-") {
            let ctx = m.context();
            let got = m.series[0].get_nearest_point(&ctx, p, interp == "true");
            let got = match got {
                None => "null".to_string(),
                Some(r) => format!("dp=({},{}) pos=({},{}) index={} text='{}'", r.data_point.x, r.data_point.y, r.position.x, r.position.y, r.index, r.text.replace('\n', "\\n")),
            };
            // A volume tracker points at the bar's top (difference): compare item and text only.
            let (g, w) = if volume { (strip_points(&got), strip_points(want)) } else { (got.clone(), want.to_string()) };
            if !lines_agree(&g, &w) {
                failures.push(format!("{label} {what} ({x},{y}): got {got}, .NET {want}"));
            }
        } else if !volume {
            let hits = m.hit_test(&HitTestArguments::new(p, what.parse().unwrap()));
            let got = match hits.iter().find(|h| matches!(h.element, ElementRef::Series(_))) {
                None => "none".to_string(),
                Some(h) => format!("Series0 nearest=({},{}) index={}", h.nearest_hit_point.x, h.nearest_hit_point.y, h.index),
            };
            if !lines_agree(&got, want) {
                failures.push(format!("{label} hit ({x},{y}) tol={what}: got {got}, .NET {want}"));
            }
        }
    }
    assert!(failures.is_empty(), "{} differ:\n{}", failures.len(), failures.join("\n"));
}

fn strip_points(s: &str) -> String {
    match (s.find("index="), s) {
        (Some(i), _) => s[i..].to_string(),
        (None, s) => s.to_string(),
    }
}

#[test]
fn the_volume_statistics_and_value_range_follow_the_dotnet_rule() {
    // Observed (`out_volrange.txt`): data max = average + (max - min) / 8 (Stacked: / 4).
    type Case = (VolumeStyle, &'static [(f64, f64)], [f64; 3], (f64, f64));
    let cases: &[Case] = &[
        (VolumeStyle::Combined, &[(100.0, 0.0)], [-0.0, 100.0, 100.0], (0.0, 112.5)),
        (VolumeStyle::Combined, &[(100.0, 40.0)], [-40.0, 100.0, 70.0], (0.0, 87.5)),
        (VolumeStyle::Combined, &[(10.0, 0.0), (0.0, 10.0)], [-10.0, 10.0, 10.0], (0.0, 12.5)),
        (VolumeStyle::Stacked, &[(100.0, 100.0)], [-100.0, 100.0, 100.0], (0.0, 150.0)),
        (VolumeStyle::Stacked, &[(10.0, 0.0), (20.0, 0.0), (30.0, 0.0)], [0.0, 30.0, 20.0], (0.0, 27.5)),
        (VolumeStyle::PositiveNegative, &[(100.0, 40.0), (30.0, 90.0)], [-90.0, 100.0, 65.0], (-88.75, 88.75)),
        (VolumeStyle::None, &[(10.0, 10.0); 10], [-10.0, 10.0, 10.0], (0.0, 12.5)),
    ];
    for (st, vols, stats, range) in cases {
        let mut s = VolumeSeries::from_items(vols.iter().enumerate().map(|(i, &(b, v))| OhlcvItem::new(i as f64, 1.0, 2.0, 0.0, 1.0, b, v)));
        s.volume_style = *st;
        s.update_max_min();
        assert_eq!([s.minimum_volume(), s.maximum_volume(), s.average_volume()], *stats, "{st:?} {vols:?}");
        assert_eq!((s.min_y(), s.max_y()), *range, "{st:?} {vols:?}");
    }
    let mut empty = VolumeSeries::from_items([OhlcvItem::new(0.0, 1.0, 2.0, 0.0, 1.0, 0.0, 0.0)]);
    empty.update_max_min();
    assert!(empty.average_volume().is_nan());
    assert_eq!((empty.min_y(), empty.max_y()), (0.0, 0.0));
}

#[test]
fn append_and_find_by_x_follow_the_dotnet_library() {
    let mut s = VolumeSeries::default();
    for it in v_items() {
        s.append(it).unwrap();
    }
    assert_eq!(s.items.len(), 6);
    let e = s.append(OhlcvItem::new(2.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0)).unwrap_err();
    assert!(e.message().contains("in order of x"));
    // Observed: the last item at or left of x, 0 before the first.
    for (x, want) in [(-1.0, 0), (0.0, 0), (0.4, 0), (0.5, 0), (2.6, 2), (5.0, 5), (9.0, 5)] {
        for start in [0, 3] {
            assert_eq!(s.find_by_x(x, start), want, "{x}");
        }
    }
    let c = CandleStickSeries::from_items(walk(20));
    for (x, want) in [(-1.0, 0), (0.6, 0), (3.0, 3), (7.7, 7), (19.0, 19), (25.0, 19)] {
        assert_eq!(c.find_by_x(x, 5), want, "{x}");
    }
    let items: Vec<OhlcvItem> = [0.0, 1.0, 2.0, 4.0, 8.0, 9.0].iter().map(|&x| OhlcvItem::new(x, 1.0, 2.0, 0.0, 1.0, 0.0, 0.0)).collect();
    for (x, want) in [(-1.0, 0), (1.0, 1), (3.0, 2), (4.0, 3), (8.9, 4), (9.0, 5), (10.0, 5)] {
        assert_eq!(OhlcvItem::find_index(&items, x, 3), want, "{x}");
    }
}

#[test]
fn the_defaults_and_items_are_the_dotnet_librarys() {
    let h = HighLowSeries::default();
    assert_eq!((h.color, h.line_style, h.line_join, h.stroke_thickness, h.tick_length), (PlotterColors::AUTOMATIC, LineStyle::Solid, LineJoin::Miter, 1.0, 4.0));
    assert!(h.dashes.is_none());
    assert_eq!(h.tracker_format_string, "{0}\n{1}: {2}\nHigh: {3:0.###}\nLow: {4:0.###}\nOpen: {5:0.###}\nClose: {6:0.###}");
    let c = CandleStickSeries::default();
    assert_eq!((c.increasing_color, c.decreasing_color, c.candle_width), (PlotterColor::from_argb(0xFF, 0x00, 0x64, 0x00), PlotterColor::from_argb(0xFF, 0xFF, 0x00, 0x00), 0.0));
    assert_eq!(c.tracker_format_string, h.tracker_format_string);
    let v = VolumeSeries::default();
    assert_eq!((v.volume_style, v.stroke_thickness, v.stroke_intensity, v.bar_width), (VolumeStyle::Combined, 1.0, 0.8, 0.0));
    assert_eq!((v.positive_color, v.negative_color, v.intercept_color), (PlotterColors::DARK_GREEN, PlotterColors::RED, PlotterColor::from_argb(0xFF, 0x80, 0x80, 0x80)));
    assert_eq!((v.intercept_stroke_thickness, v.intercept_line_style, v.positive_hollow, v.negative_hollow), (1.0, LineStyle::Dash, true, false));
    assert_eq!(v.tracker_format_string, "Time: {0}\nBuy Volume: {1}\nSell Volume: {2}");
    assert_eq!((v.minimum_volume(), v.maximum_volume(), v.average_volume()), (0.0, 0.0, 0.0));
    assert_eq!(HighLowItem::default(), HighLowItem::new(0.0, 0.0, 0.0, 0.0, 0.0));
    let u = HighLowItem::UNDEFINED;
    assert!(u.x.is_nan() && u.high.is_nan() && u.low.is_nan() && u.open.is_nan() && u.close.is_nan());
    let o = OhlcvItem::new(1.0, 2.0, 3.0, 4.0, 5.0, 0.0, 0.0);
    assert_eq!((o.open, o.high, o.low, o.close), (2.0, 3.0, 4.0, 5.0));
    assert!(o.is_valid() && !OhlcvItem::new(f64::NAN, 2.0, 3.0, 4.0, 5.0, 0.0, 0.0).is_valid() && !OhlcvItem::new(1.0, f64::NAN, 3.0, 4.0, 5.0, 0.0, 0.0).is_valid());
    assert_eq!((VolumeStyle::None as i32, VolumeStyle::Combined as i32, VolumeStyle::Stacked as i32, VolumeStyle::PositiveNegative as i32), (0, 1, 2, 3));
}

/// The x of each bar body or line drawn (screen), for the culling tests.
fn drawn_xs(rc: &RecordingRenderContext) -> Vec<f64> {
    rc.calls
        .iter()
        .filter_map(|c| match c {
            DrawCall::Rectangle { rectangle, fill, .. } if fill.is_visible() => Some(rectangle.center().x),
            _ => None,
        })
        .collect()
}

#[test]
fn long_sorted_histories_draw_only_the_bars_that_reach_the_visible_window() {
    // Candles: x axis 20.5..25.5 over 100 bars - .NET draws bars 19..25; here every bar whose
    // body (width 0.8) can reach the range, plus one to spare at each end: 19..26.
    let mut m = with(xy(Some((20.5, 25.5))), CandleStickSeries::from_items(walk(100)));
    let rc = render(&mut m);
    let xs: Vec<f64> = drawn_xs(&rc).iter().map(|s| m.axes[0].inverse_transform(*s).round()).collect();
    assert!((19..=26).all(|i| xs.contains(&f64::from(i))) && xs.len() <= 10, "{xs:?}");
    // At 20.2..24.9 the bar at 25 (body 24.6..25.4) reaches in: .NET leaves it out, here it is drawn.
    let mut m = with(xy(Some((20.2, 24.9))), CandleStickSeries::from_items(walk(100)));
    let rc = render(&mut m);
    let xs: Vec<f64> = drawn_xs(&rc).iter().map(|s| m.axes[0].inverse_transform(*s).round()).collect();
    assert!(xs.contains(&25.0) && xs.len() <= 10, "{xs:?}");
    // High/low bars: .NET draws all 100, here a window.
    let mut m = with(xy(Some((20.5, 25.5))), HighLowSeries::from_items(walk(100)));
    let rc = render(&mut m);
    assert!(rc.lines().len() <= 3 * 9, "{}", rc.lines().len());
    // Volume bars.
    let items: Vec<OhlcvItem> = (0..100).map(|i| OhlcvItem::new(i as f64, 1.0, 2.0, 0.0, 1.0, 50.0, 40.0)).collect();
    let mut m = with(xy(Some((20.5, 25.5))), VolumeSeries::from_items(items.clone()));
    let rc = render(&mut m);
    let bars = rc.calls.iter().filter(|c| matches!(c, DrawCall::Rectangle { stroke, .. } if *stroke != PlotterColors::BLACK)).count();
    assert!((6..=8).contains(&bars), "{bars}");
    // Unsorted items are all drawn.
    let mut unsorted = walk(10);
    unsorted.swap(2, 7);
    let mut m = with(xy(Some((2.0, 3.0))), CandleStickSeries::from_items(unsorted));
    let rc = render(&mut m);
    assert_eq!(drawn_xs(&rc).len(), 10);
    // Panning keeps the window search's guess and still finds the right bars.
    let mut m = with(xy(Some((50.5, 55.5))), CandleStickSeries::from_items(walk(1000)));
    render(&mut m);
    for k in 0..20 {
        let a = m.axes[0].common_mut();
        a.minimum = 50.5 + k as f64 * 7.0;
        a.maximum = 55.5 + k as f64 * 7.0;
        let rc = render(&mut m);
        let n = drawn_xs(&rc).len();
        assert!((8..=10).contains(&n), "pan {k}: {n}");
    }
}

#[test]
fn deliberate_differences_from_dotnet() {
    // `dashes` is honoured.
    let mut m = with(xy(None), hl(|s| {
        s.color = PlotterColors::BLUE;
        s.dashes = Some(vec![3.0, 1.0]);
    }));
    let rc = render(&mut m);
    assert!(rc.calls.iter().all(|c| !matches!(c, DrawCall::Line { dash_array, .. } if dash_array.as_deref() != Some(&[3.0, 1.0][..]))));
    // An explicit line style is kept with an automatic colour.
    let mut m = with(xy(None), cs(|s| s.line_style = LineStyle::Dash));
    let rc = render(&mut m);
    assert!(rc.calls.iter().any(|c| matches!(c, DrawCall::Line { dash_array: Some(_), .. })));
    // A candle with a NaN open or close is skipped; a volume bar with a NaN volume too.
    let mut m = with(xy(None), CandleStickSeries::from_items([HighLowItem::new(0.0, 10.0, 5.0, 6.0, 9.0), HighLowItem::high_low(1.0, 11.0, 7.0), HighLowItem::new(2.0, 12.0, 8.0, 9.0, 10.0)]));
    let rc = render(&mut m);
    assert_eq!(drawn_xs(&rc).len(), 2);
    assert!(exact_lines(&rc.calls).iter().all(|l| !l.contains("NaN")));
    let mut m = with(xy(None), VolumeSeries::from_items([OhlcvItem::new(0.0, 1.0, 2.0, 0.0, 1.5, 10.0, 5.0), OhlcvItem::new(1.0, 1.0, 2.0, 0.0, 0.5, f64::NAN, 8.0), OhlcvItem::new(2.0, 1.0, 2.0, 0.0, 1.5, 6.0, 6.0)]));
    let rc = render(&mut m);
    assert!(exact_lines(&rc.calls).iter().all(|l| !l.contains("NaN")));
    assert!((m.series.get_as::<VolumeSeries>(0).unwrap().average_volume() - 27.0 / 4.0).abs() < 1e-12);
    // The volume tracker points at the top of the bar.
    let mut m = with(xy(None), vs(|s| s.volume_style = VolumeStyle::Stacked));
    render(&mut m);
    let ctx = m.context();
    let x = m.axes[0].transform(1.1);
    let r = m.series[0].get_nearest_point(&ctx, ScreenPoint::new(x, 100.0), false).unwrap();
    assert_eq!((r.data_point.x, r.data_point.y, r.item), (1.0, 120.0, Some(1)));
    assert_eq!(r.text, "Time: 1\nBuy Volume: 30\nSell Volume: 90");
}

#[test]
fn legend_symbols_are_drawn_as_dotnet_draws_them() {
    // Observed (`out_highlow.txt` / `out_candle.txt`, the legend cases): high/low and candle symbols.
    let bx = PlotterRect::new(532.8, 31.2, 12.0, 14.4);
    let mut m = with(xy(None), hl(|s| s.color = PlotterColors::BLACK));
    render(&mut m);
    let ctx = m.context();
    let mut rc = RecordingRenderContext::new();
    m.series[0].render_legend(&mut rc, bx, &ctx);
    let lines = exact_lines(&rc.calls);
    let want = "Line (538.8,31.2) (538.8,45.599999999999994) stroke=#FF000000 t=1 Automatic solid Miter\nLine (534.8,41.279999999999994) (538.8,41.279999999999994) stroke=#FF000000 t=1 Automatic solid Miter\nLine (542.8,35.519999999999996) (538.8,35.519999999999996) stroke=#FF000000 t=1 Automatic solid Miter";
    assert_eq!(first_difference("highlow legend", &lines, want), None);
    let bx = PlotterRect::new(538.0, 45.599999999999994, 16.0, 14.4);
    let mut m = with(xy(None), cs(|s| {
        s.color = PlotterColors::BLUE;
        s.increasing_color = PlotterColors::GOLD;
        s.stroke_thickness = 2.0;
    }));
    render(&mut m);
    let ctx = m.context();
    let mut rc = RecordingRenderContext::new();
    m.series[0].render_legend(&mut rc, bx, &ctx);
    let want = "Line (546,45.599999999999994) (546,59.99999999999999) stroke=#FF0000FF t=2 Automatic solid Miter\nRectangle [L540 T49.919999999999995 W12 H5.759999999999998] fill=#FFFFD700 stroke=#FF0000FF t=2 Automatic";
    assert_eq!(first_difference("candle legend", &exact_lines(&rc.calls), want), None);
}
