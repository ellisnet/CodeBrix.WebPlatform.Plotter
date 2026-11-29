//! `RenderContext`: the one drawing trait everything in the library draws through (the twin of
//! C#'s `IRenderContext`).

use crate::{EdgeRenderingMode, HorizontalAlignment, LineJoin, PlotterColor, PlotterError, PlotterImage, PlotterRect, PlotterSize, ScreenPoint, VerticalAlignment};

/// The drawing abstraction (C# `IRenderContext`): every axis, series, annotation and legend draws
/// through it, so anything that can draw can host a plot by implementing it. The members, their
/// order and their arguments are C#'s; C#'s `IList<T>` arguments are slices, a C# `null` dash
/// array is `None` (a solid line), a C# `null` font family is `None` (the context's default
/// font - in this crate the first font the application registered; never a system font).
///
/// UNITS AND CONVENTIONS: screen units are CSS pixels as `f64`, origin top left, y downwards.
/// Colours are straight-alpha sRGB; an INVISIBLE colour (alpha 0, which includes
/// [`PlotterColors::UNDEFINED`](crate::PlotterColors::UNDEFINED)) means "do not fill" or "do not
/// stroke". Dash arrays are in MULTIPLES OF THE THICKNESS (C#'s convention: the context scales
/// them). `edge_rendering_mode` is a hint; `Automatic` is the context's choice.
///
/// Implementations in the crate: the [`WebGpuRenderContext`](super::WebGpuRenderContext) over the
/// Animation crate's `VectorScene` (what the plot layer draws with), the
/// [`SvgRenderContext`](super::SvgRenderContext) that writes an SVG document, the
/// [`RecordingRenderContext`](super::RecordingRenderContext) that lists the draw calls (tests), and
/// the [`ClippingRenderContext`](super::ClippingRenderContext) the model draws through. A DECORATOR
/// ([`RenderingDecorator`](super::RenderingDecorator)) wraps one context in another (the hand-drawn
/// style, [`XkcdRenderingDecorator`](super::XkcdRenderingDecorator), is one).
///
/// Errors: drawing does not return `Result`s (so that element code stays simple and an
/// implementation can always draw what it can); a context that cannot do something (no font
/// registered, an image it cannot upload) keeps the first such error and hands it over in
/// [`take_error`](Self::take_error), which the model calls after rendering and reports through
/// [`crate::PlotModel::get_last_plot_error`].
pub trait RenderContext {
    /// True when the drawing goes to a screen (hinting, pixel snapping); false for an export
    /// (C# `RendersToScreen`).
    fn renders_to_screen(&self) -> bool {
        true
    }

    /// Draws an ellipse inside `extents` (C# `DrawEllipse`).
    fn draw_ellipse(&mut self, extents: PlotterRect, fill: PlotterColor, stroke: PlotterColor, thickness: f64, edge_rendering_mode: EdgeRenderingMode);

    /// Draws several ellipses of one style (C# `DrawEllipses`); by default one `draw_ellipse`
    /// each.
    fn draw_ellipses(&mut self, extents: &[PlotterRect], fill: PlotterColor, stroke: PlotterColor, thickness: f64, edge_rendering_mode: EdgeRenderingMode) {
        for e in extents {
            self.draw_ellipse(*e, fill, stroke, thickness, edge_rendering_mode);
        }
    }

    /// Draws a polyline through `points` (C# `DrawLine`). One point draws nothing visible.
    fn draw_line(&mut self, points: &[ScreenPoint], stroke: PlotterColor, thickness: f64, edge_rendering_mode: EdgeRenderingMode, dash_array: Option<&[f64]>, line_join: LineJoin);

    /// Draws separate segments, one per PAIR of points (C# `DrawLineSegments`): points 0-1,
    /// 2-3, ...; an odd last point is ignored.
    fn draw_line_segments(&mut self, points: &[ScreenPoint], stroke: PlotterColor, thickness: f64, edge_rendering_mode: EdgeRenderingMode, dash_array: Option<&[f64]>, line_join: LineJoin);

    /// Draws a closed polygon (C# `DrawPolygon`).
    #[allow(clippy::too_many_arguments)]
    fn draw_polygon(&mut self, points: &[ScreenPoint], fill: PlotterColor, stroke: PlotterColor, thickness: f64, edge_rendering_mode: EdgeRenderingMode, dash_array: Option<&[f64]>, line_join: LineJoin);

    /// Draws several closed polygons of one style (C# `DrawPolygons`); by default one
    /// `draw_polygon` each.
    #[allow(clippy::too_many_arguments)]
    fn draw_polygons(&mut self, polygons: &[&[ScreenPoint]], fill: PlotterColor, stroke: PlotterColor, thickness: f64, edge_rendering_mode: EdgeRenderingMode, dash_array: Option<&[f64]>, line_join: LineJoin) {
        for p in polygons {
            self.draw_polygon(p, fill, stroke, thickness, edge_rendering_mode, dash_array, line_join);
        }
    }

    /// Draws a rectangle (C# `DrawRectangle`).
    fn draw_rectangle(&mut self, rectangle: PlotterRect, fill: PlotterColor, stroke: PlotterColor, thickness: f64, edge_rendering_mode: EdgeRenderingMode);

    /// Draws several rectangles of one style (C# `DrawRectangles`); by default one
    /// `draw_rectangle` each.
    fn draw_rectangles(&mut self, rectangles: &[PlotterRect], fill: PlotterColor, stroke: PlotterColor, thickness: f64, edge_rendering_mode: EdgeRenderingMode) {
        for r in rectangles {
            self.draw_rectangle(*r, fill, stroke, thickness, edge_rendering_mode);
        }
    }

    /// Draws text (C# `DrawText`): anchored at `p` by the two alignments, then rotated by
    /// `rotation` DEGREES (clockwise on screen) about `p`. `max_size`, when given, clips the text
    /// to that size. Text may hold `\n` line breaks.
    #[allow(clippy::too_many_arguments)]
    fn draw_text(
        &mut self,
        p: ScreenPoint,
        text: &str,
        fill: PlotterColor,
        font_family: Option<&str>,
        font_size: f64,
        font_weight: f64,
        rotation: f64,
        horizontal_alignment: HorizontalAlignment,
        vertical_alignment: VerticalAlignment,
        max_size: Option<PlotterSize>,
    );

    /// The size of `text` drawn unrotated in a font (C# `MeasureText`). Every layout decision of
    /// the library is made with it, so it must measure what `draw_text` draws.
    fn measure_text(&mut self, text: &str, font_family: Option<&str>, font_size: f64, font_weight: f64) -> PlotterSize;

    /// Draws part of an image into a destination rectangle (C# `DrawImage`): the source
    /// rectangle in image pixels, the destination in screen units, an opacity 0..1 and whether
    /// to interpolate when scaling.
    #[allow(clippy::too_many_arguments)]
    fn draw_image(
        &mut self,
        source: &PlotterImage,
        src_x: f64,
        src_y: f64,
        src_width: f64,
        src_height: f64,
        dest_x: f64,
        dest_y: f64,
        dest_width: f64,
        dest_height: f64,
        opacity: f64,
        interpolate: bool,
    );

    /// The tool tip of what is drawn next (C# `SetToolTip`); an empty text clears it. Most
    /// contexts ignore it (an SVG writer can keep it as a `<title>`).
    fn set_tool_tip(&mut self, _text: &str) {}

    /// Clips everything drawn until the matching `pop_clip` to a rectangle, inside the clip
    /// already in force (C# `PushClip`).
    fn push_clip(&mut self, clipping_rectangle: PlotterRect);

    /// Ends the innermost clip (C# `PopClip`).
    fn pop_clip(&mut self);

    /// How many clips are in force (C# `ClipCount`).
    fn clip_count(&self) -> usize;

    /// Called once after a whole plot is drawn (C# `CleanUp`): a context can release what only
    /// that frame needed.
    fn clean_up(&mut self) {}

    /// The first error the context met since the last call, if any (no C# counterpart: see the
    /// trait's notes on errors).
    fn take_error(&mut self) -> Option<PlotterError> {
        None
    }
}
