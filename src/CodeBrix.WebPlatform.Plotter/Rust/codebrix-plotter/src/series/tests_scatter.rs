//! Scatter series and the linear colour axis against the .NET library's draw records (observed,
//! `out_scatter.txt`, `out_coloraxis.txt`,
//! `out_barwidth.txt`).

use super::tests_format::{compare, compare_within_colour_steps, record};
use super::tests_line::{fixed, observed_series, outline, series_calls};
use super::tests_observed_points::{OBSERVED_FULL_DRAWS, OBSERVED_SERIES_DRAWS};
use super::*;
use crate::axes::{AxisPosition, ColorAxis, LinearColorAxis, TickStyle};
use crate::{MarkerType, PlotModel, PlotterColor, PlotterColors, PlotterPalettes};

fn five() -> Vec<ScatterPoint> {
    [(1.0, 1.0), (2.0, 5.0), (4.0, 3.0), (7.0, 8.0), (9.0, 2.0)].iter().map(|&(x, y)| ScatterPoint::new(x, y)).collect()
}

fn jet5_axis(key: &str) -> LinearColorAxis {
    let mut c = LinearColorAxis::new(AxisPosition::Right, PlotterPalettes::jet(5));
    c.key = key.into();
    c
}

const TYPES: [MarkerType; 8] = [MarkerType::Circle, MarkerType::Square, MarkerType::Diamond, MarkerType::Triangle, MarkerType::Cross, MarkerType::Plus, MarkerType::Star, MarkerType::Custom];

/// The model of an observed scatter case and the observed calls it should draw (after the
/// deliberate differences are applied).
fn scatter_case(case: &str) -> Option<(PlotModel, Vec<String>)> {
    let rest = case.strip_prefix("SCATTER ")?;
    let mut m = fixed(0.0, 10.0, 0.0, 10.0);
    let mut want = observed_series(case);
    let s = if let Some(t) = rest.strip_prefix("type ") {
        let t = *TYPES.iter().find(|x| format!("{x:?}") == t)?;
        ScatterSeries { marker_type: t, marker_stroke: PlotterColors::BLACK, marker_stroke_thickness: 1.0, marker_size: 4.0, marker_outline: if t == MarkerType::Custom { outline() } else { vec![] }, points: five(), ..Default::default() }
    } else {
        match rest {
            "default" => ScatterSeries::from_points(five()),
            "cross default stroke" => {
                // A deliberate difference: the automatic stroke of a Cross is the marker colour.
                for w in want.iter_mut() {
                    *w = w.replace("stroke=#00000001", "stroke=#FF4E9A06");
                }
                ScatterSeries { marker_type: MarkerType::Cross, points: five(), ..Default::default() }
            }
            "sizes" => ScatterSeries {
                marker_type: MarkerType::Circle,
                marker_fill: PlotterColor::from_argb(120, 70, 130, 180),
                marker_stroke: PlotterColors::STEEL_BLUE,
                points: vec![ScatterPoint::new(1.0, 1.0).with_size(3.0), ScatterPoint::new(2.0, 5.0).with_size(10.0), ScatterPoint::new(4.0, 3.0), ScatterPoint::new(7.0, 8.0).with_size(0.0), ScatterPoint::new(9.0, 2.0).with_size(20.0)],
                ..Default::default()
            },
            "square sizes" => ScatterSeries { points: vec![ScatterPoint::new(1.0, 1.0).with_size(3.0), ScatterPoint::new(2.0, 5.0).with_size(10.0), ScatterPoint::new(4.0, 3.0).with_size(3.0)], ..Default::default() },
            "invalid" => ScatterSeries::from_points([ScatterPoint::new(1.0, 1.0), ScatterPoint::new(f64::NAN, 5.0), ScatterPoint::new(4.0, f64::INFINITY), ScatterPoint::new(12.0, 8.0), ScatterPoint::new(9.0, 2.0)]),
            "labels" => ScatterSeries { label_format_string: "{1:0.0}".into(), marker_type: MarkerType::Circle, points: five(), ..Default::default() },
            "labels tag" => ScatterSeries {
                label_format_string: "{0} {1} {2}".into(),
                label_margin: 3.0,
                points: vec![ScatterPoint::new(1.0, 1.0).with_size(5.0).with_value(7.0), ScatterPoint::new(2.0, 5.0).with_size(8.0)],
                ..Default::default()
            },
            "binned 10" => ScatterSeries { bin_size: 10, marker_type: MarkerType::Circle, points: (0..40).map(|i| ScatterPoint::new(1.0 + 0.05 * i as f64, 1.0 + 0.03 * (i % 7) as f64)).chain([ScatterPoint::new(8.0, 8.0)]).collect(), ..Default::default() },
            "binned 3" => ScatterSeries { bin_size: 3, points: (0..20).map(|i| ScatterPoint::new(1.0 + 0.2 * i as f64, 2.0 + 0.1 * (i % 3) as f64)).collect(), ..Default::default() },
            "coloraxis" => {
                m.axes.push(jet5_axis("c"));
                // DIFFERENCE FROM .NET: the point without a value is drawn in the marker fill
                // (its group comes where it first appears: after the five colours); .NET leaves it out.
                want.push("Ellipses n=1 [L135 T85.9 W10 H10] fill=#FF4E9A06 stroke=#00000001 t=1 PreferGeometricAccuracy".into());
                let v = [(1.0, 1.0, 0.0), (2.0, 5.0, 2.5), (4.0, 3.0, 5.0), (7.0, 8.0, 7.5), (9.0, 2.0, 10.0), (5.0, 5.0, f64::NAN), (6.0, 6.0, 5.1)];
                ScatterSeries { color_axis_key: "c".into(), marker_type: MarkerType::Circle, points: v.iter().map(|&(x, y, v)| ScatterPoint::new(x, y).with_value(v)).collect(), ..Default::default() }
            }
            "coloraxis no key one colour axis" => {
                m.axes.push(jet5_axis(""));
                ScatterSeries { marker_type: MarkerType::Circle, points: vec![ScatterPoint::new(1.0, 1.0).with_value(0.0), ScatterPoint::new(2.0, 5.0).with_value(10.0)], ..Default::default() }
            }
            "coloraxis binned" => {
                m.axes.push(jet5_axis("c"));
                ScatterSeries {
                    color_axis_key: "c".into(),
                    bin_size: 20,
                    marker_type: MarkerType::Circle,
                    points: vec![ScatterPoint::new(1.0, 1.0).with_value(0.0), ScatterPoint::new(1.1, 1.1).with_value(10.0), ScatterPoint::new(7.0, 8.0).with_value(5.0)],
                    ..Default::default()
                }
            }
            "explicit fill" => ScatterSeries { marker_fill: PlotterColors::RED, marker_stroke: PlotterColors::BLUE, marker_stroke_thickness: 2.0, points: five(), ..Default::default() },
            _ => return None,
        }
    };
    m.series.push(s);
    Some((m, want))
}

#[test]
fn the_scatter_series_draws_what_the_dotnet_library_draws() {
    let mut failures = Vec::new();
    let mut cases = 0;
    for (case, _) in OBSERVED_SERIES_DRAWS {
        let Some((mut m, want)) = scatter_case(case) else { continue };
        cases += 1;
        let got = series_calls(&record(&mut m, 300.0, 200.0));
        let want: Vec<&str> = want.iter().map(String::as_str).collect();
        compare(case, &got, &want, &mut failures);
        if *case == "SCATTER labels tag" {
            assert!(m.get_last_plot_error().is_some_and(|e| e.message().contains("{2}") || e.message().contains('2')), "{:?}", m.get_last_plot_error());
        }
    }
    assert!(failures.is_empty(), "{} differences:\n{}", failures.len(), failures.join("\n"));
    assert_eq!(cases, 21);
}

fn color_axis_model(axis: LinearColorAxis, points: Vec<ScatterPoint>, marker: MarkerType, key: &str) -> PlotModel {
    let mut m = fixed(0.0, 10.0, 0.0, 10.0);
    m.axes.push(axis);
    m.series.push(ScatterSeries { color_axis_key: key.into(), marker_type: marker, points, ..Default::default() });
    m
}

fn full_case(case: &str) -> Option<PlotModel> {
    let one = || vec![ScatterPoint::new(1.0, 1.0).with_value(1.0)];
    let two = || vec![ScatterPoint::new(1.0, 1.0).with_value(1.0), ScatterPoint::new(2.0, 2.0).with_value(3.0)];
    let ranged = |palette, low: PlotterColor, high: PlotterColor, invalid: PlotterColor| {
        let mut a = LinearColorAxis::new(AxisPosition::Right, palette);
        a.key = "c".into();
        a.minimum = 0.0;
        a.maximum = 10.0;
        a.low_color = low;
        a.high_color = high;
        a.invalid_number_color = invalid;
        a
    };
    let gray = PlotterColor::from_rgb(0x80, 0x80, 0x80);
    let u = PlotterColors::UNDEFINED;
    Some(match case {
        "COLORAXIS jet5" => color_axis_model(ranged(PlotterPalettes::jet(5), u, u, gray), one(), MarkerType::Square, "c"),
        "COLORAXIS jet5 low high" => color_axis_model(ranged(PlotterPalettes::jet(5), PlotterColors::BLACK, PlotterColors::WHITE, PlotterColors::PINK), one(), MarkerType::Square, "c"),
        "COLORAXIS hot3 reversed" => {
            let mut a = ranged(PlotterPalettes::hot(3), u, u, gray);
            a.start_position = 1.0;
            a.end_position = 0.0;
            color_axis_model(a, one(), MarkerType::Square, "c")
        }
        "COLORAXIS default palette" => {
            let mut a = LinearColorAxis::new(AxisPosition::Right, PlotterPalettes::viridis(256));
            a.key = "c".into();
            a.minimum = -1.0;
            a.maximum = 1.0;
            color_axis_model(a, one(), MarkerType::Square, "c")
        }
        "COLORAXIS render as image" | "COLORAXIS low high drawn" => {
            let mut a = jet5_axis("c");
            a.palette = PlotterPalettes::jet(4);
            if case.ends_with("image") {
                a.render_as_image = true;
            } else {
                a.low_color = PlotterColors::BLACK;
                a.high_color = PlotterColors::WHITE;
            }
            color_axis_model(a, two(), MarkerType::Square, "c")
        }
        "COLORAXIS only axis, no default xy" => {
            let mut m = PlotModel { default_font: "Segoe UI".into(), ..Default::default() };
            let mut a = LinearColorAxis::new(AxisPosition::Right, PlotterPalettes::viridis(256));
            a.key = "c".into();
            m.axes.push(a);
            m.series.push(ScatterSeries::from_points(two()));
            m
        }
        _ => {
            if let Some(pos) = case.strip_prefix("COLORAXIS position ") {
                let position = match pos {
                    "Left" => AxisPosition::Left,
                    "Top" => AxisPosition::Top,
                    "Bottom" => AxisPosition::Bottom,
                    _ => AxisPosition::None,
                };
                let mut a = LinearColorAxis::new(position, PlotterPalettes::jet(4));
                a.key = "c".into();
                a.title = "val".into();
                color_axis_model(a, two(), MarkerType::Circle, "c")
            } else {
                let rest = case.strip_prefix("BARWIDTH tick ")?;
                let parts: Vec<&str> = rest.split(' ').collect();
                let mut a = ranged(PlotterPalettes::jet(2), u, u, gray);
                a.major_tick_size = parts[0].parse().ok()?;
                a.axis_distance = parts[2].parse().ok()?;
                a.tick_style = match parts[3] {
                    "Inside" => TickStyle::Inside,
                    "None" => TickStyle::None,
                    _ => TickStyle::Outside,
                };
                color_axis_model(a, one(), MarkerType::Square, "c")
            }
        }
    })
}

#[test]
fn the_linear_colour_axis_is_laid_out_and_drawn_as_dotnet_does() {
    let mut failures = Vec::new();
    let mut cases = 0;
    for (case, want) in OBSERVED_FULL_DRAWS {
        let Some(mut m) = full_case(case) else { panic!("no builder for {case}") };
        cases += 1;
        let got = record(&mut m, 300.0, 200.0);
        // .NET draws an empty LineSegments call for the ticks of TickStyle None; this crate draws none.
        let want: Vec<&str> = want.iter().copied().filter(|w| !w.starts_with("LineSegments n=0 ")).collect();
        if case.contains("default palette") || case.contains("only axis") {
            // Viridis comes from colorous here: a few colours are one or two steps off (a deliberate difference).
            compare_within_colour_steps(case, &got, &want, 2, &mut failures);
        } else {
            compare(case, &got, &want, &mut failures);
        }
    }
    assert!(failures.is_empty(), "{} differences:\n{}", failures.len(), failures.join("\n"));
    assert_eq!(cases, 15);
}

#[test]
fn the_colour_axis_maps_values_as_dotnet_does() {
    // (value, palette index, colour) observed for Jet(5) on 0..10, without and with low / high colours.
    let mut m = full_case("COLORAXIS jet5").unwrap();
    record(&mut m, 300.0, 200.0);
    let a = m.axes.get_as::<LinearColorAxis>(2).unwrap();
    let hex = super::tests_format::hex;
    for (v, i, c) in [(-5.0, 1, "#FF00008B"), (-0.0001, 1, "#FF00008B"), (0.0, 1, "#FF00008B"), (1.99, 1, "#FF00008B"), (2.0, 2, "#FF00FFFF"), (2.0000001, 2, "#FF00FFFF"), (5.0, 3, "#FFFFFF00"), (9.99, 5, "#FF8B0000"), (10.0, 5, "#FF8B0000"), (10.0001, 5, "#FF8B0000"), (15.0, 5, "#FF8B0000"), (f64::NAN, i32::MIN, "#FF808080")] {
        assert_eq!((a.get_palette_index(v), hex(a.get_color(v)).as_str()), (i, c), "{v}");
    }
    for (i, lo, hi, c) in [(0, 0.0, 2.0, "#00000000"), (1, 2.0, 4.0, "#FF00008B"), (5, 10.0, 12.0, "#FF8B0000"), (6, 12.0, 14.0, "#00000000")] {
        assert_eq!((a.get_low_value(i), a.get_high_value(i), hex(a.get_color_by_index(i)).as_str()), (lo, hi, c));
    }
    let mut m = full_case("COLORAXIS jet5 low high").unwrap();
    record(&mut m, 300.0, 200.0);
    let a = m.axes.get_as::<LinearColorAxis>(2).unwrap();
    for (v, i, c) in [(-5.0, 0, "#FF000000"), (-0.0001, 0, "#FF000000"), (0.0, 1, "#FF00008B"), (10.0, 5, "#FF8B0000"), (10.0001, 6, "#FFFFFFFF"), (f64::INFINITY, 6, "#FFFFFFFF"), (f64::NAN, i32::MIN, "#FFFFC0CB")] {
        assert_eq!((a.get_palette_index(v), hex(a.get_color(v)).as_str()), (i, c), "{v}");
    }
    // DIFFERENCE FROM .NET: +infinity without a high colour takes the last colour (.NET: the first).
    let mut m = full_case("COLORAXIS jet5").unwrap();
    record(&mut m, 300.0, 200.0);
    assert_eq!(m.axes.get_as::<LinearColorAxis>(2).unwrap().get_palette_index(f64::INFINITY), 5);
}

#[test]
fn the_scatter_values_set_the_colour_axis_range_and_a_wrong_key_is_reported() {
    let mut m = full_case("COLORAXIS position Left").unwrap();
    record(&mut m, 300.0, 200.0);
    let c = m.axes[2].common();
    assert_eq!((c.data_minimum(), c.data_maximum(), c.actual_minimum(), c.actual_maximum()), (1.0, 3.0, 0.98, 3.02));
    let s = m.series.get_as::<ScatterSeries>(0).unwrap();
    assert_eq!((s.min_value(), s.max_value(), s.color_axis_index()), (1.0, 3.0, Some(2)));
    let mut m = full_case("COLORAXIS jet5").unwrap();
    m.series.get_as_mut::<ScatterSeries>(0).unwrap().color_axis_key = "nope".into();
    record(&mut m, 300.0, 200.0);
    assert!(m.get_last_plot_error().unwrap().message().contains("\"nope\""));
}

#[test]
fn scatter_colours_come_from_the_cycle_before_the_next_line() {
    let mut m = super::tests_line::auto_axes();
    for k in 0..3 {
        m.series.push(ScatterSeries::from_points([ScatterPoint::new(k as f64, k as f64)]));
    }
    m.series.push(super::tests_line::line(&[0.0, 0.0, 1.0, 1.0]));
    m.update(true);
    let hex = super::tests_format::hex;
    let fills: Vec<String> = (0..3).map(|i| hex(m.series.get_as::<ScatterSeries>(i).unwrap().actual_marker_fill_color())).collect();
    assert_eq!(fills, ["#FF4E9A06", "#FFC88D00", "#FFCC0000"]);
    assert_eq!(hex(m.series.get_as::<LineSeries>(3).unwrap().actual_color()), "#FF204A87");
}
