//! The interpolation algorithms against the .NET library's spline points (observed,
//! `out_smooth.txt`), to 1e-9.

use super::tests_observed_points::OBSERVED_SPLINES;
use super::*;
use crate::{DataPoint, ScreenPoint};

fn algorithm(name: &str) -> InterpolationAlgorithmRef {
    match name {
        "CanonicalSpline" => InterpolationAlgorithms::canonical_spline(),
        "CatmullRomSpline" => InterpolationAlgorithms::catmull_rom_spline(),
        "UniformCatmullRomSpline" => InterpolationAlgorithms::uniform_catmull_rom_spline(),
        "ChordalCatmullRomSpline" => InterpolationAlgorithms::chordal_catmull_rom_spline(),
        "Canonical0.2" => std::rc::Rc::new(CanonicalSpline::new(0.2)),
        "CatmullRom0.25" => std::rc::Rc::new(CatmullRomSpline::new(0.25)),
        other => panic!("no algorithm {other}"),
    }
}

fn input(case: &str) -> (Vec<(f64, f64)>, bool, f64) {
    let five = vec![(0.0, 0.0), (1.0, 3.0), (2.0, 1.0), (3.5, 4.0), (4.0, 2.0)];
    match case {
        "data tol=0.5 closed=False" => (five, false, 0.5),
        "data tol=0.5 closed=True" => (five, true, 0.5),
        "data tol=0.1 closed=False" => (five, false, 0.1),
        "data tol=0.1 closed=True" => (five, true, 0.1),
        "screen tol=0.25" => (vec![(10.0, 100.0), (60.0, 20.0), (110.0, 80.0), (200.0, 10.0), (210.0, 90.0)], false, 0.25),
        "two points" => (vec![(0.0, 0.0), (1.0, 1.0)], false, 0.1),
        "duplicate" => (vec![(0.0, 0.0), (1.0, 1.0), (1.0, 1.0), (2.0, 0.0)], false, 0.1),
        other => panic!("no input {other}"),
    }
}

fn close(a: (f64, f64), b: (f64, f64)) -> bool {
    (a.0 - b.0).abs() < 1e-9 && (a.1 - b.1).abs() < 1e-9
}

#[test]
fn the_splines_are_the_dotnet_librarys_points_with_both_ends() {
    let mut checked = 0;
    for (name, case, n, all, points) in OBSERVED_SPLINES {
        let alg = algorithm(name);
        let (pts, closed, tol) = input(case);
        let ours: Vec<(f64, f64)> = if case.starts_with("screen") {
            let screen: Vec<ScreenPoint> = pts.iter().map(|&(x, y)| ScreenPoint::new(x, y)).collect();
            let mut out = Vec::new();
            alg.create_spline_screen(&screen, closed, tol, &mut out);
            out.iter().map(|p| (p.x, p.y)).collect()
        } else {
            let data: Vec<DataPoint> = pts.iter().map(|&(x, y)| DataPoint::new(x, y)).collect();
            alg.create_spline(&data, closed, tol).iter().map(|p| (p.x, p.y)).collect()
        };
        // DIFFERENCES FROM .NET: the canonical spline starts at the first point (.NET leaves it
        // out); a Catmull-Rom spline ends at its end point (.NET can stop a step short).
        let start = usize::from(name.starts_with("Canonical"));
        assert!(close(ours[0], pts[0]), "{name} {case}: starts at the first point, not {:?}", ours[0]);
        let extra = ours.len() as i64 - *n as i64 - start as i64;
        assert!(extra == 0 || extra == 1, "{name} {case}: {} points against {n}", ours.len());
        let end = if closed { pts[0] } else { *pts.last().unwrap() };
        assert!(close(*ours.last().unwrap(), end), "{name} {case}: ends at the end point, not {:?}", ours.last());
        let body = &ours[start..ours.len() - extra as usize];
        if *all {
            assert_eq!(body.len(), points.len());
            for (i, (a, b)) in body.iter().zip(points.iter()).enumerate() {
                assert!(close(*a, *b), "{name} {case} point {i}: {a:?} against {b:?}");
            }
        } else {
            for (a, b) in body[..3].iter().zip(&points[..3]) {
                assert!(close(*a, *b), "{name} {case} head: {a:?} against {b:?}");
            }
            for (a, b) in body[body.len() - 3..].iter().zip(&points[3..]) {
                assert!(close(*a, *b), "{name} {case} tail: {a:?} against {b:?}");
            }
        }
        checked += 1;
    }
    assert_eq!(checked, 42);
}

#[test]
fn a_smoothed_line_is_drawn_through_its_points() {
    let mut m = super::tests_line::fixed(0.0, 4.0, 0.0, 4.0);
    m.series.push(LineSeries { interpolation_algorithm: Some(InterpolationAlgorithms::canonical_spline()), ..super::tests_line::line(&[0.0, 0.0, 1.0, 3.0, 2.0, 1.0, 3.5, 4.0, 4.0, 2.0]) });
    let calls = super::tests_format::record(&mut m, 300.0, 200.0);
    let line = super::tests_line::series_calls(&calls).into_iter().find(|c| c.starts_with("Line")).unwrap();
    // Observed: 230 points (after the minimum segment length) from (26.246,166.5202); this curve
    // starts at the first point itself, (26.2,166.6), and keeps about as many.
    let n: i64 = line.split(' ').nth(1).unwrap().trim_start_matches("n=").parse().unwrap();
    assert!(line.starts_with("Line n=") && line.contains(" (26.2,166.6) ") && (n - 230).abs() <= 3, "{}", &line[..80]);
    assert!(line.contains("(288.4,90.9) stroke=#FF4E9A06 t=2 Automatic solid Bevel"), "ends at the last point");
}
