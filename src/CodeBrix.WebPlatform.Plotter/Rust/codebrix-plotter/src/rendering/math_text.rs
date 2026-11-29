//! Math text: sub- and superscripts written `x^{2}` and `H_{2}O` (C# `MathRenderingExtensions`:
//! `DrawMathText`, `MeasureMathText`), drawn as a LAYER OVER [`RenderContext`]'s own text calls - a
//! math text becomes several `draw_text` calls of plain text, so every render context (the WebGPU
//! one, a recording, an SVG writer) shows it without knowing about it.
//!
//! THE NOTATION, as observed in the .NET library (the observation program, public API only):
//! - A text holding neither `^{` nor `_{` is PLAIN: drawn with one `draw_text` exactly as given
//!   (alignments and `max_size` passed on) and measured with one `measure_text`. So `x^2`, `H_2O`,
//!   `{x}` and `a}` stay literal; the empty text draws nothing.
//! - Otherwise the text is read left to right. `^{` (`_{`) followed somewhere later by a `}` is a
//!   SUPERSCRIPT (SUBSCRIPT): everything up to the FIRST `}` is the script - braces do not nest
//!   (`x^{y^{z}}` is the script `y^{z` followed by the plain `}`) and markup inside a script is
//!   literal. Everything else is a PLAIN RUN, which ends just before the next `^` or `_` (an
//!   unclosed `^{` or `_{` starts a plain run of its own and is drawn literally). There is no
//!   escape character (`a\^{b}` is the run `a\` and the superscript `b`).
//! - Sizes and offsets: a script is drawn at 0.62 of the font size; a superscript's top is the top
//!   of the line, a subscript's top is 0.6 font sizes lower; both start where the last plain run
//!   ended (so `a^{b}_{c}` stacks b over c, and `x^{2}^{3}` draws 2 and 3 in one place). A plain run
//!   starts 2 units after the furthest right anything has reached so far (the first one 2 units in
//!   from the block's left end).
//! - The BLOCK is as wide as the furthest right any run reaches (the 2-unit inset included) and as
//!   high as the lowest bottom of any run; it is placed at the anchor by the two alignments, then
//!   the whole block is rotated about the anchor; every run is drawn top-left aligned at its rotated
//!   place with the block's rotation. `max_size` is not applied to a math text (observed: .NET
//!   ignores it there). A `\n` inside a run is passed on (the run is drawn as multi-line text and
//!   measured as such); math text has no line layout of its own.
//!
//! WHERE THE LIBRARY USES IT (observed in .NET, the same places here): the model's title and
//! subtitle, axis titles (with their unit), axis labels of every axis (category labels, colour axes,
//! polar angle and magnitude labels, super-exponential labels), legend titles, group names and
//! entries, and text annotations. Plain text everywhere else (path and shape annotations, series
//! labels, heat-map and contour labels, the tracker). As in .NET, titles, axis titles, axis labels
//! and text annotations are MEASURED for layout as the plain markup string (their margins and the
//! annotation's box are as .NET's); legends measure the math text.

use super::RenderContext;
use crate::{HorizontalAlignment, PlotterColor, PlotterSize, ScreenPoint, VerticalAlignment};

/// The size of a sub- or superscript relative to the text's font size (observed: 12 -> 7.44).
pub const MATH_SCRIPT_SIZE_FACTOR: f64 = 0.62;

/// How far a subscript's top lies below the line's top, in font sizes (observed: 0.6 x the font
/// size, whatever the font's line height).
pub const MATH_SUBSCRIPT_OFFSET_FACTOR: f64 = 0.6;

/// The gap before every plain run of a math text, in screen units (observed: 2 at every size).
pub const MATH_RUN_GAP: f64 = 2.0;

/// True when `text` is drawn as math text (it holds `^{` or `_{`); otherwise it is plain text.
pub fn is_math_text(text: &str) -> bool {
    text.contains("^{") || text.contains("_{")
}

/// What one run of a math text is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum MathRunKind {
    /// Plain text at the font size.
    Plain,
    /// A superscript.
    Superscript,
    /// A subscript.
    Subscript,
}

/// One run of a math text: its text and kind.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct MathRun<'t> {
    pub(crate) text: &'t str,
    pub(crate) kind: MathRunKind,
}

/// The runs of a math text, in order (see the module notes for the rules). Never panics: every
/// index it slices at is the byte index of an ASCII character (`^`, `_`, `{`, `}`), the text's end
/// or a character boundary, so every slice is on a character boundary.
pub(crate) fn parse_math_text(text: &str) -> Vec<MathRun<'_>> {
    let bytes = text.as_bytes();
    let mut runs = Vec::new();
    let mut i = 0usize;
    while i < bytes.len() {
        if i + 1 < bytes.len() && bytes[i + 1] == b'{' && (bytes[i] == b'^' || bytes[i] == b'_') {
            if let Some(close) = text[i + 2..].find('}') {
                let kind = if bytes[i] == b'^' { MathRunKind::Superscript } else { MathRunKind::Subscript };
                runs.push(MathRun { text: &text[i + 2..i + 2 + close], kind });
                i += close + 3;
                continue;
            }
        }
        // The search starts after the run's first CHARACTER (a run may start with a multi-byte one).
        let next = i + text[i..].chars().next().map_or(1, char::len_utf8);
        let end = text[next..].find(['^', '_']).map(|k| next + k).unwrap_or(bytes.len());
        runs.push(MathRun { text: &text[i..end], kind: MathRunKind::Plain });
        i = end;
    }
    runs
}

/// One placed run: where it starts inside the block (unrotated, from the block's top left) and its
/// font size.
struct PlacedRun<'t> {
    text: &'t str,
    x: f64,
    y: f64,
    font_size: f64,
}

/// Lays the runs out (measuring each once) and returns them with the block's size.
fn lay_out<'t>(rc: &mut dyn RenderContext, text: &'t str, font_family: Option<&str>, font_size: f64, font_weight: f64) -> (Vec<PlacedRun<'t>>, PlotterSize) {
    let runs = parse_math_text(text);
    let mut placed = Vec::with_capacity(runs.len());
    let (mut maximum_x, mut plain_end, mut height) = (0.0f64, 0.0f64, 0.0f64);
    for run in runs {
        let (x, y, size) = match run.kind {
            MathRunKind::Plain => (maximum_x + MATH_RUN_GAP, 0.0, font_size),
            MathRunKind::Superscript => (plain_end, 0.0, font_size * MATH_SCRIPT_SIZE_FACTOR),
            MathRunKind::Subscript => (plain_end, font_size * MATH_SUBSCRIPT_OFFSET_FACTOR, font_size * MATH_SCRIPT_SIZE_FACTOR),
        };
        let measured = rc.measure_text(run.text, font_family, size, font_weight);
        if run.kind == MathRunKind::Plain {
            plain_end = x + measured.width;
        }
        maximum_x = maximum_x.max(x + measured.width);
        height = height.max(y + measured.height);
        placed.push(PlacedRun { text: run.text, x, y, font_size: size });
    }
    (placed, PlotterSize::new(maximum_x, height))
}

/// The size of `text` as math text (C# `MeasureMathText`): one `measure_text` for a plain text,
/// else the block size of its runs (see the module notes) - exactly the block
/// [`draw_math_text`] draws, unrotated.
pub fn measure_math_text(rc: &mut dyn RenderContext, text: &str, font_family: Option<&str>, font_size: f64, font_weight: f64) -> PlotterSize {
    if !is_math_text(text) {
        return rc.measure_text(text, font_family, font_size, font_weight);
    }
    lay_out(rc, text, font_family, font_size, font_weight).1
}

/// Draws `text` as math text (C# `DrawMathText`): the arguments are [`RenderContext::draw_text`]'s.
/// A plain text (no `^{` or `_{`) is one `draw_text` with every argument passed on; a math text is
/// one `draw_text` per run, top-left aligned at its place in the block, the block aligned at `p` by
/// both alignments and rotated by `rotation` degrees (clockwise) about `p`; `max_size` is not
/// applied to a math text (as observed in .NET). The empty text draws nothing.
#[allow(clippy::too_many_arguments)]
pub fn draw_math_text(
    rc: &mut dyn RenderContext,
    p: ScreenPoint,
    text: &str,
    fill: PlotterColor,
    font_family: Option<&str>,
    font_size: f64,
    font_weight: f64,
    rotation: f64,
    horizontal_alignment: HorizontalAlignment,
    vertical_alignment: VerticalAlignment,
    max_size: Option<PlotterSize>,
) {
    if text.is_empty() {
        return;
    }
    if !is_math_text(text) {
        rc.draw_text(p, text, fill, font_family, font_size, font_weight, rotation, horizontal_alignment, vertical_alignment, max_size);
        return;
    }
    let (runs, size) = lay_out(rc, text, font_family, font_size, font_weight);
    let fx = (horizontal_alignment as i32 as f64 + 1.0) / 2.0;
    let fy = (vertical_alignment as i32 as f64 + 1.0) / 2.0;
    let angle = if rotation.is_finite() { rotation } else { 0.0 };
    let (s, c) = angle.to_radians().sin_cos();
    let (x0, y0) = (-fx * size.width, -fy * size.height);
    for run in runs {
        let (dx, dy) = (x0 + run.x, y0 + run.y);
        let at = ScreenPoint::new(p.x + dx * c - dy * s, p.y + dx * s + dy * c);
        rc.draw_text(at, run.text, fill, font_family, run.font_size, font_weight, rotation, HorizontalAlignment::Left, VerticalAlignment::Top, None);
    }
}
