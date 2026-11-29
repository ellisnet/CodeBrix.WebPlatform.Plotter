//! What the grid and field series share: the cells along one axis (linear or logarithmic), the
//! colour-axis lookup and its mapping key, the label contrast colour and the value tracker text.

use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

use crate::axes::{find_color_axis, Axis, ColorAxis};
use crate::model::PlotContext;
use crate::series::SeriesCommon;
use crate::utilities::FormatArgument;
use crate::{DataPoint, PlotterColor, PlotterColors, PlotterError, PlotterRect};

use super::super::tracking::{axis_title_or, format_item};

/// How many font sizes beyond the clip a label's anchor may lie and its text still reach in
/// (a label of up to this many characters; labels further out are not formatted or drawn).
pub(crate) const LABEL_REACH_EMS: f64 = 32.0;

/// True when two rectangles overlap (touching counts).
pub(crate) fn overlaps(a: &PlotterRect, b: &PlotterRect) -> bool {
    b.left <= a.right() && b.right() >= a.left && b.top <= a.bottom() && b.bottom() >= a.top
}

/// A label font size relative to a cell or rectangle `height` on the screen, bounded by the clip's
/// height (a zoomed-in cell would otherwise ask for text thousands of pixels high, which costs
/// glyph work in proportion to its size and cannot be read anyway).
pub(crate) fn relative_label_size(fraction: f64, height: f64, clip: Option<PlotterRect>) -> f64 {
    let size = fraction * height;
    match clip {
        Some(c) if size > c.height && c.height > 0.0 => c.height,
        _ => size,
    }
}

/// The colour-axis title the tracker writes when the colour axis has none (C#
/// `DefaultColorAxisTitle`, observed "Value").
pub const DEFAULT_COLOR_AXIS_TITLE: &str = "Value";

/// The cells of a grid along one direction, in the axis' own space (natural logarithms on a
/// logarithmic axis): cell `i` spans `[a + i step, a + (i + 1) step]`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct CellAxis {
    a: f64,
    step: f64,
    log: bool,
}

impl CellAxis {
    /// The cells of `n` values from `v0` (the first) to `v1` (the last), as centres (`edges` false)
    /// or as the outer edges (`edges` true); `None` when they are not defined (a value that is
    /// not finite, or not positive on a logarithmic axis). One value centred on `v0 == v1` is a
    /// cell one unit wide (one natural-log unit on a logarithmic axis); with `v0 != v1` it spans
    /// them.
    pub(crate) fn new(v0: f64, v1: f64, n: usize, edges: bool, log: bool) -> Option<CellAxis> {
        let (t0, t1) = if log { (v0.ln(), v1.ln()) } else { (v0, v1) };
        if n == 0 || !t0.is_finite() || !t1.is_finite() {
            return None;
        }
        let (a, step) = if edges {
            (t0, (t1 - t0) / n as f64)
        } else if n > 1 {
            let step = (t1 - t0) / (n - 1) as f64;
            (t0 - step * 0.5, step)
        } else if t1 != t0 {
            (t0, t1 - t0)
        } else {
            (t0 - 0.5, 1.0)
        };
        if step == 0.0 {
            return None;
        }
        Some(CellAxis { a, step, log })
    }

    /// The data value at a position in cell units (0 = the first cell's outer edge).
    pub(crate) fn at(&self, k: f64) -> f64 {
        let t = self.a + k * self.step;
        if self.log {
            t.exp()
        } else {
            t
        }
    }

    /// The centre of cell `i` (in the axis' space: the geometric middle on a logarithmic axis).
    pub(crate) fn centre(&self, i: usize) -> f64 {
        self.at(i as f64 + 0.5)
    }

    /// The position of a data value in cell units (NaN where the axis cannot hold it).
    pub(crate) fn fraction(&self, v: f64) -> f64 {
        let t = if self.log { v.ln() } else { v };
        (t - self.a) / self.step
    }

    /// The smallest and largest data value the `n` cells cover.
    pub(crate) fn extent(&self, n: usize) -> (f64, f64) {
        let (p, q) = (self.at(0.0), self.at(n as f64));
        (p.min(q), p.max(q))
    }
}

/// A colour axis found for a series: its index, the axis and its colour side.
pub(crate) type FoundColorAxis<'a> = (usize, &'a dyn Axis, &'a dyn ColorAxis);

/// The colour axis of a series and the axis itself, at render (the key's error when it names
/// none; `Ok(None)` without colour axes).
pub(crate) fn color_axis_of<'a>(ctx: &PlotContext<'a>, key: &str) -> Result<Option<FoundColorAxis<'a>>, PlotterError> {
    let Some(i) = find_color_axis(ctx.axes, key)? else { return Ok(None) };
    let axis = ctx.axis(Some(i)).ok_or_else(|| PlotterError::new("the colour axis vanished"))?;
    let color = axis.as_color_axis().ok_or_else(|| PlotterError::new("the colour axis is not a colour axis"))?;
    Ok(Some((i, axis, color)))
}

/// The error of a series that needs a colour axis and has none (C#: "Color axis not
/// specified.").
pub(crate) fn no_color_axis(series: &str) -> PlotterError {
    PlotterError::new(format!("the {series} has no colour axis: add a colour axis (a LinearColorAxis, LogarithmicColorAxis, CategoryColorAxis or RangeColorAxis) to the model's axes, or name one with color_axis_key"))
}

/// A key of a colour axis' value-to-colour mapping ([`ColorAxis::mapping_key`], else the actual
/// range and the colours of every palette index).
pub(crate) fn mapping_signature(axis: &dyn Axis, color: &dyn ColorAxis) -> u64 {
    let mut h = DefaultHasher::new();
    let c = axis.common();
    c.actual_minimum().to_bits().hash(&mut h);
    c.actual_maximum().to_bits().hash(&mut h);
    axis.is_logarithmic().hash(&mut h);
    match color.mapping_key() {
        Some(k) => k.hash(&mut h),
        None => {
            let n = color.get_palette_index(c.actual_maximum()).max(color.get_palette_index(c.actual_minimum())).clamp(0, 1_000_000);
            for i in -1..=n + 1 {
                color.get_color_by_index(i).to_uint().hash(&mut h);
            }
            color.get_color_by_index(i32::MIN).to_uint().hash(&mut h);
        }
    }
    h.finish()
}

/// Black or white, whichever is easier to read on `background` (the WCAG contrast ratio of the
/// two against its relative luminance; a translucent background counts as its colour over white).
///
/// DIFFERENCE FROM .NET: the .NET heat map picks the label colour by the background's HSV value
/// (observed: black on pure blue and on red, white on 60 % gray); this library picks the colour
/// with the higher contrast, which is the same on most colours and readable on all.
pub(crate) fn contrast_color(background: PlotterColor) -> PlotterColor {
    let alpha = background.a as f64 / 255.0;
    let channel = |v: u8| {
        let s = (v as f64 / 255.0) * alpha + (1.0 - alpha);
        if s <= 0.04045 {
            s / 12.92
        } else {
            ((s + 0.055) / 1.055).powf(2.4)
        }
    };
    let l = 0.2126 * channel(background.r) + 0.7152 * channel(background.g) + 0.0722 * channel(background.b);
    let on_black = (l + 0.05) / 0.05;
    let on_white = 1.05 / (l + 0.05);
    if on_black >= on_white {
        PlotterColors::BLACK
    } else {
        PlotterColors::WHITE
    }
}

/// The tracker text of a series whose points carry a value (C# `{0}` title, `{1}` x axis title
/// or "X", `{2}` x, `{3}` y axis title or "Y", `{4}` y, `{5}` colour axis title or `value_name`,
/// `{6}` value, then `extra`); named `{X}`, `{Y}`, `{Value}` too. A format error becomes the text.
pub(crate) fn value_tracker_text(series: &SeriesCommon, x: &dyn Axis, y: &dyn Axis, value_name: &str, p: DataPoint, value: f64, extra: &[&dyn FormatArgument]) -> String {
    let xv = x.get_value(p.x);
    let yv = y.get_value(p.y);
    let (xt, yt) = (axis_title_or(x, "X"), axis_title_or(y, "Y"));
    let mut args: Vec<&dyn FormatArgument> = vec![&series.title, &xt, &*xv, &yt, &*yv, &value_name, &value];
    args.extend_from_slice(extra);
    format_item(&series.tracker_format_string, &args, &[("X", &p.x), ("Y", &p.y), ("Value", &value)]).unwrap_or_else(|e| e.message().to_string())
}

/// The colour axis title for the tracker: the axis' title, else [`DEFAULT_COLOR_AXIS_TITLE`].
pub(crate) fn color_axis_title(axis: Option<&dyn Axis>) -> &str {
    match axis {
        Some(a) if !a.common().title.is_empty() => a.common().title.as_str(),
        _ => DEFAULT_COLOR_AXIS_TITLE,
    }
}
