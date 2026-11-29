//! The .NET NUMBER format strings, translated: what `double.ToString(format,
//! CultureInfo.InvariantCulture)` writes, for the standard formats F, N, E, G, P and R (either
//! case, with a precision) and for custom formats (`0`, `#`, `.`, `,`, `%`, `‰`, `E+0`, quoted
//! literals, `\` escapes, `;` sections). The invariant culture is the one rule: `.` decimal point,
//! `,` group separator, `NaN`, `Infinity`, `-Infinity`. A format this crate cannot translate is an
//! ERROR that says so, never a guess - use a label formatter closure instead.
//!
//! Rounding is the .NET rounding, observed: the standard formats round the exact
//! binary value half to even (`F2` of 0.125 is `0.12`); custom formats round the value's 15
//! significant digits half away from zero (`0.00` of 0.125 is `0.13`, of 1.005 is `1.01`). A
//! negative value keeps its minus sign when it rounds to zero (`F1` of -0.0001 is `-0.0`), as
//! .NET does.

use crate::PlotterError;

/// Writes `value` as `format` would in .NET with the invariant culture. An empty format is
/// `G` (the shortest text that reads back as the same number).
pub fn format_number(value: f64, format: &str) -> Result<String, PlotterError> {
    if value.is_nan() {
        return Ok("NaN".to_string());
    }
    if value.is_infinite() {
        return Ok(if value > 0.0 { "Infinity".to_string() } else { "-Infinity".to_string() });
    }
    if format.is_empty() {
        return Ok(general(value, None, 'E'));
    }
    if format.contains('{') || format.contains('}') {
        return Err(untranslatable(format, "it contains braces - that is a composite format (\"{0:0.00}\"); a number format is what follows the colon (\"0.00\")"));
    }
    match parse_standard(format) {
        Some((letter, precision)) => standard(value, letter, precision, format),
        None => super::number_format_custom::custom(value, format),
    }
}

/// `Some((letter, precision))` when the format is a standard one: a letter and up to nine
/// digits.
fn parse_standard(format: &str) -> Option<(char, Option<usize>)> {
    let mut chars = format.chars();
    let letter = chars.next()?;
    if !letter.is_ascii_alphabetic() {
        return None;
    }
    let rest = chars.as_str();
    if rest.len() > 9 || !rest.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    Some((letter, if rest.is_empty() { None } else { rest.parse().ok() }))
}

fn standard(value: f64, letter: char, precision: Option<usize>, format: &str) -> Result<String, PlotterError> {
    let neg = value.is_sign_negative();
    let a = value.abs();
    let sign = if neg { "-" } else { "" };
    Ok(match letter {
        'F' | 'f' => format!("{sign}{}", fixed(a, precision.unwrap_or(2))),
        'N' | 'n' => format!("{sign}{}", group(&fixed(a, precision.unwrap_or(2)))),
        'P' | 'p' => format!("{sign}{} %", group(&percent(a, precision.unwrap_or(2)))),
        'E' | 'e' => {
            let (mantissa, exp) = scientific_digits(a, precision.unwrap_or(6));
            let e = if letter == 'E' { 'E' } else { 'e' };
            format!("{sign}{mantissa}{e}{}{:03}", if exp < 0 { '-' } else { '+' }, exp.abs())
        }
        'G' | 'g' => general(value, precision.filter(|p| *p > 0), if letter == 'G' { 'E' } else { 'e' }),
        'R' | 'r' => general(value, None, 'E'),
        'C' | 'c' => return Err(untranslatable(format, "the currency format is not offered (it depends on a culture); use a label formatter")),
        'D' | 'd' | 'X' | 'x' | 'B' | 'b' => return Err(untranslatable(format, "this format is for integers only (.NET refuses it for a double too)")),
        _ => return Err(untranslatable(format, "it is not a .NET standard number format")),
    })
}

fn untranslatable(format: &str, why: &str) -> PlotterError {
    PlotterError::new(format!("the number format string \"{format}\" cannot be translated: {why}. Supported: F, N, E, G, P, R (with a precision) and custom formats such as 0.00, #,##0, 0.0%, 0.0E+00"))
}

/// The value (0 or more) with `decimals` digits after the point, rounded half to even on the
/// exact binary value.
fn fixed(a: f64, decimals: usize) -> String {
    format!("{a:.decimals$}")
}

/// The value times 100 with `decimals` digits after the point: the exact decimal digits of the
/// value with two more decimals, the point moved two places (no rounding error from a multiply,
/// as .NET).
fn percent(a: f64, decimals: usize) -> String {
    let s = fixed(a, decimals + 2);
    let (int, frac) = s.split_once('.').unwrap_or((&s, ""));
    let (moved, rest) = frac.split_at(2.min(frac.len()));
    let int = format!("{int}{moved}");
    let int = int.trim_start_matches('0');
    let int = if int.is_empty() { "0" } else { int };
    if rest.is_empty() {
        int.to_string()
    } else {
        format!("{int}.{rest}")
    }
}

/// Inserts `,` every three digits into the integer part of a plain number.
pub(crate) fn group(s: &str) -> String {
    let (int, rest) = match s.find('.') {
        Some(i) => (&s[..i], &s[i..]),
        None => (s, ""),
    };
    let mut out = String::with_capacity(s.len() + int.len() / 3);
    for (i, c) in int.chars().enumerate() {
        if i > 0 && (int.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(c);
    }
    out.push_str(rest);
    out
}

/// `(mantissa with `decimals` digits after the point, decimal exponent)` of a value of 0 or more,
/// rounded half to even on the exact binary value.
fn scientific_digits(a: f64, decimals: usize) -> (String, i32) {
    let s = format!("{a:.decimals$e}");
    let (m, e) = s.split_once('e').unwrap_or((&s, "0"));
    (m.to_string(), e.parse().unwrap_or(0))
}

/// The significant digits (no leading or trailing zeros, at least "0") and the decimal exponent
/// of the first digit, of a value of 0 or more: the shortest digits that read back as the same
/// number when `precision` is None, else `precision` significant digits rounded half to even.
pub(crate) fn significant_digits(a: f64, precision: Option<usize>) -> (String, i32) {
    let s = match precision {
        Some(p) => format!("{a:.prec$e}", prec = p.max(1) - 1),
        None => format!("{a:e}"),
    };
    let (m, e) = s.split_once('e').unwrap_or((&s, "0"));
    let exp: i32 = e.parse().unwrap_or(0);
    let mut digits: String = m.chars().filter(|c| c.is_ascii_digit()).collect();
    while digits.len() > 1 && digits.ends_with('0') {
        digits.pop();
    }
    (digits, exp)
}

/// The general format: fixed notation unless the exponent is below -4 or at least the precision
/// (17 for the shortest form, as observed: 1E+16 is written in full, 1E+17 is not); the exponent
/// written with its sign and at least two digits.
fn general(value: f64, precision: Option<usize>, e: char) -> String {
    let sign = if value.is_sign_negative() { "-" } else { "" };
    let a = value.abs();
    let (digits, exp) = significant_digits(a, precision);
    if a == 0.0 {
        return format!("{sign}0");
    }
    let limit = precision.map(|p| p as i32).unwrap_or(17);
    if exp < -4 || exp >= limit {
        let mantissa = if digits.len() > 1 { format!("{}.{}", &digits[..1], &digits[1..]) } else { digits };
        return format!("{sign}{mantissa}{e}{}{:02}", if exp < 0 { '-' } else { '+' }, exp.abs());
    }
    format!("{sign}{}", place_point(&digits, exp))
}

/// Plain decimal text of digits whose first digit has decimal exponent `exp`.
pub(crate) fn place_point(digits: &str, exp: i32) -> String {
    if exp < 0 {
        format!("0.{}{}", "0".repeat((-exp - 1) as usize), digits)
    } else {
        let int_len = exp as usize + 1;
        if digits.len() <= int_len {
            format!("{}{}", digits, "0".repeat(int_len - digits.len()))
        } else {
            format!("{}.{}", &digits[..int_len], &digits[int_len..])
        }
    }
}
