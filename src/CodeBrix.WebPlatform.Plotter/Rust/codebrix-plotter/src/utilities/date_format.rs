//! The .NET DATE format strings (C# `DateTime.ToString(format, CultureInfo.InvariantCulture)`
//! and `DateTimeOffset.ToString(...)`), translated by the library itself over the `time` crate's
//! date and time types - `time` has its own format-description language, not .NET's.
//!
//! What is translated (the invariant culture, as observed in .NET - the observed
//! outputs are the crate's tests):
//! - CUSTOM formats: `d dd ddd dddd` (day, day names), `M MM MMM MMMM` (month, month names), `y yy
//!   yyy yyyy yyyyy` (year), `h hh H HH m mm s ss` (time), `f`..`fffffff` (fraction, truncated),
//!   `F`..`FFFFFFF` (fraction without trailing zeros; nothing - and no '.' before it - when zero),
//!   `t tt` (A / AM), `g gg` (era "A.D."), `K` and `z zz zzz` (offsets), `:` and `/` (the
//!   invariant separators), `'text'` and `"text"` (literals), `\c` (one literal character), `%c`
//!   (a single-letter custom specifier); every other character is copied.
//! - STANDARD formats (one letter): `d D f F g G m M o O r R s t T u U y Y`, as their invariant
//!   patterns (`d` is `MM/dd/yyyy`, `G` is `MM/dd/yyyy HH:mm:ss`, ...). An empty format is `G`.
//!
//! A format .NET rejects (an unknown single letter such as `h` or `q`, a lone `%` or `\`, an
//! unclosed quote, more than seven `f`) is an ERROR that names the format - never a guess.
//! DIFFERENCE from .NET: `z`, `zz`, `zzz` on a date without an offset (a `PrimitiveDateTime`, .NET's
//! "unspecified" kind) are an error here; .NET writes the offset of the machine's local time zone
//! there, which says nothing about the value (a browser page has no such machine setting to
//! honour). Format an `OffsetDateTime` to write an offset.

use time::{Date, Month, OffsetDateTime, PrimitiveDateTime, UtcOffset, Weekday};

use crate::PlotterError;

/// The first-week rule of a week number (C# `System.Globalization.CalendarWeekRule`), used by the
/// date axis' `ww` / `w` label specifiers.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum CalendarWeekRule {
    /// Week 1 is the week that holds January 1.
    FirstDay = 0,
    /// Week 1 is the first full week (starting on the first day of the week) of the year.
    FirstFullWeek = 1,
    /// Week 1 is the first week with at least four days in the year (the default, as the .NET
    /// date axis has it).
    #[default]
    FirstFourDayWeek = 2,
}

/// The week number of a date (C# `Calendar.GetWeekOfYear(date, rule, firstDayOfWeek)` of the
/// Gregorian calendar): weeks start on `first_day_of_week`; a date before week 1 of its year
/// belongs to the last week of the previous year. As in .NET (and unlike ISO 8601), a date at the
/// end of December is never counted as week 1 of the next year.
pub fn week_of_year(date: Date, rule: CalendarWeekRule, first_day_of_week: Weekday) -> u32 {
    let start = first_week_start(date.year(), rule, first_day_of_week);
    match start {
        Some(start) if date >= start => ((date - start).whole_days() / 7 + 1) as u32,
        _ => match Date::from_calendar_date(date.year() - 1, Month::December, 31) {
            Ok(last) => match first_week_start(last.year(), rule, first_day_of_week) {
                Some(s) if last >= s => ((last - s).whole_days() / 7 + 1) as u32,
                _ => 1,
            },
            Err(_) => 1,
        },
    }
}

/// The first day of week 1 of a year.
fn first_week_start(year: i32, rule: CalendarWeekRule, first_day_of_week: Weekday) -> Option<Date> {
    let jan1 = Date::from_calendar_date(year, Month::January, 1).ok()?;
    let offset = (7 + jan1.weekday().number_days_from_monday() as i64 - first_day_of_week.number_days_from_monday() as i64) % 7;
    let week_start = jan1.checked_sub(time::Duration::days(offset))?;
    match rule {
        CalendarWeekRule::FirstDay => Some(week_start),
        CalendarWeekRule::FirstFullWeek => {
            if offset == 0 {
                Some(jan1)
            } else {
                week_start.checked_add(time::Duration::days(7))
            }
        }
        CalendarWeekRule::FirstFourDayWeek => {
            if 7 - offset >= 4 {
                Some(week_start)
            } else {
                week_start.checked_add(time::Duration::days(7))
            }
        }
    }
}

/// What a date format writes from: the calendar fields, the fraction in 100 ns ticks, and how
/// the value relates to UTC (.NET's `DateTimeKind` / `DateTimeOffset`).
#[derive(Clone, Copy, Debug)]
pub(crate) struct DateParts {
    pub date: Date,
    pub hour: u8,
    pub minute: u8,
    pub second: u8,
    /// The fraction of the second in 100-nanosecond ticks (0..=9_999_999), as .NET counts it.
    pub ticks: u32,
    pub zone: DateZone,
    /// The week number the date axis' `ww` / `w` specifiers write; None outside the date axis
    /// (where `w` is an ordinary character, as in .NET).
    pub week: Option<u32>,
}

/// How a formatted date relates to UTC.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum DateZone {
    /// No offset known (.NET's Unspecified kind): `K` writes nothing, `z` is an error.
    Unspecified,
    /// UTC (.NET's Utc kind): `K` writes "Z", `zzz` "+00:00".
    Utc,
    /// A fixed offset (.NET's `DateTimeOffset`): `K` and `zzz` write it.
    Offset(UtcOffset),
}

impl DateParts {
    pub(crate) fn from_primitive(value: PrimitiveDateTime, zone: DateZone) -> DateParts {
        DateParts { date: value.date(), hour: value.hour(), minute: value.minute(), second: value.second(), ticks: value.nanosecond() / 100, zone, week: None }
    }

    fn to_utc(self) -> DateParts {
        match self.zone {
            DateZone::Offset(o) => {
                let p = PrimitiveDateTime::new(self.date, time::Time::from_hms(self.hour, self.minute, self.second).unwrap_or(time::Time::MIDNIGHT));
                let Some(utc) = p.assume_offset(o).checked_to_offset(UtcOffset::UTC) else { return self };
                DateParts { date: utc.date(), hour: utc.hour(), minute: utc.minute(), second: utc.second(), ticks: self.ticks, zone: DateZone::Utc, week: self.week }
            }
            _ => self,
        }
    }
}

/// Writes a date and time with a .NET date format string, the invariant culture (C#
/// `DateTime.ToString(format, CultureInfo.InvariantCulture)` for a date of the Unspecified kind).
/// An empty format is the general format `G` (`MM/dd/yyyy HH:mm:ss`).
///
/// ```
/// use codebrix_plotter::utilities::format_date_time;
/// use time::{Date, Month, PrimitiveDateTime, Time};
/// let t = PrimitiveDateTime::new(Date::from_calendar_date(2026, Month::February, 1).unwrap(), Time::from_hms(12, 30, 0).unwrap());
/// assert_eq!(format_date_time(t, "yyyy-MM-dd HH:mm").unwrap(), "2026-02-01 12:30");
/// assert_eq!(format_date_time(t, "ddd, d MMM yy").unwrap(), "Sun, 1 Feb 26");
/// assert_eq!(format_date_time(t, "D").unwrap(), "Sunday, 01 February 2026");
/// assert!(format_date_time(t, "q").is_err());
/// ```
pub fn format_date_time(value: PrimitiveDateTime, format: &str) -> Result<String, PlotterError> {
    format_parts(&DateParts::from_primitive(value, DateZone::Unspecified), format)
}

/// Writes a date, time and offset with a .NET date format string, the invariant culture (C#
/// `DateTimeOffset.ToString(format, CultureInfo.InvariantCulture)`): `K` and `zzz` write the
/// offset; `r`, `R`, `u` and `U` write the UTC time.
pub fn format_offset_date_time(value: OffsetDateTime, format: &str) -> Result<String, PlotterError> {
    let p = PrimitiveDateTime::new(value.date(), value.time());
    format_parts(&DateParts::from_primitive(p, DateZone::Offset(value.offset())), format)
}

/// The invariant pattern of a standard (one-letter) date format, and whether it writes UTC.
fn standard_pattern(c: char) -> Option<(&'static str, bool)> {
    Some(match c {
        'd' => ("MM/dd/yyyy", false),
        'D' => ("dddd, dd MMMM yyyy", false),
        'f' => ("dddd, dd MMMM yyyy HH:mm", false),
        'F' => ("dddd, dd MMMM yyyy HH:mm:ss", false),
        'g' => ("MM/dd/yyyy HH:mm", false),
        'G' => ("MM/dd/yyyy HH:mm:ss", false),
        'm' | 'M' => ("MMMM dd", false),
        'o' | 'O' => ("yyyy'-'MM'-'dd'T'HH':'mm':'ss'.'fffffffK", false),
        'r' | 'R' => ("ddd, dd MMM yyyy HH':'mm':'ss 'GMT'", true),
        's' => ("yyyy'-'MM'-'dd'T'HH':'mm':'ss", false),
        't' => ("HH:mm", false),
        'T' => ("HH:mm:ss", false),
        'u' => ("yyyy'-'MM'-'dd HH':'mm':'ss'Z'", true),
        'U' => ("dddd, dd MMMM yyyy HH:mm:ss", true),
        'y' | 'Y' => ("yyyy MMMM", false),
        _ => return None,
    })
}

const MONTHS: [&str; 12] = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];
const DAYS: [&str; 7] = ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday"];

/// Formats the parts with a .NET date format (standard or custom).
pub(crate) fn format_parts(parts: &DateParts, format: &str) -> Result<String, PlotterError> {
    let mut chars = format.chars();
    let single = match (chars.next(), chars.next()) {
        (None, _) => Some('G'),
        (Some(c), None) => Some(c),
        _ => None,
    };
    if let Some(c) = single {
        if !(parts.week.is_some() && c == 'w') {
            let (pattern, utc) = standard_pattern(c).ok_or_else(|| bad(format, &format!("'{c}' is not one of the .NET standard date formats (d D f F g G m M o O r R s t T u U y Y); to use '{c}' as a custom specifier write %{c}")))?;
            let p = if utc { parts.to_utc() } else { *parts };
            return format_custom(&p, pattern, format);
        }
    }
    format_custom(parts, format, format)
}

fn bad(format: &str, why: &str) -> PlotterError {
    PlotterError::new(format!("the date format \"{format}\" cannot be translated: {why}"))
}

/// Formats with a custom .NET date format; `original` is the format named in errors.
fn format_custom(p: &DateParts, format: &str, original: &str) -> Result<String, PlotterError> {
    let chars: Vec<char> = format.chars().collect();
    let mut out = String::with_capacity(format.len() + 8);
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        match c {
            '\'' | '"' => {
                let quote = c;
                i += 1;
                loop {
                    match chars.get(i) {
                        None => return Err(bad(original, &format!("the quoted text has no closing {quote}"))),
                        Some(&q) if q == quote => break,
                        Some('\\') => {
                            i += 1;
                            match chars.get(i) {
                                Some(&e) => out.push(e),
                                None => return Err(bad(original, "it ends with a '\\' inside quotes")),
                            }
                        }
                        Some(&ch) => out.push(ch),
                    }
                    i += 1;
                }
                i += 1;
            }
            '\\' => match chars.get(i + 1) {
                Some(&e) => {
                    out.push(e);
                    i += 2;
                }
                None => return Err(bad(original, "it ends with a '\\' (write \\\\ for a backslash)")),
            },
            '%' => match chars.get(i + 1) {
                Some(&e) if e != '%' => {
                    write_specifier(p, e, 1, &mut out, original)?;
                    i += 2;
                }
                _ => return Err(bad(original, "a '%' must be followed by one custom specifier letter")),
            },
            ':' => {
                out.push(':');
                i += 1;
            }
            '/' => {
                out.push('/');
                i += 1;
            }
            _ if is_specifier(c, p.week.is_some()) => {
                let mut n = 1;
                while chars.get(i + n) == Some(&c) {
                    n += 1;
                }
                write_specifier(p, c, n, &mut out, original)?;
                i += n;
            }
            _ => {
                out.push(c);
                i += 1;
            }
        }
    }
    Ok(out)
}

fn is_specifier(c: char, weeks: bool) -> bool {
    matches!(c, 'd' | 'f' | 'F' | 'g' | 'h' | 'H' | 'K' | 'm' | 'M' | 's' | 't' | 'y' | 'z') || (weeks && c == 'w')
}

fn pad(out: &mut String, v: i64, width: usize) {
    use std::fmt::Write;
    if v < 0 {
        out.push('-');
    }
    let _ = write!(out, "{:0width$}", v.unsigned_abs(), width = width);
}

/// Writes one run of `n` equal specifier letters.
fn write_specifier(p: &DateParts, c: char, n: usize, out: &mut String, original: &str) -> Result<(), PlotterError> {
    let date = p.date;
    match c {
        'd' => match n {
            1 => pad(out, date.day() as i64, 1),
            2 => pad(out, date.day() as i64, 2),
            3 => out.push_str(&DAYS[date.weekday().number_days_from_monday() as usize][..3]),
            _ => out.push_str(DAYS[date.weekday().number_days_from_monday() as usize]),
        },
        'M' => {
            let m = date.month() as u8 as usize;
            match n {
                1 => pad(out, m as i64, 1),
                2 => pad(out, m as i64, 2),
                3 => out.push_str(&MONTHS[m - 1][..3]),
                _ => out.push_str(MONTHS[m - 1]),
            }
        }
        'y' => {
            let y = date.year() as i64;
            match n {
                1 => pad(out, y.rem_euclid(100), 1),
                2 => pad(out, y.rem_euclid(100), 2),
                _ => pad(out, y, n),
            }
        }
        'h' => {
            let h = match p.hour % 12 {
                0 => 12,
                h => h,
            };
            pad(out, h as i64, n.min(2));
        }
        'H' => pad(out, p.hour as i64, n.min(2)),
        'm' => pad(out, p.minute as i64, n.min(2)),
        's' => pad(out, p.second as i64, n.min(2)),
        'f' | 'F' => {
            if n > 7 {
                return Err(bad(original, "more than seven fraction digits ('f' or 'F') are not allowed"));
            }
            let digits = p.ticks / 10u32.pow(7 - n as u32);
            if c == 'f' {
                pad(out, digits as i64, n);
            } else if digits != 0 {
                let mut s = format!("{:0width$}", digits, width = n);
                while s.ends_with('0') {
                    s.pop();
                }
                out.push_str(&s);
            } else if out.ends_with('.') {
                out.pop();
            }
        }
        't' => {
            let am = p.hour < 12;
            out.push_str(match (n, am) {
                (1, true) => "A",
                (1, false) => "P",
                (_, true) => "AM",
                (_, false) => "PM",
            });
        }
        'g' => out.push_str("A.D."),
        'K' => match p.zone {
            DateZone::Unspecified => {}
            DateZone::Utc => out.push('Z'),
            DateZone::Offset(o) => write_offset(out, o, 3),
        },
        'z' => match p.zone {
            DateZone::Unspecified => {
                return Err(bad(original, "'z' writes a time-zone offset, and this date has none (format a date with an offset - an OffsetDateTime - or set the date axis' time_zone)"));
            }
            DateZone::Utc => write_offset(out, UtcOffset::UTC, n),
            DateZone::Offset(o) => write_offset(out, o, n),
        },
        'w' => {
            let week = p.week.unwrap_or(1) as i64;
            for _ in 0..n / 2 {
                pad(out, week, 2);
            }
            if n % 2 == 1 {
                pad(out, week, 1);
            }
        }
        _ => out.extend(std::iter::repeat_n(c, n)),
    }
    Ok(())
}

/// `z` (+h), `zz` (+hh), `zzz` (+hh:mm).
fn write_offset(out: &mut String, o: UtcOffset, n: usize) {
    let total = o.whole_minutes();
    out.push(if total < 0 { '-' } else { '+' });
    let (h, m) = ((total.abs() / 60) as i64, (total.abs() % 60) as i64);
    match n {
        1 => pad(out, h, 1),
        2 => pad(out, h, 2),
        _ => {
            pad(out, h, 2);
            out.push(':');
            pad(out, m, 2);
        }
    }
}

impl super::FormatArgument for PrimitiveDateTime {
    /// A date in a composite format string: `{0:yyyy-MM-dd}` through [`format_date_time`];
    /// `{0}` is the general format `G`.
    fn format_argument(&self, format: Option<&str>) -> Result<String, PlotterError> {
        format_date_time(*self, format.unwrap_or(""))
    }
}

impl super::FormatArgument for OffsetDateTime {
    /// A date with an offset in a composite format string, through [`format_offset_date_time`].
    fn format_argument(&self, format: Option<&str>) -> Result<String, PlotterError> {
        format_offset_date_time(*self, format.unwrap_or(""))
    }
}

impl super::FormatArgument for Date {
    /// A date (at midnight) in a composite format string, through [`format_date_time`].
    fn format_argument(&self, format: Option<&str>) -> Result<String, PlotterError> {
        format_date_time(PrimitiveDateTime::new(*self, time::Time::MIDNIGHT), format.unwrap_or(""))
    }
}
