//! `AnimatedValues`: what a series draws, as plain numbers, for data transitions and entrances -
//! and the arithmetic on them (conforming old values to new ones, interpolating, drawing a path
//! on along its length).

use crate::{DataPoint, ScreenPoint};

/// One list of records a series draws (no C# counterpart): `stride` numbers per record, one
/// record per point / item / slice, in the series' own order. A line series' points are one list
/// of stride 2 (x, y); a bar series' items one list of stride 1 (the value); a scatter series'
/// points one of stride 4 (x, y, size, value).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AnimatedList {
    /// Numbers per record (at least 1).
    pub stride: usize,
    /// The records, one after another (`records() x stride` numbers).
    pub values: Vec<f64>,
    /// True when the first two numbers of each record are the x and y of a LINE drawn through
    /// the records in order: the entrance then DRAWS IT ON along its length (when the series
    /// gives no [`entrance_values`](crate::series::Series::entrance_values) of its own).
    pub path: bool,
}

impl AnimatedList {
    /// A list of `stride` numbers per record (a stride of 0 is taken as 1).
    pub fn new(stride: usize, values: Vec<f64>) -> AnimatedList {
        AnimatedList { stride: stride.max(1), values, path: false }
    }

    /// The points' x and y as a list of stride 2 that is NOT a path (an area's second line).
    pub fn points(points: &[DataPoint]) -> AnimatedList {
        let mut values = Vec::with_capacity(points.len() * 2);
        for p in points {
            values.push(p.x);
            values.push(p.y);
        }
        AnimatedList { stride: 2, values, path: false }
    }

    /// The points of a line drawn through them: a list of stride 2 that IS a path (its entrance
    /// draws it on).
    pub fn path_of(points: &[DataPoint]) -> AnimatedList {
        AnimatedList { path: true, ..AnimatedList::points(points) }
    }

    /// The number of records.
    pub fn records(&self) -> usize {
        self.values.len() / self.stride.max(1)
    }

    /// Record `i`'s numbers (empty past the end).
    pub fn record(&self, i: usize) -> &[f64] {
        let s = self.stride.max(1);
        self.values.get(i * s..(i + 1) * s).unwrap_or(&[])
    }

    /// Writes a stride-2 list back into points: x and y of the first `min(records, points)`
    /// points (the rest are left as they are).
    pub fn write_points(&self, points: &mut [DataPoint]) {
        if self.stride != 2 {
            return;
        }
        let (pairs, _) = self.values.as_chunks::<2>();
        for (p, r) in points.iter_mut().zip(pairs) {
            p.x = r[0];
            p.y = r[1];
        }
    }

    /// A copy whose field `field` of every record is `f(record index, record)` (an entrance's
    /// start: a bar's value at its base, an area's y on its baseline).
    pub fn with_field(&self, field: usize, f: impl Fn(usize, &[f64]) -> f64) -> AnimatedList {
        let mut out = self.clone();
        let s = self.stride.max(1);
        if field < s {
            for (i, r) in out.values.chunks_exact_mut(s).enumerate() {
                let v = f(i, r);
                r[field] = v;
            }
        }
        out
    }
}

/// What a series draws, as numbers (no C# counterpart; the `Series` animation hook): a few
/// single numbers (`scalars`: a pie's angle span, a scatter series' marker size) and lists of
/// records (`lists`). A series gives them through
/// [`Series::animated_values`](crate::series::Series::animated_values) and takes interpolated
/// ones back through [`Series::set_animated_values`](crate::series::Series::set_animated_values)
/// for the time of one drawing; the model restores the series' own values right after.
///
/// THE RULES OF A TRANSITION (from the values drawn before an `update(true)` to the new ones):
/// - every number eases from its old to its new value on the curve; a number that is not finite
///   (NaN: an undefined point) in the old OR the new values takes the new value at once;
/// - a list that GREW: its new records ease in from the series' entrance start for that record
///   (a bar from its base, a scatter marker from size 0, an area from its baseline) when the
///   series has one, else from the old list's LAST record (a line's new points grow out of its
///   old end); a list that SHRANK: the records it lost are gone at once;
/// - scalars that changed in number, or a list whose stride changed, take the new values at once.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AnimatedValues {
    /// Single numbers.
    pub scalars: Vec<f64>,
    /// Lists of records.
    pub lists: Vec<AnimatedList>,
}

impl AnimatedValues {
    /// Values of these scalars and lists.
    pub fn new(scalars: Vec<f64>, lists: Vec<AnimatedList>) -> AnimatedValues {
        AnimatedValues { scalars, lists }
    }

    /// One list and no scalars.
    pub fn of_list(list: AnimatedList) -> AnimatedValues {
        AnimatedValues { scalars: Vec::new(), lists: vec![list] }
    }

    /// True when a list is a path (the entrance can draw it on).
    pub fn has_path(&self) -> bool {
        self.lists.iter().any(|l| l.path)
    }

    /// True when both have the same number of scalars and the same lists (strides and record
    /// counts): a series' values were not changed behind the model's back.
    pub fn same_shape(&self, other: &AnimatedValues) -> bool {
        self.scalars.len() == other.scalars.len()
            && self.lists.len() == other.lists.len()
            && self.lists.iter().zip(&other.lists).all(|(a, b)| a.stride == b.stride && a.values.len() == b.values.len())
    }
}

/// `from` brought to the shape of `to` by THE RULES OF A TRANSITION (see [`AnimatedValues`]),
/// with `enter` the series' entrance start for `to` (for the records a list gained).
pub(crate) fn conform(from: &AnimatedValues, to: &AnimatedValues, enter: Option<&AnimatedValues>) -> AnimatedValues {
    let scalars = if from.scalars.len() == to.scalars.len() { from.scalars.clone() } else { to.scalars.clone() };
    let lists = to
        .lists
        .iter()
        .enumerate()
        .map(|(l, t)| {
            let s = t.stride.max(1);
            let f = from.lists.get(l).filter(|f| f.stride == t.stride);
            let e = enter.and_then(|e| e.lists.get(l)).filter(|e| e.stride == t.stride);
            let mut values = Vec::with_capacity(t.values.len());
            for i in 0..t.records() {
                let record = match (f, e) {
                    (Some(f), _) if i < f.records() => f.record(i),
                    (_, Some(e)) if i < e.records() => e.record(i),
                    (Some(f), _) if f.records() > 0 => f.record(f.records() - 1),
                    _ => t.record(i),
                };
                if record.len() == s {
                    values.extend_from_slice(record);
                } else {
                    values.extend_from_slice(t.record(i));
                }
            }
            AnimatedList { stride: t.stride, values, path: t.path }
        })
        .collect();
    AnimatedValues { scalars, lists }
}

/// Interpolates two values of the same shape at eased progress `t` into `out` (which takes
/// `to`'s shape): `from + (to - from) x t`, the new value where either is not finite.
pub(crate) fn lerp_into(from: &AnimatedValues, to: &AnimatedValues, t: f64, out: &mut AnimatedValues) {
    fn mix(a: f64, b: f64, t: f64) -> f64 {
        if t == 1.0 || !a.is_finite() || !b.is_finite() {
            return b;
        }
        let v = a + (b - a) * t;
        if v.is_finite() {
            v
        } else {
            b
        }
    }
    out.scalars.clear();
    out.scalars.extend(to.scalars.iter().enumerate().map(|(i, &b)| mix(from.scalars.get(i).copied().unwrap_or(b), b, t)));
    out.lists.resize_with(to.lists.len(), AnimatedList::default);
    for (l, b) in to.lists.iter().enumerate() {
        let o = &mut out.lists[l];
        o.stride = b.stride;
        o.path = b.path;
        o.values.clear();
        let a = from.lists.get(l).map(|a| a.values.as_slice()).unwrap_or(&[]);
        o.values.extend(b.values.iter().enumerate().map(|(i, &bv)| mix(a.get(i).copied().unwrap_or(bv), bv, t)));
    }
}

/// Draws every path list of `values` on to `fraction` of its SCREEN length (0..1): the records
/// past the drawn length get a y of NaN (the line ends there; x is kept, so a sorted line stays
/// sorted), and the record where it ends moves to the exact end point, found on screen and
/// mapped back to data with `from_screen`. `to_screen` gives a record's screen point (`None`
/// for a point that is not drawn: it breaks the line and adds no length). A path of no length
/// (one point, all points on one spot) is revealed by count. `screen` is a buffer the caller keeps
/// (no allocation per frame).
pub(crate) fn reveal_paths(values: &mut AnimatedValues, fraction: f64, to_screen: &dyn Fn(f64, f64) -> Option<ScreenPoint>, from_screen: &dyn Fn(ScreenPoint) -> Option<DataPoint>, screen: &mut Vec<Option<ScreenPoint>>) {
    if fraction >= 1.0 {
        return;
    }
    let fraction = if fraction.is_finite() { fraction.max(0.0) } else { 1.0 };
    for list in values.lists.iter_mut().filter(|l| l.path && l.stride >= 2) {
        let s = list.stride;
        let n = list.records();
        screen.clear();
        screen.extend((0..n).map(|i| to_screen(list.values[i * s], list.values[i * s + 1])));
        let mut total = 0.0;
        for i in 1..n {
            if let (Some(a), Some(b)) = (screen[i - 1], screen[i]) {
                total += a.distance_to(b);
            }
        }
        if total <= 0.0 || !total.is_finite() {
            let shown = (fraction * n as f64).ceil() as usize;
            for i in shown.min(n)..n {
                list.values[i * s + 1] = f64::NAN;
            }
            continue;
        }
        let target = fraction * total;
        let mut done = 0.0;
        let mut cut: Option<usize> = None;
        for i in 1..n {
            let (Some(a), Some(b)) = (screen[i - 1], screen[i]) else { continue };
            let seg = a.distance_to(b);
            if done + seg > target {
                let q = if seg > 0.0 { (target - done) / seg } else { 0.0 };
                let end = ScreenPoint::new(a.x + (b.x - a.x) * q, a.y + (b.y - a.y) * q);
                if let Some(p) = from_screen(end).filter(|p| p.x.is_finite() && p.y.is_finite()) {
                    list.values[i * s] = p.x;
                    list.values[i * s + 1] = p.y;
                    cut = Some(i + 1);
                } else {
                    cut = Some(i);
                }
                break;
            }
            done += seg;
        }
        // A target of 0 hides everything but the first point (nothing of a line shows).
        let from = if fraction <= 0.0 { 1 } else { cut.unwrap_or(n) };
        for i in from.min(n)..n {
            list.values[i * s + 1] = f64::NAN;
        }
    }
}
