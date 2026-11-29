//! `EllipseAnnotation`: a filled ellipse about a data point (C# `EllipseAnnotation`), as observed
//! in the .NET library (`out_rect.txt`, `out_extra.txt`).

use std::any::Any;
use std::ops::{Deref, DerefMut};

use super::shape_text::{draw_shape_text, shape_colors};
use super::{Annotation, AnnotationCommon, ShapeAnnotationCommon};
use crate::model::{ElementHit, HitTestArguments, PlotContext};
use crate::rendering::RenderContext;
use crate::{PlotterError, PlotterRect};

/// A filled ellipse (C# `EllipseAnnotation`): centred on (`x`, `y`), `width` by `height` in data
/// units, with an optional text in its middle.
///
/// ```
/// use codebrix_plotter::annotations::EllipseAnnotation;
/// let mut e = EllipseAnnotation::new(6.0, 3.0, 4.0, 2.5);
/// e.text = "ellipse".into();
/// ```
///
/// DRAWING (observed): the ellipse inside the screen rectangle of (`x` - `width` / 2, `y` -
/// `height` / 2) to (`x` + `width` / 2, `y` + `height` / 2) - a negative size is the same
/// ellipse -, filled with `fill`, outlined with `stroke` / `stroke_thickness` (both in the
/// selection colour while selected), in the element's edge mode. The text (Center / Middle by
/// default, `text_rotation`) is at `text_position` when that is set, else at the centre.
/// DIFFERENCE: an ellipse whose size is not set (NaN, the default) draws nothing (.NET draws a
/// NaN ellipse).
///
/// HIT-TESTING (observed): a point inside the ellipse or on its edge hits (the point itself);
/// the tolerance is not used.
#[derive(Clone, Debug)]
pub struct EllipseAnnotation {
    /// The shape members (the annotation dereferences to them).
    pub shape: ShapeAnnotationCommon,
    /// The centre's x, in data units (C# `X`, 0).
    pub x: f64,
    /// The centre's y (C# `Y`, 0).
    pub y: f64,
    /// The width, in data units of the x axis (C# `Width`, NaN).
    pub width: f64,
    /// The height, in data units of the y axis (C# `Height`, NaN).
    pub height: f64,
    /// What the ellipse computed when it was drawn last.
    pub computed: EllipseAnnotationComputed,
}

/// What an ellipse annotation computed when it was drawn last: its screen rectangle.
#[derive(Clone, Debug, Default)]
pub struct EllipseAnnotationComputed {
    pub(crate) rect: Option<PlotterRect>,
}

impl Default for EllipseAnnotation {
    fn default() -> EllipseAnnotation {
        EllipseAnnotation { shape: ShapeAnnotationCommon::default(), x: 0.0, y: 0.0, width: f64::NAN, height: f64::NAN, computed: EllipseAnnotationComputed::default() }
    }
}

impl EllipseAnnotation {
    /// An ellipse centred on (`x`, `y`) of a data size, everything else default.
    pub fn new(x: f64, y: f64, width: f64, height: f64) -> EllipseAnnotation {
        EllipseAnnotation { x, y, width, height, ..Default::default() }
    }

    /// The screen rectangle the ellipse was drawn in last, `None` before the first render.
    pub fn actual_rectangle(&self) -> Option<PlotterRect> {
        self.computed.rect
    }
}

impl Deref for EllipseAnnotation {
    type Target = ShapeAnnotationCommon;
    fn deref(&self) -> &ShapeAnnotationCommon {
        &self.shape
    }
}

impl DerefMut for EllipseAnnotation {
    fn deref_mut(&mut self) -> &mut ShapeAnnotationCommon {
        &mut self.shape
    }
}

impl Annotation for EllipseAnnotation {
    fn common(&self) -> &AnnotationCommon {
        &self.shape.textual.annotation
    }
    fn common_mut(&mut self) -> &mut AnnotationCommon {
        &mut self.shape.textual.annotation
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }

    fn render(&mut self, rc: &mut dyn RenderContext, ctx: &PlotContext<'_>) -> Result<(), PlotterError> {
        self.computed.rect = None;
        let c = &self.shape.textual.annotation;
        let (Some(xa), Some(ya)) = (ctx.axis(c.x_axis_index()), ctx.axis(c.y_axis_index())) else {
            return Ok(());
        };
        let (hw, hh) = (self.width / 2.0, self.height / 2.0);
        let p0 = xa.transform_xy(self.x - hw, self.y - hh, ya);
        let p1 = xa.transform_xy(self.x + hw, self.y + hh, ya);
        if [p0.x, p0.y, p1.x, p1.y].iter().all(|v| v.is_finite()) {
            let rect = PlotterRect::from_points(p0, p1);
            let (fill, stroke) = shape_colors(&self.shape, ctx);
            rc.draw_ellipse(rect, fill, stroke, self.shape.stroke_thickness, c.element.edge_rendering_mode);
            self.computed.rect = Some(rect);
        }
        let t = &self.shape.textual;
        let p = if t.text_position.is_defined() { xa.transform_xy(t.text_position.x, t.text_position.y, ya) } else { xa.transform_xy(self.x, self.y, ya) };
        draw_shape_text(rc, ctx, t, p);
        Ok(())
    }

    fn hit_test(&self, _ctx: &PlotContext<'_>, args: &HitTestArguments) -> Option<ElementHit> {
        let r = self.computed.rect?;
        let c = r.center();
        let (rx, ry) = (r.width / 2.0, r.height / 2.0);
        if rx <= 0.0 || ry <= 0.0 {
            return None;
        }
        let (dx, dy) = ((args.point.x - c.x) / rx, (args.point.y - c.y) / ry);
        // A point on the edge hits (observed); allow for the rounding of the transforms.
        (dx * dx + dy * dy <= 1.0 + 1e-12).then_some(ElementHit { nearest_hit_point: args.point, item: None, index: 0.0 })
    }
}
