//! Steps and ticks against the .NET library's `AxisUtilities` (observed,
//! `out_util.txt`) and the step rule.

use super::axis_ticks::{nice_ceil, nice_floor};
use super::*;

#[test]
fn minor_intervals_are_a_quarter_of_a_two_and_a_fifth_otherwise() {
    let rows = [
        (1.0, 0.2),
        (2.0, 0.5),
        (5.0, 1.0),
        (10.0, 2.0),
        (3.0, 0.6),
        (25.0, 5.0),
        (7.0, 1.4),
        (0.3, 0.06),
        (4.0, 0.8),
        (0.2, 0.05),
        (0.5, 0.1),
        (1.5, 0.3),
        (2.5, 0.5),
        (20.0, 5.0),
        (50.0, 10.0),
        (6.0, 1.2),
        (8.0, 1.6),
        (9.0, 1.8),
        (0.05, 0.01),
        (1e-7, 2e-8),
        (2e-7, 5e-8),
        (15.0, 3.0),
        (30.0, 6.0),
    ];
    for (major, minor) in rows {
        let got = AxisUtilities::calculate_minor_interval(major);
        assert!((got - minor).abs() <= minor * 1e-12, "{major}: {got} against {minor}");
    }
}

#[test]
fn tick_values_match_the_observed_ones() {
    let t = |a, b, s| AxisUtilities::create_tick_values(a, b, s, MAX_TICKS).unwrap();
    assert_eq!(t(0.0, 1.0, 0.2), vec![0.0, 0.2, 0.4, 0.6000000000000001, 0.8, 1.0]);
    assert_eq!(t(-0.1, 10.1, 2.0), vec![0.0, 2.0, 4.0, 6.0, 8.0, 10.0]);
    assert_eq!(t(0.0, 1.0000000000001, 0.2).len(), 6);
    assert_eq!(t(0.0, 0.9999999999999, 0.2).len(), 6, "an end a hair short still gets its tick");
    assert_eq!(t(1e-13, 1.0, 0.2)[0], 0.0);
    assert_eq!(t(-1e-10, 1.0, 0.2)[0], 0.0);
    assert_eq!(t(1000.097, 1000.403, 0.05), vec![1000.1, 1000.15, 1000.2, 1000.25, 1000.3000000000001, 1000.35, 1000.4]);
    assert_eq!(t(0.0, 1.0, 0.3), vec![0.0, 0.3, 0.6, 0.8999999999999999]);
    assert_eq!(t(5.0, 1.0, 1.0), vec![5.0, 4.0, 3.0, 2.0, 1.0]);
    assert!(AxisUtilities::create_tick_values(0.0, 10.0, 0.0, MAX_TICKS).is_err());
    // More multiples than max_ticks: every k-th, over the whole range (C# gives 0..9 here).
    assert_eq!(AxisUtilities::create_tick_values(0.0, 100.0, 1.0, 10).unwrap(), (0..10).map(|i| 11.0 * i as f64).collect::<Vec<_>>());
    assert_eq!(AxisUtilities::filter_redundant_minor_ticks(&[0.0, 1.0, 2.0], &[0.0, 0.5, 1.0, 1.5, 2.0000000001, 2.5]), vec![0.5, 1.5, 2.5]);
}

#[test]
fn a_tick_a_rounding_error_away_from_zero_is_zero() {
    // 0.1 steps from -0.3: -0.3 + 3 * 0.1 is 5.55e-17 in floating point; it is written as 0.
    let v = AxisUtilities::create_tick_values(-0.30000000000000004 + 1e-17, 0.3, 0.1, MAX_TICKS).unwrap();
    assert!(v.contains(&0.0));
    assert!(v.iter().all(|x| x.is_sign_positive() || *x < 0.0), "no -0.0");
    let v = AxisUtilities::create_tick_values(-1.0, 1.0, 0.5, MAX_TICKS).unwrap();
    assert!(v[2] == 0.0 && v[2].is_sign_positive());
}

#[test]
fn nice_numbers() {
    assert_eq!(nice_ceil(1.124), 2.0);
    assert_eq!(nice_ceil(0.2205), 0.5);
    assert_eq!(nice_ceil(17.41), 20.0);
    assert_eq!(nice_ceil(5.366), 10.0);
    assert_eq!(nice_ceil(0.0155), 0.02);
    assert_eq!(nice_ceil(2.0), 2.0);
    assert_eq!(nice_ceil(1e-5 * 4.4), 5e-5);
    assert_eq!(nice_floor(51.0), 50.0);
    assert_eq!(nice_floor(10.2), 10.0);
    assert_eq!(nice_floor(2.04), 2.0);
    assert_eq!(nice_floor(1.0), 1.0);
    assert_eq!(nice_floor(9.99), 5.0);
}

#[test]
fn the_tick_count_is_capped_by_thinning_over_the_whole_range() {
    // 10201 multiples of 0.001 in -0.1..10.1: every 11th (0.011 apart), from -0.099 to the end.
    let v = AxisUtilities::create_tick_values(-0.1, 10.1, 0.001, MAX_TICKS).unwrap();
    assert!(v.len() <= MAX_TICKS && v.len() > 900, "{}", v.len());
    assert!(v[0] >= -0.1 - 1e-12 && *v.last().unwrap() > 10.0, "{} .. {}", v[0], v.last().unwrap());
    // A step tiny against the range neither panics nor allocates beyond the cap.
    let v = AxisUtilities::create_tick_values(0.0, 1e5, 1e-16, 1000).unwrap();
    assert!(v.len() <= 1000 && !v.is_empty());
    let v = AxisUtilities::create_tick_values(-1e308, 1e308, 1e-300, 1000).unwrap();
    assert!(v.len() <= 1000);
    // An axis with an explicit step far too small for its range still draws, labelled to its end.
    let mut m = crate::PlotModel::new();
    let mut x = super::LinearAxis::new(super::AxisPosition::Bottom);
    x.major_step = 1e-15;
    m.axes.push(x);
    m.axes.push(super::LinearAxis::new(super::AxisPosition::Left));
    m.series.push(crate::series::LineSeries::from_points([crate::DataPoint::new(0.0, 0.0), crate::DataPoint::new(1e5, 1.0)]));
    m.update(true);
    let mut rc = crate::rendering::RecordingRenderContext::new();
    m.render(&mut rc, crate::PlotterRect::new(0.0, 0.0, 600.0, 400.0));
    assert!(m.get_last_plot_error().is_none());
}
