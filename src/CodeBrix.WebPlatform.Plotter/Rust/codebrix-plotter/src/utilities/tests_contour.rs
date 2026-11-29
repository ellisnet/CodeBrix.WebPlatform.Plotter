//! The contour tracer on analytic fields: circles, saddles, plateaus, NaN cells, levels on grid
//! values; the automatic levels against what the .NET library was observed to choose
//! (`out_contour.txt`, `out_round2.txt`).

use super::*;
use crate::DataPoint;

fn axis(from: f64, step: f64, n: usize) -> Vec<f64> {
    (0..n).map(|i| from + step * i as f64).collect()
}

fn circle_grid() -> (ValueGrid, Vec<f64>) {
    let xs = axis(-2.0, 0.1, 41);
    (ValueGrid::from_fn(41, 41, |i, j| xs[i] * xs[i] + xs[j] * xs[j]), xs)
}

#[test]
fn circles_become_one_closed_line_per_level_on_the_true_circle() {
    let (g, xs) = circle_grid();
    let lines = calculate_contour_lines(&g, &xs, &xs, &[0.25, 1.0, 2.25, 3.0]).unwrap();
    assert_eq!(lines.len(), 4);
    for (k, (l, r)) in lines.iter().zip([0.5f64, 1.0, 1.5, 3f64.sqrt()]).enumerate() {
        assert_eq!(l.level_index, k);
        assert!(l.closed, "level {} closed", l.level);
        assert_eq!(l.points.first(), l.points.last());
        assert!(l.points.len() > 12);
        for p in &l.points {
            let d = (p.x * p.x + p.y * p.y).sqrt() - r;
            assert!(d.abs() < 0.01, "point {p:?} is {d} off the circle of radius {r}");
        }
        // No repeated consecutive points.
        assert!(l.points.windows(2).all(|w| w[0] != w[1]));
    }
}

#[test]
fn a_circle_cut_by_the_grid_edge_is_an_open_line_ending_on_the_edge() {
    let (g, xs) = circle_grid();
    let lines = calculate_contour_lines(&g, &xs, &xs, &[5.0]).unwrap();
    // Radius sqrt(5) > 2: four arcs in the corners, each open, ending on the grid's border.
    assert_eq!(lines.len(), 4);
    for l in &lines {
        assert!(!l.closed);
        for p in [l.points[0], *l.points.last().unwrap()] {
            assert!((p.x.abs() - 2.0).abs() < 1e-12 || (p.y.abs() - 2.0).abs() < 1e-12, "{p:?} on the border");
        }
    }
}

#[test]
fn a_saddle_cell_is_decided_by_the_mean_of_its_corners() {
    // a = [0,0] = 1, b = [1,0] = 0, c = [1,1] = 1, d = [0,1] = 0 (mean 0.5).
    let g = ValueGrid::from_columns(vec![vec![1.0, 0.0], vec![0.0, 1.0]]).unwrap();
    let xy = [0.0, 1.0];
    let near = |l: &ContourLine, c: DataPoint| l.points.iter().all(|p| (p.x - c.x).abs() <= 0.5 + 1e-12 && (p.y - c.y).abs() <= 0.5 + 1e-12);
    // Mean above the level: the two high corners are joined; the lines cut off the low corners b and d.
    let lines = calculate_contour_lines(&g, &xy, &xy, &[0.5]).unwrap();
    assert_eq!(lines.len(), 2);
    assert!(lines.iter().any(|l| near(l, DataPoint::new(1.0, 0.0))) && lines.iter().any(|l| near(l, DataPoint::new(0.0, 1.0))));
    // Mean below: the lines cut off the high corners a and c.
    let lines = calculate_contour_lines(&g, &xy, &xy, &[0.6]).unwrap();
    assert_eq!(lines.len(), 2);
    assert!(lines.iter().any(|l| near(l, DataPoint::new(0.0, 0.0))) && lines.iter().any(|l| near(l, DataPoint::new(1.0, 1.0))));
}

#[test]
fn the_zero_lines_of_x_times_y_lie_on_the_axes() {
    let c = [-0.75, -0.25, 0.25, 0.75];
    let g = ValueGrid::from_fn(4, 4, |i, j| c[i] * c[j]);
    let lines = calculate_contour_lines(&g, &c, &c, &[0.0]).unwrap();
    assert_eq!(lines.len(), 2, "{lines:?}");
    for l in &lines {
        assert!(!l.closed);
        assert!(l.points.iter().all(|p| p.x.abs() < 1e-12 || p.y.abs() < 1e-12), "{l:?}");
    }
}

#[test]
fn a_plateau_has_no_contour_and_a_level_on_one_peak_value_draws_nothing() {
    let xy = axis(0.0, 1.0, 3);
    let flat = ValueGrid::from_fn(3, 3, |_, _| 1.0);
    for level in [0.5, 1.0, 1.5] {
        assert!(calculate_contour_lines(&flat, &xy, &xy, &[level]).unwrap().is_empty());
    }
    let peak = ValueGrid::from_fn(3, 3, |i, j| -((i as f64 - 1.0).abs() + (j as f64 - 1.0).abs()));
    assert!(calculate_contour_lines(&peak, &xy, &xy, &[0.0]).unwrap().is_empty());
    assert_eq!(calculate_contour_lines(&peak, &xy, &xy, &[-0.5]).unwrap().len(), 1);
}

#[test]
fn a_level_on_grid_values_runs_through_those_grid_points() {
    // A ramp along x: the level 1 is the column x = 1, one straight open line.
    let xs = axis(0.0, 1.0, 3);
    let ys = axis(0.0, 1.0, 5);
    let g = ValueGrid::from_fn(3, 5, |i, _| i as f64);
    let lines = calculate_contour_lines(&g, &xs, &ys, &[1.0]).unwrap();
    assert_eq!(lines.len(), 1);
    let l = &lines[0];
    assert!(!l.closed);
    assert!(l.points.iter().all(|p| p.x == 1.0));
    let mut ys_seen: Vec<f64> = l.points.iter().map(|p| p.y).collect();
    ys_seen.sort_by(f64::total_cmp);
    assert_eq!(ys_seen, ys);
    // A diamond through grid points is one closed line.
    let c = axis(-2.0, 1.0, 5);
    let d = ValueGrid::from_fn(5, 5, |i, j| c[i].abs() + c[j].abs());
    let lines = calculate_contour_lines(&d, &c, &c, &[1.0]).unwrap();
    assert_eq!(lines.len(), 1, "{lines:?}");
    assert!(lines[0].closed);
    assert!(lines[0].points.iter().all(|p| (p.x.abs() + p.y.abs() - 1.0).abs() < 1e-12));
}

#[test]
fn nan_cells_stop_the_line() {
    let (mut g, xs) = circle_grid();
    // A NaN on the circle of radius 1 at (1, 0): grid index 30, 20.
    g.set(30, 20, f64::NAN);
    let lines = calculate_contour_lines(&g, &xs, &xs, &[1.0]).unwrap();
    assert_eq!(lines.len(), 1);
    let l = &lines[0];
    assert!(!l.closed, "the loop is cut open at the NaN");
    // No point inside the four cells around the NaN (x 0.9..1.1, y -0.1..0.1).
    assert!(l.points.iter().all(|p| !(p.x > 0.9 + 1e-9 && p.x < 1.1 - 1e-9 && p.y > -0.1 + 1e-9 && p.y < 0.1 - 1e-9)));
    // Infinite values are skipped the same way and never produce NaN points.
    g.set(30, 20, f64::INFINITY);
    let lines = calculate_contour_lines(&g, &xs, &xs, &[1.0]).unwrap();
    assert!(lines.iter().all(|l| l.points.iter().all(|p| p.x.is_finite() && p.y.is_finite())));
}

#[test]
fn the_coordinates_must_match_the_grid_and_conrec_hands_over_every_segment() {
    let g = ValueGrid::from_fn(3, 4, |i, j| (i + 2 * j) as f64);
    let e = calculate_contour_lines(&g, &axis(0.0, 1.0, 4), &axis(0.0, 1.0, 3), &[1.0]).unwrap_err();
    assert!(e.message().contains("3 x 4 grid"), "{}", e.message());
    let (xs, ys) = (axis(10.0, 1.0, 3), axis(0.0, 1.0, 4));
    let mut segments = Vec::new();
    Conrec::contour(&g, &xs, &ys, &[0.5, 3.5], |x1, y1, x2, y2, z| segments.push((x1, y1, x2, y2, z))).unwrap();
    assert!(segments.iter().any(|s| s.4 == 0.5) && segments.iter().any(|s| s.4 == 3.5));
    // x comes from the first index (observed in .NET: the column coordinates are the x).
    assert!(segments.iter().all(|s| (10.0..=12.0).contains(&s.0) && (0.0..=3.0).contains(&s.1)));
    let joined = calculate_contour_lines(&g, &xs, &ys, &[0.5, 3.5]).unwrap();
    assert_eq!(joined.len(), 2);
}

#[test]
fn automatic_levels_use_a_tenth_of_the_power_of_ten_of_the_range() {
    // Observed .NET steps: 0..1 -> 0.1, 12..130 -> 10, -6.5..8.1 -> 1, 0..0.37 -> 0.01, 0..18 -> 1.
    assert_eq!(automatic_contour_levels(0.0, 1.0, f64::NAN), vec![0.0, 0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 0.8, 0.9, 1.0]);
    assert_eq!(automatic_contour_levels(12.0, 130.0, f64::NAN), (2..=13).map(|k| k as f64 * 10.0).collect::<Vec<_>>());
    assert_eq!(automatic_contour_levels(-6.5480756, 8.1062505, f64::NAN), (-6..=8).map(f64::from).collect::<Vec<_>>());
    let small = automatic_contour_levels(0.0, 0.37, f64::NAN);
    assert_eq!((small.len(), small[3], small[37]), (38, 0.03, 0.37));
    assert_eq!(automatic_contour_levels(0.0, 18.0, f64::NAN).len(), 19);
    // An explicit step: its multiples (observed: 12..130 step 39.33 -> 39.33, 78.67, 118).
    let l = automatic_contour_levels(12.0, 130.0, 118.0 / 3.0);
    assert_eq!(l.len(), 3);
    assert!((l[0] - 39.3333333333).abs() < 1e-9 && (l[2] - 118.0).abs() < 1e-9);
    assert_eq!(automatic_contour_levels(-8.0, 8.0, 16.0 / 3.0)[1], 0.0);
    assert_eq!(automatic_contour_levels(0.0, 18.0, 2.5), vec![0.0, 2.5, 5.0, 7.5, 10.0, 12.5, 15.0, 17.5]);
    assert_eq!(automatic_contour_levels(0.0, 1.0, 0.1)[3], 0.3, "rounded to 12 significant digits");
    // No range, no levels.
    assert!(automatic_contour_levels(1.0, 1.0, f64::NAN).is_empty());
    assert!(automatic_contour_levels(f64::NAN, 1.0, f64::NAN).is_empty());
    assert!(automatic_contour_levels(0.0, 1.0, 1e-9).is_empty(), "more than 100000 levels");
}

#[test]
fn tidy_rounds_to_twelve_significant_digits() {
    assert_eq!(tidy(0.1 + 0.2), 0.3);
    assert_eq!(tidy(-0.0), 0.0);
    assert_eq!(tidy(123456.789), 123456.789);
    assert_eq!(tidy(1e-300), 1e-300);
}
