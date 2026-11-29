//! Area series against the .NET library's draw records (observed,
//! `out_area.txt`).

use super::tests_format::{compare, record};
use super::tests_line::{auto_axes, observed_series, series_calls};
use super::*;
use crate::{DataPoint, LineStyle, MarkerType, PlotterColor, PlotterColors};

fn pts(xy: &[f64]) -> Vec<DataPoint> {
    xy.chunks(2).map(|c| DataPoint::new(c[0], c[1])).collect()
}

fn area(p1: &[f64], p2: &[f64]) -> AreaSeries {
    AreaSeries { points: pts(p1), points2: pts(p2), ..Default::default() }
}

const P: [f64; 8] = [0.0, 2.0, 1.0, 3.0, 2.0, 4.0, 3.0, 3.0];
const P2: [f64; 6] = [0.0, 0.0, 1.5, 1.0, 3.0, 0.5];

fn area_case(case: &str) -> Option<AreaSeries> {
    let n = f64::NAN;
    Some(match case {
        "AREA plain" => area(&P, &[]),
        "AREA constant y2 1" => AreaSeries { constant_y2: 1.0, ..area(&P, &[]) },
        "AREA between" => AreaSeries { color: PlotterColors::STEEL_BLUE, color2: PlotterColors::DARK_ORANGE, fill: PlotterColor::from_argb(80, 70, 130, 180), ..area(&P, &P2) },
        "AREA between reverse2 false" => AreaSeries { reverse2: false, ..area(&P, &P2) },
        "AREA markers" => AreaSeries { marker_type: MarkerType::Circle, marker_size: 4.0, stroke_thickness: 2.0, color: PlotterColors::STEEL_BLUE, fill: PlotterColor::from_argb(64, 70, 130, 180), ..area(&[0.0, 3.0, 1.0, 2.0, 2.0, 3.0, 3.0, 4.0], &[]) },
        "AREA broken" => area(&[0.0, 2.0, 1.0, 3.0, 2.0, n, 3.0, 3.0, 4.0, 1.0], &[]),
        "AREA broken points2" => area(&[0.0, 2.0, 1.0, 3.0, 2.0, 2.5, 3.0, 3.0], &[0.0, 0.0, 1.0, n, 2.0, 1.0, 3.0, 0.0]),
        "AREA dashed color2 none" => AreaSeries { line_style: LineStyle::Dash, color2: PlotterColors::UNDEFINED, ..area(&[0.0, 2.0, 1.0, 3.0, 2.0, 4.0], &[0.0, 1.0, 2.0, 1.0]) },
        "AREA stroke 0" => AreaSeries { stroke_thickness: 0.0, ..area(&[0.0, 2.0, 1.0, 3.0, 2.0, 4.0], &[]) },
        // The .NET area draws no labels: AreaSeries offers none (the record has no text).
        "AREA labels" => area(&[0.0, 2.0, 1.0, 3.0, 2.0, 4.0], &[]),
        _ => return None,
    })
}

#[test]
fn the_area_series_draws_what_the_dotnet_library_draws() {
    let mut failures = Vec::new();
    let mut cases = 0;
    for (case, _) in super::tests_observed_points::OBSERVED_SERIES_DRAWS {
        let Some(s) = area_case(case) else { continue };
        cases += 1;
        let mut m = auto_axes();
        m.series.push(s);
        let mut got = series_calls(&record(&mut m, 300.0, 200.0));
        let want = observed_series(case);
        if *case == "AREA broken" {
            // DIFFERENCE FROM .NET: the two runs are filled down to the baseline; .NET draws no fill.
            assert_eq!(got.len(), want.len() + 2);
            assert!(got[3].starts_with("Polygon n=4 (93.0353,165.1157) (28.7706,165.1157) (28.7706,66.1614) (93.0353,16.6843) fill=#644E9A06"), "{}", got[3]);
            assert!(got[4].starts_with("Polygon n=4 (285.8294,165.1157) (221.5647,165.1157) (221.5647,16.6843) (285.8294,115.6386)"), "{}", got[4]);
            got.truncate(want.len());
        }
        let want: Vec<&str> = want.iter().map(String::as_str).collect();
        compare(case, &got, &want, &mut failures);
    }
    assert!(failures.is_empty(), "{} differences:\n{}", failures.len(), failures.join("\n"));
    assert_eq!(cases, 10);
}

#[test]
fn the_actual_colours_and_the_extent_are_the_dotnet_ones() {
    let mut m = auto_axes();
    for k in 0..3 {
        m.series.push(area(&[0.0, k as f64, 1.0, k as f64 + 1.0], &[]));
    }
    m.series.push(AreaSeries { constant_y2: 1.0, ..area(&P, &[]) });
    m.series.push(area(&[0.0, 2.0, 1.0, 3.0, 2.0, 4.0], &[0.0, 1.0, 2.0, 1.0]));
    m.update(true);
    let a = |i: usize| m.series.get_as::<AreaSeries>(i).unwrap();
    let hex = super::tests_format::hex;
    let observed = [("#FF4E9A06", "#644E9A06"), ("#FFC88D00", "#64C88D00"), ("#FFCC0000", "#64CC0000")];
    for (i, (c, f)) in observed.iter().enumerate() {
        assert_eq!((hex(a(i).actual_color()).as_str(), hex(a(i).actual_color2()).as_str(), hex(a(i).actual_fill()).as_str()), (*c, *c, *f));
    }
    // The constant baseline counts in the extent; with points2, ConstantY2 does not.
    assert_eq!((a(3).min_y(), a(3).max_y()), (1.0, 4.0));
    assert_eq!((a(4).min_y(), a(4).max_y()), (1.0, 4.0));
}

#[test]
fn smoothed_areas_fill_between_the_smoothed_lines() {
    let mut m = auto_axes();
    m.series.push(AreaSeries { interpolation_algorithm: Some(InterpolationAlgorithms::canonical_spline()), ..area(&[0.0, 2.0, 1.0, 3.0, 2.0, 1.0, 3.0, 3.0], &P2) });
    let calls = series_calls(&record(&mut m, 300.0, 200.0));
    let n = |c: &str| c.split(' ').nth(1).unwrap().trim_start_matches("n=").parse::<usize>().unwrap();
    // Observed: 178 and 129 points on the lines, 306 in the fill (the .NET canonical spline
    // leaves out each line's first point, which this one keeps).
    assert!(calls[0].starts_with("Line") && calls[1].starts_with("Line") && calls[2].starts_with("Polygon"));
    assert!((n(&calls[0]) as i64 - 178).abs() <= 2 && (n(&calls[1]) as i64 - 129).abs() <= 2 && (n(&calls[2]) as i64 - 306).abs() <= 3, "{} {} {}", n(&calls[0]), n(&calls[1]), n(&calls[2]));
}
