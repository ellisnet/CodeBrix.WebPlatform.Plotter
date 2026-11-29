//! The .NET CUSTOM number formats (`0.00`, `#,##0`, `0.0%`, `0.0E+00`, `'text'0`, `pos;neg;zero`
//! ...), translated: see [`super::format_number`]. The value's 15 significant digits are taken
//! first and then rounded half away from zero at the place the format asks for, which is what
//! .NET does (observed: `0.00` of 1.005 is `1.01`, `0` of 2.5 is `3`).

use super::number_format::{group, significant_digits};
use crate::PlotterError;

#[derive(Debug)]
enum Token {
    Literal(String),
    IntDigit,
    Point,
    FracDigit,
    Exponent { upper: bool, always_sign: bool, min_digits: usize },
}

#[derive(Debug, Default)]
struct Section {
    tokens: Vec<Token>,
    int_placeholders: usize,
    int_min: usize,
    frac_min: usize,
    frac_max: usize,
    grouping: bool,
    /// Decimal places the value is shifted by (+2 per %, +3 per permille, -3 per scaling comma).
    scale: i32,
    has_exponent: bool,
}

/// Formats with a custom format string.
pub(crate) fn custom(value: f64, format: &str) -> Result<String, PlotterError> {
    let sections: Vec<Section> = split_sections(format)?.iter().map(|s| parse_section(s)).collect::<Result<_, _>>()?;
    let negative = value.is_sign_negative();
    let a = value.abs();
    let first = &sections[0];
    // Two or three sections: a negative value uses the second (no automatic minus sign) unless
    // it is empty or the value rounds to zero there.
    if negative && sections.len() >= 2 && !sections[1].tokens.is_empty() {
        let (text, zero) = format_section(&sections[1], a);
        if !zero {
            return Ok(text);
        }
        if sections.len() >= 3 {
            return Ok(format_section(&sections[2], a).0);
        }
        let (text, _) = format_section(first, a);
        return Ok(if text.is_empty() { text } else { format!("-{text}") });
    }
    let (text, zero) = format_section(first, a);
    if zero && sections.len() >= 3 {
        return Ok(format_section(&sections[2], a).0);
    }
    if negative && !text.is_empty() {
        return Ok(format!("-{text}"));
    }
    Ok(text)
}

/// Splits on `;` outside quotes and escapes; at most three sections are used, as in .NET.
fn split_sections(format: &str) -> Result<Vec<String>, PlotterError> {
    let mut sections = vec![String::new()];
    let mut chars = format.chars();
    let mut quote: Option<char> = None;
    while let Some(c) = chars.next() {
        let cur = sections.last_mut().unwrap();
        match (quote, c) {
            (Some(q), c) if c == q => {
                quote = None;
                cur.push(c);
            }
            (Some(_), c) => cur.push(c),
            (None, '\\') => {
                cur.push('\\');
                match chars.next() {
                    Some(n) => cur.push(n),
                    None => return Err(PlotterError::new(format!("the number format string \"{format}\" cannot be translated: it ends with a lone '\\'"))),
                }
            }
            (None, '\'') | (None, '"') => {
                quote = Some(c);
                cur.push(c);
            }
            (None, ';') => sections.push(String::new()),
            (None, c) => cur.push(c),
        }
    }
    if quote.is_some() {
        return Err(PlotterError::new(format!("the number format string \"{format}\" cannot be translated: a quoted literal is not closed")));
    }
    sections.truncate(3);
    Ok(sections)
}

fn parse_section(s: &str) -> Result<Section, PlotterError> {
    let mut sec = Section::default();
    let chars: Vec<char> = s.chars().collect();
    let mut i = 0;
    let mut seen_point = false;
    let mut pending_commas = 0;
    let mut first_int_zero: Option<usize> = None;
    let mut literal = String::new();
    let flush = |literal: &mut String, tokens: &mut Vec<Token>| {
        if !literal.is_empty() {
            tokens.push(Token::Literal(std::mem::take(literal)));
        }
    };
    while i < chars.len() {
        let c = chars[i];
        match c {
            '0' | '#' if !seen_point => {
                if pending_commas > 0 && sec.int_placeholders > 0 {
                    sec.grouping = true;
                }
                pending_commas = 0;
                if c == '0' && first_int_zero.is_none() {
                    first_int_zero = Some(sec.int_placeholders);
                }
                sec.int_placeholders += 1;
                flush(&mut literal, &mut sec.tokens);
                sec.tokens.push(Token::IntDigit);
            }
            '0' | '#' => {
                sec.frac_max += 1;
                if c == '0' {
                    sec.frac_min = sec.frac_max;
                }
                flush(&mut literal, &mut sec.tokens);
                sec.tokens.push(Token::FracDigit);
            }
            ',' if !seen_point => pending_commas += 1,
            ',' => {}
            '.' if !seen_point => {
                sec.scale -= 3 * pending_commas;
                pending_commas = 0;
                seen_point = true;
                flush(&mut literal, &mut sec.tokens);
                sec.tokens.push(Token::Point);
            }
            '.' => {}
            '%' => {
                sec.scale += 2;
                literal.push('%');
            }
            '\u{2030}' => {
                sec.scale += 3;
                literal.push('\u{2030}');
            }
            'E' | 'e' => {
                let mut j = i + 1;
                let mut always_sign = false;
                if j < chars.len() && (chars[j] == '+' || chars[j] == '-') {
                    always_sign = chars[j] == '+';
                    j += 1;
                }
                let zeros = chars[j..].iter().take_while(|&&z| z == '0').count();
                if zeros > 0 && !sec.has_exponent {
                    flush(&mut literal, &mut sec.tokens);
                    sec.tokens.push(Token::Exponent { upper: c == 'E', always_sign, min_digits: zeros });
                    sec.has_exponent = true;
                    i = j + zeros;
                    continue;
                }
                literal.push(c);
            }
            '\\' => {
                i += 1;
                if i < chars.len() {
                    literal.push(chars[i]);
                }
            }
            '\'' | '"' => {
                i += 1;
                while i < chars.len() && chars[i] != c {
                    literal.push(chars[i]);
                    i += 1;
                }
            }
            _ => {
                if !seen_point && pending_commas > 0 {
                    sec.scale -= 3 * pending_commas;
                    pending_commas = 0;
                }
                literal.push(c);
            }
        }
        i += 1;
    }
    if !seen_point {
        sec.scale -= 3 * pending_commas;
    }
    flush(&mut literal, &mut sec.tokens);
    sec.int_min = first_int_zero.map(|z| sec.int_placeholders - z).unwrap_or(0);
    Ok(sec)
}

/// Rounds a digit string (first digit at decimal exponent `exp`) to its first `keep` digits,
/// half away from zero. Returns the new digits and exponent ("0" and 0 when nothing is left).
fn round_half_away(digits: &str, exp: i32, keep: i32) -> (Vec<u8>, i32) {
    let d: Vec<u8> = digits.bytes().map(|b| b - b'0').collect();
    if keep < 0 {
        return (vec![0], 0);
    }
    let keep = keep as usize;
    if keep >= d.len() {
        return (d, exp);
    }
    let mut out: Vec<u8> = d[..keep].to_vec();
    if d[keep] >= 5 {
        let mut i = out.len();
        loop {
            if i == 0 {
                out.insert(0, 1);
                return (out, exp + 1);
            }
            i -= 1;
            if out[i] == 9 {
                out[i] = 0;
            } else {
                out[i] += 1;
                break;
            }
        }
    }
    if out.is_empty() {
        return (vec![0], 0);
    }
    (out, exp)
}

/// Formats a value of 0 or more with one section; also says whether it rounded to zero.
fn format_section(sec: &Section, a: f64) -> (String, bool) {
    let (digits, mut exp) = if a == 0.0 { ("0".to_string(), 0) } else { significant_digits(a, Some(15)) };
    if a != 0.0 {
        exp += sec.scale;
    }
    let (int_str, frac_str, exp_out, zero) = if sec.has_exponent {
        let n_int = sec.int_placeholders.max(1) as i32;
        let keep = n_int + sec.frac_max as i32;
        let (mut d, mut e) = round_half_away(&digits, exp, keep);
        if d.len() > keep as usize {
            d.truncate(keep as usize);
        }
        let zero = d.iter().all(|&x| x == 0);
        if zero {
            e = n_int - 1;
        }
        let exp_out = e - (n_int - 1);
        while d.len() < keep as usize {
            d.push(0);
        }
        let int: String = d[..n_int as usize].iter().map(|x| (b'0' + x) as char).collect();
        let frac: String = d[n_int as usize..].iter().map(|x| (b'0' + x) as char).collect();
        (int, frac, exp_out, zero)
    } else {
        let keep = exp + 1 + sec.frac_max as i32;
        let (d, e) = round_half_away(&digits, exp, keep);
        let zero = d.iter().all(|&x| x == 0);
        let mut int = String::new();
        let mut frac = String::new();
        if !zero {
            for (i, x) in d.iter().enumerate() {
                let place = e - i as i32;
                if place >= 0 {
                    int.push((b'0' + x) as char);
                } else {
                    let pos = (-place - 1) as usize;
                    while frac.len() < pos {
                        frac.push('0');
                    }
                    frac.push((b'0' + x) as char);
                }
            }
            if e > 0 && (d.len() as i32) <= e {
                for _ in 0..(e + 1 - d.len() as i32) {
                    int.push('0');
                }
            }
        }
        (int, frac, 0, zero)
    };
    // Integer digits: no leading zeros, padded to the minimum.
    let mut int = int_str.trim_start_matches('0').to_string();
    while int.len() < sec.int_min {
        int.insert(0, '0');
    }
    if sec.has_exponent && int.is_empty() && sec.int_placeholders > 0 {
        int.push('0');
    }
    if sec.grouping {
        int = group(&int);
    }
    // Fraction digits: padded to frac_max, trailing zeros trimmed down to frac_min.
    let mut frac = frac_str;
    frac.truncate(sec.frac_max);
    while frac.len() < sec.frac_max {
        frac.push('0');
    }
    while frac.len() > sec.frac_min && frac.ends_with('0') {
        frac.pop();
    }
    // Integer digits are placed right-aligned over the integer placeholders (a literal between
    // two placeholders lands inside the number, as in .NET); the first placeholder takes every
    // extra leading digit. With grouping they all go to the first placeholder.
    let int_chars: Vec<char> = int.chars().collect();
    let n = sec.int_placeholders;
    let mut int_seen = 0;
    let mut frac_seen = 0;
    let frac_chars: Vec<char> = frac.chars().collect();
    let mut out = String::new();
    for t in &sec.tokens {
        match t {
            Token::Literal(s) => out.push_str(s),
            Token::IntDigit => {
                let k = int_seen;
                int_seen += 1;
                if sec.grouping {
                    if k == 0 {
                        out.push_str(&int);
                    }
                    continue;
                }
                let len = int_chars.len();
                if k == 0 {
                    let lead = len.saturating_sub(n - 1);
                    out.extend(&int_chars[..lead]);
                } else if len + k >= n {
                    out.push(int_chars[len + k - n]);
                }
            }
            Token::Point => {
                if n == 0 {
                    out.push_str(&int);
                }
                if !frac.is_empty() {
                    out.push('.');
                }
            }
            Token::FracDigit => {
                if let Some(c) = frac_chars.get(frac_seen) {
                    out.push(*c);
                }
                frac_seen += 1;
            }
            Token::Exponent { upper, always_sign, min_digits } => {
                out.push(if *upper { 'E' } else { 'e' });
                if exp_out < 0 {
                    out.push('-');
                } else if *always_sign {
                    out.push('+');
                }
                out.push_str(&format!("{:0width$}", exp_out.abs(), width = *min_digits));
            }
        }
    }
    (out, zero)
}
