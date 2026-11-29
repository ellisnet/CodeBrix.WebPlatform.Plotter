//! Test support of the shape annotation and financial series tests: the draw calls of a
//! recording in the format of the observation program `Program.cs` (every
//! number in full), and the comparison of two such records with numbers equal to 1e-9.

use crate::rendering::DrawCall;
use crate::{PlotterColor, PlotterRect, PlotterSize, ScreenPoint};

fn n(v: f64) -> String {
    if v.is_nan() {
        "NaN".into()
    } else {
        format!("{v}")
    }
}

fn hex(c: PlotterColor) -> String {
    format!("#{:02X}{:02X}{:02X}{:02X}", c.a, c.r, c.g, c.b)
}

fn pts(p: &[ScreenPoint]) -> String {
    p.iter().map(|q| format!("({},{})", n(q.x), n(q.y))).collect::<Vec<_>>().join(" ")
}

fn rect(r: &PlotterRect) -> String {
    format!("[L{} T{} W{} H{}]", n(r.left), n(r.top), n(r.width), n(r.height))
}

fn dash(d: &Option<Vec<f64>>) -> String {
    match d {
        None => "solid".to_string(),
        Some(d) => format!("dash[{}]", d.iter().map(|v| n(*v)).collect::<Vec<_>>().join(",")),
    }
}

/// A recorded call in the observation program's format; `None` for the calls the tables leave
/// out (axis tick batches, numeric axis labels, tool tips).
pub(crate) fn format_exact(c: &DrawCall) -> Option<String> {
    Some(match c {
        DrawCall::Line { points, stroke, thickness, edge_rendering_mode, dash_array, line_join } => {
            format!("Line {} stroke={} t={} {:?} {} {:?}", pts(points), hex(*stroke), n(*thickness), edge_rendering_mode, dash(dash_array), line_join)
        }
        DrawCall::LineSegments { .. } | DrawCall::ToolTip(_) => return None,
        DrawCall::Polygon { points, fill, stroke, thickness, edge_rendering_mode, dash_array, line_join } => {
            format!("Polygon {} fill={} stroke={} t={} {:?} {} {:?}", pts(points), hex(*fill), hex(*stroke), n(*thickness), edge_rendering_mode, dash(dash_array), line_join)
        }
        DrawCall::Polygons { polygons, fill, stroke, thickness, edge_rendering_mode } => {
            let p: Vec<String> = polygons.iter().map(|q| pts(q)).collect();
            format!("Polygons n={} fill={} stroke={} t={} {:?} {}", polygons.len(), hex(*fill), hex(*stroke), n(*thickness), edge_rendering_mode, p.join(" | "))
        }
        DrawCall::Rectangle { rectangle, fill, stroke, thickness, edge_rendering_mode } => {
            format!("Rectangle {} fill={} stroke={} t={} {:?}", rect(rectangle), hex(*fill), hex(*stroke), n(*thickness), edge_rendering_mode)
        }
        DrawCall::Rectangles { rectangles, fill, stroke, thickness, edge_rendering_mode } => {
            let r: Vec<String> = rectangles.iter().map(rect).collect();
            format!("Rectangles n={} fill={} stroke={} t={} {:?} {}", rectangles.len(), hex(*fill), hex(*stroke), n(*thickness), edge_rendering_mode, r.join(" "))
        }
        DrawCall::Ellipse { extents, fill, stroke, thickness, edge_rendering_mode } => {
            format!("Ellipse {} fill={} stroke={} t={} {:?}", rect(extents), hex(*fill), hex(*stroke), n(*thickness), edge_rendering_mode)
        }
        DrawCall::Ellipses { extents, fill, stroke, thickness, edge_rendering_mode } => {
            let r: Vec<String> = extents.iter().map(rect).collect();
            format!("Ellipses n={} fill={} stroke={} t={} {:?} {}", extents.len(), hex(*fill), hex(*stroke), n(*thickness), edge_rendering_mode, r.join(" "))
        }
        DrawCall::Text { position, text, fill, font_family, font_size, font_weight, rotation, horizontal_alignment, vertical_alignment, max_size } => {
            use crate::{HorizontalAlignment as H, VerticalAlignment as V};
            let numeric = !text.is_empty() && text.chars().all(|ch| ch.is_ascii_digit() || ch == '.' || ch == '-') && !text.starts_with('.');
            let axis_align = matches!((horizontal_alignment, vertical_alignment), (H::Center, V::Top) | (H::Right, V::Middle) | (H::Left, V::Middle) | (H::Center, V::Bottom));
            if numeric && *rotation == 0.0 && max_size.is_none() && axis_align {
                return None;
            }
            let max = match max_size {
                None => "none".to_string(),
                Some(PlotterSize { width, height }) => format!("{}x{}", n(*width), n(*height)),
            };
            format!(
                "Text '{}' at ({},{}) fill={} font={} size={} weight={} rot={} {:?}/{:?} max={}",
                text.replace('\n', "\\n"),
                n(position.x),
                n(position.y),
                hex(*fill),
                font_family.as_deref().unwrap_or("null"),
                n(*font_size),
                n(*font_weight),
                n(*rotation),
                horizontal_alignment,
                vertical_alignment,
                max
            )
        }
        DrawCall::Image { image_size, source, destination, opacity, interpolate } => format!(
            "Image {}x{} src=[{},{},{},{}] dst=[{},{},{},{}] opacity={} interpolate={}",
            image_size.0,
            image_size.1,
            n(source[0]),
            n(source[1]),
            n(source[2]),
            n(source[3]),
            n(destination[0]),
            n(destination[1]),
            n(destination[2]),
            n(destination[3]),
            n(*opacity),
            if *interpolate { "True" } else { "False" }
        ),
        DrawCall::PushClip(r) => format!("PushClip {}", rect(r)),
        DrawCall::PopClip => "PopClip".to_string(),
        DrawCall::CleanUp => "CleanUp".to_string(),
    })
}

/// The calls of a recording as the tables hold them.
pub(crate) fn exact_lines(calls: &[DrawCall]) -> Vec<String> {
    calls.iter().filter_map(format_exact).collect()
}

/// A line split into its text and its numbers (a number: an optional sign, digits, an optional
/// fraction and exponent; or NaN / Infinity).
fn tokens(s: &str) -> (Vec<String>, Vec<f64>) {
    let mut text = Vec::new();
    let mut nums = Vec::new();
    let b = s.as_bytes();
    let mut i = 0;
    let mut cur = String::new();
    while i < b.len() {
        let rest = &s[i..];
        let starts_number = |k: usize| k < b.len() && (b[k].is_ascii_digit());
        let is_num = (b[i] == b'-' && starts_number(i + 1) && (i == 0 || !b[i - 1].is_ascii_alphanumeric())) || (b[i].is_ascii_digit() && (i == 0 || !b[i - 1].is_ascii_alphabetic() || b[i - 1] == b'L' || b[i - 1] == b'T' || b[i - 1] == b'W' || b[i - 1] == b'H'));
        if rest.starts_with("NaN") {
            text.push(std::mem::take(&mut cur));
            nums.push(f64::NAN);
            i += 3;
            continue;
        }
        if rest.starts_with("-Infinity") || rest.starts_with("Infinity") {
            text.push(std::mem::take(&mut cur));
            let neg = rest.starts_with('-');
            nums.push(if neg { f64::NEG_INFINITY } else { f64::INFINITY });
            i += if neg { 9 } else { 8 };
            continue;
        }
        if is_num {
            let start = i;
            i += 1;
            while i < b.len() && (b[i].is_ascii_digit() || b[i] == b'.') {
                i += 1;
            }
            if i < b.len() && (b[i] == b'e' || b[i] == b'E') && i + 1 < b.len() && (b[i + 1].is_ascii_digit() || b[i + 1] == b'-' || b[i + 1] == b'+') {
                i += 2;
                while i < b.len() && b[i].is_ascii_digit() {
                    i += 1;
                }
            }
            text.push(std::mem::take(&mut cur));
            nums.push(s[start..i].parse::<f64>().unwrap_or(f64::NAN));
            continue;
        }
        cur.push(b[i] as char);
        i += 1;
    }
    text.push(cur);
    (text, nums)
}

/// True when two numbers agree: both NaN, equal infinities, or within 1e-9 (absolute) / 1e-12
/// (relative).
pub(crate) fn near(a: f64, b: f64) -> bool {
    (a.is_nan() && b.is_nan()) || a == b || (a - b).abs() <= 1e-9 || (a - b).abs() <= 1e-12 * a.abs().max(b.abs())
}

/// True when two formatted lines agree: the same text, numbers equal to 1e-9.
pub(crate) fn lines_agree(a: &str, b: &str) -> bool {
    let (ta, na) = tokens(a);
    let (tb, nb) = tokens(b);
    ta == tb && na.len() == nb.len() && na.iter().zip(&nb).all(|(x, y)| near(*x, *y))
}

/// The first difference between a recording and an observed record (one call per line), if any.
pub(crate) fn first_difference(label: &str, got: &[String], want: &str) -> Option<String> {
    let want: Vec<&str> = want.split('\n').filter(|l| !l.is_empty()).collect();
    let n = got.len().max(want.len());
    for i in 0..n {
        let g = got.get(i).map(String::as_str).unwrap_or("<nothing>");
        let w = want.get(i).copied().unwrap_or("<nothing>");
        if !lines_agree(g, w) {
            return Some(format!("{label} call {i} of {}/{}:\n   got  {g}\n   .NET {w}", got.len(), want.len()));
        }
    }
    None
}

#[test]
fn the_exact_comparison_reads_numbers_and_text() {
    assert!(lines_agree("Line (1,2.5) (3,-4E-05) stroke=#FF000000 t=1", "Line (1.0000000000001,2.5) (3,-0.00004) stroke=#FF000000 t=1"));
    assert!(!lines_agree("Line (1,2) stroke=#FF000000", "Line (1,2.1) stroke=#FF000000"));
    assert!(lines_agree("Rectangle [L1 TNaN W2 HNaN]", "Rectangle [L1 TNaN W2 HNaN]"));
    assert!(!lines_agree("Text 'a' at (1,2)", "Text 'b' at (1,2)"));
    assert!(lines_agree("Rectangle [L-4.68 T1e21 W2 H3]", "Rectangle [L-4.68 T1E+21 W2 H3]"));
}
