//! The helper utilities of the .NET library that make sense in Rust (C# root namespace:
//! `ArrayBuilder`, `ArrayExtensions`, `ScreenPointHelper`, `StringHelper`,
//! `PlotterSizeExtensions`; `CodeBrix.Plotter.Utilities.Helpers`), written from their observed
//! behaviour (`out_helpers.txt`, through their public API).
//!
//! Not here, and why: `ComparerHelper` / `HashCodeBuilder` (Rust has closures in `sort_by` and
//! `#[derive(Hash)]`), `ReflectionPath` / `ListBuilder` / `TypeExtensions` (reflection binding is
//! replaced by filling the data directly), `StreamExtensions` / `BinaryReaderExtensions` /
//! `XmlWriterBase` / `Arrays` (the .NET library's own codecs and writers), `Helpers.Swap`
//! (`std::mem::swap`). `Conrec` and the decimator are in [`crate::utilities::Conrec`] and
//! [`crate::series::Decimator`].

use super::{format_composite, FormatArgument, ValueGrid};
use crate::{HorizontalAlignment, PlotterError, PlotterRect, PlotterSize, ScreenPoint, VerticalAlignment};

/// A value rounded to 15 significant digits (what the .NET array builder's decimal-exact steps
/// give: `CreateVector(0, 1, 0.1)` holds 0.3, not 0.30000000000000004).
fn round15(v: f64) -> f64 {
    if !v.is_finite() || v == 0.0 {
        return v;
    }
    format!("{v:.14e}").parse().unwrap_or(v)
}

/// Builders of value arrays (C# static class `ArrayBuilder`).
#[derive(Clone, Copy, Debug)]
pub struct ArrayBuilder;

impl ArrayBuilder {
    /// `n` values evenly from `x0` to `x1`, both included (C# `CreateVector(x0, x1, n)`). As a
    /// difference from C# (which gives `[NaN]`), one value is `[x0]`.
    ///
    /// ```
    /// use codebrix_plotter::utilities::ArrayBuilder;
    /// assert_eq!(ArrayBuilder::create_vector(0.0, 0.3, 4), vec![0.0, 0.1, 0.2, 0.3]);
    /// ```
    pub fn create_vector(x0: f64, x1: f64, n: usize) -> Vec<f64> {
        match n {
            0 => Vec::new(),
            1 => vec![x0],
            _ => (0..n).map(|i| round15(x0 + (x1 - x0) * i as f64 / (n - 1) as f64)).collect(),
        }
    }

    /// Values from `x0` in steps of `dx`, `round((x1 - x0) / dx) + 1` of them (half to even, as C#
    /// `CreateVector(x0, x1, dx)`; the last may pass `x1`: 0 to 1 by 0.35 ends at 1.05). An
    /// error for a step that does not lead from `x0` towards `x1` (C# throws) or is not finite.
    ///
    /// ```
    /// use codebrix_plotter::utilities::ArrayBuilder;
    /// assert_eq!(ArrayBuilder::create_vector_step(0.0, 1.0, 0.25).unwrap(), vec![0.0, 0.25, 0.5, 0.75, 1.0]);
    /// assert_eq!(ArrayBuilder::create_vector_step(0.0, 1.0, 0.1).unwrap()[3], 0.3);
    /// assert!(ArrayBuilder::create_vector_step(1.0, 0.0, 0.25).is_err());
    /// ```
    pub fn create_vector_step(x0: f64, x1: f64, dx: f64) -> Result<Vec<f64>, PlotterError> {
        let steps = ((x1 - x0) / dx).round_ties_even();
        if !steps.is_finite() || steps < 0.0 || !dx.is_finite() {
            return Err(PlotterError::new(format!("create_vector_step: a step of {dx} does not lead from {x0} to {x1}; give a step with the sign of x1 - x0")));
        }
        if steps > 1e8 {
            return Err(PlotterError::new(format!("create_vector_step: {steps} values from {x0} to {x1} by {dx} are too many; take a larger step")));
        }
        Ok((0..=steps as usize).map(|i| round15(x0 + i as f64 * dx)).collect())
    }

    /// `f(x[i], y[j])` at `[i, j]` (C# `Evaluate(f, x, y)`, a `double[x.Length, y.Length]`).
    pub fn evaluate(f: impl Fn(f64, f64) -> f64, x: &[f64], y: &[f64]) -> ValueGrid {
        ValueGrid::from_fn(x.len(), y.len(), |i, j| f(x[i], y[j]))
    }

    /// Sets every value of an array (C# `Fill(this double[], value)`).
    pub fn fill(array: &mut [f64], value: f64) {
        array.fill(value);
    }

    /// Sets every value of a grid (C# `Fill2D(this double[,], value)`).
    pub fn fill_2d(grid: &mut ValueGrid, value: f64) {
        grid.values_mut().fill(value);
    }
}

/// Minimum and maximum helpers (C# static class `ArrayExtensions`).
#[derive(Clone, Copy, Debug)]
pub struct ArrayExtensions;

impl ArrayExtensions {
    /// The largest value, `default_value` for none, NaN when any value is NaN (C#
    /// `MaxOrDefault`).
    pub fn max_or_default(values: impl IntoIterator<Item = f64>, default_value: f64) -> f64 {
        Self::fold_or_default(values, default_value, f64::max)
    }

    /// The smallest value, `default_value` for none, NaN when any value is NaN (C#
    /// `MinOrDefault`).
    pub fn min_or_default(values: impl IntoIterator<Item = f64>, default_value: f64) -> f64 {
        Self::fold_or_default(values, default_value, f64::min)
    }

    fn fold_or_default(values: impl IntoIterator<Item = f64>, default_value: f64, pick: fn(f64, f64) -> f64) -> f64 {
        let mut acc: Option<f64> = None;
        for v in values {
            if v.is_nan() {
                return f64::NAN;
            }
            acc = Some(acc.map_or(v, |a| pick(a, v)));
        }
        acc.unwrap_or(default_value)
    }

    /// The largest value of a grid, NaN values left out; `f64::MIN` for none (C# `Max2D`).
    pub fn max_2d(grid: &ValueGrid) -> f64 {
        grid.values().iter().fold(f64::MIN, |m, &v| if v > m { v } else { m })
    }

    /// The smallest value of a grid; `f64::MAX` for none (C# `Min2D(excludeNaN)`): NaN when a
    /// value is NaN, unless `exclude_nan` leaves those out.
    pub fn min_2d(grid: &ValueGrid, exclude_nan: bool) -> f64 {
        let mut m = f64::MAX;
        for &v in grid.values() {
            if v.is_nan() {
                if exclude_nan {
                    continue;
                }
                return f64::NAN;
            }
            m = m.min(v);
        }
        m
    }
}

/// Geometry of screen points (C# static class `ScreenPointHelper`).
#[derive(Clone, Copy, Debug)]
pub struct ScreenPointHelper;

impl ScreenPointHelper {
    /// The point of a polyline nearest to `point` (C# `FindNearestPointOnPolyline`). `None` for
    /// no points; the point itself for one (C# answers (0, 0) for both - a deliberate
    /// difference).
    pub fn find_nearest_point_on_polyline(point: ScreenPoint, points: &[ScreenPoint]) -> Option<ScreenPoint> {
        match points.len() {
            0 => None,
            1 => Some(points[0]),
            _ => {
                let mut best: Option<(ScreenPoint, f64)> = None;
                for w in points.windows(2) {
                    let p = Self::find_point_on_line(point, w[0], w[1]);
                    let d = (p.x - point.x).powi(2) + (p.y - point.y).powi(2);
                    if best.is_none_or(|(_, bd)| d < bd) {
                        best = Some((p, d));
                    }
                }
                best.map(|(p, _)| p)
            }
        }
    }

    /// The point of the segment `p1`-`p2` nearest to `p` (C# `FindPointOnLine`): the
    /// projection, held to the segment's ends; `p1` for a segment of no length.
    pub fn find_point_on_line(p: ScreenPoint, p1: ScreenPoint, p2: ScreenPoint) -> ScreenPoint {
        let u = Self::find_position_on_line(p, p1, p2);
        if u.is_nan() || u <= 0.0 {
            return p1;
        }
        if u >= 1.0 {
            return p2;
        }
        ScreenPoint::new(p1.x + u * (p2.x - p1.x), p1.y + u * (p2.y - p1.y))
    }

    /// Where the projection of `p` falls on the line through `p1` and `p2`, 0 at `p1` and 1 at
    /// `p2`, not held to the segment (C# `FindPositionOnLine`); NaN for a segment of no length.
    pub fn find_position_on_line(p: ScreenPoint, p1: ScreenPoint, p2: ScreenPoint) -> f64 {
        let (dx, dy) = (p2.x - p1.x, p2.y - p1.y);
        ((p.x - p1.x) * dx + (p.y - p1.y) * dy) / (dx * dx + dy * dy)
    }

    /// True when `p` lies inside the polygon (C# `IsPointInPolygon`; the crossing rule: points on
    /// the left and bottom edges count as inside, on the right and top edges as outside).
    pub fn is_point_in_polygon(p: ScreenPoint, polygon: &[ScreenPoint]) -> bool {
        let n = polygon.len();
        let mut inside = false;
        let mut j = n.wrapping_sub(1);
        for i in 0..n {
            let (a, b) = (polygon[i], polygon[j]);
            if (a.y > p.y) != (b.y > p.y) && p.x < (b.x - a.x) * (p.y - a.y) / (b.y - a.y) + a.x {
                inside = !inside;
            }
            j = i;
        }
        inside
    }

    /// The centroid of a polygon's area (C# `GetCentroid`); NaN coordinates for a polygon of no
    /// area (fewer than three points, or all on a line).
    pub fn get_centroid(points: &[ScreenPoint]) -> ScreenPoint {
        let n = points.len();
        let (mut a, mut cx, mut cy) = (0.0, 0.0, 0.0);
        for i in 0..n {
            let (p, q) = (points[i], points[(i + 1) % n]);
            let c = p.x * q.y - q.x * p.y;
            a += c;
            cx += (p.x + q.x) * c;
            cy += (p.y + q.y) * c;
        }
        a *= 0.5;
        if a == 0.0 {
            return ScreenPoint::new(f64::NAN, f64::NAN);
        }
        ScreenPoint::new(cx / (6.0 * a), cy / (6.0 * a))
    }

    /// The points of a polyline thinned so that consecutive kept points lie at least
    /// `minimum_distance` apart, the first and the last always kept (C# `ResamplePoints`).
    pub fn resample_points(points: &[ScreenPoint], minimum_distance: f64) -> Vec<ScreenPoint> {
        let Some((&first, rest)) = points.split_first() else { return Vec::new() };
        let mut out = vec![first];
        let d2 = minimum_distance * minimum_distance;
        if let Some((&last, middle)) = rest.split_last() {
            for &p in middle {
                let q = out[out.len() - 1];
                if (p.x - q.x).powi(2) + (p.y - q.y).powi(2) >= d2 {
                    out.push(p);
                }
            }
            out.push(last);
        }
        out
    }
}

/// Text helpers (C# static class `StringHelper`).
#[derive(Clone, Copy, Debug)]
pub struct StringHelper;

impl StringHelper {
    /// A composite format from a bare number format (C# `CreateValidFormatString`): empty gives
    /// `"{0}"`, a string holding `{` is kept, anything else becomes `"{0:" + it + "}"`.
    pub fn create_valid_format_string(input: &str) -> String {
        if input.is_empty() {
            "{0}".to_string()
        } else if input.contains('{') {
            input.to_string()
        } else {
            format!("{{0:{input}}}")
        }
    }

    /// The lines of a text, split at `"\r\n"` and `"\n"` (a lone `"\r"` does not split; an
    /// empty text is one empty line) (C# `SplitLines`).
    pub fn split_lines(text: &str) -> Vec<&str> {
        text.split('\n').map(|l| l.strip_suffix('\r').unwrap_or(l)).collect()
    }

    /// A composite format with arguments, invariant culture (C# `StringHelper.Format`; the item
    /// property paths of C# - reflection - are not supported: pass the values).
    pub fn format(format: &str, values: &[&dyn FormatArgument]) -> Result<String, PlotterError> {
        format_composite(format, values)
    }
}

/// Small numeric helpers (C# static class `CodeBrix.Plotter.Utilities.Helpers`; `Swap` is
/// `std::mem::swap`).
#[derive(Clone, Copy, Debug)]
pub struct Helpers;

impl Helpers {
    /// The value at `value` on the line through (x0, y0) and (x1, y1) (C# `LinearInterpolation`;
    /// NaN when x0 = x1).
    pub fn linear_interpolation(x0: f64, y0: f64, x1: f64, y1: f64, value: f64) -> f64 {
        y0 + (y1 - y0) * (value - x0) / (x1 - x0)
    }

    /// The first item whose projection is smallest (C# `ArgMin`; None for no items, where C#
    /// throws).
    pub fn arg_min<T, K: PartialOrd>(items: impl IntoIterator<Item = T>, projection: impl Fn(&T) -> K) -> Option<T> {
        let mut best: Option<(T, K)> = None;
        for item in items {
            let k = projection(&item);
            if best.as_ref().is_none_or(|(_, bk)| k < *bk) {
                best = Some((item, k));
            }
        }
        best.map(|(t, _)| t)
    }
}

/// The alignment fractions: 0 at the left / top, 1 at the right / bottom.
fn fractions(ha: HorizontalAlignment, va: VerticalAlignment) -> (f64, f64) {
    let fx = match ha {
        HorizontalAlignment::Left => 0.0,
        HorizontalAlignment::Center => 0.5,
        HorizontalAlignment::Right => 1.0,
    };
    let fy = match va {
        VerticalAlignment::Top => 0.0,
        VerticalAlignment::Middle => 0.5,
        VerticalAlignment::Bottom => 1.0,
    };
    (fx, fy)
}

impl PlotterSize {
    /// The corners of a text block of this size anchored at `origin` by the alignment and
    /// rotated by `angle` degrees about it (C# `PlotterSizeExtensions.GetPolygon`): top-left,
    /// top-right, bottom-right, bottom-left of the unrotated block.
    pub fn get_polygon(self, origin: ScreenPoint, angle: f64, ha: HorizontalAlignment, va: VerticalAlignment) -> [ScreenPoint; 4] {
        let (fx, fy) = fractions(ha, va);
        let (l, t) = (-fx * self.width, -fy * self.height);
        let (r, b) = (l + self.width, t + self.height);
        let (s, c) = angle.to_radians().sin_cos();
        let at = |x: f64, y: f64| ScreenPoint::new(origin.x + x * c - y * s, origin.y + x * s + y * c);
        [at(l, t), at(r, t), at(r, b), at(l, b)]
    }

    /// The bounding rectangle, relative to the anchor, of a text block of this size aligned and
    /// rotated by `angle` degrees about its anchor (C# `PlotterSizeExtensions.GetBounds`).
    ///
    /// ```
    /// use codebrix_plotter::{HorizontalAlignment, PlotterSize, VerticalAlignment};
    /// let r = PlotterSize::new(20.0, 10.0).get_bounds(0.0, HorizontalAlignment::Center, VerticalAlignment::Middle);
    /// assert_eq!((r.left, r.top, r.width, r.height), (-10.0, -5.0, 20.0, 10.0));
    /// ```
    pub fn get_bounds(self, angle: f64, ha: HorizontalAlignment, va: VerticalAlignment) -> PlotterRect {
        let p = self.get_polygon(ScreenPoint::new(0.0, 0.0), angle, ha, va);
        let (mut x0, mut y0, mut x1, mut y1) = (f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY);
        for q in p {
            x0 = x0.min(q.x);
            y0 = y0.min(q.y);
            x1 = x1.max(q.x);
            y1 = y1.max(q.y);
        }
        PlotterRect::new(x0, y0, x1 - x0, y1 - y0)
    }
}
