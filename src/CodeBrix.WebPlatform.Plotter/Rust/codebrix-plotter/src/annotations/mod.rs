//! Annotations (C# namespace `CodeBrix.Plotter.Annotations`): the [`Annotation`] trait, the
//! shared [`AnnotationCommon`] members and [`AnnotationLayer`].
//!
//! AN ANNOTATION OF YOUR OWN implements [`Annotation`] over an [`AnnotationCommon`]:
//!
//! ```
//! use std::any::Any;
//! use codebrix_plotter::annotations::{Annotation, AnnotationCommon};
//! use codebrix_plotter::rendering::{RecordingRenderContext, RenderContext};
//! use codebrix_plotter::series::LineSeries;
//! use codebrix_plotter::{DataPoint, EdgeRenderingMode, LineJoin, PlotContext, PlotModel, PlotterColors, PlotterError, PlotterRect};
//!
//! /// A horizontal threshold line at a y value.
//! struct Threshold { annotation: AnnotationCommon, y: f64 }
//!
//! impl Annotation for Threshold {
//!     fn common(&self) -> &AnnotationCommon { &self.annotation }
//!     fn common_mut(&mut self) -> &mut AnnotationCommon { &mut self.annotation }
//!     fn as_any(&self) -> &dyn Any { self }
//!     fn as_any_mut(&mut self) -> &mut dyn Any { self }
//!     fn render(&mut self, rc: &mut dyn RenderContext, ctx: &PlotContext<'_>) -> Result<(), PlotterError> {
//!         let c = self.common();
//!         let (Some(x), Some(y)) = (ctx.axis(c.x_axis_index()), ctx.axis(c.y_axis_index())) else { return Ok(()) };
//!         let (x0, x1) = (x.common().actual_minimum(), x.common().actual_maximum());
//!         let line = [x.transform_xy(x0, self.y, y), x.transform_xy(x1, self.y, y)];
//!         rc.draw_line(&line, PlotterColors::RED, 1.0, EdgeRenderingMode::PreferSharpness, Some(&[4.0, 1.0]), LineJoin::Miter);
//!         Ok(())
//!     }
//! }
//!
//! let mut model = PlotModel::new();
//! model.series.push(LineSeries::from_points([DataPoint::new(0.0, 0.0), DataPoint::new(1.0, 5.0)]));
//! model.annotations.push(Threshold { annotation: AnnotationCommon::default(), y: 3.0 });
//! model.update(true);
//! let mut rc = RecordingRenderContext::new();
//! model.render(&mut rc, PlotterRect::new(0.0, 0.0, 400.0, 300.0));
//! assert_eq!(rc.lines().len(), 2); // the series' line and the threshold
//! assert!(model.get_last_plot_error().is_none());
//! ```
//!
//! THE FAMILY (as C#'s): every annotation holds an [`AnnotationCommon`]; those with a text hold
//! it inside a [`TextualAnnotationCommon`] (text, position, alignments, rotation); the line-like
//! ones inside a [`PathAnnotationCommon`] (colour, dashes, limits, text along the line - drawn by
//! [`render_path`]), the filled shapes inside a [`ShapeAnnotationCommon`] (fill, stroke). Each
//! dereferences to the next, so `line.text`, `line.color` and `line.layer` all work. Built:
//! [`TextAnnotation`], [`ArrowAnnotation`] (textual); [`LineAnnotation`],
//! [`FunctionAnnotation`], [`PolylineAnnotation`] (path); [`RectangleAnnotation`],
//! [`EllipseAnnotation`], [`PointAnnotation`], [`PolygonAnnotation`] (shape);
//! [`ImageAnnotation`] (placed by [`PlotLength`](crate::PlotLength)s). The model resolves the
//! annotations' axis keys, clips them and draws them in their layers.

use std::any::Any;
use std::ops::{Deref, DerefMut};

use crate::model::{ElementDowncast, ElementHit, HitTestArguments, IntoElement, PlotContext, PlotElementCommon};
use crate::rendering::RenderContext;
use crate::{PlotterError, PlotterRect};

mod arrow_annotation;
mod ellipse_annotation;
mod function_annotation;
mod image_annotation;
mod line_annotation;
pub mod path;
mod point_annotation;
mod polygon_annotation;
mod polyline_annotation;
mod rectangle_annotation;
mod shape;
mod shape_text;
mod text_annotation;
pub mod textual;

pub use arrow_annotation::{ArrowAnnotation, ArrowAnnotationComputed};
pub use ellipse_annotation::{EllipseAnnotation, EllipseAnnotationComputed};
pub use function_annotation::{FunctionAnnotation, FunctionAnnotationEquation, FunctionAnnotationType};
pub use image_annotation::{ImageAnnotation, ImageAnnotationComputed};
pub use line_annotation::{LineAnnotation, LineAnnotationType};
pub use point_annotation::{PointAnnotation, PointAnnotationComputed};
pub use polygon_annotation::{PolygonAnnotation, PolygonAnnotationComputed};
pub use polyline_annotation::{PolylineAnnotation, PolylineAnnotationComputed};
pub use rectangle_annotation::{RectangleAnnotation, RectangleAnnotationComputed};
pub use path::{hit_test_path, render_path, AnnotationTextOrientation, PathAnnotationCommon, PathAnnotationComputed};
pub use shape::ShapeAnnotationCommon;
pub use text_annotation::{TextAnnotation, TextAnnotationComputed};
pub use textual::TextualAnnotationCommon;

#[cfg(test)]
mod tests_annotations;
#[cfg(test)]
mod tests_hit_visibility;
#[cfg(test)]
pub(crate) mod tests_exact_support;
#[cfg(test)]
mod tests_observed_shape_hits;
#[cfg(test)]
mod tests_shapes;
#[cfg(test)]
mod tests_shapes_catalogue;
#[cfg(test)]
mod tests_observed_shapes;
#[cfg(test)]
mod tests_observed_annotations;

/// When an annotation is drawn (C# `AnnotationLayer`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum AnnotationLayer {
    /// Before the axes (after the plot area background).
    BelowAxes = 0,
    /// After the axes of the BelowSeries layer, before the series.
    BelowSeries = 1,
    /// After the series (the default, as observed for C#'s TextAnnotation).
    #[default]
    AboveSeries = 2,
}

/// The members every annotation has (C# `Annotation`), as public fields with the C# defaults.
/// Each annotation type holds one as its `annotation` field and dereferences to it.
#[derive(Clone, Debug)]
pub struct AnnotationCommon {
    /// When it is drawn (C# `Layer`, AboveSeries).
    pub layer: AnnotationLayer,
    /// The key of its x axis; empty for the model's default x axis (C# `XAxisKey`).
    pub x_axis_key: String,
    /// The key of its y axis; empty for the model's default y axis (C# `YAxisKey`).
    pub y_axis_key: String,
    /// True to clip it to the x axis' screen range (C# `ClipByXAxis`, true). False: clipped to
    /// the whole plot bounds across instead (a deliberate difference from .NET, where it had no
    /// visible effect: here the flag does what its name says).
    pub clip_by_x_axis: bool,
    /// True to clip it to the y axis' screen range (C# `ClipByYAxis`, true).
    pub clip_by_y_axis: bool,
    /// The members every element has.
    pub element: PlotElementCommon,
    /// What the model computed: the resolved axes (read through the getters).
    pub computed: AnnotationComputed,
}

/// The resolved axes of an annotation.
#[derive(Clone, Debug, Default)]
pub struct AnnotationComputed {
    pub(crate) x_axis: Option<usize>,
    pub(crate) y_axis: Option<usize>,
}

impl Default for AnnotationCommon {
    fn default() -> AnnotationCommon {
        AnnotationCommon {
            layer: AnnotationLayer::AboveSeries,
            x_axis_key: String::new(),
            y_axis_key: String::new(),
            clip_by_x_axis: true,
            clip_by_y_axis: true,
            element: PlotElementCommon::default(),
            computed: AnnotationComputed::default(),
        }
    }
}

impl Deref for AnnotationCommon {
    type Target = PlotElementCommon;
    fn deref(&self) -> &PlotElementCommon {
        &self.element
    }
}

impl DerefMut for AnnotationCommon {
    fn deref_mut(&mut self) -> &mut PlotElementCommon {
        &mut self.element
    }
}

impl AnnotationCommon {
    /// The resolved x axis (index into `model.axes`), after `update` (C# `XAxis`).
    pub fn x_axis_index(&self) -> Option<usize> {
        self.computed.x_axis
    }

    /// The resolved y axis (index into `model.axes`), after `update` (C# `YAxis`).
    pub fn y_axis_index(&self) -> Option<usize> {
        self.computed.y_axis
    }

    pub(crate) fn set_axes(&mut self, x: Option<usize>, y: Option<usize>) {
        self.computed.x_axis = x;
        self.computed.y_axis = y;
    }
}

/// An annotation (C# abstract class `Annotation`). Implement it for an annotation of your own:
/// hold an [`AnnotationCommon`], return it from `common` / `common_mut`, `self` from `as_any` /
/// `as_any_mut`, and implement [`render`](Self::render).
///
/// The model resolves `x_axis_key` / `y_axis_key` in `update` (as for a series; C#
/// `EnsureAxes()`), and at render draws each annotation in its [`AnnotationLayer`] inside
/// [`clipping_rect`](Self::clipping_rect).
pub trait Annotation {
    /// The shared members.
    fn common(&self) -> &AnnotationCommon;
    /// The shared members, mutable.
    fn common_mut(&mut self) -> &mut AnnotationCommon;
    /// The annotation as `Any`, for typed access.
    fn as_any(&self) -> &dyn Any;
    /// The annotation as `Any`, mutable.
    fn as_any_mut(&mut self) -> &mut dyn Any;

    /// The rectangle the annotation is clipped to (C# `GetClippingRect`): between its axes'
    /// screen ranges; across the whole plot bounds on a side whose `clip_by_*_axis` is false.
    fn clipping_rect(&self, ctx: &PlotContext<'_>) -> Option<PlotterRect> {
        let c = self.common();
        let r = ctx.clipping_rect(c.computed.x_axis, c.computed.y_axis)?;
        let b = ctx.plot_bounds;
        let x_vertical = ctx.axis(c.computed.x_axis).is_some_and(|a| a.common().is_vertical());
        let (clip_h, clip_v) = if x_vertical { (c.clip_by_y_axis, c.clip_by_x_axis) } else { (c.clip_by_x_axis, c.clip_by_y_axis) };
        let (left, right) = if clip_h { (r.left, r.right()) } else { (b.left, b.right()) };
        let (top, bottom) = if clip_v { (r.top, r.bottom()) } else { (b.top, b.bottom()) };
        Some(PlotterRect::create(left, top, right, bottom))
    }

    /// Draws the annotation (C# `Render(rc)`), inside its clip.
    fn render(&mut self, rc: &mut dyn RenderContext, ctx: &PlotContext<'_>) -> Result<(), PlotterError>;

    /// Hit-tests the annotation (C# `Element.HitTest`), after it was drawn; no hit by default.
    /// The text annotation answers a point inside its box, the line annotation the nearest point
    /// of its line closer than the tolerance (or a point in its text box).
    fn hit_test(&self, _ctx: &PlotContext<'_>, _args: &HitTestArguments) -> Option<ElementHit> {
        None
    }
}

impl<'a> dyn Annotation + 'a {
    /// The annotation as its concrete type.
    pub fn downcast_ref<T: Annotation + 'static>(&self) -> Option<&T> {
        self.as_any().downcast_ref::<T>()
    }

    /// The annotation as its concrete type, mutable.
    pub fn downcast_mut<T: Annotation + 'static>(&mut self) -> Option<&mut T> {
        self.as_any_mut().downcast_mut::<T>()
    }
}

impl ElementDowncast for dyn Annotation {
    fn element_as_any(&self) -> &dyn Any {
        self.as_any()
    }
    fn element_as_any_mut(&mut self) -> &mut dyn Any {
        self.as_any_mut()
    }
}

impl<A: Annotation + 'static> IntoElement<dyn Annotation> for A {
    fn into_element(self) -> Box<dyn Annotation> {
        Box::new(self)
    }
}

impl IntoElement<dyn Annotation> for Box<dyn Annotation> {
    fn into_element(self) -> Box<dyn Annotation> {
        self
    }
}
