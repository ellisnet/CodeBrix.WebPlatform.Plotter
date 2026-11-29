//! `ArrowAnnotation`: an arrow from a start point to an end point, with an optional text at its
//! start (C# `ArrowAnnotation`), as observed in the .NET library
//! (`out_arrow.txt`, `out_extra.txt`).

use std::any::Any;
use std::ops::{Deref, DerefMut};

use super::textual::{is_transposed, orientate_vector, transform_point};
use super::{Annotation, AnnotationCommon, TextualAnnotationCommon};
use crate::model::{ElementHit, HitTestArguments, PlotContext};
use crate::rendering::RenderContext;
use crate::{DataPoint, HorizontalAlignment, LineJoin, LineStyle, PlotterColor, PlotterColors, PlotterError, ScreenPoint, ScreenVector, VerticalAlignment};

/// An arrow (C# `ArrowAnnotation`): a line from `start_point` to `end_point` (data units) ending
/// in a head, with an optional text at the start.
///
/// ```
/// use codebrix_plotter::annotations::ArrowAnnotation;
/// use codebrix_plotter::{DataPoint, PlotterColors, ScreenVector};
/// let mut a = ArrowAnnotation::new(DataPoint::new(1.0, 1.0), DataPoint::new(4.0, 4.0));
/// a.text = "peak".into();
/// a.color = PlotterColors::RED;
/// // Or: an arrow of a fixed screen length pointing at a data point.
/// let b = ArrowAnnotation::by_direction(DataPoint::new(5.0, 8.0), ScreenVector::new(-60.0, 40.0));
/// assert_eq!(b.arrow_direction, ScreenVector::new(-60.0, 40.0));
/// ```
///
/// DRAWING (observed): when `arrow_direction` is not zero the arrow starts at the end point
/// minus that screen vector (turned with the axes for a transposed annotation) and
/// `start_point` is not used. The head is a filled polygon in `color`: its tip at the end
/// point, its base `head_length * stroke_thickness` back along the arrow, `head_width *
/// stroke_thickness` to each side, and its inner point `veeness * stroke_thickness` from the
/// base towards the tip; the line runs from the start to that inner point in `color`,
/// `stroke_thickness`, the dashes of `line_style` and `line_join` (the head is always solid).
/// A selected arrow draws line and head in the model's selection colour. THE TEXT: at
/// `text_position` with the text alignments when that is set; otherwise at the start point,
/// aligned AWAY from the arrow: the alignment follows the arrow's screen direction in eight
/// sectors of 45 degrees (pointing right: Right / Middle, down and right: Right / Bottom, down:
/// Center / Bottom, ...). The text is drawn in the element's font and text colour, rotated by
/// `text_rotation`.
///
/// HIT-TESTING (observed): a point nearer than the tolerance to the start point hits it
/// (index 1), else to the end point (index 2), else to the line between them (index 0).
#[derive(Clone, Debug)]
pub struct ArrowAnnotation {
    /// The text members (the annotation dereferences to them).
    pub textual: TextualAnnotationCommon,
    /// Where the arrow starts, in data units (C# `StartPoint`, (0, 0)).
    pub start_point: DataPoint,
    /// Where the arrow points to, in data units (C# `EndPoint`, (0, 0)).
    pub end_point: DataPoint,
    /// The arrow as a screen vector ending at `end_point`; zero to use `start_point` (C#
    /// `ArrowDirection`, (0, 0)).
    pub arrow_direction: ScreenVector,
    /// The colour of line and head (C# `Color`, blue).
    pub color: PlotterColor,
    /// The head's length, in multiples of the stroke thickness (C# `HeadLength`, 10).
    pub head_length: f64,
    /// The head's half width, in multiples of the stroke thickness (C# `HeadWidth`, 3).
    pub head_width: f64,
    /// How far the head's inner point lies inside it, in multiples of the stroke thickness
    /// (C# `Veeness`, 0).
    pub veeness: f64,
    /// The line thickness (C# `StrokeThickness`, 2).
    pub stroke_thickness: f64,
    /// The line's dash style (C# `LineStyle`, Solid).
    pub line_style: LineStyle,
    /// How the line's segments meet (C# `LineJoin`, Miter).
    pub line_join: LineJoin,
    /// What the arrow computed when it was drawn last.
    pub computed: ArrowAnnotationComputed,
}

/// What an arrow computed when it was drawn last: its screen start and end (for hit-testing).
#[derive(Clone, Debug, Default)]
pub struct ArrowAnnotationComputed {
    pub(crate) ends: Option<(ScreenPoint, ScreenPoint)>,
}

impl Default for ArrowAnnotation {
    fn default() -> ArrowAnnotation {
        ArrowAnnotation {
            textual: TextualAnnotationCommon::default(),
            start_point: DataPoint::new(0.0, 0.0),
            end_point: DataPoint::new(0.0, 0.0),
            arrow_direction: ScreenVector::new(0.0, 0.0),
            color: PlotterColors::BLUE,
            head_length: 10.0,
            head_width: 3.0,
            veeness: 0.0,
            stroke_thickness: 2.0,
            line_style: LineStyle::Solid,
            line_join: LineJoin::Miter,
            computed: ArrowAnnotationComputed::default(),
        }
    }
}

impl ArrowAnnotation {
    /// An arrow from one data point to another, everything else default.
    pub fn new(start_point: DataPoint, end_point: DataPoint) -> ArrowAnnotation {
        ArrowAnnotation { start_point, end_point, ..Default::default() }
    }

    /// An arrow given by a screen vector that ends at a data point.
    pub fn by_direction(end_point: DataPoint, arrow_direction: ScreenVector) -> ArrowAnnotation {
        ArrowAnnotation { end_point, arrow_direction, ..Default::default() }
    }

    /// The screen start and end drawn last, `None` before the first render.
    pub fn screen_ends(&self) -> Option<(ScreenPoint, ScreenPoint)> {
        self.computed.ends
    }
}

/// The alignment of a text placed at the start of an arrow pointing along `d` (screen): away
/// from the arrow, in eight sectors of 45 degrees (observed).
pub(crate) fn alignment_away_from(d: ScreenVector) -> (HorizontalAlignment, VerticalAlignment) {
    let angle = d.y.atan2(d.x).to_degrees();
    let a = angle.abs();
    let ha = if a < 67.5 {
        HorizontalAlignment::Right
    } else if a <= 112.5 {
        HorizontalAlignment::Center
    } else {
        HorizontalAlignment::Left
    };
    let va = if !(22.5..=157.5).contains(&a) {
        VerticalAlignment::Middle
    } else if angle > 0.0 {
        VerticalAlignment::Bottom
    } else {
        VerticalAlignment::Top
    };
    (ha, va)
}

impl Deref for ArrowAnnotation {
    type Target = TextualAnnotationCommon;
    fn deref(&self) -> &TextualAnnotationCommon {
        &self.textual
    }
}

impl DerefMut for ArrowAnnotation {
    fn deref_mut(&mut self) -> &mut TextualAnnotationCommon {
        &mut self.textual
    }
}

impl Annotation for ArrowAnnotation {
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
        self.computed.ends = None;
        let c = &self.textual.annotation;
        let Some(end) = transform_point(ctx, c, self.end_point) else {
            return Ok(());
        };
        let start = if self.arrow_direction.x != 0.0 || self.arrow_direction.y != 0.0 {
            end - orientate_vector(is_transposed(ctx, c), self.arrow_direction)
        } else {
            match transform_point(ctx, c, self.start_point) {
                Some(s) => s,
                None => return Ok(()),
            }
        };
        let d = end - start;
        let e = &c.element;
        let color = e.selectable_color(self.color, &ctx.defaults);
        let t = self.stroke_thickness;
        let length = d.length();
        if length > 0.0 {
            let u = d * (1.0 / length);
            let n = ScreenVector::new(-u.y, u.x);
            let base = end - u * (self.head_length * t);
            let inner = base + u * (self.veeness * t);
            let side = n * (self.head_width * t);
            rc.draw_line(&[start, inner], color, t, e.edge_rendering_mode, self.line_style.dash_array(), self.line_join);
            rc.draw_polygon(&[base + side, end, base - side, inner], color, PlotterColors::UNDEFINED, 0.0, e.edge_rendering_mode, None, LineJoin::Miter);
        } else {
            // A zero-length arrow (observed): a dot of a line and a two-point head.
            rc.draw_line(&[start, end], color, t, e.edge_rendering_mode, self.line_style.dash_array(), self.line_join);
            rc.draw_polygon(&[end, end], color, PlotterColors::UNDEFINED, 0.0, e.edge_rendering_mode, None, LineJoin::Miter);
        }
        self.computed.ends = Some((start, end));
        let tx = &self.textual;
        if !tx.text.is_empty() {
            let (p, ha, va) = match transform_point(ctx, c, tx.text_position) {
                Some(p) if tx.text_position.is_defined() => (p, tx.text_horizontal_alignment, tx.text_vertical_alignment),
                _ => {
                    let (ha, va) = alignment_away_from(d);
                    (start, ha, va)
                }
            };
            let font = e.actual_font(&ctx.defaults);
            rc.draw_text(p, &tx.text, e.actual_text_color(&ctx.defaults), font, e.actual_font_size(&ctx.defaults), e.font_weight, tx.text_rotation, ha, va, None);
        }
        Ok(())
    }

    fn hit_test(&self, _ctx: &PlotContext<'_>, args: &HitTestArguments) -> Option<ElementHit> {
        let (start, end) = self.computed.ends?;
        if start.distance_to(args.point) < args.tolerance {
            return Some(ElementHit { nearest_hit_point: start, item: None, index: 1.0 });
        }
        if end.distance_to(args.point) < args.tolerance {
            return Some(ElementHit { nearest_hit_point: end, item: None, index: 2.0 });
        }
        let (q, d) = super::textual::nearest_point_on_polyline(args.point, &[start, end])?;
        (d < args.tolerance).then_some(ElementHit { nearest_hit_point: q, item: None, index: 0.0 })
    }
}
