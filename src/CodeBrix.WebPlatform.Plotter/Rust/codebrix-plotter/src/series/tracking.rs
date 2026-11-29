//! What the point series share for the tracker, hit-testing and drawing large data: the nearest
//! point and the nearest point on a line, the tracker text (C# `StringHelper.Format` with the
//! series' item), and the binary search for the visible x-window (C#
//! `XYAxisSeries.FindWindowStartIndex`). Observed in the .NET library
//! (`out_tracker.txt`, `out_cull.txt`).
//!
//! PUBLIC for a SERIES OF YOUR OWN: the tracker text with numbered AND named placeholders
//! ([`format_item`]), the axis-title fall-back ([`axis_title_or`]), the tracker result
//! ([`hit_result`]), the nearest-point searches and the visible-window helpers are the ones the
//! library's series use.
//!
//! ```
//! use codebrix_plotter::series::tracking::{format_item, nearest_index};
//! use codebrix_plotter::ScreenPoint;
//!
//! // An item with members of its own: named placeholders take them, numbered ones the arguments.
//! let (x, y, weight) = (2.5, 7.0, 0.25);
//! let text = format_item("{0}: {X:0.0}, {Y} weighs {Weight:P0}", &[&"Probe"], &[("X", &x), ("Y", &y), ("Weight", &weight)]).unwrap();
//! assert_eq!(text, "Probe: 2.5, 7 weighs 25 %");
//! // An unknown name is an error that names it.
//! assert!(format_item("{Size}", &[], &[("X", &x)]).unwrap_err().message().contains("Size"));
//!
//! // The nearest of some screen points (index, squared distance).
//! let points = [ScreenPoint::new(0.0, 0.0), ScreenPoint::new(10.0, 0.0), ScreenPoint::new(20.0, 0.0)];
//! let (i, d2) = nearest_index(points.iter().copied().enumerate(), ScreenPoint::new(12.0, 1.0)).unwrap();
//! assert_eq!((i, d2), (1, 5.0));
//! ```

use crate::axes::Axis;
use crate::model::{PlotContext, TrackerHitResult};
use crate::utilities::{format_composite, FormatArgument};
use crate::{DataPoint, PlotterError, ScreenPoint};

/// The index of the LAST item whose x is at most `target_x`, by binary search over items sorted
/// by x (C# `XYAxisSeries.FindWindowStartIndex(items, xgetter, targetX, initialGuess)`); 0 when
/// none is. Items whose x is NaN (undefined points) are stepped over. `initial_guess` is where the
/// search looks first (the index found for the previous frame is a good guess while panning); it
/// changes only the speed, never the answer.
pub fn find_window_start_index<T>(items: &[T], x_of: impl Fn(&T) -> f64, target_x: f64, initial_guess: usize) -> usize {
    let n = items.len();
    if n == 0 {
        return 0;
    }
    let p = first_beyond(items, &x_of, target_x, 0, initial_guess);
    (0..p).rev().find(|&j| !x_of(&items[j]).is_nan()).unwrap_or(0)
}

/// The first index `i >= from` from which every defined x is beyond `target` (binary search; the
/// x of an index is the first defined x at or after it, infinite after the last). An undefined
/// probe looks ahead only as far as the search's upper end (what lies beyond it is known to be
/// beyond the target), so a long run of undefined points costs no more than the run's part of the
/// remaining range.
fn first_beyond<T>(items: &[T], x_of: &impl Fn(&T) -> f64, target: f64, from: usize, guess: usize) -> usize {
    let n = items.len();
    // The first defined x in [i, end), or infinity (= beyond) when there is none.
    let f = |i: usize, end: usize| (i..end).map(|j| x_of(&items[j])).find(|x| !x.is_nan()).unwrap_or(f64::INFINITY);
    let (mut lo, mut hi) = (from, n);
    if guess >= from && guess < n {
        if f(guess, n) <= target {
            lo = guess + 1;
        } else {
            hi = guess;
        }
    }
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        if f(mid, hi) <= target {
            lo = mid + 1;
        } else {
            hi = mid;
        }
    }
    lo
}

/// Where the items with a defined x begin and end, for the item count it was found for (see
/// [`defined_extent`]): a series keeps one from its update so that drawing and the tracker never
/// walk an undefined head or tail (a preallocated, partly filled buffer of a live plot).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DefinedExtent {
    /// The first item with a defined x (the count when none has).
    pub start: usize,
    /// One past the last item with a defined x.
    pub end: usize,
    /// The item count this was found for.
    pub len: usize,
}

impl DefinedExtent {
    /// The range to search in items of length `len`: the defined extent when it was found for
    /// that many items, else everything (the items changed since).
    pub fn range(&self, len: usize) -> std::ops::Range<usize> {
        if self.len == len && self.start <= self.end && self.end <= len {
            self.start..self.end
        } else {
            0..len
        }
    }
}

/// The extent of the items whose x is defined (not NaN): walks the undefined head and tail only.
pub fn defined_extent<T>(items: &[T], x_of: impl Fn(&T) -> f64) -> DefinedExtent {
    let n = items.len();
    let start = items.iter().position(|it| !x_of(it).is_nan()).unwrap_or(n);
    let end = if start == n { n } else { items.iter().rposition(|it| !x_of(it).is_nan()).map_or(n, |i| i + 1) };
    DefinedExtent { start: start.min(end), end, len: n }
}

/// True when the defined x values never decrease (the condition for culling to the x-window).
pub fn is_x_monotonic<T>(items: &[T], x_of: impl Fn(&T) -> f64) -> bool {
    let mut last = f64::NEG_INFINITY;
    for it in items {
        let x = x_of(it);
        if x.is_nan() {
            continue;
        }
        if x < last {
            return false;
        }
        last = x;
    }
    true
}

/// What [`point_extent_and_monotonic`] finds in one pass over a series' points.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PointExtent {
    /// The smallest x of the points whose x and y are both finite (NaN when there is none).
    pub min_x: f64,
    /// The largest such x.
    pub max_x: f64,
    /// The smallest such y.
    pub min_y: f64,
    /// The largest such y.
    pub max_y: f64,
    /// True when the defined (not NaN) x values never decrease ([`is_x_monotonic`]).
    pub x_monotonic: bool,
}

/// The data extent of points (what `SeriesCommon::set_data_extent_from_points` finds) and whether
/// their x values never decrease ([`is_x_monotonic`]), in ONE pass instead of two - for a series
/// of your own whose `update_max_min` runs every frame of a live plot. The same values as the two
/// separate passes (where the smallest or largest value is a zero met with both signs, the zero's
/// sign may differ, as `f64::min` leaves it open).
pub fn point_extent_and_monotonic(points: &[DataPoint]) -> PointExtent {
    // Plain comparisons from +/- infinity (the values compared are finite, so no NaN rule is needed in the
    // loop - cheaper than f64::min / max, notably in WebAssembly); no finite point leaves NaN, as before.
    let (mut min_x, mut max_x, mut min_y, mut max_y) = (f64::INFINITY, f64::NEG_INFINITY, f64::INFINITY, f64::NEG_INFINITY);
    let mut last = f64::NEG_INFINITY;
    let mut x_monotonic = true;
    let mut any = false;
    for p in points {
        let (x, y) = (p.x, p.y);
        if !x.is_nan() {
            x_monotonic &= x >= last;
            last = x;
        }
        if x.is_finite() && y.is_finite() {
            any = true;
            if x < min_x {
                min_x = x;
            }
            if x > max_x {
                max_x = x;
            }
            if y < min_y {
                min_y = y;
            }
            if y > max_y {
                max_y = y;
            }
        }
    }
    if !any {
        return PointExtent { min_x: f64::NAN, max_x: f64::NAN, min_y: f64::NAN, max_y: f64::NAN, x_monotonic };
    }
    PointExtent { min_x, max_x, min_y, max_y, x_monotonic }
}

/// The range of items to draw for the visible x range `[x_min, x_max]` of items sorted by x (the
/// .NET rule, observed): from one item before the last item at or left of `x_min`, to the first
/// item right of `x_max` (inclusive). For unsorted items, everything. `guess` is the start found
/// the frame before (speed only).
pub fn visible_window<T>(items: &[T], x_of: impl Fn(&T) -> f64, monotonic: bool, x_min: f64, x_max: f64, guess: usize) -> (usize, usize) {
    let n = items.len();
    if !monotonic || n == 0 || x_min.is_nan() || x_max.is_nan() {
        return (0, n);
    }
    let start = find_window_start_index(items, &x_of, x_min, guess).saturating_sub(1);
    let beyond = first_beyond(items, &x_of, x_max, start, start);
    let end = (beyond..n).find(|&j| !x_of(&items[j]).is_nan()).map(|j| j + 1).unwrap_or(n);
    (start, end.max(start))
}

/// The nearest of a run of screen points to `point` (squared distance and index).
pub fn nearest_index(points: impl Iterator<Item = (usize, ScreenPoint)>, point: ScreenPoint) -> Option<(usize, f64)> {
    let mut best: Option<(usize, f64)> = None;
    for (i, p) in points {
        let d = p.distance_to_squared(point);
        if d.is_finite() && best.is_none_or(|(_, bd)| d < bd) {
            best = Some((i, d));
        }
    }
    best
}

/// The nearest point to `point` on the segments between consecutive VALID points (a segment
/// touching an invalid point is no segment): (index of the segment's first point, fraction
/// 0..1 along it, the screen point, squared distance).
pub fn nearest_on_line(points: &[DataPoint], x: &dyn Axis, y: &dyn Axis, point: ScreenPoint) -> Option<(usize, f64, ScreenPoint, f64)> {
    nearest_on_line_of(points.len(), |i| points[i], x, y, point)
}

/// The point on segment `a`-`b` nearest to `point`: (fraction, point, squared distance).
fn on_segment(a: ScreenPoint, s: ScreenPoint, point: ScreenPoint) -> (f64, ScreenPoint, f64) {
    let (dx, dy) = (s.x - a.x, s.y - a.y);
    let l2 = dx * dx + dy * dy;
    let t = if l2 > 0.0 { (((point.x - a.x) * dx + (point.y - a.y) * dy) / l2).clamp(0.0, 1.0) } else { 0.0 };
    let q = ScreenPoint::new(a.x + t * dx, a.y + t * dy);
    (t, q, q.distance_to_squared(point))
}

/// [`nearest_on_line`] over `n` points read through `at` (a series whose second line is a
/// constant base line reads it without building it).
pub fn nearest_on_line_of(n: usize, at: impl Fn(usize) -> DataPoint, x: &dyn Axis, y: &dyn Axis, point: ScreenPoint) -> Option<(usize, f64, ScreenPoint, f64)> {
    let valid = |p: &DataPoint| x.is_valid_value(p.x) && y.is_valid_value(p.y);
    let mut best: Option<(usize, f64, ScreenPoint, f64)> = None;
    let mut previous: Option<(usize, ScreenPoint)> = None;
    for i in 0..n {
        let p = at(i);
        if !valid(&p) {
            previous = None;
            continue;
        }
        let s = x.transform_xy(p.x, p.y, y);
        if let Some((j, a)) = previous {
            let (t, q, d) = on_segment(a, s, point);
            if d.is_finite() && best.is_none_or(|b| d < b.3) {
                best = Some((j, t, q, d));
            }
        }
        previous = Some((i, s));
    }
    best
}

/// True when the nearest-point searches may use the x order of the points: sorted x
/// ([`is_x_monotonic`]) on two XY axes (whose screen position along the x axis then grows or
/// shrinks with x).
pub fn can_search_by_x(x_monotonic: bool, x: &dyn Axis, y: &dyn Axis) -> bool {
    x_monotonic && x.is_xy_axis() && y.is_xy_axis()
}

/// The screen coordinate along the x axis.
fn along(x: &dyn Axis, p: ScreenPoint) -> f64 {
    if x.common().is_horizontal() {
        p.x
    } else {
        p.y
    }
}

/// The squared distance from `v` to the interval between `a` and `b` (0 inside; NaN when an end is).
fn interval_distance_squared(v: f64, a: f64, b: f64) -> f64 {
    let (lo, hi) = if a <= b { (a, b) } else { (b, a) };
    let d = if v < lo {
        lo - v
    } else if v > hi {
        v - hi
    } else if lo.is_nan() || hi.is_nan() {
        f64::NAN
    } else {
        0.0
    };
    d * d
}

/// The point among `n` points SORTED BY X (read through `at`; see [`can_search_by_x`]) nearest to
/// `point` on the screen, among those both axes accept: the same answer as a full search (the
/// first of equally near ones), found by walking outwards from the pointer's x and stopping each
/// way once the distance along the x axis alone exceeds the best - so a tracker move costs the
/// points near the pointer, not all of them. (index, squared distance).
pub fn nearest_point_by_x(n: usize, at: impl Fn(usize) -> DataPoint, x: &dyn Axis, y: &dyn Axis, point: ScreenPoint) -> Option<(usize, f64)> {
    let target = x.inverse_transform_xy(point.x, point.y, y).x;
    if target.is_nan() || n == 0 {
        return nearest_index((0..n).map(&at).enumerate().filter(|(_, p)| x.is_valid_value(p.x) && y.is_valid_value(p.y)).map(|(i, p)| (i, x.transform_xy(p.x, p.y, y))), point);
    }
    let i0 = find_index_of(n, &at, target);
    let pa = along(x, point);
    let mut best: Option<(usize, f64)> = None;
    let visit = |i: usize, best: &mut Option<(usize, f64)>| -> bool {
        let p = at(i);
        if p.x.is_nan() {
            return true;
        }
        let s = x.transform_xy(p.x, p.y, y);
        let a = along(x, s) - pa;
        if let Some((_, bd)) = *best {
            if a * a > bd {
                return false;
            }
        }
        if x.is_valid_value(p.x) && y.is_valid_value(p.y) {
            let d = s.distance_to_squared(point);
            if d.is_finite() && best.is_none_or(|(bi, bd)| d < bd || (d == bd && i < bi)) {
                *best = Some((i, d));
            }
        }
        true
    };
    for i in i0..n {
        if !visit(i, &mut best) {
            break;
        }
    }
    for i in (0..i0).rev() {
        if !visit(i, &mut best) {
            break;
        }
    }
    best
}

/// The nearest point on the line through `n` points SORTED BY X (see [`nearest_point_by_x`]):
/// the same answer as [`nearest_on_line_of`], from the segments near the pointer's x.
pub fn nearest_on_line_by_x(n: usize, at: impl Fn(usize) -> DataPoint, x: &dyn Axis, y: &dyn Axis, point: ScreenPoint) -> Option<(usize, f64, ScreenPoint, f64)> {
    let target = x.inverse_transform_xy(point.x, point.y, y).x;
    if target.is_nan() || n < 2 {
        return nearest_on_line_of(n, at, x, y, point);
    }
    let i0 = find_index_of(n, &at, target);
    let pa = along(x, point);
    let valid = |p: &DataPoint| x.is_valid_value(p.x) && y.is_valid_value(p.y);
    let mut best: Option<(usize, f64, ScreenPoint, f64)> = None;
    // Segment k joins points k and k + 1 (both valid).
    let visit = |k: usize, best: &mut Option<(usize, f64, ScreenPoint, f64)>| -> bool {
        let (p, q) = (at(k), at(k + 1));
        if p.x.is_nan() || q.x.is_nan() {
            return true;
        }
        let (a, b) = (x.transform_xy(p.x, p.y, y), x.transform_xy(q.x, q.y, y));
        let lower = interval_distance_squared(pa, along(x, a), along(x, b));
        if let Some(bb) = *best {
            if lower > bb.3 {
                return false;
            }
        }
        if valid(&p) && valid(&q) {
            let (t, sq, d) = on_segment(a, b, point);
            if d.is_finite() && best.is_none_or(|bb| d < bb.3 || (d == bb.3 && k < bb.0)) {
                *best = Some((k, t, sq, d));
            }
        }
        true
    };
    for k in i0..n - 1 {
        if !visit(k, &mut best) {
            break;
        }
    }
    for k in (0..i0.min(n - 1)).rev() {
        if !visit(k, &mut best) {
            break;
        }
    }
    best
}

/// The item among `n` items SORTED BY X (read through `x_of`; an item whose x is NaN is never
/// counted) with the smallest finite `distance(i)` (`None`: the item does not count), the first of
/// equally near ones - the same answer as a full search over every item, found by walking outwards
/// from the last item at or left of `target_x` and stopping each way once `bound(i)` exceeds the
/// best distance. `bound(i)` must never exceed `distance(i)` and must not shrink as `i` moves away
/// from `target_x` (either way): the distance along the x axis alone does that for a distance on
/// the screen ([`nearest_point_by_x`] is this with the points' screen distance). For a series of
/// your own whose items have a distance rule of their own (a stem, a bar, the nearest of several
/// values at one x). `(index, distance)`; a NaN `target_x` searches every item.
///
/// ```
/// use codebrix_plotter::series::tracking::nearest_by_x;
/// let xs = [0.0, 1.0, 2.0, f64::NAN, 4.0, 5.0];
/// let near = |i: usize| (xs[i] - 3.8f64).abs();
/// assert_eq!(nearest_by_x(xs.len(), |i| xs[i], 3.8, near, |i| Some(near(i))), Some((4, near(4))));
/// ```
pub fn nearest_by_x(n: usize, x_of: impl Fn(usize) -> f64, target_x: f64, bound: impl Fn(usize) -> f64, distance: impl Fn(usize) -> Option<f64>) -> Option<(usize, f64)> {
    let mut best: Option<(usize, f64)> = None;
    let consider = |i: usize, best: &mut Option<(usize, f64)>| {
        if let Some(d) = distance(i) {
            if d.is_finite() && best.is_none_or(|(bi, bd)| d < bd || (d == bd && i < bi)) {
                *best = Some((i, d));
            }
        }
    };
    if target_x.is_nan() {
        for i in (0..n).filter(|&i| !x_of(i).is_nan()) {
            consider(i, &mut best);
        }
        return best;
    }
    let i0 = find_index_of(n, &|i| DataPoint::new(x_of(i), 0.0), target_x);
    // Visits item i; false once the bound shows nothing further out that way can be nearer.
    let visit = |i: usize, best: &mut Option<(usize, f64)>| -> bool {
        if x_of(i).is_nan() {
            return true;
        }
        if best.is_some_and(|(_, bd)| bound(i) > bd) {
            return false;
        }
        consider(i, best);
        true
    };
    for i in i0..n {
        if !visit(i, &mut best) {
            break;
        }
    }
    for i in (0..i0.min(n)).rev() {
        if !visit(i, &mut best) {
            break;
        }
    }
    best
}

/// The last index whose defined x is at most `target` among `n` points sorted by x (0 when none).
fn find_index_of(n: usize, at: &impl Fn(usize) -> DataPoint, target: f64) -> usize {
    // The first index from which every defined x is beyond the target (as `first_beyond`).
    let f = |i: usize, end: usize| (i..end).map(|j| at(j).x).find(|x| !x.is_nan()).unwrap_or(f64::INFINITY);
    let (mut lo, mut hi) = (0usize, n);
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        if f(mid, hi) <= target {
            lo = mid + 1;
        } else {
            hi = mid;
        }
    }
    (0..lo).rev().find(|&j| !at(j).x.is_nan()).unwrap_or(0)
}

/// The tracker result of a point series at a data point (fills everything but `series`, which the
/// model fills): `line_extents` is the clip between the two axes.
#[allow(clippy::too_many_arguments)]
pub fn hit_result(ctx: &PlotContext<'_>, x_axis: Option<usize>, y_axis: Option<usize>, data_point: DataPoint, position: ScreenPoint, index: f64, item: Option<usize>, text: String) -> TrackerHitResult {
    TrackerHitResult {
        series: None,
        data_point,
        item,
        index,
        position,
        text,
        line_extents: ctx.clipping_rect(x_axis, y_axis).unwrap_or_default(),
        x_axis,
        y_axis,
    }
}

/// An axis title for the tracker text: the title, else `fallback` ("X" / "Y", as .NET).
pub fn axis_title_or<'a>(axis: &'a dyn Axis, fallback: &'a str) -> &'a str {
    let t = axis.common().title.as_str();
    if t.is_empty() {
        fallback
    } else {
        t
    }
}

/// Formats a tracker or label format string (C# `StringHelper.Format(provider, format, item,
/// args)`): the numbered placeholders take `args`; a NAMED placeholder (`{X}`, `{Y:0.00}`,
/// `{Value}`) takes the item member of that name from `named` (C# reads the item's property by
/// reflection; here each series names what its items offer). An unknown name or index is an
/// error that names it.
pub fn format_item(format: &str, args: &[&dyn FormatArgument], named: &[(&str, &dyn FormatArgument)]) -> Result<String, PlotterError> {
    // Without a named placeholder (a `{` followed by a letter or `_`, not `{{`) the format goes
    // straight to the composite formatter (no rewriting: what labels per point mostly are).
    let has_named = format.as_bytes().windows(2).any(|w| w[0] == b'{' && (w[1].is_ascii_alphabetic() || w[1] == b'_' || w[1] >= 0x80));
    if !has_named {
        return format_composite(format, args);
    }
    // Rewrite named placeholders as numbers after the positional arguments.
    let mut rewritten = String::with_capacity(format.len() + 8);
    let mut extra: Vec<&dyn FormatArgument> = Vec::new();
    let chars: Vec<char> = format.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if c == '{' && chars.get(i + 1) == Some(&'{') {
            rewritten.push_str("{{");
            i += 2;
            continue;
        }
        if c == '{' && chars.get(i + 1).is_some_and(|n| n.is_alphabetic() || *n == '_') {
            let start = i + 1;
            let mut end = start;
            while end < chars.len() && (chars[end].is_alphanumeric() || chars[end] == '_' || chars[end] == '.') {
                end += 1;
            }
            let name: String = chars[start..end].iter().collect();
            let Some((_, value)) = named.iter().find(|(n, _)| *n == name) else {
                return Err(PlotterError::new(format!("the format \"{format}\" names \"{{{name}}}\", which this series' items do not have (they have {})", named.iter().map(|(n, _)| *n).collect::<Vec<_>>().join(", "))));
            };
            let number = args.len() + extra.len();
            extra.push(*value);
            rewritten.push('{');
            rewritten.push_str(&number.to_string());
            i = end;
            continue;
        }
        rewritten.push(c);
        i += 1;
    }
    let mut all: Vec<&dyn FormatArgument> = args.to_vec();
    all.extend(extra);
    format_composite(&rewritten, &all)
}
