//! The shared piece of the filled-shape annotations (C# `ShapeAnnotation`: rectangle, ellipse,
//! point and polygon annotations): [`ShapeAnnotationCommon`]. Each shape annotation holds a `shape: ShapeAnnotationCommon` and dereferences to it.

use std::ops::{Deref, DerefMut};

use super::TextualAnnotationCommon;
use crate::{PlotterColor, PlotterColors};

/// The members of every shape annotation (C# `ShapeAnnotation`), with the C# defaults observed on
/// new C# `RectangleAnnotation` / `PointAnnotation` objects. It dereferences to
/// [`TextualAnnotationCommon`] (the text drawn in or by the shape) and on to
/// [`AnnotationCommon`](super::AnnotationCommon). A shape type sets its own text alignment
/// defaults (Center / Middle for a rectangle, Center / Top for a point).
#[derive(Clone, Debug)]
pub struct ShapeAnnotationCommon {
    /// The text members.
    pub textual: TextualAnnotationCommon,
    /// The fill (C# `Fill`, light blue #FFADD8E6).
    pub fill: PlotterColor,
    /// The outline (C# `Stroke`, black).
    pub stroke: PlotterColor,
    /// The outline's thickness (C# `StrokeThickness`, 0).
    pub stroke_thickness: f64,
}

impl Default for ShapeAnnotationCommon {
    fn default() -> ShapeAnnotationCommon {
        ShapeAnnotationCommon { textual: TextualAnnotationCommon::default(), fill: PlotterColors::LIGHT_BLUE, stroke: PlotterColors::BLACK, stroke_thickness: 0.0 }
    }
}

impl Deref for ShapeAnnotationCommon {
    type Target = TextualAnnotationCommon;
    fn deref(&self) -> &TextualAnnotationCommon {
        &self.textual
    }
}

impl DerefMut for ShapeAnnotationCommon {
    fn deref_mut(&mut self) -> &mut TextualAnnotationCommon {
        &mut self.textual
    }
}
