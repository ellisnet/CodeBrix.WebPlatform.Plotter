//! `PointAnnotation`: a marker at a data point with an optional text beside it (C#
//! `PointAnnotation`), as observed in the .NET library
//! (`out_point.txt`, `out_extra.txt`).

use std::any::Any;
use std::ops::{Deref, DerefMut};

use super::shape_text::{draw_shape_text, shape_colors};
use super::{Annotation, AnnotationCommon, ShapeAnnotationCommon, TextualAnnotationCommon};
use crate::model::{ElementHit, HitTestArguments, PlotContext};
use crate::rendering::{draw_marker, is_stroke_only, MarkerBuffers, MarkerStyle, RenderContext};
use crate::{HorizontalAlignment, MarkerType, PlotterError, ScreenPoint, ScreenVector, VerticalAlignment};

/// A marker at a data point (C# `PointAnnotation`), drawn by the shared marker helper.
///
/// ```
/// use codebrix_plotter::annotations::PointAnnotation;
/// use codebrix_plotter::{MarkerType, PlotterColors};
/// let mut p = PointAnnotation::new(3.0, 4.0);
/// p.marker_type = MarkerType::Diamond;
/// p.size = 6.0;
/// p.fill = PlotterColors::STEEL_BLUE;
/// p.text = "here".into();
/// ```
///
/// DRAWING (observed): the marker `marker_type` (C# `Shape`) of `size` (half its width) at
/// (`x`, `y`), filled with `fill`, outlined with `stroke` / `stroke_thickness`; a Custom marker
/// uses `custom_outline` (an empty outline is an error, as .NET). The text sits `size +
/// text_margin` screen units away from the point on the side its alignment names: Top (the
/// default) puts the text's top below the point, Bottom its bottom above it, Left its left to
/// the right, Right its right to the left; Center / Middle on the point's line; then
/// `text_rotation`. DIFFERENCES: Cross, Plus and Star markers are drawn in `stroke` (at least
/// 1 thick, so the default 0 still shows them - as for the series' markers; .NET draws nothing
/// for them at all); a set `text_position` places the text there with its alignments (.NET
/// ignores it for a point annotation); a selected point annotation draws its marker in the
/// selection colour (.NET does not recolour it).
///
/// HIT-TESTING (observed): a point nearer to the centre than `size` hits (the centre); the
/// tolerance is not used.
#[derive(Clone, Debug)]
pub struct PointAnnotation {
    /// The shape members (the annotation dereferences to them; text Center / Top by default).
    pub shape: ShapeAnnotationCommon,
    /// The x of the point, in data units (C# `X`, 0).
    pub x: f64,
    /// The y of the point (C# `Y`, 0).
    pub y: f64,
    /// The marker's size, half its width in screen units (C# `Size`, 4).
    pub size: f64,
    /// The space between the marker and its text (C# `TextMargin`, 2).
    pub text_margin: f64,
    /// The marker (C# `Shape`, Circle).
    pub marker_type: MarkerType,
    /// The outline of a Custom marker, in units of the size (C# `CustomOutline`, null).
    pub custom_outline: Vec<ScreenPoint>,
    /// What the point computed when it was drawn last.
    pub computed: PointAnnotationComputed,
}

/// What a point annotation computed when it was drawn last: its screen centre, and a buffer.
#[derive(Clone, Debug, Default)]
pub struct PointAnnotationComputed {
    pub(crate) center: Option<ScreenPoint>,
    markers: MarkerBuffers,
}

impl Default for PointAnnotation {
    fn default() -> PointAnnotation {
        PointAnnotation {
            shape: ShapeAnnotationCommon { textual: TextualAnnotationCommon { text_horizontal_alignment: HorizontalAlignment::Center, text_vertical_alignment: VerticalAlignment::Top, ..Default::default() }, ..Default::default() },
            x: 0.0,
            y: 0.0,
            size: 4.0,
            text_margin: 2.0,
            marker_type: MarkerType::Circle,
            custom_outline: Vec::new(),
            computed: PointAnnotationComputed::default(),
        }
    }
}

impl PointAnnotation {
    /// A point annotation at (`x`, `y`), everything else default.
    pub fn new(x: f64, y: f64) -> PointAnnotation {
        PointAnnotation { x, y, ..Default::default() }
    }

    /// The screen centre drawn last, `None` before the first render.
    pub fn screen_position(&self) -> Option<ScreenPoint> {
        self.computed.center
    }
}

impl Deref for PointAnnotation {
    type Target = ShapeAnnotationCommon;
    fn deref(&self) -> &ShapeAnnotationCommon {
        &self.shape
    }
}

impl DerefMut for PointAnnotation {
    fn deref_mut(&mut self) -> &mut ShapeAnnotationCommon {
        &mut self.shape
    }
}

impl Annotation for PointAnnotation {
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
        self.computed.center = None;
        let c = &self.shape.textual.annotation;
        let (Some(xa), Some(ya)) = (ctx.axis(c.x_axis_index()), ctx.axis(c.y_axis_index())) else {
            return Ok(());
        };
        if self.marker_type == MarkerType::Custom && self.custom_outline.is_empty() {
            return Err(PlotterError::new("a point annotation's marker_type is Custom but custom_outline is empty: set custom_outline (points in units of the size), or choose another marker type"));
        }
        let p = xa.transform_xy(self.x, self.y, ya);
        let (fill, stroke) = shape_colors(&self.shape, ctx);
        let thickness = if is_stroke_only(self.marker_type) { self.shape.stroke_thickness.max(1.0) } else { self.shape.stroke_thickness };
        let style = MarkerStyle { marker_type: self.marker_type, outline: &self.custom_outline, fill, stroke, stroke_thickness: thickness, edge_rendering_mode: c.element.edge_rendering_mode };
        draw_marker(rc, p, self.size, &style, &mut self.computed.markers);
        self.computed.center = Some(p);
        let t = &self.shape.textual;
        let anchor = if t.text_position.is_defined() {
            xa.transform_xy(t.text_position.x, t.text_position.y, ya)
        } else {
            let d = self.size + self.text_margin;
            let dx = match t.text_horizontal_alignment {
                HorizontalAlignment::Left => d,
                HorizontalAlignment::Center => 0.0,
                HorizontalAlignment::Right => -d,
            };
            let dy = match t.text_vertical_alignment {
                VerticalAlignment::Top => d,
                VerticalAlignment::Middle => 0.0,
                VerticalAlignment::Bottom => -d,
            };
            p + ScreenVector::new(dx, dy)
        };
        draw_shape_text(rc, ctx, t, anchor);
        Ok(())
    }

    fn hit_test(&self, _ctx: &PlotContext<'_>, args: &HitTestArguments) -> Option<ElementHit> {
        let p = self.computed.center?;
        (p.distance_to(args.point) < self.size).then_some(ElementHit { nearest_hit_point: p, item: None, index: 0.0 })
    }
}
