//! The .NET TIME-SPAN format strings (C# `TimeSpan.ToString(format,
//! CultureInfo.InvariantCulture)`), translated by the library itself.
//!
//! - STANDARD formats: `c` (also `t`, `T`; the default): `[-][d.]hh:mm:ss[.fffffff]`; `g`:
//!   `[-][d:]h:mm:ss[.FFFFFFF]`; `G`: `[-]d:hh:mm:ss.fffffff`.
//! - CUSTOM formats: `d`..`dddddddd` (whole days, at least that many digits), `h hh` (hours of
//!   the day), `m mm`, `s ss`, `f`..`fffffff` (fraction, truncated), `F`..`FFFFFFF` (fraction
//!   without trailing zeros), `'text'` / `"text"`, `\c`, `%c`. As in .NET EVERY other character -
//!   `:` and `.` included - must be quoted or escaped (`hh\:mm`), custom formats write no sign,
//!   and a format .NET rejects is an error that names it. (The time-span AXIS escapes `:` and `.`
//!   in its label format itself - see `TimeSpanAxis`.)
//!
//! A time span is counted in .NET's 100-nanosecond ticks; a `time::Duration` is rounded to the
//! nearest tick.

use time::Duration;

use crate::PlotterError;

/// Writes a duration with a .NET time-span format string (C# `TimeSpan.ToString(format,
/// CultureInfo.InvariantCulture)`); an empty format is `c`.
///
/// ```
/// use codebrix_plotter::utilities::format_time_span;
/// use time::Duration;
/// let d = Duration::seconds(3661) + Duration::milliseconds(250);
/// assert_eq!(format_time_span(d, "").unwrap(), "01:01:01.2500000");
/// assert_eq!(format_time_span(d, "g").unwrap(), "1:01:01.25");
/// assert_eq!(format_time_span(d, "hh\\:mm").unwrap(), "01:01");
/// assert!(format_time_span(d, "hh:mm").is_err()); // ':' must be escaped, as in .NET
/// ```
pub fn format_time_span(value: Duration, format: &str) -> Result<String, PlotterError> {
    let nanos = value.whole_nanoseconds();
    let ticks = (nanos + if nanos >= 0 { 50 } else { -50 }) / 100;
    format_ticks(ticks.clamp(i64::MIN as i128, i64::MAX as i128) as i64, format)
}

fn bad(format: &str, why: &str) -> PlotterError {
    PlotterError::new(format!("the time-span format \"{format}\" cannot be translated: {why}"))
}

const TICKS_PER_SECOND: i64 = 10_000_000;

/// The parts of a tick count: sign, days, hours, minutes, seconds, fraction ticks.
fn split(ticks: i64) -> (bool, u64, u64, u64, u64, u64) {
    let negative = ticks < 0;
    let t = ticks.unsigned_abs();
    let tps = TICKS_PER_SECOND as u64;
    let fraction = t % tps;
    let secs = t / tps;
    (negative, secs / 86400, (secs / 3600) % 24, (secs / 60) % 60, secs % 60, fraction)
}

/// Formats a tick count (100 ns units) with a .NET time-span format.
pub(crate) fn format_ticks(ticks: i64, format: &str) -> Result<String, PlotterError> {
    let (negative, days, hours, minutes, seconds, fraction) = split(ticks);
    let sign = if negative { "-" } else { "" };
    let mut chars = format.chars();
    let single = match (chars.next(), chars.next()) {
        (None, _) => Some('c'),
        (Some(c), None) => Some(c),
        _ => None,
    };
    if let Some(c) = single {
        return match c {
            'c' | 't' | 'T' => {
                let mut s = String::from(sign);
                if days > 0 {
                    s.push_str(&format!("{days}."));
                }
                s.push_str(&format!("{hours:02}:{minutes:02}:{seconds:02}"));
                if fraction > 0 {
                    s.push_str(&format!(".{fraction:07}"));
                }
                Ok(s)
            }
            'g' => {
                let mut s = String::from(sign);
                if days > 0 {
                    s.push_str(&format!("{days}:"));
                }
                s.push_str(&format!("{hours}:{minutes:02}:{seconds:02}"));
                if fraction > 0 {
                    let mut f = format!("{fraction:07}");
                    while f.ends_with('0') {
                        f.pop();
                    }
                    s.push('.');
                    s.push_str(&f);
                }
                Ok(s)
            }
            'G' => Ok(format!("{sign}{days}:{hours:02}:{minutes:02}:{seconds:02}.{fraction:07}")),
            _ => Err(bad(format, &format!("'{c}' is not one of the .NET standard time-span formats (c g G); to use '{c}' as a custom specifier write %{c}"))),
        };
    }
    let chars: Vec<char> = format.chars().collect();
    let mut out = String::new();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        match c {
            '\'' | '"' => {
                let quote = c;
                i += 1;
                loop {
                    match chars.get(i) {
                        None => return Err(bad(format, &format!("the quoted text has no closing {quote}"))),
                        Some(&q) if q == quote => break,
                        Some('\\') => {
                            i += 1;
                            match chars.get(i) {
                                Some(&e) => out.push(e),
                                None => return Err(bad(format, "it ends with a '\\' inside quotes")),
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
                None => return Err(bad(format, "it ends with a '\\'")),
            },
            '%' => match chars.get(i + 1) {
                Some(&e) if e != '%' => {
                    write_span(&mut out, e, 1, (days, hours, minutes, seconds, fraction), format)?;
                    i += 2;
                }
                _ => return Err(bad(format, "a '%' must be followed by one custom specifier letter")),
            },
            'd' | 'h' | 'm' | 's' | 'f' | 'F' => {
                let mut n = 1;
                while chars.get(i + n) == Some(&c) {
                    n += 1;
                }
                write_span(&mut out, c, n, (days, hours, minutes, seconds, fraction), format)?;
                i += n;
            }
            _ => return Err(bad(format, &format!("'{c}' is not a time-span specifier; write literal text in quotes or after a backslash (\"hh\\:mm\")"))),
        }
    }
    Ok(out)
}

fn write_span(out: &mut String, c: char, n: usize, (days, hours, minutes, seconds, fraction): (u64, u64, u64, u64, u64), format: &str) -> Result<(), PlotterError> {
    let two = |v: u64, n: usize, out: &mut String| -> Result<(), PlotterError> {
        match n {
            1 => out.push_str(&v.to_string()),
            2 => out.push_str(&format!("{v:02}")),
            _ => return Err(bad(format, &format!("'{}' may appear at most twice in a row", c))),
        }
        Ok(())
    };
    match c {
        'd' => {
            if n > 8 {
                return Err(bad(format, "at most eight 'd' are allowed"));
            }
            out.push_str(&format!("{days:0n$}"));
        }
        'h' => two(hours, n, out)?,
        'm' => two(minutes, n, out)?,
        's' => two(seconds, n, out)?,
        'f' | 'F' => {
            if n > 7 {
                return Err(bad(format, "more than seven fraction digits ('f' or 'F') are not allowed"));
            }
            let digits = fraction / 10u64.pow(7 - n as u32);
            if c == 'f' {
                out.push_str(&format!("{digits:0n$}"));
            } else if digits != 0 {
                let mut s = format!("{digits:0n$}");
                while s.ends_with('0') {
                    s.pop();
                }
                out.push_str(&s);
            }
        }
        _ => return Err(bad(format, &format!("'{c}' is not a time-span specifier"))),
    }
    Ok(())
}

impl super::FormatArgument for Duration {
    /// A duration in a composite format string: `{0:hh\:mm}` through [`format_time_span`]; `{0}`
    /// is the constant format `c`.
    fn format_argument(&self, format: Option<&str>) -> Result<String, PlotterError> {
        format_time_span(*self, format.unwrap_or(""))
    }
}
