//! Test support: recorded draw calls written in the format of the observation program
//! (`Program.cs`, numbers as C# "0.####", every point listed), and the comparison
//! of a recording against an observed .NET record.

use crate::rendering::{DrawCall, RecordingRenderContext};
use crate::utilities::format_number;
use crate::{PlotModel, PlotterColor, PlotterRect, PlotterSize, ScreenPoint};

pub(crate) fn f4(v: f64) -> String {
    format_number(v, "0.####").unwrap()
}

pub(crate) fn hex(c: PlotterColor) -> String {
    format!("#{:02X}{:02X}{:02X}{:02X}", c.a, c.r, c.g, c.b)
}

fn pts(p: &[ScreenPoint]) -> String {
    p.iter().map(|q| format!("({},{})", f4(q.x), f4(q.y))).collect::<Vec<_>>().join(" ")
}

fn rect(r: &PlotterRect) -> String {
    format!("[L{} T{} W{} H{}]", f4(r.left), f4(r.top), f4(r.width), f4(r.height))
}

fn dash(d: &Option<Vec<f64>>) -> String {
    match d {
        None => "solid".to_string(),
        Some(d) => format!("dash[{}]", d.iter().map(|v| f4(*v)).collect::<Vec<_>>().join(",")),
    }
}

/// A recorded call as the observation program printed it.
pub(crate) fn line_of(c: &DrawCall) -> String {
    match c {
        DrawCall::Line { points, stroke, thickness, edge_rendering_mode, dash_array, line_join } => {
            format!("Line n={} {} stroke={} t={} {:?} {} {:?}", points.len(), pts(points), hex(*stroke), f4(*thickness), edge_rendering_mode, dash(dash_array), line_join)
        }
        DrawCall::LineSegments { points, stroke, thickness, edge_rendering_mode, dash_array, line_join } => {
            format!("LineSegments n={} {} stroke={} t={} {:?} {} {:?}", points.len(), pts(points), hex(*stroke), f4(*thickness), edge_rendering_mode, dash(dash_array), line_join)
        }
        DrawCall::Polygon { points, fill, stroke, thickness, edge_rendering_mode, dash_array, line_join } => {
            format!("Polygon n={} {} fill={} stroke={} t={} {:?} {} {:?}", points.len(), pts(points), hex(*fill), hex(*stroke), f4(*thickness), edge_rendering_mode, dash(dash_array), line_join)
        }
        // The recording context keeps no dash array or join for polygons; the series pass solid / Miter.
        DrawCall::Polygons { polygons, fill, stroke, thickness, edge_rendering_mode } => format!(
            "Polygons n={} {} fill={} stroke={} t={} {:?} solid Miter",
            polygons.len(),
            polygons.iter().map(|p| pts(p)).collect::<Vec<_>>().join(" | "),
            hex(*fill),
            hex(*stroke),
            f4(*thickness),
            edge_rendering_mode
        ),
        DrawCall::Rectangle { rectangle, fill, stroke, thickness, edge_rendering_mode } => {
            format!("Rectangle {} fill={} stroke={} t={} {:?}", rect(rectangle), hex(*fill), hex(*stroke), f4(*thickness), edge_rendering_mode)
        }
        DrawCall::Rectangles { rectangles, fill, stroke, thickness, edge_rendering_mode } => {
            format!("Rectangles n={} {} fill={} stroke={} t={} {:?}", rectangles.len(), rectangles.iter().map(rect).collect::<Vec<_>>().join(" "), hex(*fill), hex(*stroke), f4(*thickness), edge_rendering_mode)
        }
        DrawCall::Ellipse { extents, fill, stroke, thickness, edge_rendering_mode } => {
            format!("Ellipse {} fill={} stroke={} t={} {:?}", rect(extents), hex(*fill), hex(*stroke), f4(*thickness), edge_rendering_mode)
        }
        DrawCall::Ellipses { extents, fill, stroke, thickness, edge_rendering_mode } => {
            format!("Ellipses n={} {} fill={} stroke={} t={} {:?}", extents.len(), extents.iter().map(rect).collect::<Vec<_>>().join(" "), hex(*fill), hex(*stroke), f4(*thickness), edge_rendering_mode)
        }
        DrawCall::Text { position, text, fill, font_family, font_size, font_weight, rotation, horizontal_alignment, vertical_alignment, max_size } => {
            let max = match max_size {
                None => "none".to_string(),
                Some(PlotterSize { width, height }) => format!("{}x{}", f4(*width), if *height == f64::MAX { "MAX".to_string() } else { f4(*height) }),
            };
            format!(
                "Text '{}' at ({},{}) fill={} font={} size={} weight={} rot={} {:?}/{:?} max={}",
                text.replace('\n', "\\n"),
                f4(position.x),
                f4(position.y),
                hex(*fill),
                font_family.as_deref().unwrap_or("null"),
                f4(*font_size),
                f4(*font_weight),
                f4(*rotation),
                horizontal_alignment,
                vertical_alignment,
                max
            )
        }
        DrawCall::Image { image_size, source, destination, opacity, interpolate } => format!(
            "Image {}x{} src=({},{},{},{}) dest=({},{},{},{}) opacity={} interpolate={}",
            image_size.0,
            image_size.1,
            f4(source[0]),
            f4(source[1]),
            f4(source[2]),
            f4(source[3]),
            f4(destination[0]),
            f4(destination[1]),
            f4(destination[2]),
            f4(destination[3]),
            f4(*opacity),
            if *interpolate { "True" } else { "False" }
        ),
        DrawCall::PushClip(r) => format!("PushClip {}", rect(r)),
        DrawCall::PopClip => "PopClip".to_string(),
        DrawCall::CleanUp => "CleanUp".to_string(),
        other => format!("{other:?}"),
    }
}

/// Renders a model (after `update(true)`) and returns every call in the observed format.
pub(crate) fn record(m: &mut PlotModel, w: f64, h: f64) -> Vec<String> {
    m.update(true);
    let mut rc = RecordingRenderContext::new();
    m.render(&mut rc, PlotterRect::new(0.0, 0.0, w, h));
    rc.calls.iter().map(line_of).collect()
}

/// Compares two call lists; the differences, each naming the case and the call.
pub(crate) fn compare(case: &str, got: &[String], want: &[&str], failures: &mut Vec<String>) -> usize {
    let n = got.len().max(want.len());
    for i in 0..n {
        let g = got.get(i).map(String::as_str).unwrap_or("<nothing>");
        let w = want.get(i).copied().unwrap_or("<nothing>");
        if g != w {
            failures.push(format!("{case} call {i}:\n   got  {g}\n   .NET {w}"));
        }
    }
    n
}

/// Splits a call into its text without colours and its colours (`#AARRGGBB`).
fn split_colours(s: &str) -> (String, Vec<[u8; 4]>) {
    let mut text = String::new();
    let mut colours = Vec::new();
    let b = s.as_bytes();
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'#' && i + 9 <= b.len() && b[i + 1..i + 9].iter().all(|c| c.is_ascii_hexdigit()) {
            let h = &s[i + 1..i + 9];
            let v = u32::from_str_radix(h, 16).unwrap();
            colours.push(v.to_be_bytes());
            text.push('#');
            i += 9;
        } else {
            text.push(b[i] as char);
            i += 1;
        }
    }
    (text, colours)
}

/// As [`compare`], but colours may differ by up to `steps` per channel.
pub(crate) fn compare_within_colour_steps(case: &str, got: &[String], want: &[&str], steps: u8, failures: &mut Vec<String>) -> usize {
    let n = got.len().max(want.len());
    for i in 0..n {
        let g = got.get(i).map(String::as_str).unwrap_or("<nothing>");
        let w = want.get(i).copied().unwrap_or("<nothing>");
        let ((gt, gc), (wt, wc)) = (split_colours(g), split_colours(w));
        let close = gt == wt && gc.len() == wc.len() && gc.iter().zip(&wc).all(|(a, b)| a.iter().zip(b).all(|(x, y)| x.abs_diff(*y) <= steps));
        if !close {
            failures.push(format!("{case} call {i}:\n   got  {g}\n   .NET {w}"));
        }
    }
    n
}
