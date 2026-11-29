//! Dates and durations as axis values (C# `DateTimeAxis.ToDouble` / `ToDateTime` and
//! `TimeSpanAxis.ToDouble` / `ToTimeSpan`), over the `time` crate's types.
//!
//! A date is plotted as its DAY NUMBER since 1899-12-30 00:00 (the OLE-automation day number C#
//! uses: 2026-01-01 is 46023, 2026-03-01 06:30 is 46082.270833333336 - observed); a
//! duration as its SECONDS (1 h is 3600). The date and time-span axes are built on
//! these; an application uses them to fill data points:
//! `DataPoint::new(date_time_to_double(when), value)`.

use time::{Date, Duration, Month, PrimitiveDateTime, Time};

/// The default precision of a date converted back from a day number (C#
/// `DateTimeAxis.DefaultPrecision`): one millisecond.
pub const DEFAULT_DATE_TIME_PRECISION: Duration = Duration::milliseconds(1);

/// 1899-12-30 00:00, day number 0.
fn epoch() -> PrimitiveDateTime {
    match Date::from_calendar_date(1899, Month::December, 30) {
        Ok(d) => PrimitiveDateTime::new(d, Time::MIDNIGHT),
        Err(_) => PrimitiveDateTime::MIN,
    }
}

/// The day number of a date and time (C# `DateTimeAxis.ToDouble(DateTime)`): days since
/// 1899-12-30 00:00, the time of day as the fraction. Computed as .NET computes it - the span in
/// 100-nanosecond ticks divided by the ticks of a day - so the day numbers are .NET's to the last
/// bit (observed: 2026-03-01 06:30:00.001 is 46082.270833344905).
pub fn date_time_to_double(value: PrimitiveDateTime) -> f64 {
    let ticks = (value - epoch()).whole_nanoseconds().div_euclid(100);
    ticks as f64 / 864_000_000_000.0
}

/// The date and time of a day number, rounded to `precision` (C# `DateTimeAxis.ToDateTime(value,
/// precision)`; pass [`DEFAULT_DATE_TIME_PRECISION`] for C#'s default; a zero precision rounds
/// nothing - C# throws there). `None` when the value is not a number or lies outside the dates
/// `time` can hold (C# returns `DateTime.MinValue`).
pub fn double_to_date_time(value: f64, precision: Duration) -> Option<PrimitiveDateTime> {
    if !value.is_finite() || value.abs() > 1.0e8 {
        return None;
    }
    let p = precision.whole_nanoseconds();
    let nanos: i128 = if p > 0 {
        // The number of precision steps first (exact enough in f64), then exact integer nanoseconds.
        (value * (86_400_000_000_000.0 / p as f64)).round() as i128 * p
    } else {
        (value * 86_400_000_000_000.0).round() as i128
    };
    let seconds = nanos.div_euclid(1_000_000_000);
    let rest = nanos.rem_euclid(1_000_000_000);
    epoch().checked_add(Duration::seconds(i64::try_from(seconds).ok()?))?.checked_add(Duration::nanoseconds(rest as i64))
}

/// The seconds of a duration (C# `TimeSpanAxis.ToDouble(TimeSpan)`).
pub fn time_span_to_double(value: Duration) -> f64 {
    value.as_seconds_f64()
}

/// The duration of a number of seconds (C# `TimeSpanAxis.ToTimeSpan(double)`); `None` when the
/// value is not a finite number.
pub fn double_to_time_span(value: f64) -> Option<Duration> {
    if !value.is_finite() || value.abs() > 9.0e15 {
        return None;
    }
    Some(Duration::seconds_f64(value))
}
