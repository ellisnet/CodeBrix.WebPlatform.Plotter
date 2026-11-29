//! The interval selection of the date and time-span axes, as observed in the .NET library
//! (sweeps over about 1500 axes; the observed tables are the tests).
//!
//! With `R` the axis range and `M = floor(axis length / interval_length)` (at least 1), a step is
//! taken from a LIST of "good" steps: the smallest step `s` with `R / s < M`; if that gives fewer
//! than `minimum_major_interval_count` intervals, the largest step that gives at least that many.
//!
//! - THE TIME LIST of the date axis (in days; seconds shown): 0.001 0.002 0.01 0.1 1 2 5 10 30 |
//!   60 120 300 600 1800 | 3600 14400 28800 43200 | 1 2 5 7 14 30.5 61 91.5 122 183 365.25 days,
//!   then doubling. Milliseconds .. Days use all of it (the type sets the label format). `Auto`
//!   takes YEARS for a range above 365.25 days, MONTHS when the list gives 30.5 days or more,
//!   else the list's step.
//! - MONTHS and YEARS: a 1-2-5 step of the range in months (30.5 days) or years (365.25 days) per
//!   `axis length / interval_length` (the linear axis' rule); ticks on the first day of a month /
//!   year, every `max(1, round(step))` of them, from the month / year of the axis minimum.
//! - WEEKS: always one week; major ticks on `first_day_of_week` at the time of day of the axis
//!   minimum (as .NET places them), minor ticks every day at midnight.
//! - THE TIME-SPAN LIST (seconds): 1 5 10 30 60 120 300 600 900 1200 1800 3600 7200 14400, then
//!   doubling.

use super::AxisCommon;

/// Days per month and per year in the steps (as the .NET library counts them).
pub(crate) const DAYS_PER_MONTH: f64 = 30.5;
pub(crate) const DAYS_PER_YEAR: f64 = 365.25;

/// The time list in days, up to and including 14 days.
pub(crate) const TIME_STEPS_SECONDS: [f64; 23] = [
    0.001, 0.002, 0.01, 0.1, 1.0, 2.0, 5.0, 10.0, 30.0, 60.0, 120.0, 300.0, 600.0, 1800.0, 3600.0, 14400.0, 28800.0, 43200.0, 86400.0, 172800.0, 432000.0, 604800.0, 1209600.0,
];

/// The day steps beyond 14 days (before the doubling from 365.25 days).
const LONG_DAY_STEPS: [f64; 6] = [30.5, 61.0, 91.5, 122.0, 183.0, 365.25];

/// The time-span list in seconds (before the doubling from 14400).
const TIME_SPAN_STEPS: [f64; 14] = [1.0, 5.0, 10.0, 30.0, 60.0, 120.0, 300.0, 600.0, 900.0, 1200.0, 1800.0, 3600.0, 7200.0, 14400.0];

/// The number of major intervals the axis wants, `floor(length / interval_length)`, at least 1.
pub(crate) fn max_intervals(c: &AxisCommon) -> f64 {
    if c.interval_length > 0.0 && c.computed.screen_length.is_finite() {
        (c.computed.screen_length / c.interval_length).floor().max(1.0)
    } else {
        1.0
    }
}

/// Picks from an increasing list (extended by `next` while the last is too small).
fn pick(range: f64, max_i: f64, min_count: f64, list: &mut Vec<f64>, next: impl Fn(f64) -> f64) -> f64 {
    if !crate::foundation::is_positive(range) || !range.is_finite() {
        return list[0];
    }
    while list.len() < 4096 && range / list[list.len() - 1] >= max_i {
        let last = list[list.len() - 1];
        list.push(next(last));
    }
    let mut i = list.iter().position(|&s| range / s < max_i).unwrap_or(list.len() - 1);
    while i > 0 && range / list[i] < min_count {
        i -= 1;
    }
    list[i]
}

/// The date axis' step in DAYS from the full time list (Milliseconds .. Days, and Auto below 14
/// days).
pub(crate) fn time_step_days(range_days: f64, max_i: f64, min_count: f64) -> f64 {
    let mut list: Vec<f64> = TIME_STEPS_SECONDS.iter().map(|s| s / 86400.0).collect();
    list.extend_from_slice(&LONG_DAY_STEPS);
    pick(range_days, max_i, min_count, &mut list, |s| s * 2.0)
}

/// The time-span axis' step in seconds.
pub(crate) fn time_span_step_seconds(range_seconds: f64, max_i: f64, min_count: f64) -> f64 {
    let mut list = TIME_SPAN_STEPS.to_vec();
    pick(range_seconds, max_i, min_count, &mut list, |s| s * 2.0)
}

/// A 1-2-5 step of `range` units for the axis' length (the linear axis' automatic step rule:
/// the smallest nice step at least `range / n`, then the maximum and minimum interval counts).
pub(crate) fn nice_step(c: &AxisCommon, range: f64) -> f64 {
    use super::axis_ticks::{nice_ceil, nice_floor};
    if !crate::foundation::is_positive(range) || !range.is_finite() {
        return 1.0;
    }
    let n = if c.interval_length > 0.0 { c.computed.screen_length / c.interval_length } else { 0.0 };
    let mut step = if n > 0.0 { nice_ceil(range / n) } else { nice_ceil(range) };
    if range / step > c.maximum_major_interval_count {
        step = nice_ceil(range / c.maximum_major_interval_count);
    }
    if c.minimum_major_interval_count > 0.0 && range / step < c.minimum_major_interval_count {
        step = nice_floor(range / c.minimum_major_interval_count);
    }
    if !crate::foundation::is_positive(step) || !step.is_finite() {
        range
    } else {
        step
    }
}
