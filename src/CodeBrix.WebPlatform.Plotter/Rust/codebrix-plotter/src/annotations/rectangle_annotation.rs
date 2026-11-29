//! `RectangleAnnotation`: a filled rectangle, band or the whole plot area (C#
//! `RectangleAnnotation`), as observed in the .NET library
//! (`out_rect.txt`, `out_misc.txt`).

use std::any::Any;
use std::ops::{Deref, DerefMut};

use super::shape_text::{draw_shape_text, shape_colors};
use super::{Annotation, AnnotationCommon, ShapeAnnotationCommon};
use crate::model::{ElementHit, HitTestArguments, PlotContext};
use crate::rendering::RenderContext;
use crate::{EdgeRenderingMode, PlotterError, PlotterRect};

/// A filled rectangle between data values (C# `RectangleAnnotation`), with an optional text in
/// its middle.
///
/// ```
/// use codebrix_plotter::annotations::RectangleAnnotation;
/// use codebrix_plotter::PlotterColors;
/// // A vertical band across the whole y range:
/// let mut band = RectangleAnnotation::new(1.0, 2.5, f64::NEG_INFINITY, f64::INFINITY);
/// band.fill = PlotterColors::LIGHT_GREEN;
/// band.text = "band".into();
/// band.text_rotation = -90.0;
/// assert!(RectangleAnnotation::default().minimum_y.is_infinite());
/// ```
///
/// DRAWING (observed): a bound that is infinite - the default for all four - OR NaN stands for
/// that end of its axis' visible range, so leaving out the y bounds gives a vertical band, all
/// four the whole plot area; the bounds may come in either order. The rectangle is filled with
/// `fill` and outlined with `stroke` / `stroke_thickness` (both in the selection colour while
/// selected), sharp edges for the Automatic edge mode. The text (alignments Center / Middle by
/// default, `text_rotation`) is at `text_position` when that is set, else at the middle of the
/// rectangle.
///
/// HIT-TESTING (observed): a point inside the rectangle or on its edge hits (the point itself);
/// the tolerance is not used.
#[derive(Clone, Debug)]
pub struct RectangleAnnotation {
    /// The shape members (the annotation dereferences to them).
    pub shape: ShapeAnnotationCommon,
    /// The left bound in data units; infinite or NaN for the axis' end (C# `MinimumX`, -inf).
    pub minimum_x: f64,
    /// The right bound (C# `MaximumX`, +inf).
    pub maximum_x: f64,
    /// The lower bound (C# `MinimumY`, -inf).
    pub minimum_y: f64,
    /// The upper bound (C# `MaximumY`, +inf).
    pub maximum_y: f64,
    /// What the rectangle computed when it was drawn last.
    pub computed: RectangleAnnotationComputed,
}

/// What a rectangle annotation computed when it was drawn last: its screen rectangle.
#[derive(Clone, Debug, Default)]
pub struct RectangleAnnotationComputed {
    pub(crate) rect: Option<PlotterRect>,
}

impl Default for RectangleAnnotation {
    fn default() -> RectangleAnnotation {
        RectangleAnnotation {
            shape: ShapeAnnotationCommon::default(),
            minimum_x: f64::NEG_INFINITY,
            maximum_x: f64::INFINITY,
            minimum_y: f64::NEG_INFINITY,
            maximum_y: f64::INFINITY,
            computed: RectangleAnnotationComputed::default(),
        }
    }
}

impl RectangleAnnotation {
    /// A rectangle between data bounds (infinite for an axis' end), everything else default.
    pub fn new(minimum_x: f64, maximum_x: f64, minimum_y: f64, maximum_y: f64) -> RectangleAnnotation {
        RectangleAnnotation { minimum_x, maximum_x, minimum_y, maximum_y, ..Default::default() }
    }

    /// The screen rectangle drawn last, `None` before the first render.
    pub fn actual_rectangle(&self) -> Option<PlotterRect> {
        self.computed.rect
    }
}

/// A bound, or the axis' end it stands for when infinite or NaN.
fn bound(v: f64, axis_end: f64) -> f64 {
    if v.is_finite() {
        v
    } else {
        axis_end
    }
}

impl Deref for RectangleAnnotation {
    type Target = ShapeAnnotationCommon;
    fn deref(&self) -> &ShapeAnnotationCommon {
        &self.shape
    }
}

impl DerefMut for RectangleAnnotation {
    fn deref_mut(&mut self) -> &mut ShapeAnnotationCommon {
        &mut self.shape
    }
}

impl Annotation for RectangleAnnotation {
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
        let (xc, yc) = (xa.common(), ya.common());
        let x0 = bound(self.minimum_x, if self.minimum_x == f64::INFINITY { xc.clip_maximum() } else { xc.clip_minimum() });
        let x1 = bound(self.maximum_x, if self.maximum_x == f64::NEG_INFINITY { xc.clip_minimum() } else { xc.clip_maximum() });
        let y0 = bound(self.minimum_y, if self.minimum_y == f64::INFINITY { yc.clip_maximum() } else { yc.clip_minimum() });
        let y1 = bound(self.maximum_y, if self.maximum_y == f64::NEG_INFINITY { yc.clip_minimum() } else { yc.clip_maximum() });
        let rect = PlotterRect::from_points(xa.transform_xy(x0, y0, ya), xa.transform_xy(x1, y1, ya));
        let (fill, stroke) = shape_colors(&self.shape, ctx);
        let mode = c.element.edge_rendering_mode.get_actual(EdgeRenderingMode::PreferSharpness);
        rc.draw_rectangle(rect, fill, stroke, self.shape.stroke_thickness, mode);
        self.computed.rect = Some(rect);
        let t = &self.shape.textual;
        let p = if t.text_position.is_defined() { xa.transform_xy(t.text_position.x, t.text_position.y, ya) } else { xa.transform_xy((x0 + x1) / 2.0, (y0 + y1) / 2.0, ya) };
        draw_shape_text(rc, ctx, t, p);
        Ok(())
    }

    fn hit_test(&self, _ctx: &PlotContext<'_>, args: &HitTestArguments) -> Option<ElementHit> {
        let r = self.computed.rect?;
        r.contains_point(args.point).then_some(ElementHit { nearest_hit_point: args.point, item: None, index: 0.0 })
    }
}
