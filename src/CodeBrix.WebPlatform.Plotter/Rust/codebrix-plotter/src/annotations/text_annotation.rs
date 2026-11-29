//! `TextAnnotation`: a text at a data point (C# `TextAnnotation`).

use std::any::Any;
use std::ops::{Deref, DerefMut};

use super::textual::{draw_text_box, is_transposed, orientate_vector, point_in_polygon, text_box_corners, transform_point};
use super::{Annotation, AnnotationCommon, TextualAnnotationCommon};
use crate::model::{ElementHit, HitTestArguments, PlotContext};
use crate::rendering::RenderContext;
use crate::{DataPoint, HorizontalAlignment, PlotterColor, PlotterColors, PlotterError, PlotterThickness, ScreenPoint, ScreenVector, VerticalAlignment};

/// A text at a data point (C# `TextAnnotation`), in a box.
///
/// ```
/// use codebrix_plotter::annotations::TextAnnotation;
/// use codebrix_plotter::{DataPoint, HorizontalAlignment, ScreenVector, VerticalAlignment};
/// let mut a = TextAnnotation::new("outlier", DataPoint::new(2.0, 4.0));
/// a.text_horizontal_alignment = HorizontalAlignment::Left;
/// a.text_vertical_alignment = VerticalAlignment::Bottom;
/// a.offset = ScreenVector::new(8.0, -8.0);
/// ```
///
/// DRAWING (observed): the anchor is `text_position` through the axes plus `offset` (in screen
/// units; for a transposed annotation the offset is turned with the axes: (-y, -x)); the box is
/// the text's extent at the anchor by the alignments, grown by `padding`, rotated with the text
/// by `text_rotation`, filled with `background` and outlined with `stroke` /
/// `stroke_thickness` - a rectangle when the rotation is a multiple of 90 degrees, a polygon
/// otherwise. THE DEFAULTS DRAW A BOX: `stroke` is black and 1 thick, as in .NET. Then the text in
/// the element's font, size, weight and text colour (the model's selection colour while
/// selected). An empty text draws the box only (.NET throws for a null text; here empty is null:
/// difference).
///
/// HIT-TESTING: a point inside the box (as drawn last) hits, the nearest point being the point
/// itself; the tolerance is not used (observed).
#[derive(Clone, Debug)]
pub struct TextAnnotation {
    /// The text members (the annotation dereferences to them).
    pub textual: TextualAnnotationCommon,
    /// The box's fill (C# `Background`, Undefined: none).
    pub background: PlotterColor,
    /// The box's outline (C# `Stroke`, black).
    pub stroke: PlotterColor,
    /// The outline's thickness (C# `StrokeThickness`, 1).
    pub stroke_thickness: f64,
    /// A screen offset of the anchor (C# `Offset`, 0).
    pub offset: ScreenVector,
    /// Space between the text and the box (C# `Padding`, 4 on each side).
    pub padding: PlotterThickness,
    /// What the annotation computed when it was drawn last.
    pub computed: TextAnnotationComputed,
}

/// What a text annotation computed when it was drawn last: its box (for hit-testing).
#[derive(Clone, Debug, Default)]
pub struct TextAnnotationComputed {
    pub(crate) bounds: Option<[ScreenPoint; 4]>,
}

impl Default for TextAnnotation {
    fn default() -> TextAnnotation {
        TextAnnotation {
            textual: TextualAnnotationCommon { text_horizontal_alignment: HorizontalAlignment::Center, text_vertical_alignment: VerticalAlignment::Bottom, ..Default::default() },
            background: PlotterColors::UNDEFINED,
            stroke: PlotterColors::BLACK,
            stroke_thickness: 1.0,
            offset: ScreenVector::new(0.0, 0.0),
            padding: PlotterThickness::uniform(4.0),
            computed: TextAnnotationComputed::default(),
        }
    }
}

impl TextAnnotation {
    /// A text at a data point, everything else default.
    pub fn new(text: impl Into<String>, position: DataPoint) -> TextAnnotation {
        let mut a = TextAnnotation::default();
        a.textual.text = text.into();
        a.textual.text_position = position;
        a
    }

    /// The box as drawn last (top left, top right, bottom right, bottom left before rotating;
    /// C#'s actual bounds), `None` before the first render.
    pub fn actual_bounds(&self) -> Option<[ScreenPoint; 4]> {
        self.computed.bounds
    }
}

impl Deref for TextAnnotation {
    type Target = TextualAnnotationCommon;
    fn deref(&self) -> &TextualAnnotationCommon {
        &self.textual
    }
}

impl DerefMut for TextAnnotation {
    fn deref_mut(&mut self) -> &mut TextualAnnotationCommon {
        &mut self.textual
    }
}

impl Annotation for TextAnnotation {
    fn common(&self) -> &AnnotationCommon {
        &self.textual.annotation
    }
    fn common_mut(&mut self) -> &mut AnnotationCommon {
        &mut self.textual.annotation
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }

    fn render(&mut self, rc: &mut dyn RenderContext, ctx: &PlotContext<'_>) -> Result<(), PlotterError> {
        let c = &self.textual.annotation;
        // Not drawn: not hit either (no bounds from an earlier frame stay behind).
        self.computed.bounds = None;
        let Some(anchor) = transform_point(ctx, c, self.textual.text_position) else {
            return Ok(());
        };
        let p = anchor + orientate_vector(is_transposed(ctx, c), self.offset);
        let e = &c.element;
        let font = e.actual_font(&ctx.defaults);
        let size = e.actual_font_size(&ctx.defaults);
        let t = &self.textual;
        let measured = if t.text.is_empty() { crate::PlotterSize::EMPTY } else { rc.measure_text(&t.text, font, size, e.font_weight) };
        let corners = text_box_corners(p, measured, t.text_horizontal_alignment, t.text_vertical_alignment, self.padding, t.text_rotation);
        draw_text_box(rc, &corners, t.text_rotation, self.background, self.stroke, self.stroke_thickness, e.edge_rendering_mode);
        if !t.text.is_empty() {
            let color = e.selectable_color(e.actual_text_color(&ctx.defaults), &ctx.defaults);
            crate::rendering::draw_math_text(rc, p, &t.text, color, font, size, e.font_weight, t.text_rotation, t.text_horizontal_alignment, t.text_vertical_alignment, None);
        }
        self.computed.bounds = Some(corners);
        Ok(())
    }

    /// A hit inside the box as drawn last - and only where the box can be seen: inside the
    /// annotation's clip, with its axes resolved (DIFFERENCE: .NET also answers a hit on a text
    /// that its clip hides, e.g. one placed outside the axis range; observed,
    /// `out_fixseries.txt`).
    fn hit_test(&self, ctx: &PlotContext<'_>, args: &HitTestArguments) -> Option<ElementHit> {
        let c = &self.textual.annotation;
        if c.computed.x_axis.is_none() || c.computed.y_axis.is_none() {
            return None;
        }
        if self.clipping_rect(ctx).is_some_and(|r| !r.contains_point(args.point)) {
            return None;
        }
        let b = self.computed.bounds?;
        if point_in_polygon(args.point, &b) {
            Some(ElementHit { nearest_hit_point: args.point, item: None, index: 0.0 })
        } else {
            None
        }
    }
}
