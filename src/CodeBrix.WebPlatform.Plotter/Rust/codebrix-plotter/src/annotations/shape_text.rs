//! What the filled-shape annotations share: the text drawn at a shape's
//! anchor, the shape's fill and stroke with selection, and the centroid of a polygon.

use super::{ShapeAnnotationCommon, TextualAnnotationCommon};
use crate::model::PlotContext;
use crate::rendering::RenderContext;
use crate::{PlotterColor, ScreenPoint};

/// Draws a shape annotation's text at `p` (observed): the text alignments and rotation of the
/// annotation, the element's font, size, weight and text colour (a selected shape keeps its text
/// colour). Nothing for an empty text or an undefined point.
pub(crate) fn draw_shape_text(rc: &mut dyn RenderContext, ctx: &PlotContext<'_>, t: &TextualAnnotationCommon, p: ScreenPoint) {
    if t.text.is_empty() || !p.x.is_finite() || !p.y.is_finite() {
        return;
    }
    let e = &t.annotation.element;
    rc.draw_text(p, &t.text, e.actual_text_color(&ctx.defaults), e.actual_font(&ctx.defaults), e.actual_font_size(&ctx.defaults), e.font_weight, t.text_rotation, t.text_horizontal_alignment, t.text_vertical_alignment, None);
}

/// The fill and stroke a shape is drawn with: both in the model's selection colour while the
/// shape is selected (observed; an invisible fill or stroke stays invisible).
pub(crate) fn shape_colors(s: &ShapeAnnotationCommon, ctx: &PlotContext<'_>) -> (PlotterColor, PlotterColor) {
    let e = &s.textual.annotation.element;
    (e.selectable_color(s.fill, &ctx.defaults), e.selectable_color(s.stroke, &ctx.defaults))
}

/// The area centroid of a closed polygon (the point a polygon annotation's text is centred on,
/// observed); `None` for fewer than three points or no area.
pub(crate) fn polygon_centroid(points: &[ScreenPoint]) -> Option<ScreenPoint> {
    let n = points.len();
    if n < 3 {
        return None;
    }
    let (mut a, mut cx, mut cy) = (0.0, 0.0, 0.0);
    for i in 0..n {
        let (p, q) = (points[i], points[(i + 1) % n]);
        let cross = p.x * q.y - q.x * p.y;
        a += cross;
        cx += (p.x + q.x) * cross;
        cy += (p.y + q.y) * cross;
    }
    if a == 0.0 || !a.is_finite() {
        return None;
    }
    Some(ScreenPoint::new(cx / (3.0 * a), cy / (3.0 * a)))
}
