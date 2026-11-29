//! What the banded lines share (two- and three-colour lines, extrapolation intervals): the
//! screen rectangle of a band of values, the screen position of a limit, and drawing one run
//! of a line clipped to a band. Observed in the .NET library
//! (`out_twocolor.txt`, `out_threecolor.txt`, `out_extrap.txt`): each band
//! is pushed as a clip of its own and the whole run is drawn inside it.

use crate::axes::Axis;
use crate::rendering::RenderContext;
use crate::{PlotterColor, PlotterRect, ScreenPoint};

use super::super::line_drawing::LineLook;

/// The screen ends of an axis: where its clip minimum and clip maximum are drawn.
pub(crate) fn screen_ends(axis: &dyn Axis) -> (f64, f64) {
    let c = axis.common();
    (axis.transform(c.clip_minimum()), axis.transform(c.clip_maximum()))
}

/// Where a value of the y axis is drawn, kept between the axis' screen ends. A value the axis
/// cannot place (a limit of 0 on a logarithmic axis) lies beyond the end on its side.
pub(crate) fn limit_position(y: &dyn Axis, value: f64) -> f64 {
    let (at_min, at_max) = screen_ends(y);
    let s = y.transform(value);
    let s = if s.is_finite() {
        s
    } else if value < y.common().clip_minimum() || value.is_nan() {
        at_min
    } else {
        at_max
    };
    s.max(at_min.min(at_max)).min(at_min.max(at_max))
}

/// The rectangle of the values of the y axis between the screen positions `s0` and `s1`,
/// across the whole x axis (a band of a two- or three-colour line; transposition follows the
/// axes).
pub(crate) fn y_band(x: &dyn Axis, y: &dyn Axis, s0: f64, s1: f64) -> PlotterRect {
    let (xa, xb) = screen_ends(x);
    if y.common().is_vertical() {
        PlotterRect::create(xa, s0, xb, s1)
    } else {
        PlotterRect::create(s0, xa, s1, xb)
    }
}

/// The rectangle of the values of the x axis between the screen positions `s0` and `s1`,
/// across the whole y axis (an interval of an extrapolation line).
pub(crate) fn x_band(x: &dyn Axis, y: &dyn Axis, s0: f64, s1: f64) -> PlotterRect {
    let (ya, yb) = screen_ends(y);
    if x.common().is_vertical() {
        PlotterRect::create(ya, s0, yb, s1)
    } else {
        PlotterRect::create(s0, ya, s1, yb)
    }
}

/// How the part of a line inside one band is drawn.
#[derive(Clone, Copy)]
pub(crate) struct BandLook<'a> {
    pub color: PlotterColor,
    pub dashes: Option<&'a [f64]>,
}

/// Draws a processed run inside a band: push the band as a clip, draw, pop.
pub(crate) fn draw_in_band(rc: &mut dyn RenderContext, band: PlotterRect, look: &LineLook<'_>, band_look: BandLook<'_>, points: &[ScreenPoint]) {
    rc.push_clip(band);
    rc.draw_line(points, band_look.color, look.thickness, look.mode, band_look.dashes, look.join);
    rc.pop_clip();
}

/// The dash pattern of a band: its own pattern, else its style's (an Automatic style takes the
/// main line's pattern).
pub(crate) fn band_dashes<'a>(dashes: &'a Option<Vec<f64>>, style: crate::LineStyle, main: Option<&'a [f64]>) -> Option<&'a [f64]> {
    match dashes {
        Some(d) => Some(d.as_slice()),
        None if style == crate::LineStyle::Automatic => main,
        None => style.dash_array(),
    }
}
