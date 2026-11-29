//! The .NET date and time-span format translators against observed .NET outputs, the week
//! numbers, and dates and durations in composite formats.

use time::{Date, Duration, Month, PrimitiveDateTime, Time, UtcOffset, Weekday};

use super::*;
use crate::axes::{DateTimeAxis, TimeSpanAxis};

#[path = "tests_observed_date_formats.rs"]
mod observed;

fn date(y: i32, mo: u8, d: u8, h: u8, mi: u8, s: u8, ms: u16) -> PrimitiveDateTime {
    PrimitiveDateTime::new(Date::from_calendar_date(y, Month::try_from(mo).unwrap(), d).unwrap(), Time::from_hms_milli(h, mi, s, ms).unwrap())
}

/// Formats whose .NET output depends on the machine's local time zone (`zz`, `zzz` on a date
/// without an offset; `U` converts a date without an offset from local time to UTC) - an error
/// (`zz`) or no conversion (`U`) here, see `date_format`'s notes.
fn machine_dependent(format: &str) -> bool {
    matches!(format, "zz" | "zzz" | "U")
}

#[test]
fn every_observed_dotnet_date_format_output_is_reproduced() {
    let mut failures = Vec::new();
    for (format, [y, mo, d, h, mi, s, ms], expected) in observed::OBSERVED_DATE_FORMATS {
        if machine_dependent(format) {
            continue;
        }
        let t = date(*y as i32, *mo as u8, *d as u8, *h as u8, *mi as u8, *s as u8, *ms as u16);
        let ours = format_date_time(t, format);
        let ok = match (expected, &ours) {
            (Ok(e), Ok(o)) => e == o,
            (Err(()), Err(_)) => true,
            _ => false,
        };
        if !ok {
            failures.push(format!("{format:?} on {t}: ours {ours:?} / .NET {expected:?}"));
        }
    }
    assert!(failures.is_empty(), "{} differences:\n{}", failures.len(), failures.join("\n"));
}

#[test]
fn every_observed_date_axis_label_is_reproduced() {
    let axis = DateTimeAxis::default();
    let mut failures = Vec::new();
    for (format, value, expected) in observed::OBSERVED_DATE_AXIS_FORMATS {
        // `w` alone is a week number here; in .NET a one-digit week makes it a standard format
        // and fails (date_time_axis notes).
        if *format == "w" {
            continue;
        }
        let ours = axis.format_date(*value, format);
        let ok = match &ours {
            Ok(o) => o == expected,
            Err(_) => expected.starts_with('!'),
        };
        if !ok {
            failures.push(format!("{format:?} at {value}: ours {ours:?} / .NET {expected:?}"));
        }
    }
    assert!(failures.is_empty(), "{} differences:\n{}", failures.len(), failures.join("\n"));
}

#[test]
fn every_observed_time_span_axis_label_and_time_span_format_output_is_reproduced() {
    let mut failures = Vec::new();
    for (format, value, expected) in observed::OBSERVED_SPAN_AXIS_FORMATS {
        // A '.' or an escaped ':' in a time-span axis' format works here and fails in .NET
        // (time_span_axis notes).
        if format.contains('.') || format.contains("\\:") {
            continue;
        }
        let f = if *format == "<null>" { "" } else { format };
        let ours = TimeSpanAxis::format_span(*value, f);
        let ok = match &ours {
            Ok(o) => o == expected,
            Err(_) => expected.starts_with('!'),
        };
        if !ok {
            failures.push(format!("axis {format:?} at {value}: ours {ours:?} / .NET {expected:?}"));
        }
    }
    for (format, value, expected) in observed::OBSERVED_SPAN_FORMATS {
        let d = Duration::nanoseconds((value * 1e9).round() as i64);
        let ours = format_time_span(d, format);
        let ok = match (expected, &ours) {
            (Ok(e), Ok(o)) => e == o,
            (Err(()), Err(_)) => true,
            _ => false,
        };
        if !ok {
            failures.push(format!("{format:?} at {value}: ours {ours:?} / .NET {expected:?}"));
        }
    }
    assert!(failures.is_empty(), "{} differences:\n{}", failures.len(), failures.join("\n"));
}

#[test]
fn an_untranslatable_format_is_an_error_that_names_it() {
    let t = date(2026, 2, 1, 12, 30, 0, 0);
    for bad in ["q", "h", "%", "\\", "'unclosed", "ffffffff", "dd%"] {
        let e = format_date_time(t, bad).unwrap_err().to_string();
        assert!(e.contains(&format!("\"{bad}\"")), "{e}");
    }
    assert!(format_date_time(t, "zzz").unwrap_err().to_string().contains("offset"));
    for bad in ["x", "h:mm", "hhh", "ddddddddd", "d"] {
        assert!(format_time_span(Duration::seconds(5), bad).is_err(), "{bad}");
    }
}

#[test]
fn dates_with_an_offset_write_it_and_the_utc_formats_convert() {
    let t = date(2026, 2, 1, 12, 30, 0, 0).assume_offset(UtcOffset::from_hms(2, 0, 0).unwrap());
    assert_eq!(format_offset_date_time(t, "yyyy-MM-dd HH:mm zzz").unwrap(), "2026-02-01 12:30 +02:00");
    assert_eq!(format_offset_date_time(t, "z|zz|K").unwrap(), "+2|+02|+02:00");
    assert_eq!(format_offset_date_time(t, "u").unwrap(), "2026-02-01 10:30:00Z");
    assert_eq!(format_offset_date_time(t, "R").unwrap(), "Sun, 01 Feb 2026 10:30:00 GMT");
    assert_eq!(format_offset_date_time(t, "o").unwrap(), "2026-02-01T12:30:00.0000000+02:00");
    let west = date(2026, 1, 1, 0, 0, 0, 0).assume_offset(UtcOffset::from_hms(-5, -30, 0).unwrap());
    assert_eq!(format_offset_date_time(west, "zzz").unwrap(), "-05:30");
}

#[test]
fn dates_and_durations_fill_composite_formats() {
    let t = date(2026, 3, 1, 6, 30, 0, 0);
    let d = Duration::seconds(3661);
    assert_eq!(format_composite("{0:yyyy-MM-dd} {0:HH:mm} {1:c} {2:0.0}", &[&t, &d, &1.25]).unwrap(), "2026-03-01 06:30 01:01:01 1.3");
    assert_eq!(format_composite("{0}", &[&t]).unwrap(), "03/01/2026 06:30:00");
    assert_eq!(format_composite("{0}", &[&d]).unwrap(), "01:01:01");
    assert_eq!(format_composite("{0:dddd}", &[&t.date()]).unwrap(), "Sunday");
    assert!(format_composite("{0:q}", &[&t]).is_err());
}

/// The week numbers .NET's `Calendar.GetWeekOfYear` gives (observed through a date axis' `ww`):
/// rule, first day, then the weeks of 2026-01-01, 2026-01-04, 2026-01-05, 2025-12-29,
/// 2027-01-01, 2027-01-03, 2026-12-31, 2021-01-03, 2020-12-31.
#[test]
fn week_numbers_follow_the_calendar_week_rule_and_first_day_as_dotnet() {
    let dates = [(2026, 1, 1), (2026, 1, 4), (2026, 1, 5), (2025, 12, 29), (2027, 1, 1), (2027, 1, 3), (2026, 12, 31), (2021, 1, 3), (2020, 12, 31)];
    let observed: [(CalendarWeekRule, Weekday, [u32; 9]); 9] = [
        (CalendarWeekRule::FirstDay, Weekday::Monday, [1, 1, 2, 53, 1, 1, 53, 1, 53]),
        (CalendarWeekRule::FirstDay, Weekday::Sunday, [1, 2, 2, 53, 1, 2, 53, 2, 53]),
        (CalendarWeekRule::FirstDay, Weekday::Thursday, [1, 1, 1, 53, 1, 1, 53, 1, 54]),
        (CalendarWeekRule::FirstFullWeek, Weekday::Monday, [52, 52, 1, 52, 52, 52, 52, 52, 52]),
        (CalendarWeekRule::FirstFullWeek, Weekday::Sunday, [52, 1, 1, 52, 52, 1, 52, 1, 52]),
        (CalendarWeekRule::FirstFullWeek, Weekday::Thursday, [1, 1, 1, 52, 53, 53, 53, 53, 53]),
        (CalendarWeekRule::FirstFourDayWeek, Weekday::Monday, [1, 1, 2, 53, 53, 53, 53, 53, 53]),
        (CalendarWeekRule::FirstFourDayWeek, Weekday::Sunday, [53, 1, 1, 53, 52, 1, 52, 1, 53]),
        (CalendarWeekRule::FirstFourDayWeek, Weekday::Thursday, [1, 1, 1, 52, 1, 1, 53, 1, 53]),
    ];
    for (rule, first, weeks) in observed {
        for ((y, m, d), w) in dates.iter().zip(weeks) {
            let day = Date::from_calendar_date(*y, Month::try_from(*m as u8).unwrap(), *d).unwrap();
            assert_eq!(week_of_year(day, rule, first), w, "{rule:?} {first:?} {day}");
        }
    }
}

#[test]
fn day_numbers_and_their_dates_are_the_dotnet_ones() {
    // Observed: DateTimeAxis.ToDouble / ToDateTime.
    assert_eq!(date_time_to_double(date(2026, 3, 1, 6, 30, 0, 1)), 46082.270833344905);
    assert_eq!(date_time_to_double(date(1800, 1, 1, 6, 0, 0, 0)), -36521.75);
    assert_eq!(date_time_to_double(date(9999, 12, 31, 23, 59, 59, 0)), 2958465.999988426);
    assert_eq!(date_time_to_double(date(1, 1, 1, 0, 0, 0, 0)), -693593.0);
    let back = |v: f64, p: Duration| double_to_date_time(v, p).map(|t| format_date_time(t, "yyyy-MM-ddTHH:mm:ss.fffffff").unwrap());
    assert_eq!(back(46023.123456789, Duration::milliseconds(1)).as_deref(), Some("2026-01-01T02:57:46.6670000"));
    assert_eq!(back(46023.123456789, Duration::seconds(1)).as_deref(), Some("2026-01-01T02:57:47.0000000"));
    assert_eq!(back(46023.123456789, Duration::minutes(1)).as_deref(), Some("2026-01-01T02:58:00.0000000"));
    assert_eq!(back(46023.5, Duration::days(1)).as_deref(), Some("2026-01-02T00:00:00.0000000"));
    assert_eq!(back(-1.25, Duration::milliseconds(1)).as_deref(), Some("1899-12-28T18:00:00.0000000"));
    assert_eq!(back(46082.50000115741, Duration::milliseconds(1)).as_deref(), Some("2026-03-01T12:00:00.1000000"));
    assert_eq!(back(f64::NAN, Duration::milliseconds(1)), None);
    assert_eq!(back(1e10, Duration::milliseconds(1)), None);
}
