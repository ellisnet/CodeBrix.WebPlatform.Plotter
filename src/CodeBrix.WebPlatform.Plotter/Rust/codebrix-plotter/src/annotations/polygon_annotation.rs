//! `PolygonAnnotation`: a filled polygon through data points (C# `PolygonAnnotation`), as
//! observed in the .NET library (`out_polygon.txt`,
//! `out_extra.txt`).

use std::any::Any;
use std::ops::{Deref, DerefMut};

use super::shape_text::{draw_shape_text, polygon_centroid, shape_colors};
use super::textual::point_in_polygon;
use super::{Annotation, AnnotationCommon, ShapeAnnotationCommon};
use crate::model::{ElementHit, HitTestArguments, PlotContext};
use crate::rendering::{reduce_points, RenderContext};
use crate::{DataPoint, LineJoin, LineStyle, PlotterColors, PlotterError, ScreenPoint};

/// A filled polygon (C# `PolygonAnnotation`) with an optional text in its middle.
///
/// ```
/// use codebrix_plotter::annotations::PolygonAnnotation;
/// use codebrix_plotter::{DataPoint, PlotterColor, PlotterColors};
/// let mut p = PolygonAnnotation::from_points([DataPoint::new(6.0, 1.0), DataPoint::new(9.0, 2.0), DataPoint::new(7.0, 6.0)]);
/// p.fill = PlotterColor::from_argb(80, 70, 130, 180);
/// p.stroke = PlotterColors::STEEL_BLUE;
/// p.stroke_thickness = 2.0;
/// p.text = "region".into();
/// ```
///
/// DRAWING (observed): the points through the annotation's axes - an undefined point, or one its
/// axis cannot show, is left out -, reduced by `minimum_segment_length` (as a path), drawn as
/// one closed polygon filled with `fill` and outlined with `stroke` / `stroke_thickness` in the
/// dashes of `line_style` and `line_join` (fill and outline in the selection colour while
/// selected), in the element's edge mode. The text (Center / Middle by default, `text_rotation`)
/// is at `text_position` when that is set, else at the area centroid of the corners (before the
/// reduction).
/// DIFFERENCES: `LineStyle::None` draws the fill without an outline (.NET then draws no polygon
/// at all, only its text); the centroid is taken over the points drawn, so an undefined point
/// does not lose the text (.NET's centroid becomes NaN), and a polygon without area draws no
/// text (.NET draws it at NaN).
///
/// HIT-TESTING (observed): a point inside the polygon as drawn last hits (the point itself); the
/// tolerance is not used.
#[derive(Clone, Debug)]
pub struct PolygonAnnotation {
    /// The shape members (the annotation dereferences to them).
    pub shape: ShapeAnnotationCommon,
    /// The corners, in data units (C# `Points`).
    pub points: Vec<DataPoint>,
    /// The outline's dash style (C# `LineStyle`, Solid).
    pub line_style: LineStyle,
    /// How the outline's segments meet (C# `LineJoin`, Miter).
    pub line_join: LineJoin,
    /// Corners closer than this to the last one kept are dropped (C# `MinimumSegmentLength`, 2).
    pub minimum_segment_length: f64,
    /// What the polygon computed when it was drawn last.
    pub computed: PolygonAnnotationComputed,
}

/// What a polygon annotation computed when it was drawn last: its screen corners, and a buffer.
#[derive(Clone, Debug, Default)]
pub struct PolygonAnnotationComputed {
    pub(crate) screen_points: Vec<ScreenPoint>,
    raw: Vec<ScreenPoint>,
}

impl Default for PolygonAnnotation {
    fn default() -> PolygonAnnotation {
        PolygonAnnotation { shape: ShapeAnnotationCommon::default(), points: Vec::new(), line_style: LineStyle::Solid, line_join: LineJoin::Miter, minimum_segment_length: 2.0, computed: PolygonAnnotationComputed::default() }
    }
}

impl PolygonAnnotation {
    /// A polygon through data points, everything else default.
    pub fn from_points(points: impl IntoIterator<Item = DataPoint>) -> PolygonAnnotation {
        PolygonAnnotation { points: points.into_iter().collect(), ..Default::default() }
    }

    /// The screen corners drawn last (empty before the first render).
    pub fn screen_points(&self) -> &[ScreenPoint] {
        &self.computed.screen_points
    }
}

impl Deref for PolygonAnnotation {
    type Target = ShapeAnnotationCommon;
    fn deref(&self) -> &ShapeAnnotationCommon {
        &self.shape
    }
}

impl DerefMut for PolygonAnnotation {
    fn deref_mut(&mut self) -> &mut ShapeAnnotationCommon {
        &mut self.shape
    }
}

impl Annotation for PolygonAnnotation {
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
        self.computed.screen_points.clear();
        let c = &self.shape.textual.annotation;
        let (Some(xa), Some(ya)) = (ctx.axis(c.x_axis_index()), ctx.axis(c.y_axis_index())) else {
            return Ok(());
        };
        let PolygonAnnotationComputed { screen_points, raw } = &mut self.computed;
        raw.clear();
        raw.extend(self.points.iter().filter(|p| p.is_defined() && xa.is_valid_value(p.x) && ya.is_valid_value(p.y)).map(|p| xa.transform_xy(p.x, p.y, ya)));
        if raw.is_empty() {
            return Ok(());
        }
        reduce_points(raw, self.minimum_segment_length, screen_points);
        let (fill, stroke) = shape_colors(&self.shape, ctx);
        let stroke = if self.line_style == LineStyle::None { PlotterColors::UNDEFINED } else { stroke };
        rc.draw_polygon(screen_points, fill, stroke, self.shape.stroke_thickness, c.element.edge_rendering_mode, self.line_style.dash_array(), self.line_join);
        let t = &self.shape.textual;
        let p = if t.text_position.is_defined() { Some(xa.transform_xy(t.text_position.x, t.text_position.y, ya)) } else { polygon_centroid(raw) };
        if let Some(p) = p {
            draw_shape_text(rc, ctx, t, p);
        }
        Ok(())
    }

    fn hit_test(&self, _ctx: &PlotContext<'_>, args: &HitTestArguments) -> Option<ElementHit> {
        point_in_polygon(args.point, &self.computed.screen_points).then_some(ElementHit { nearest_hit_point: args.point, item: None, index: 0.0 })
    }
}
