//! The shared pieces of the annotations that carry text (C# `TransposableAnnotation` and
//! `TextualAnnotation`): [`TextualAnnotationCommon`], the transform of a data point through an
//! annotation's axes (transposition included), the text box and its drawing, and small screen
//! geometry helpers (point in polygon, nearest point on a polyline) for hit-testing.

use std::ops::{Deref, DerefMut};

use super::AnnotationCommon;
use crate::model::PlotContext;
use crate::rendering::RenderContext;
use crate::{DataPoint, EdgeRenderingMode, HorizontalAlignment, LineJoin, PlotterColor, PlotterRect, PlotterSize, PlotterThickness, ScreenPoint, ScreenVector, VerticalAlignment};

/// The members of every annotation with a text (C# `TextualAnnotation`): the text, where it is,
/// its alignment and rotation. Text, arrow, shape and path annotations hold one as their
/// `textual` field (directly or through their family's common struct) and dereference to it; it
/// dereferences to [`AnnotationCommon`]. The alignment defaults differ per annotation type (set
/// by each type's `Default`).
#[derive(Clone, Debug)]
pub struct TextualAnnotationCommon {
    /// The members every annotation has.
    pub annotation: AnnotationCommon,
    /// The text; empty for none (C# `Text`, null).
    pub text: String,
    /// Where the text is, in data units (C# `TextPosition`); its meaning depends on the type.
    pub text_position: DataPoint,
    /// The text's horizontal alignment (C# `TextHorizontalAlignment`).
    pub text_horizontal_alignment: HorizontalAlignment,
    /// The text's vertical alignment (C# `TextVerticalAlignment`).
    pub text_vertical_alignment: VerticalAlignment,
    /// The text's rotation in degrees, clockwise (C# `TextRotation`, 0).
    pub text_rotation: f64,
}

impl Default for TextualAnnotationCommon {
    fn default() -> TextualAnnotationCommon {
        TextualAnnotationCommon {
            annotation: AnnotationCommon::default(),
            text: String::new(),
            text_position: DataPoint::UNDEFINED,
            text_horizontal_alignment: HorizontalAlignment::Center,
            text_vertical_alignment: VerticalAlignment::Middle,
            text_rotation: 0.0,
        }
    }
}

impl Deref for TextualAnnotationCommon {
    type Target = AnnotationCommon;
    fn deref(&self) -> &AnnotationCommon {
        &self.annotation
    }
}

impl DerefMut for TextualAnnotationCommon {
    fn deref_mut(&mut self) -> &mut AnnotationCommon {
        &mut self.annotation
    }
}

/// A data point through an annotation's resolved axes (C# `Annotation.Transform`): `None` until
/// the model resolved them. A transposed annotation (its x axis vertical) swaps the screen axes.
pub fn transform_point(ctx: &PlotContext<'_>, c: &AnnotationCommon, p: DataPoint) -> Option<ScreenPoint> {
    let x = ctx.axis(c.x_axis_index())?;
    let y = ctx.axis(c.y_axis_index())?;
    Some(x.transform_xy(p.x, p.y, y))
}

/// A screen point back to data units through an annotation's axes (C#
/// `Annotation.InverseTransform`).
pub fn inverse_transform_point(ctx: &PlotContext<'_>, c: &AnnotationCommon, p: ScreenPoint) -> Option<DataPoint> {
    let x = ctx.axis(c.x_axis_index())?;
    let y = ctx.axis(c.y_axis_index())?;
    Some(x.inverse_transform_xy(p.x, p.y, y))
}

/// True when the annotation's x axis is vertical (C# `IsTransposed()`).
pub fn is_transposed(ctx: &PlotContext<'_>, c: &AnnotationCommon) -> bool {
    ctx.axis(c.x_axis_index()).is_some_and(|a| a.common().is_vertical())
}

/// A screen vector as a transposed element sees it (C# `Orientate(ScreenVector)`): unchanged,
/// or for a transposed element (-y, -x) (observed with a text annotation's offset).
pub fn orientate_vector(transposed: bool, v: ScreenVector) -> ScreenVector {
    if transposed {
        ScreenVector::new(-v.y, -v.x)
    } else {
        v
    }
}

/// The four corners (top left, top right, bottom right, bottom left before rotating) of the box
/// of a text of `size` anchored at `p` by the alignments, grown by `padding`, rotated by
/// `rotation` degrees clockwise about `p` - the box the text annotations draw behind their text.
pub fn text_box_corners(p: ScreenPoint, size: PlotterSize, ha: HorizontalAlignment, va: VerticalAlignment, padding: PlotterThickness, rotation: f64) -> [ScreenPoint; 4] {
    let x0 = match ha {
        HorizontalAlignment::Left => 0.0,
        HorizontalAlignment::Center => -size.width * 0.5,
        HorizontalAlignment::Right => -size.width,
    };
    let y0 = match va {
        VerticalAlignment::Top => 0.0,
        VerticalAlignment::Middle => -size.height * 0.5,
        VerticalAlignment::Bottom => -size.height,
    };
    let (l, r) = (x0 - padding.left, x0 + size.width + padding.right);
    let (t, b) = (y0 - padding.top, y0 + size.height + padding.bottom);
    let (sin, cos) = rotation.to_radians().sin_cos();
    let rot = |x: f64, y: f64| ScreenPoint::new(p.x + x * cos - y * sin, p.y + x * sin + y * cos);
    [rot(l, t), rot(r, t), rot(r, b), rot(l, b)]
}

/// True for a rotation that is a whole multiple of 90 degrees (the box is then drawn as a
/// rectangle; otherwise as a polygon - observed).
pub fn is_right_angle(rotation: f64) -> bool {
    let r = rotation.rem_euclid(90.0);
    r.abs() < 1e-9 || (90.0 - r).abs() < 1e-9
}

/// Draws a text box: a rectangle (the corners' bounds) when `rotation` is a multiple of 90
/// degrees, else the rotated polygon (observed). An invisible fill and stroke still make the call
/// (the .NET library's draw record has it; a context draws nothing for them).
pub fn draw_text_box(rc: &mut dyn RenderContext, corners: &[ScreenPoint; 4], rotation: f64, fill: PlotterColor, stroke: PlotterColor, thickness: f64, mode: EdgeRenderingMode) {
    if is_right_angle(rotation) {
        let (mut l, mut t, mut r, mut b) = (f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY);
        for c in corners {
            l = l.min(c.x);
            t = t.min(c.y);
            r = r.max(c.x);
            b = b.max(c.y);
        }
        rc.draw_rectangle(PlotterRect::create(l, t, r, b), fill, stroke, thickness, mode);
    } else {
        rc.draw_polygon(corners, fill, stroke, thickness, mode, None, LineJoin::Miter);
    }
}

/// True when a point lies inside a polygon (even-odd rule).
pub fn point_in_polygon(p: ScreenPoint, polygon: &[ScreenPoint]) -> bool {
    let mut inside = false;
    let n = polygon.len();
    if n < 3 {
        return false;
    }
    let mut j = n - 1;
    for i in 0..n {
        let (a, b) = (polygon[i], polygon[j]);
        if (a.y > p.y) != (b.y > p.y) && p.x < (b.x - a.x) * (p.y - a.y) / (b.y - a.y) + a.x {
            inside = !inside;
        }
        j = i;
    }
    inside
}

/// The point of a polyline nearest a screen point, and its distance (`None` for no segment).
pub fn nearest_point_on_polyline(p: ScreenPoint, points: &[ScreenPoint]) -> Option<(ScreenPoint, f64)> {
    let mut best: Option<(ScreenPoint, f64)> = None;
    let mut consider = |q: ScreenPoint| {
        let d = q.distance_to(p);
        if best.is_none_or(|(_, bd)| d < bd) {
            best = Some((q, d));
        }
    };
    if points.len() == 1 {
        consider(points[0]);
    }
    for w in points.windows(2) {
        let (a, b) = (w[0], w[1]);
        let (dx, dy) = (b.x - a.x, b.y - a.y);
        let l2 = dx * dx + dy * dy;
        let t = if l2 > 0.0 { (((p.x - a.x) * dx + (p.y - a.y) * dy) / l2).clamp(0.0, 1.0) } else { 0.0 };
        consider(ScreenPoint::new(a.x + t * dx, a.y + t * dy));
    }
    best
}
