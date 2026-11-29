//! The bodies of the `Series` animation hook for the library's own series (each series file
//! holds three short methods that call these), and helpers a series of an application's own may
//! use the same way.

use super::{AnimatedList, AnimatedValues};
use crate::DataPoint;

/// A list of records of `N` numbers, one per item, read by `get`.
pub fn list_of<T, const N: usize>(items: &[T], get: impl Fn(&T) -> [f64; N]) -> AnimatedList {
    let mut values = Vec::with_capacity(items.len() * N);
    for item in items {
        values.extend_from_slice(&get(item));
    }
    AnimatedList::new(N, values)
}

/// [`list_of`] written into a list of the caller's, REUSING its buffer (for a series'
/// [`Series::animated_values_into`](crate::series::Series::animated_values_into)): `N` numbers
/// per item, not a path.
pub fn list_into<T, const N: usize>(items: &[T], get: impl Fn(&T) -> [f64; N], out: &mut AnimatedList) {
    out.stride = N.max(1);
    out.path = false;
    out.values.clear();
    out.values.reserve(items.len() * N);
    for item in items {
        out.values.extend_from_slice(&get(item));
    }
}

/// Gives `out` these `scalars` and `lists` lists, keeping the buffers it has (the first step of a
/// series' `animated_values_into`; then fill `out.lists[i]` with [`list_into`]).
pub fn shape_into(out: &mut AnimatedValues, scalars: &[f64], lists: usize) {
    out.scalars.clear();
    out.scalars.extend_from_slice(scalars);
    out.lists.truncate(lists);
    out.lists.resize_with(lists, AnimatedList::default);
}

/// Writes a list of records back into items with `set` (the first `min(records, items)`); a
/// missing list or one of another stride writes nothing.
pub fn write_list<T>(list: Option<&AnimatedList>, stride: usize, items: &mut [T], set: impl Fn(&mut T, &[f64])) {
    let Some(list) = list.filter(|l| l.stride == stride) else { return };
    for (item, r) in items.iter_mut().zip(list.values.chunks_exact(stride)) {
        set(item, r);
    }
}

/// A copy of `values` whose list `list` has field `field` of every record set to `f(record
/// index, record)` (an entrance's start).
pub fn with_field(values: &AnimatedValues, list: usize, field: usize, f: impl Fn(usize, &[f64]) -> f64) -> AnimatedValues {
    let mut out = values.clone();
    if let Some(l) = out.lists.get_mut(list) {
        *l = l.with_field(field, f);
    }
    out
}

/// A line's values: its points as one path list (the entrance draws it on).
pub(crate) fn line_values(points: &[DataPoint]) -> AnimatedValues {
    AnimatedValues::of_list(AnimatedList::path_of(points))
}

/// A line's values written into `out` (buffers reused).
pub(crate) fn line_values_into(points: &[DataPoint], out: &mut AnimatedValues) {
    shape_into(out, &[], 1);
    list_into(points, |p| [p.x, p.y], &mut out.lists[0]);
    out.lists[0].path = true;
}

/// Points as one list of stride 2 that is not a path, written into `out` (buffers reused).
pub(crate) fn points_into(points: &[DataPoint], out: &mut AnimatedValues) {
    shape_into(out, &[], 1);
    list_into(points, |p| [p.x, p.y], &mut out.lists[0]);
}

/// An area's values written into `out` (buffers reused).
pub(crate) fn area_values_into(points: &[DataPoint], points2: &[DataPoint], out: &mut AnimatedValues) {
    shape_into(out, &[], 2);
    list_into(points, |p| [p.x, p.y], &mut out.lists[0]);
    list_into(points2, |p| [p.x, p.y], &mut out.lists[1]);
}

/// Writes a line's values back.
pub(crate) fn set_line_values(values: &AnimatedValues, points: &mut [DataPoint]) {
    if let Some(l) = values.lists.first() {
        l.write_points(points);
    }
}

/// An area's values: its points and its second points (not paths: an area RISES from its
/// baseline when it enters).
pub(crate) fn area_values(points: &[DataPoint], points2: &[DataPoint]) -> AnimatedValues {
    AnimatedValues::new(Vec::new(), vec![AnimatedList::points(points), AnimatedList::points(points2)])
}

/// Writes an area's values back.
pub(crate) fn set_area_values(values: &AnimatedValues, points: &mut [DataPoint], points2: &mut [DataPoint]) {
    if let Some(l) = values.lists.first() {
        l.write_points(points);
    }
    if let Some(l) = values.lists.get(1) {
        l.write_points(points2);
    }
}

/// An area's entrance start: each point of the first line on the baseline - the second line's
/// point of the same index when the two lines have the same length, else `constant_y2`.
pub(crate) fn area_entrance(values: &AnimatedValues, constant_y2: f64) -> AnimatedValues {
    let second = values.lists.get(1).cloned().unwrap_or_default();
    let first_len = values.lists.first().map_or(0, |l| l.records());
    let same = second.records() == first_len;
    with_field(values, 0, 1, |i, _| if same { second.record(i).get(1).copied().unwrap_or(constant_y2) } else { constant_y2 })
}

/// The entrance start of a list whose field `field` rises from `base` (a stem, a linear bar, a
/// bar).
pub(crate) fn rise_from(values: &AnimatedValues, field: usize, base: f64) -> AnimatedValues {
    with_field(values, 0, field, |_, _| base)
}
