//! Contour lines over a grid of values, WRITTEN FOR THIS LIBRARY: marching
//! squares with saddle handling, then the segments joined into polylines. Browser-free.
//!
//! THE ALGORITHM. For each level and each grid cell whose four corners are finite, a corner is
//! "above" when its value is `>= level`. The crossings lie on the cell edges whose two corners
//! differ, placed by linear interpolation between the corner values. A cell with two crossings
//! gives one segment; a SADDLE (diagonal corners above, the other two below) has four crossings
//! and the mean of the four corners decides which pairs join: a mean above the level joins the
//! two "above" corners' region (the segments cut off the "below" corners), else the segments cut
//! off the "above" corners. A cell with a non-finite corner gives nothing (the line stops at it).
//! Every crossing is identified by its GRID EDGE, which the two cells beside it share, so the
//! segments join into polylines exactly (no distance tolerance); a polyline that comes back to
//! its start is closed (its first point repeated at the end). Open polylines that meet at the
//! same point (a level passing exactly through a grid value) are joined afterwards.
//!
//! A level equal to grid values: those values count as above, so a plateau exactly at a level
//! draws nothing and a line through a grid point passes through that point.
//!
//! DIFFERENCE FROM .NET: the .NET library traces contours with CONREC (cells split into four
//! triangles at the cell centre), which gives other points along the same lines, and it joins
//! them with a tolerance; this library's lines are the marching-squares lines described here
//! (`Conrec::contour` keeps the .NET entry point and callback with these segments).

use std::collections::HashMap;

use super::ValueGrid;
use crate::{DataPoint, PlotterError};

/// One contour line (C# `ContourSeries.Contour`): a level and the points of a polyline in data
/// coordinates.
#[derive(Clone, Debug, PartialEq)]
pub struct ContourLine {
    /// The contour level (C# `ContourLevel`).
    pub level: f64,
    /// The index of the level in the list of levels the lines were made for.
    pub level_index: usize,
    /// The points, in order (a closed line repeats its first point at the end) (C# `Points`).
    pub points: Vec<DataPoint>,
    /// True when the line is a closed loop.
    pub closed: bool,
}

/// The CONREC entry point of the .NET library (C# static class `Conrec`), kept for parity of
/// names: [`Conrec::contour`] hands every segment to a callback.
#[derive(Clone, Copy, Debug)]
pub struct Conrec;

impl Conrec {
    /// Calls `renderer(x1, y1, x2, y2, level)` for every contour segment of `d` at the levels
    /// `z` (C# `Conrec.Contour(d, x, y, z, renderer)`): `x[i]` is the coordinate of `d[i, *]`,
    /// `y[j]` of `d[*, j]`. The segments are this library's marching-squares segments (see the
    /// module notes), not CONREC's triangles.
    pub fn contour(d: &ValueGrid, x: &[f64], y: &[f64], z: &[f64], mut renderer: impl FnMut(f64, f64, f64, f64, f64)) -> Result<(), PlotterError> {
        check_coordinates(d, x, y)?;
        for &level in z {
            for_each_segment(d, x, y, level, |a, b| {
                let (p, q) = (crossing(d, x, y, level, a), crossing(d, x, y, level, b));
                renderer(p.x, p.y, q.x, q.y, level);
            });
        }
        Ok(())
    }
}

/// Checks that there is one coordinate per grid column and row.
fn check_coordinates(d: &ValueGrid, x: &[f64], y: &[f64]) -> Result<(), PlotterError> {
    if x.len() != d.width() || y.len() != d.height() {
        return Err(PlotterError::new(format!(
            "a {} x {} grid needs {} x coordinates and {} y coordinates, but {} and {} were given (ContourSeries: column_coordinates are the x coordinates of the first index, row_coordinates the y coordinates of the second)",
            d.width(),
            d.height(),
            d.width(),
            d.height(),
            x.len(),
            y.len()
        )));
    }
    Ok(())
}

/// A grid edge: `(horizontal, i, j)` - horizontal edges run from `[i, j]` to `[i + 1, j]`,
/// vertical edges from `[i, j]` to `[i, j + 1]`.
type EdgeKey = (bool, usize, usize);

/// The crossing of a level on a grid edge (always interpolated from the lower corner, so the two
/// cells sharing the edge compute the same point).
fn crossing(d: &ValueGrid, x: &[f64], y: &[f64], level: f64, (horizontal, i, j): EdgeKey) -> DataPoint {
    let (i2, j2) = if horizontal { (i + 1, j) } else { (i, j + 1) };
    let (v0, v1) = (d[(i, j)], d[(i2, j2)]);
    let t = if v1 != v0 { ((level - v0) / (v1 - v0)).clamp(0.0, 1.0) } else { 0.5 };
    DataPoint::new(x[i] + t * (x[i2] - x[i]), y[j] + t * (y[j2] - y[j]))
}

/// Calls `f(edge, edge)` for every segment of one level (marching squares).
fn for_each_segment(d: &ValueGrid, _x: &[f64], _y: &[f64], level: f64, mut f: impl FnMut(EdgeKey, EdgeKey)) {
    if !level.is_finite() || d.width() < 2 || d.height() < 2 {
        return;
    }
    for i in 0..d.width() - 1 {
        for j in 0..d.height() - 1 {
            let (a, b, c, e) = (d[(i, j)], d[(i + 1, j)], d[(i + 1, j + 1)], d[(i, j + 1)]);
            if !(a.is_finite() && b.is_finite() && c.is_finite() && e.is_finite()) {
                continue;
            }
            let case = (a >= level) as u8 | ((b >= level) as u8) << 1 | ((c >= level) as u8) << 2 | ((e >= level) as u8) << 3;
            // The cell's edges: bottom a-b, right b-c, top d-c, left a-d.
            let bottom = (true, i, j);
            let right = (false, i + 1, j);
            let top = (true, i, j + 1);
            let left = (false, i, j);
            let centre_above = (a + b + c + e) * 0.25 >= level;
            match case {
                0 | 15 => {}
                1 | 14 => f(left, bottom),
                2 | 13 => f(bottom, right),
                3 | 12 => f(left, right),
                4 | 11 => f(right, top),
                6 | 9 => f(bottom, top),
                7 | 8 => f(left, top),
                5 => {
                    // a and c above.
                    if centre_above {
                        f(bottom, right);
                        f(top, left);
                    } else {
                        f(left, bottom);
                        f(right, top);
                    }
                }
                _ => {
                    // 10: b and d above.
                    if centre_above {
                        f(left, bottom);
                        f(right, top);
                    } else {
                        f(bottom, right);
                        f(top, left);
                    }
                }
            }
        }
    }
}

/// The contour lines of `data` at `levels` (C# `ContourSeries.CalculateContours`, as polylines):
/// `x[i]` is the x coordinate of `data[i, *]`, `y[j]` the y coordinate of `data[*, j]`. The
/// lines come level by level in the order of `levels`. An error says what is wrong with the
/// coordinates.
///
/// ```
/// use codebrix_plotter::utilities::{calculate_contour_lines, ValueGrid};
/// let xs: Vec<f64> = (0..21).map(|i| -2.0 + 0.2 * i as f64).collect();
/// let grid = ValueGrid::from_fn(21, 21, |i, j| xs[i] * xs[i] + xs[j] * xs[j]);
/// let lines = calculate_contour_lines(&grid, &xs, &xs, &[1.0]).unwrap();
/// assert_eq!(lines.len(), 1);
/// assert!(lines[0].closed);
/// assert!(lines[0].points.iter().all(|p| ((p.x * p.x + p.y * p.y).sqrt() - 1.0).abs() < 0.02));
/// ```
pub fn calculate_contour_lines(data: &ValueGrid, x: &[f64], y: &[f64], levels: &[f64]) -> Result<Vec<ContourLine>, PlotterError> {
    check_coordinates(data, x, y)?;
    let mut lines = Vec::new();
    let mut segments: Vec<(EdgeKey, EdgeKey)> = Vec::new();
    let mut ends: HashMap<EdgeKey, [usize; 2]> = HashMap::new();
    for (level_index, &level) in levels.iter().enumerate() {
        segments.clear();
        ends.clear();
        for_each_segment(data, x, y, level, |a, b| segments.push((a, b)));
        for (s, &(a, b)) in segments.iter().enumerate() {
            for k in [a, b] {
                let e = ends.entry(k).or_insert([usize::MAX, usize::MAX]);
                if e[0] == usize::MAX {
                    e[0] = s;
                } else {
                    e[1] = s;
                }
            }
        }
        let mut used = vec![false; segments.len()];
        let mut chains: Vec<(Vec<EdgeKey>, bool)> = Vec::new();
        // Open chains start at an edge that only one segment touches.
        for s in 0..segments.len() {
            if used[s] {
                continue;
            }
            let (a, b) = segments[s];
            let start = if ends[&a][1] == usize::MAX {
                Some(a)
            } else if ends[&b][1] == usize::MAX {
                Some(b)
            } else {
                None
            };
            if let Some(start) = start {
                chains.push((walk(&segments, &ends, &mut used, s, start), false));
            }
        }
        // The rest are closed loops.
        for s in 0..segments.len() {
            if !used[s] {
                let start = segments[s].0;
                chains.push((walk(&segments, &ends, &mut used, s, start), true));
            }
        }
        let mut level_lines: Vec<ContourLine> = chains
            .into_iter()
            .map(|(keys, closed)| {
                let mut points: Vec<DataPoint> = Vec::with_capacity(keys.len());
                for k in keys {
                    let p = crossing(data, x, y, level, k);
                    if points.last() != Some(&p) {
                        points.push(p);
                    }
                }
                ContourLine { level, level_index, points, closed }
            })
            .collect();
        join_touching(&mut level_lines);
        lines.extend(level_lines.into_iter().filter(|l| l.points.len() >= 2));
    }
    Ok(lines)
}

/// Walks a chain of segments from `start` (an end of segment `first`), marking them used; closed
/// loops end with their start edge again.
fn walk(segments: &[(EdgeKey, EdgeKey)], ends: &HashMap<EdgeKey, [usize; 2]>, used: &mut [bool], first: usize, start: EdgeKey) -> Vec<EdgeKey> {
    let mut keys = vec![start];
    let mut s = first;
    let mut at = start;
    loop {
        used[s] = true;
        let (a, b) = segments[s];
        let next_key = if a == at { b } else { a };
        keys.push(next_key);
        at = next_key;
        let pair = ends[&at];
        let next = if pair[0] != s { pair[0] } else { pair[1] };
        if next == usize::MAX || used[next] {
            break;
        }
        s = next;
    }
    keys
}

/// Joins open lines of one level whose ends are the same point (a level through a grid value
/// splits a line there); a joined line whose ends meet becomes closed.
fn join_touching(lines: &mut Vec<ContourLine>) {
    if lines.len() > 4000 {
        return;
    }
    let mut i = 0;
    while i < lines.len() {
        if lines[i].closed || lines[i].points.len() < 2 {
            i += 1;
            continue;
        }
        let mut merged = false;
        for j in (i + 1)..lines.len() {
            if lines[j].closed || lines[j].points.len() < 2 {
                continue;
            }
            let (a0, a1) = (lines[i].points[0], lines[i].points[lines[i].points.len() - 1]);
            let (b0, b1) = (lines[j].points[0], lines[j].points[lines[j].points.len() - 1]);
            if !(a1 == b0 || a1 == b1 || a0 == b1 || a0 == b0) {
                continue;
            }
            let other = std::mem::take(&mut lines[j].points);
            let points = &mut lines[i].points;
            if a1 == b0 {
                points.extend_from_slice(&other[1..]);
            } else if a1 == b1 {
                points.extend(other.iter().rev().skip(1));
            } else if a0 == b1 {
                let mut p = other;
                p.extend_from_slice(&points[1..]);
                *points = p;
            } else {
                let mut p: Vec<DataPoint> = other.into_iter().rev().collect();
                p.extend_from_slice(&points[1..]);
                *points = p;
            }
            lines.remove(j);
            merged = true;
            break;
        }
        if merged {
            let l = &mut lines[i];
            if l.points.len() > 2 && l.points.first() == l.points.last() {
                l.closed = true;
            }
        } else {
            i += 1;
        }
    }
}

/// The automatic contour levels between the smallest and largest value of the data (C#
/// `ContourSeries` with `ContourLevels` unset): the multiples of `step` from `min` to `max`;
/// with a NaN (or non-positive) `step` the step is a power of ten, a tenth of the largest power
/// of ten not above the range (observed: a range of 14.6 gives steps of 1, 118 of 10, 0.37 of
/// 0.01). The values are rounded to 12 significant digits (no 0.30000000000000004). No levels
/// for an empty or zero range, nor when there would be more than 100000.
///
/// ```
/// use codebrix_plotter::utilities::automatic_contour_levels;
/// assert_eq!(automatic_contour_levels(-0.25, 0.37, f64::NAN).len(), 63); // steps of 0.01
/// assert_eq!(automatic_contour_levels(-0.25, 1.37, f64::NAN), vec![-0.2, -0.1, 0.0, 0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 0.8, 0.9, 1.0, 1.1, 1.2, 1.3]);
/// assert_eq!(automatic_contour_levels(12.0, 130.0, 40.0), vec![40.0, 80.0, 120.0]);
/// ```
pub fn automatic_contour_levels(min: f64, max: f64, step: f64) -> Vec<f64> {
    if !min.is_finite() || !max.is_finite() || max <= min {
        return Vec::new();
    }
    let (step, power) = if step > 0.0 && step.is_finite() {
        (step, None)
    } else {
        let e = (max - min).log10().floor() as i32 - 1;
        (10f64.powi(e), Some(e))
    };
    let (k0, k1) = ((min / step).ceil(), (max / step).floor());
    if !(k0.is_finite() && k1.is_finite()) || k1 < k0 || k1 - k0 > 100_000.0 {
        return Vec::new();
    }
    (k0 as i64..=k1 as i64)
        .map(|k| match power {
            Some(e) if e < 0 => k as f64 / 10f64.powi(-e),
            Some(e) => k as f64 * 10f64.powi(e),
            None => tidy(k as f64 * step),
        })
        .collect()
}

/// A value rounded to 12 significant digits (0 stays 0, -0 becomes 0).
pub(crate) fn tidy(v: f64) -> f64 {
    if v == 0.0 || !v.is_finite() {
        return if v == 0.0 { 0.0 } else { v };
    }
    let p = 10f64.powi(11 - v.abs().log10().floor() as i32);
    if !p.is_finite() || p == 0.0 {
        return v;
    }
    let r = (v * p).round() / p;
    if r == 0.0 {
        0.0
    } else {
        r
    }
}
