//! Drawing (C# `IRenderContext`, `RenderingExtensions`, the decorator hook; where C# has
//! `CodeBrix.Plotter.Skia`, this module holds the WebGPU side): the [`RenderContext`] trait
//! everything draws through; the [`WebGpuRenderContext`] over the Animation crate's
//! `VectorScene` (text as COVERAGE TEXT by default, [`TextRendering`]); the [`SvgRenderContext`] / [`SvgExporter`] and the [`PngExporter`] (output); the
//! [`RecordingRenderContext`] that lists draw calls for tests; geometric [`clipping`]; the drawing
//! helpers and markers; math text; the [`RenderingDecorator`] hook and the hand-drawn
//! [`XkcdRenderingDecorator`]; and the [`FontTextMeasurer`] over the Animation crate's font
//! registry.

pub mod clipping;
mod font_text_measurer;
mod markers;
mod math_text;
mod png;
mod recording_render_context;
mod render_context;
mod render_helpers;
mod svg;
mod webgpu_geometry;
mod webgpu_render_context;
mod webgpu_text;
#[cfg(test)]
mod webgpu_text_background;
mod xkcd_rendering_decorator;

use std::rc::Rc;

pub use clipping::{ClipBuffers, ClipResult, ClippingRenderContext};
pub use font_text_measurer::{FontResolver, FontTextMeasurer};
pub use math_text::{draw_math_text, is_math_text, measure_math_text, MATH_RUN_GAP, MATH_SCRIPT_SIZE_FACTOR, MATH_SUBSCRIPT_OFFSET_FACTOR};
pub use png::PngExporter;
pub use markers::{draw_marker, draw_markers, is_stroke_only, marker_stroke_for, MarkerBuffers, MarkerSizes, MarkerStyle};
pub use recording_render_context::{DrawCall, RecordingRenderContext, SimpleTextMeasurer};
pub use render_context::RenderContext;
pub use svg::{SvgExporter, SvgRenderContext, SvgTextMode};
pub use render_helpers::{draw_circle, draw_line_pen, draw_line_segments_pen, draw_rectangle_thickness, fill_rectangle, reduce_points};
pub use webgpu_render_context::{WebGpuRenderContext, WebGpuRenderStats, MAX_DASHES_PER_STROKE};
pub use xkcd_rendering_decorator::{XkcdRenderingDecorator, XkcdRenderingOptions};
/// How text is drawn and the background coverage text is corrected for: the Animation crate's
/// types, named here for the settings of [`WebGpuRenderContext::set_text_rendering`],
/// [`PngExporter::text_rendering`] and the plot layer and canvas (coverage text with the
/// automatic background by default).
pub use codebrix_webgpu_animation::text::{CoverageBackground, TextRendering};

/// Wraps the render context a plot is drawn with in another (C# `PlotModel.RenderingDecorator`,
/// a `Func<IRenderContext, IRenderContext>`): the model calls it once per render with the
/// context it was given and draws into what it returns - for example a hand-drawn style that
/// forwards everything with wobbly lines.
pub type RenderingDecorator = Rc<dyn for<'a> Fn(&'a mut dyn RenderContext) -> Box<dyn RenderContext + 'a>>;

#[cfg(test)]
mod tests;
#[cfg(test)]
pub(crate) mod tests_catalogue;
#[cfg(test)]
mod tests_bounded_rendering;
#[cfg(test)]
mod tests_clipping;
#[cfg(test)]
mod tests_markers;
#[cfg(test)]
mod tests_math_text;
#[cfg(test)]
mod tests_math_text_places;
#[cfg(test)]
mod tests_webgpu;
#[cfg(test)]
mod tests_webgpu_robustness;
#[cfg(test)]
mod tests_webgpu_coverage_text;
#[cfg(test)]
pub(crate) use webgpu_text_background::{DrawnText, On};
#[cfg(test)]
mod tests_xkcd;
