//! The helper utilities against the .NET library's outputs (observed,
//! `out_helpers.txt`, through the published package's public API).

use super::{ArrayBuilder, ArrayExtensions, Helpers, ScreenPointHelper, StringHelper, ValueGrid};
use crate::{HorizontalAlignment as H, PlotterSize, ScreenPoint, VerticalAlignment as V};

fn sp(x: f64, y: f64) -> ScreenPoint {
    ScreenPoint::new(x, y)
}

#[test]
fn the_array_builder_gives_the_dotnet_vectors() {
    assert_eq!(ArrayBuilder::create_vector(0.0, 1.0, 5), vec![0.0, 0.25, 0.5, 0.75, 1.0]);
    assert_eq!(ArrayBuilder::create_vector(0.0, 1.0, 1), vec![0.0], "(.NET: [NaN])");
    assert!(ArrayBuilder::create_vector(0.0, 1.0, 0).is_empty());
    assert_eq!(ArrayBuilder::create_vector(1.0, -1.0, 3), vec![1.0, 0.0, -1.0]);
    assert_eq!(ArrayBuilder::create_vector(0.0, 0.3, 4), vec![0.0, 0.1, 0.2, 0.3]);
    let v = |a, b, d| ArrayBuilder::create_vector_step(a, b, d).unwrap();
    assert_eq!(v(0.0, 1.0, 0.25), vec![0.0, 0.25, 0.5, 0.75, 1.0]);
    assert_eq!(v(0.0, 1.0, 0.3), vec![0.0, 0.3, 0.6, 0.9]);
    assert_eq!(v(0.0, 1.0, 0.4), vec![0.0, 0.4, 0.8]);
    assert_eq!(v(0.0, 1.0, 0.35), vec![0.0, 0.35, 0.7, 1.05]);
    assert!(ArrayBuilder::create_vector_step(1.0, 0.0, 0.25).is_err(), "(.NET: OverflowException)");
    assert_eq!(v(1.0, 0.0, -0.25), vec![1.0, 0.75, 0.5, 0.25, 0.0]);
    assert_eq!(v(0.0, 0.0, 0.1), vec![0.0]);
    assert_eq!(v(0.0, 1.0, 2.0), vec![0.0]);
    assert_eq!(v(0.0, 1.0, 0.1), vec![0.0, 0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 0.8, 0.9, 1.0]);
    let g = ArrayBuilder::evaluate(|x, y| x * 10.0 + y, &[1.0, 2.0, 3.0], &[0.5, 0.25]);
    assert_eq!((g.width(), g.height(), g[(2, 1)], g[(0, 0)]), (3, 2, 30.25, 10.5));
    let mut a = [0.0; 3];
    ArrayBuilder::fill(&mut a, 2.5);
    assert_eq!(a, [2.5; 3]);
    let mut g = ValueGrid::new(2, 2);
    ArrayBuilder::fill_2d(&mut g, -1.0);
    assert_eq!((g[(0, 0)], g[(1, 1)]), (-1.0, -1.0));
}

#[test]
fn the_array_extensions_treat_nan_as_dotnet_does() {
    assert_eq!(ArrayExtensions::max_or_default([], 9.0), 9.0);
    assert_eq!(ArrayExtensions::min_or_default([1.0, 3.0, 2.0], 9.0), 1.0);
    assert_eq!(ArrayExtensions::max_or_default([1.0, 3.0, 2.0], 9.0), 3.0);
    assert!(ArrayExtensions::max_or_default([f64::NAN, 1.0], 9.0).is_nan() && ArrayExtensions::min_or_default([1.0, f64::NAN], 9.0).is_nan());
    let m2 = ValueGrid::from_columns(vec![vec![1.0, f64::NAN], vec![-2.0, 5.0]]).unwrap();
    assert_eq!(ArrayExtensions::max_2d(&m2), 5.0);
    assert!(ArrayExtensions::min_2d(&m2, false).is_nan());
    assert_eq!(ArrayExtensions::min_2d(&m2, true), -2.0);
    let m4 = ValueGrid::from_columns(vec![vec![f64::NAN]]).unwrap();
    assert_eq!((ArrayExtensions::max_2d(&m4), ArrayExtensions::min_2d(&m4, true)), (f64::MIN, f64::MAX));
    let m5 = ValueGrid::new(0, 0);
    assert_eq!((ArrayExtensions::max_2d(&m5), ArrayExtensions::min_2d(&m5, false)), (f64::MIN, f64::MAX));
}

#[test]
fn the_screen_point_helpers_are_the_dotnet_ones() {
    let square = [sp(0.0, 0.0), sp(10.0, 0.0), sp(10.0, 10.0), sp(0.0, 10.0)];
    for (p, inside) in [((5.0, 5.0), true), ((15.0, 5.0), false), ((10.0, 5.0), false), ((0.0, 0.0), true), ((5.0, 0.0), true), ((5.0, 10.0), false), ((-1.0, 5.0), false)] {
        assert_eq!(ScreenPointHelper::is_point_in_polygon(sp(p.0, p.1), &square), inside, "{p:?}");
    }
    let tri = [sp(0.0, 0.0), sp(10.0, 0.0), sp(0.0, 10.0)];
    assert_eq!(ScreenPointHelper::get_centroid(&square), sp(5.0, 5.0));
    assert_eq!(ScreenPointHelper::get_centroid(&tri), sp(3.3333333333333335, 3.3333333333333335));
    assert!(ScreenPointHelper::get_centroid(&[sp(0.0, 0.0), sp(4.0, 0.0)]).x.is_nan());
    let concave = [sp(0.0, 0.0), sp(10.0, 0.0), sp(10.0, 10.0), sp(5.0, 2.0), sp(0.0, 10.0)];
    assert_eq!(ScreenPointHelper::get_centroid(&concave), sp(5.0, 3.4444444444444446));
    assert!(!ScreenPointHelper::is_point_in_polygon(sp(5.0, 5.0), &concave) && ScreenPointHelper::is_point_in_polygon(sp(5.0, 1.0), &concave));
    let (a, b) = (sp(0.0, 0.0), sp(10.0, 0.0));
    for (p, on, pos) in [((5.0, 5.0), (5.0, 0.0), 0.5), ((-5.0, 3.0), (0.0, 0.0), -0.5), ((15.0, -3.0), (10.0, 0.0), 1.5), ((5.0, 0.0), (5.0, 0.0), 0.5)] {
        assert_eq!(ScreenPointHelper::find_point_on_line(sp(p.0, p.1), a, b), sp(on.0, on.1));
        assert_eq!(ScreenPointHelper::find_position_on_line(sp(p.0, p.1), a, b), pos);
    }
    assert_eq!(ScreenPointHelper::find_point_on_line(sp(5.0, 5.0), sp(1.0, 1.0), sp(1.0, 1.0)), sp(1.0, 1.0));
    assert!(ScreenPointHelper::find_position_on_line(sp(5.0, 5.0), sp(1.0, 1.0), sp(1.0, 1.0)).is_nan());
    let pl = [sp(0.0, 0.0), sp(10.0, 0.0), sp(10.0, 10.0)];
    for (p, n) in [((5.0, 3.0), (5.0, 0.0)), ((12.0, 5.0), (10.0, 5.0)), ((20.0, 20.0), (10.0, 10.0)), ((-3.0, -3.0), (0.0, 0.0)), ((9.0, 1.0), (9.0, 0.0))] {
        assert_eq!(ScreenPointHelper::find_nearest_point_on_polyline(sp(p.0, p.1), &pl), Some(sp(n.0, n.1)), "{p:?}");
    }
    assert_eq!(ScreenPointHelper::find_nearest_point_on_polyline(sp(1.0, 1.0), &[sp(3.0, 3.0)]), Some(sp(3.0, 3.0)), "(.NET: (0, 0))");
    assert_eq!(ScreenPointHelper::find_nearest_point_on_polyline(sp(1.0, 1.0), &[]), None, "(.NET: (0, 0))");
    let rp = [sp(0.0, 0.0), sp(1.0, 0.0), sp(2.0, 0.0), sp(5.0, 0.0), sp(5.5, 0.0), sp(9.0, 0.0), sp(9.0, 3.0)];
    assert_eq!(ScreenPointHelper::resample_points(&rp, 0.0), rp.to_vec());
    assert_eq!(ScreenPointHelper::resample_points(&rp, 1.5), vec![sp(0.0, 0.0), sp(2.0, 0.0), sp(5.0, 0.0), sp(9.0, 0.0), sp(9.0, 3.0)]);
    assert_eq!(ScreenPointHelper::resample_points(&rp, 3.0), vec![sp(0.0, 0.0), sp(5.0, 0.0), sp(9.0, 0.0), sp(9.0, 3.0)]);
    assert_eq!(ScreenPointHelper::resample_points(&rp, 10.0), vec![sp(0.0, 0.0), sp(9.0, 3.0)]);
    assert!(ScreenPointHelper::resample_points(&[], 1.0).is_empty());
}

#[test]
fn the_string_and_number_helpers_are_the_dotnet_ones() {
    for (s, want) in [("", "{0}"), ("0.00", "{0:0.00}"), ("{0:0.00}", "{0:0.00}"), ("x={0}", "x={0}"), ("{0} and {1}", "{0} and {1}"), ("N2", "{0:N2}"), ("abc", "{0:abc}"), ("{", "{"), ("a{0}b", "a{0}b")] {
        assert_eq!(StringHelper::create_valid_format_string(s), want);
    }
    assert_eq!(StringHelper::split_lines("a\nb"), vec!["a", "b"]);
    assert_eq!(StringHelper::split_lines("a\r\nb"), vec!["a", "b"]);
    assert_eq!(StringHelper::split_lines("a\rb"), vec!["a\rb"]);
    assert_eq!(StringHelper::split_lines(""), vec![""]);
    assert_eq!(StringHelper::split_lines("a\n\nb\n"), vec!["a", "", "b", ""]);
    assert_eq!(StringHelper::format("{0}:{1:0.0}", &[&1.25, &2.5]).unwrap(), "1.25:2.5");
    assert_eq!(Helpers::linear_interpolation(0.0, 0.0, 10.0, 100.0, 2.5), 25.0);
    assert_eq!(Helpers::linear_interpolation(0.0, 0.0, 10.0, 100.0, -5.0), -50.0);
    assert!(Helpers::linear_interpolation(1.0, 5.0, 1.0, 9.0, 1.0).is_nan());
    assert_eq!(Helpers::linear_interpolation(0.0, 1.0, 2.0, 3.0, 2.0), 3.0);
    assert_eq!(Helpers::arg_min(["ccc", "a", "bb", "z"], |s| s.len()), Some("a"));
    assert_eq!(Helpers::arg_min(["bb", "aa", "c"], |s| -(s.len() as i64)), Some("bb"));
    assert_eq!(Helpers::arg_min(Vec::<&str>::new(), |s| s.len()), None);
}

#[test]
fn text_block_bounds_and_polygons_are_the_dotnet_ones() {
    let s = PlotterSize::new(20.0, 10.0);
    let o = sp(100.0, 50.0);
    let close = |a: ScreenPoint, b: (f64, f64)| (a.x - b.0).abs() < 1e-9 && (a.y - b.1).abs() < 1e-9;
    type Case = (f64, H, V, [f64; 4], [(f64, f64); 4]);
    let cases: [Case; 5] = [
        (0.0, H::Left, V::Top, [0.0, 0.0, 20.0, 10.0], [(100.0, 50.0), (120.0, 50.0), (120.0, 60.0), (100.0, 60.0)]),
        (0.0, H::Center, V::Middle, [-10.0, -5.0, 20.0, 10.0], [(90.0, 45.0), (110.0, 45.0), (110.0, 55.0), (90.0, 55.0)]),
        (90.0, H::Left, V::Top, [-10.0, 0.0, 10.000000000000002, 20.0], [(100.0, 50.0), (100.0, 70.0), (90.0, 70.0), (90.0, 50.0)]),
        (30.0, H::Right, V::Bottom, [-17.320508075688775, -18.660254037844386, 22.320508075688775, 18.660254037844386], [(87.67949192431122, 31.339745962155614), (105.0, 41.33974596215561), (100.0, 50.0), (82.67949192431122, 40.0)]),
        (-45.0, H::Center, V::Top, [-7.0710678118654755, -7.071067811865475, 21.213203435596427, 21.213203435596427], [(92.92893218813452, 57.071067811865476), (107.07106781186548, 42.928932188134524), (114.14213562373095, 50.0), (100.0, 64.14213562373095)]),
    ];
    for (angle, ha, va, bounds, poly) in cases {
        let r = s.get_bounds(angle, ha, va);
        for (got, want) in [r.left, r.top, r.width, r.height].iter().zip(bounds) {
            assert!((got - want).abs() < 1e-9, "{angle} {ha:?} {va:?}: {r:?}");
        }
        for (got, want) in s.get_polygon(o, angle, ha, va).iter().zip(poly) {
            assert!(close(*got, want), "{angle}: {got:?} vs {want:?}");
        }
    }
}
