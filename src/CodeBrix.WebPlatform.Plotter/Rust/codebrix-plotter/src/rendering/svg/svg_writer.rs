//! The text-level side of the SVG writer: numbers, escaping, paints, path data and the base64
//! form of embedded pictures. Plain string writing (no XML library): every attribute value and
//! every text written goes through [`escape_attribute`] or [`escape_text`], which also drop the
//! characters XML 1.0 does not allow.

use std::fmt::Write;

use codebrix_webgpu_animation::kurbo::{Affine, BezPath, PathEl};

use crate::PlotterColor;

/// How many decimals a coordinate is written with (CSS pixels: a thousandth of a pixel).
const DECIMALS: usize = 3;

/// Writes a number with at most three decimals, without trailing zeros, never "-0" and never in
/// exponent form. A number that is not finite is written as 0 (callers leave out what is not
/// finite before they get here).
pub(crate) fn write_number(out: &mut String, v: f64) {
    if !v.is_finite() {
        out.push('0');
        return;
    }
    let start = out.len();
    let _ = write!(out, "{v:.DECIMALS$}");
    if out[start..].contains('.') {
        while out.ends_with('0') {
            out.pop();
        }
        if out.ends_with('.') {
            out.pop();
        }
    }
    if &out[start..] == "-0" {
        out.truncate(start);
        out.push('0');
    }
}

/// A number as [`write_number`] writes it.
pub(crate) fn number(v: f64) -> String {
    let mut s = String::new();
    write_number(&mut s, v);
    s
}

/// True for a character XML 1.0 allows in a document.
fn is_xml_char(c: char) -> bool {
    matches!(c, '\u{9}' | '\u{A}' | '\u{D}' | '\u{20}'..='\u{D7FF}' | '\u{E000}'..='\u{FFFD}' | '\u{10000}'..='\u{10FFFF}')
}

/// Text content escaped for an element's body: `&`, `<`, `>` as entities; characters XML does
/// not allow are left out.
pub(crate) fn escape_text(out: &mut String, text: &str) {
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            c if is_xml_char(c) => out.push(c),
            _ => {}
        }
    }
}

/// A value escaped for a double-quoted attribute: `&`, `<`, `>`, `"` and `'` as entities, tabs
/// and line breaks as character references (an attribute value's own line breaks would be
/// normalised to spaces by a reader); characters XML does not allow are left out.
pub(crate) fn escape_attribute(out: &mut String, value: &str) {
    for c in value.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            '\t' => out.push_str("&#9;"),
            '\n' => out.push_str("&#10;"),
            '\r' => out.push_str("&#13;"),
            c if is_xml_char(c) => out.push(c),
            _ => {}
        }
    }
}

/// Writes ` name="value"` with the value escaped.
pub(crate) fn attribute(out: &mut String, name: &str, value: &str) {
    out.push(' ');
    out.push_str(name);
    out.push_str("=\"");
    escape_attribute(out, value);
    out.push('"');
}

/// Writes ` name="number"`.
pub(crate) fn number_attribute(out: &mut String, name: &str, v: f64) {
    out.push(' ');
    out.push_str(name);
    out.push_str("=\"");
    write_number(out, v);
    out.push('"');
}

/// Writes a paint: ` fill="#rrggbb"` (or `stroke`) and, for a see-through colour, its opacity
/// (` fill-opacity="0.5"`); ` fill="none"` for an invisible colour. Colours are straight-alpha
/// sRGB, as SVG's are.
pub(crate) fn paint(out: &mut String, property: &str, color: PlotterColor) {
    out.push(' ');
    out.push_str(property);
    if color.is_invisible() {
        out.push_str("=\"none\"");
        return;
    }
    let _ = write!(out, "=\"#{:02x}{:02x}{:02x}\"", color.r, color.g, color.b);
    if color.a < 255 {
        out.push(' ');
        out.push_str(property);
        out.push_str("-opacity=\"");
        write_number(out, color.a as f64 / 255.0);
        out.push('"');
    }
}

/// The CSS font-family value of a family name: quoted, with its own quotes and backslashes
/// escaped (CSS), so that a name with spaces or digits is read as one family.
pub(crate) fn css_family(family: &str) -> String {
    let mut s = String::with_capacity(family.len() + 2);
    s.push('\'');
    for c in family.chars() {
        if c == '\'' || c == '\\' {
            s.push('\\');
        }
        s.push(c);
    }
    s.push('\'');
    s
}

/// Writes the path data of a kurbo path, every point mapped through `transform`.
pub(crate) fn write_path_data(out: &mut String, path: &BezPath, transform: Affine) {
    // One command letter per element, its points after it separated by spaces.
    let points = |out: &mut String, letter: char, ps: &[codebrix_webgpu_animation::kurbo::Point]| {
        out.push(letter);
        for (i, p) in ps.iter().enumerate() {
            let p = transform * *p;
            if i > 0 {
                out.push(' ');
            }
            write_number(out, p.x);
            out.push(',');
            write_number(out, p.y);
        }
    };
    for (i, el) in path.elements().iter().enumerate() {
        if i > 0 {
            out.push(' ');
        }
        match *el {
            PathEl::MoveTo(p) => points(out, 'M', &[p]),
            PathEl::LineTo(p) => points(out, 'L', &[p]),
            PathEl::QuadTo(a, b) => points(out, 'Q', &[a, b]),
            PathEl::CurveTo(a, b, c) => points(out, 'C', &[a, b, c]),
            PathEl::ClosePath => out.push('Z'),
        }
    }
}

const BASE64: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

/// Appends the base64 form (RFC 4648, with padding) of `bytes`.
pub(crate) fn write_base64(out: &mut String, bytes: &[u8]) {
    out.reserve(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let b = [chunk[0], *chunk.get(1).unwrap_or(&0), *chunk.get(2).unwrap_or(&0)];
        let n = (b[0] as u32) << 16 | (b[1] as u32) << 8 | b[2] as u32;
        out.push(BASE64[(n >> 18) as usize & 63] as char);
        out.push(BASE64[(n >> 12) as usize & 63] as char);
        out.push(if chunk.len() > 1 { BASE64[(n >> 6) as usize & 63] as char } else { '=' });
        out.push(if chunk.len() > 2 { BASE64[n as usize & 63] as char } else { '=' });
    }
}
