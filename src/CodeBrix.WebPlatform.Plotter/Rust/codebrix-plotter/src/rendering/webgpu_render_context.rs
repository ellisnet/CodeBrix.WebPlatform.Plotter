//! `WebGpuRenderContext`: the [`RenderContext`] that records a plot into the Animation crate's
//! `VectorScene` - the context the plot canvas draws with. Building a scene needs no
//! GPU, so everything here runs (and is tested) on the host; a `VectorScene` is drawn by the
//! Animation crate's renderer (`OffscreenRenderer`, or the plot layer on a canvas).

use std::collections::HashSet;
use std::sync::Arc;

use codebrix_webgpu_animation::kurbo::{Affine, Ellipse, Rect, Shape};
use codebrix_webgpu_animation::peniko::{Blob, Brush, Color, Fill, ImageAlphaType, ImageBrush, ImageData, ImageFormat, ImageQuality, ImageSampler};
use codebrix_webgpu_animation::rendering::VectorScene;
use codebrix_webgpu_animation::text::{FontRegistry, TextRendering};

use super::clipping::{clip_margin, dash_period, ClipBuffers, ClipResult};
use super::webgpu_geometry::{bounded_dash_array, clamped_rect, is_axis_aligned, is_dashed, limited_rect, path_length, plot_stroke, polyline_path, polyline_path_in, segments_axis_aligned, segments_length, segments_path, wholly_outside, Placement, COORDINATE_LIMIT};
use super::webgpu_text::TextCache;
#[cfg(test)]
use super::webgpu_text_background::{DrawNotes, DrawnText};
use super::{FontTextMeasurer, RenderContext};
use crate::foundation::is_positive;
use crate::{EdgeRenderingMode, HorizontalAlignment, LineJoin, PlotterColor, PlotterError, PlotterImage, PlotterRect, PlotterSize, ScreenPoint, VerticalAlignment};

/// What a [`WebGpuRenderContext`] recorded since its scene was last emptied (no C# counterpart):
/// counts by kind, for a host that wants to know what a plot costs and for tests.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct WebGpuRenderStats {
    /// Filled shapes (rectangles, ellipses, polygons; pictures not included).
    pub fills: usize,
    /// Anti-aliased strokes (exact geometry, width scaling with the screen).
    pub strokes: usize,
    /// Sharp strokes: snapped to device pixels, whole device pixels wide (fixed-width strokes).
    pub sharp_strokes: usize,
    /// Texts drawn (one per `draw_text` call that drew glyphs), whichever way.
    pub texts: usize,
    /// Of those, the texts handed to the renderer as COVERAGE TEXT (one coverage-text run each;
    /// the renderer itself may still draw a run as outlines - a turn that is not a quarter turn,
    /// a glyph above its largest coverage size: its `RenderStats::coverage_fallbacks` counts
    /// those). The rest were filled as glyph outlines.
    pub coverage_texts: usize,
    /// Pictures drawn.
    pub images: usize,
    /// Clips pushed.
    pub clips: usize,
    /// Lines, polygons, ellipses and rectangles dropped because they lay wholly outside the current
    /// clip (or the visible area), and pieces cut away by the context's own clipping safety net.
    pub culled: usize,
    /// Dashed strokes drawn SOLID because their dashes would have exceeded the context's bound
    /// ([`MAX_DASHES_PER_STROKE`]).
    pub solid_for_too_many_dashes: usize,
    /// The points of the lines, segment lists and polygons recorded into the scene (after the
    /// context's culling and clipping; what a series handed over after its own culling and
    /// decimation): the number the renderer flattens and strokes, for a page that shows what a
    /// large plot costs (added for the live-data measurements).
    pub points: usize,
}

/// The most dashes one dashed stroke is expanded into (no C# counterpart): a dashed stroke that
/// would make more is drawn SOLID instead (counted in `WebGpuRenderStats::solid_for_too_many_dashes`),
/// so that no stroke, however long, costs unbounded work - the Animation renderer expands dashes on
/// the CPU.
pub const MAX_DASHES_PER_STROKE: f64 = 200_000.0;

/// The render context over a `VectorScene` (the WebGPU twin of the .NET library's Skia render
/// context): everything a plot draws becomes kurbo shapes filled and stroked with peniko brushes,
/// in the scene's DEVICE pixels, while the plot works in CSS pixels (top left origin, y down).
///
/// - LINES: the line style's dash array (in multiples of the thickness), the join, butt caps. A
///   point that is not finite breaks a line.
/// - EDGES (`EdgeRenderingMode`): `PreferSharpness` and `PreferSpeed` - and `Adaptive` for shapes
///   made only of horizontal and vertical edges - SNAP positions to device pixels and draw the
///   line a whole number of device pixels wide as a FIXED-WIDTH stroke, so that a 1-unit gridline
///   is one crisp pixel on any screen; `Automatic` and `PreferGeometricAccuracy` draw the exact
///   geometry, anti-aliased (a series line, a pie slice).
/// - TEXT: laid out by the Animation crate's text engine in fonts of the [`FontRegistry`] (bytes
///   the application registered: never a system font, no fallback font), MEASURED by the
///   context's [`FontTextMeasurer`] over the same registry (so what is measured is what is
///   drawn), placed by both alignments, then rotated about the anchor. DRAWN AS COVERAGE TEXT by
///   default ([`set_text_rendering`](WebGpuRenderContext::set_text_rendering): crisp glyph masks
///   on whole device pixels, their edges corrected for the colour behind the text - see that
///   method); `TextRendering::Outlines` fills the glyph outlines. The family and weight resolve to
///   a registered font as the measurer says (weight 600 and more: "<family> Bold" when
///   registered). With no font registered, or an unknown family, the text is NOT drawn and the
///   error is handed over in [`take_error`](RenderContext::take_error) (the model reports it as
///   its last plot error). Characters the font lacks are drawn as the font's missing-glyph box and
///   reported ONCE per font and character, the same way.
/// - PICTURES: [`PlotterImage`]s, uploaded once per picture (the pixel buffer is the key).
/// - CLIPS: clip layers, nested.
/// - A SAFETY NET for geometry far off the screen (no C# counterpart): the model already clips what
///   it draws (`rendering::clipping`), but anything drawn straight into this context - a custom
///   look, a series that skips the clipper, drawing outside every clip - is bounded here too: a
///   line, polygon, ellipse or rectangle wholly outside the current clip (or, with no clip, the
///   [`visible area`](WebGpuRenderContext::set_visible_area)) is dropped; lines and polygons are
///   clipped to the clip grown by `clipping::inflated_clip` (so no coordinate the renderer sees is
///   more than about three clips away, and in-view drawing is unchanged); with neither a clip nor a
///   visible area to ±1e7 CSS pixels; and a dashed stroke whose dashes would exceed
///   [`MAX_DASHES_PER_STROKE`] is drawn solid.
///
/// USE: `begin(pixel_ratio)` before a plot is drawn into it (it empties the scene and sets the
/// device pixels per CSS pixel - `frame.info.surface_ratio()` on a canvas), then
/// `model.render(&mut context, rect)`, then draw [`scene`](WebGpuRenderContext::scene). Keep one
/// context for a plot: it keeps its laid-out texts and uploaded pictures between scenes.
pub struct WebGpuRenderContext {
    scene: VectorScene,
    measurer: FontTextMeasurer,
    ratio: f64,
    clip_depth: usize,
    error: Option<PlotterError>,
    reported_missing: HashSet<(String, char)>,
    texts: TextCache,
    images: Vec<(PlotterImage, ImageData)>,
    stats: WebGpuRenderStats,
    /// The effective clips pushed (each inside the one before), CSS pixels.
    clips: Vec<PlotterRect>,
    visible_area: Option<PlotterRect>,
    clip_buffers: ClipBuffers,
    /// The path elements of the last stroked polyline, kept for the next one.
    path_storage: Vec<codebrix_webgpu_animation::kurbo::PathEl>,
    /// How text is drawn (coverage text by default).
    text_rendering: TextRendering,
    /// The draws since `begin` (tests: what `CoverageBackground::Auto` looks at).
    #[cfg(test)]
    draw_notes: DrawNotes,
    /// Each text drawn since `begin` and how it was handed to the scene (tests).
    #[cfg(test)]
    drawn_texts: Vec<DrawnText>,
}

impl std::fmt::Debug for WebGpuRenderContext {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("WebGpuRenderContext").field("measurer", &self.measurer).field("ratio", &self.ratio).field("clip_depth", &self.clip_depth).field("stats", &self.stats).field("text_rendering", &self.text_rendering).finish()
    }
}

/// How many pictures a context keeps uploaded before it starts again.
const IMAGE_CACHE_LIMIT: usize = 64;

impl WebGpuRenderContext {
    /// A context drawing text in the fonts of `fonts` (a shared handle: fonts registered later
    /// are found too), with the default font resolution (see [`FontTextMeasurer::new`]).
    pub fn new(fonts: FontRegistry) -> WebGpuRenderContext {
        WebGpuRenderContext::with_measurer(FontTextMeasurer::new(fonts))
    }

    /// A context with a measurer of the application's own (for example one with a font resolver,
    /// [`FontTextMeasurer::with_resolver`]): it draws with the measurer's registry and resolution.
    pub fn with_measurer(measurer: FontTextMeasurer) -> WebGpuRenderContext {
        WebGpuRenderContext {
            scene: VectorScene::new(),
            measurer,
            ratio: 1.0,
            clip_depth: 0,
            error: None,
            reported_missing: HashSet::new(),
            texts: TextCache::default(),
            images: Vec::new(),
            stats: WebGpuRenderStats::default(),
            clips: Vec::new(),
            visible_area: None,
            clip_buffers: ClipBuffers::new(),
            path_storage: Vec::new(),
            text_rendering: TextRendering::COVERAGE,
            #[cfg(test)]
            draw_notes: DrawNotes::default(),
            #[cfg(test)]
            drawn_texts: Vec::new(),
        }
    }

    /// How the context draws text (no C# counterpart). Kept across [`begin`](Self::begin).
    ///
    /// - `TextRendering::COVERAGE` (= `Coverage(CoverageBackground::Auto)`, THE DEFAULT): the
    ///   Animation crate's COVERAGE TEXT - each glyph rasterised once into a glyph atlas at its
    ///   size in device pixels and drawn as a mask on whole device pixels, its partly covered
    ///   pixels given the weight a browser's text has. `Auto` lets the renderer find what lies
    ///   behind each text itself: when the topmost earlier draw meeting the text is a solid
    ///   rectangle at least 90 % opaque that holds it (the model's background where the plot
    ///   layer fills it, an outline-free legend or annotation box, a bar), corrected for its
    ///   colour; otherwise by the renderer's backdrop (the page through a transparent canvas:
    ///   plain coverage; the colour of an opaque canvas clear or of a PNG export's background:
    ///   corrected for it). The context never passes a colour of its own. The renderer draws as
    ///   outlines by itself what coverage text cannot draw: a turn that is not a quarter turn (an
    ///   axis label at 45 degrees; -90, 90 and 180 stay coverage text) and glyphs above 64 device
    ///   pixels (`COVERAGE_TEXT_MAX_SIZE`).
    /// - `TextRendering::Coverage(CoverageBackground::Color(c))` / `Coverage(FromTint)`: coverage
    ///   text corrected for that background, the same for every text (the Animation crate's rules).
    /// - `TextRendering::Outlines`: the glyph outlines filled by the vector renderer (4x
    ///   multisampling, positions exactly as laid out), one fill per text - the library's text
    ///   before coverage text.
    ///
    /// Measuring, alignment, rotation, clipping and the errors are the same either way.
    pub fn set_text_rendering(&mut self, rendering: TextRendering) {
        self.text_rendering = rendering;
    }

    /// How the context draws text (see [`set_text_rendering`](Self::set_text_rendering)).
    pub fn text_rendering(&self) -> TextRendering {
        self.text_rendering
    }

    /// The draws since [`begin`](Self::begin) (tests).
    #[cfg(test)]
    pub(crate) fn draw_notes(&self) -> &DrawNotes {
        &self.draw_notes
    }

    /// Notes a draw's box (tests; kurbo's box in CSS pixels).
    #[cfg(test)]
    fn note_draw(&mut self, b: Rect) {
        self.draw_notes.note(PlotterRect::new(b.x0, b.y0, b.width(), b.height()));
    }

    /// Each text drawn since [`begin`](Self::begin), in order (tests).
    #[cfg(test)]
    pub(crate) fn drawn_texts(&self) -> &[DrawnText] {
        &self.drawn_texts
    }

    /// The area that can be seen when no clip is pushed (CSS pixels; `None`, the default: ±1e7
    /// CSS pixels): geometry wholly outside it is dropped and lines and polygons are clipped to a
    /// margin around it (the plot layer sets its rectangle). Kept across [`begin`](Self::begin).
    pub fn set_visible_area(&mut self, area: Option<PlotterRect>) {
        self.visible_area = area.and_then(limited_rect);
    }

    /// The area geometry is bounded by now: the innermost clip, else the visible area, else the
    /// ±1e7 square.
    fn bound(&self) -> PlotterRect {
        self.clips
            .last()
            .copied()
            .or(self.visible_area)
            .unwrap_or(PlotterRect::new(-COORDINATE_LIMIT, -COORDINATE_LIMIT, 2.0 * COORDINATE_LIMIT, 2.0 * COORDINATE_LIMIT))
    }

    /// The rectangle lines and polygons are clipped to: the bound grown on every side by twice the
    /// larger side of the plot's frame (the visible area, else the outermost clip - the model's
    /// whole rectangle) plus the stroke's `clipping::clip_margin` - the same rule as the model's
    /// own clipping, so what the model already clipped passes unchanged; the ±1e7 square itself
    /// when nothing smaller is known.
    fn clip_region(&self, thickness: f64) -> PlotterRect {
        let Some(frame) = self.visible_area.or(self.clips.first().copied()) else { return self.bound() };
        let m = 2.0 * frame.width.max(frame.height) + clip_margin(thickness);
        self.bound().inflate(m, m)
    }

    /// True (and counted) when points stroked `thickness` wide cannot reach the bound.
    fn cull(&mut self, points: &[ScreenPoint], thickness: f64) -> bool {
        let reach = clip_margin(thickness);
        if wholly_outside(points, self.bound(), reach) {
            self.stats.culled += 1;
            return true;
        }
        false
    }

    /// The dash array to stroke a path of `length` CSS pixels with: the given one, or `None`
    /// (solid, counted) when its dashes would exceed [`MAX_DASHES_PER_STROKE`]. A solid line's
    /// length is never read (callers pass 0 rather than measure a long series line every frame).
    fn dashes_for<'a>(&mut self, dash_array: Option<&'a [f64]>, thickness: f64, length: f64) -> Option<&'a [f64]> {
        let bounded = bounded_dash_array(dash_array, thickness, length, MAX_DASHES_PER_STROKE);
        if bounded.is_none() && is_dashed(dash_array) {
            self.stats.solid_for_too_many_dashes += 1;
        }
        bounded
    }

    /// Strokes one polyline that is already clipped.
    fn stroke_polyline(&mut self, points: &[ScreenPoint], stroke: PlotterColor, thickness: f64, edge_rendering_mode: EdgeRenderingMode, dash_array: Option<&[f64]>, line_join: LineJoin) {
        let placement = Placement::resolve(edge_rendering_mode, self.ratio, is_axis_aligned(points));
        let w = placement.device_width(thickness);
        let storage = std::mem::take(&mut self.path_storage);
        let Some(path) = polyline_path_in(storage, points, false, |p| placement.stroke_point(p, w)) else { return };
        self.stats.points += points.len();
        let dashes = self.dashes_for(dash_array, thickness, if is_dashed(dash_array) { path_length(points, false) } else { 0.0 });
        self.stroke_path(&path, stroke, thickness, placement, dashes, line_join);
        // The elements' storage is kept for the next line (no allocation per frame for a long series).
        self.path_storage = path.into_elements();
    }

    /// Fills and strokes one polygon that is already clipped.
    #[allow(clippy::too_many_arguments)]
    fn draw_clipped_polygon(&mut self, points: &[ScreenPoint], fill: PlotterColor, stroke: PlotterColor, thickness: f64, edge_rendering_mode: EdgeRenderingMode, dash_array: Option<&[f64]>, line_join: LineJoin) {
        let placement = Placement::resolve(edge_rendering_mode, self.ratio, is_axis_aligned(points));
        let stroked = stroke.is_visible() && thickness > 0.0;
        let w = placement.device_width(thickness);
        let path = if stroked {
            polyline_path(points, true, |p| placement.stroke_point(p, w))
        } else {
            polyline_path(points, true, |p| (placement.fill_coordinate(p.x), placement.fill_coordinate(p.y)))
        };
        let Some(path) = path else { return };
        self.stats.points += points.len();
        self.fill_shape(&path, fill);
        if stroked {
            let dashes = self.dashes_for(dash_array, thickness, if is_dashed(dash_array) { path_length(points, true) } else { 0.0 });
            self.stroke_path(&path, stroke, thickness, placement, dashes, line_join);
        }
    }

    /// Starts a new scene: empties the scene (keeping its storage), the open clips and the
    /// counts, and sets the device pixels per CSS pixel (a value that is not a positive number
    /// counts as 1).
    pub fn begin(&mut self, pixel_ratio: f64) {
        self.scene.reset();
        self.clip_depth = 0;
        self.clips.clear();
        #[cfg(test)]
        self.draw_notes.clear();
        #[cfg(test)]
        self.drawn_texts.clear();
        self.stats = WebGpuRenderStats::default();
        self.ratio = if pixel_ratio.is_finite() && pixel_ratio > 0.0 { pixel_ratio } else { 1.0 };
    }

    /// The scene recorded since [`begin`](Self::begin), in device pixels.
    pub fn scene(&self) -> &VectorScene {
        &self.scene
    }

    /// The scene, to add drawing of the application's own over the plot (device pixels).
    pub fn scene_mut(&mut self) -> &mut VectorScene {
        &mut self.scene
    }

    /// The device pixels per CSS pixel of the current scene.
    pub fn pixel_ratio(&self) -> f64 {
        self.ratio
    }

    /// The measurer (and through it the font registry) the context measures and draws with.
    pub fn measurer(&self) -> &FontTextMeasurer {
        &self.measurer
    }

    /// What was recorded since [`begin`](Self::begin).
    pub fn stats(&self) -> WebGpuRenderStats {
        self.stats
    }

    /// How many laid-out texts the context keeps (shaped once, drawn again from the cache).
    pub fn cached_text_count(&self) -> usize {
        self.texts.len()
    }

    /// The transform from CSS pixels to the scene's device pixels.
    fn device(&self) -> Affine {
        Affine::scale(self.ratio)
    }

    fn fail(&mut self, error: PlotterError) {
        if self.error.is_none() {
            self.error = Some(error);
        }
    }

    fn solid(color: PlotterColor) -> Brush {
        Brush::Solid(Color::from_rgba8(color.r, color.g, color.b, color.a))
    }

    /// Fills a shape given in CSS pixels.
    fn fill_shape(&mut self, shape: &impl Shape, fill: PlotterColor) {
        if fill.is_invisible() {
            return;
        }
        let device = self.device();
        self.scene.fill(Fill::NonZero, device, &Self::solid(fill), None, shape);
        self.stats.fills += 1;
        #[cfg(test)]
        self.note_draw(shape.bounding_box());
    }

    /// Strokes a path given in CSS pixels (already snapped for a sharp placement).
    fn stroke_path(&mut self, path: &impl Shape, stroke: PlotterColor, thickness: f64, placement: Placement, dash_array: Option<&[f64]>, join: LineJoin) {
        if stroke.is_invisible() || !is_positive(thickness) || !thickness.is_finite() {
            return;
        }
        let brush = Self::solid(stroke);
        let device = self.device();
        if placement.sharp {
            // Fixed width in DEVICE pixels (the reference space), whatever the CSS-to-device scale.
            let width = placement.device_width(thickness);
            let style = plot_stroke(width, join, dash_array, width);
            self.scene.stroke_fixed_width(&style, device, Affine::IDENTITY, &brush, None, path);
            self.stats.sharp_strokes += 1;
        } else {
            let style = plot_stroke(thickness, join, dash_array, thickness);
            self.scene.stroke(&style, device, &brush, None, path);
            self.stats.strokes += 1;
        }
        #[cfg(test)]
        self.note_draw(path.bounding_box().inflate(thickness / 2.0, thickness / 2.0));
    }

    /// The rectangle's edges as a sharp or exact placement asks, for its fill and its stroke.
    fn placed_rect(&self, r: PlotterRect, placement: Placement, thickness: f64, stroked: bool) -> Option<(Rect, Rect)> {
        let rect = clamped_rect(r)?;
        if !placement.sharp {
            return Some((rect, rect));
        }
        if stroked {
            let w = placement.device_width(thickness);
            let s = Rect::new(placement.stroke_coordinate(rect.x0, w), placement.stroke_coordinate(rect.y0, w), placement.stroke_coordinate(rect.x1, w), placement.stroke_coordinate(rect.y1, w));
            Some((s, s))
        } else {
            // Snapped to device-pixel edges, but never to nothing: a rectangle with a size keeps at least one device
            // pixel each way (thin bars of a dense bar chart stay visible).
            let (x0, x1) = placement.fill_span(rect.x0, rect.x1);
            let (y0, y1) = placement.fill_span(rect.y0, rect.y1);
            let f = Rect::new(x0, y0, x1, y1);
            Some((f, f))
        }
    }

    /// The uploaded form of a picture (made once per pixel buffer).
    fn image_data(&mut self, image: &PlotterImage) -> ImageData {
        if let Some((_, data)) = self.images.iter().find(|(known, _)| known.shares_pixels_with(image)) {
            return data.clone();
        }
        let data = ImageData {
            data: Blob::new(Arc::new(image.pixels().to_vec())),
            format: ImageFormat::Rgba8,
            alpha_type: ImageAlphaType::Alpha,
            width: image.width(),
            height: image.height(),
        };
        if self.images.len() >= IMAGE_CACHE_LIMIT {
            self.images.clear();
        }
        self.images.push((image.clone(), data.clone()));
        data
    }
}

impl RenderContext for WebGpuRenderContext {
    fn draw_ellipse(&mut self, extents: PlotterRect, fill: PlotterColor, stroke: PlotterColor, thickness: f64, edge_rendering_mode: EdgeRenderingMode) {
        // An ellipse has no straight edge: only an explicit sharp mode snaps its box.
        let placement = Placement::resolve(edge_rendering_mode, self.ratio, false);
        let stroked = stroke.is_visible() && thickness > 0.0;
        if self.cull(&[ScreenPoint::new(extents.left, extents.top), ScreenPoint::new(extents.right(), extents.bottom())], thickness) {
            return;
        }
        let Some((fill_box, stroke_box)) = self.placed_rect(extents, placement, thickness, stroked) else { return };
        self.fill_shape(&Ellipse::from_rect(fill_box), fill);
        if stroked {
            self.stroke_path(&Ellipse::from_rect(stroke_box), stroke, thickness, placement, None, LineJoin::Miter);
        }
    }

    fn draw_line(&mut self, points: &[ScreenPoint], stroke: PlotterColor, thickness: f64, edge_rendering_mode: EdgeRenderingMode, dash_array: Option<&[f64]>, line_join: LineJoin) {
        if stroke.is_invisible() || points.len() < 2 || self.cull(points, thickness) {
            return;
        }
        let region = self.clip_region(thickness);
        let mut buffers = std::mem::take(&mut self.clip_buffers);
        // A clipped run keeps the whole line's dash phase (rendering::clipping).
        match buffers.clip_polyline_dashed(points, region, dash_period(dash_array, thickness)) {
            ClipResult::Inside => self.stroke_polyline(points, stroke, thickness, edge_rendering_mode, dash_array, line_join),
            ClipResult::Clipped => {
                self.stats.culled += 1;
                for run in buffers.runs() {
                    self.stroke_polyline(run, stroke, thickness, edge_rendering_mode, dash_array, line_join);
                }
            }
        }
        self.clip_buffers = buffers;
    }

    fn draw_line_segments(&mut self, points: &[ScreenPoint], stroke: PlotterColor, thickness: f64, edge_rendering_mode: EdgeRenderingMode, dash_array: Option<&[f64]>, line_join: LineJoin) {
        if stroke.is_invisible() || points.len() < 2 || self.cull(points, thickness) {
            return;
        }
        let region = self.clip_region(thickness);
        let mut buffers = std::mem::take(&mut self.clip_buffers);
        let points = match buffers.clip_segments(points, region) {
            ClipResult::Inside => points,
            ClipResult::Clipped => {
                self.stats.culled += 1;
                buffers.segments()
            }
        };
        if points.len() >= 2 {
            let placement = Placement::resolve(edge_rendering_mode, self.ratio, segments_axis_aligned(points));
            let w = placement.device_width(thickness);
            if let Some(path) = segments_path(points, |p| placement.stroke_point(p, w)) {
                self.stats.points += points.len();
                let dashes = self.dashes_for(dash_array, thickness, if is_dashed(dash_array) { segments_length(points) } else { 0.0 });
                self.stroke_path(&path, stroke, thickness, placement, dashes, line_join);
            }
        }
        self.clip_buffers = buffers;
    }

    fn draw_polygon(&mut self, points: &[ScreenPoint], fill: PlotterColor, stroke: PlotterColor, thickness: f64, edge_rendering_mode: EdgeRenderingMode, dash_array: Option<&[f64]>, line_join: LineJoin) {
        if points.len() < 2 || (fill.is_invisible() && stroke.is_invisible()) || self.cull(points, thickness) {
            return;
        }
        let region = self.clip_region(thickness);
        let mut buffers = std::mem::take(&mut self.clip_buffers);
        match buffers.clip_polygon(points, region) {
            ClipResult::Inside => self.draw_clipped_polygon(points, fill, stroke, thickness, edge_rendering_mode, dash_array, line_join),
            ClipResult::Clipped => {
                self.stats.culled += 1;
                if buffers.polygon().len() >= 3 {
                    self.draw_clipped_polygon(buffers.polygon(), fill, stroke, thickness, edge_rendering_mode, dash_array, line_join);
                }
            }
        }
        self.clip_buffers = buffers;
    }

    fn draw_rectangle(&mut self, rectangle: PlotterRect, fill: PlotterColor, stroke: PlotterColor, thickness: f64, edge_rendering_mode: EdgeRenderingMode) {
        if fill.is_invisible() && stroke.is_invisible() {
            return;
        }
        if self.cull(&[ScreenPoint::new(rectangle.left, rectangle.top), ScreenPoint::new(rectangle.right(), rectangle.bottom())], thickness) {
            return;
        }
        let placement = Placement::resolve(edge_rendering_mode, self.ratio, true);
        let stroked = stroke.is_visible() && thickness > 0.0;
        let Some((fill_box, stroke_box)) = self.placed_rect(rectangle, placement, thickness, stroked) else { return };
        if fill_box.width() > 0.0 && fill_box.height() > 0.0 {
            #[cfg(test)]
            if let Some(r) = limited_rect(rectangle) {
                let shown = self.clips.last().map_or(r, |clip| clip.intersect(r));
                self.draw_notes.rectangle_next(shown, fill);
            }
            self.fill_shape(&fill_box, fill);
        }
        if stroked {
            self.stroke_path(&stroke_box, stroke, thickness, placement, None, LineJoin::Miter);
        }
    }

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
    ) {
        if text.is_empty() || fill.is_invisible() || !is_positive(font_size) || !font_size.is_finite() || !p.x.is_finite() || !p.y.is_finite() {
            return;
        }
        let laid_out = match self.texts.get(&self.measurer, text, font_family, font_size, font_weight, horizontal_alignment) {
            Ok(t) => t,
            Err(e) => {
                self.fail(e);
                return;
            }
        };
        let new_missing: Vec<char> = laid_out.missing.iter().copied().filter(|c| self.reported_missing.insert((laid_out.family.clone(), *c))).collect();
        if !new_missing.is_empty() {
            let list: String = new_missing.iter().map(|c| format!("'{c}' (U+{:04X})", *c as u32)).collect::<Vec<_>>().join(", ");
            self.fail(PlotterError::new(format!(
                "the font \"{}\" has no glyph for {list} in \"{text}\": drawn as the font's missing-glyph box; register a font that has them (reported once per font and character)",
                laid_out.family
            )));
        }
        if laid_out.outline.elements().is_empty() {
            return;
        }
        // Alignment before rotation, about the anchor (C#'s rule), with the MEASURED size.
        let size = laid_out.size;
        let dx = -size.width * (horizontal_alignment as i32 as f64 + 1.0) / 2.0;
        let dy = -size.height * (vertical_alignment as i32 as f64 + 1.0) / 2.0;
        let rotation = if rotation.is_finite() { rotation } else { 0.0 };
        let place = self.device() * Affine::translate((p.x, p.y)) * Affine::rotate(rotation.to_radians()) * Affine::translate((dx, dy));
        // Never an absurd or non-finite size (the title's f64::MAX height): render_helpers::text_clip_box.
        let clip = super::render_helpers::text_clip_box(size, max_size);
        if let Some((x0, y0, x1, y1)) = clip {
            let area = Rect::new(x0, y0, x1, y1);
            self.scene.push_clip_layer(place, &area);
            self.stats.clips += 1;
        }
        let rendering = self.text_rendering;
        if rendering.is_coverage() {
            let color = Color::from_rgba8(fill.r, fill.g, fill.b, fill.a);
            self.scene.draw_text_layout(&laid_out.layout, place, color, rendering);
            self.stats.coverage_texts += 1;
        } else {
            self.scene.fill(Fill::NonZero, place, &Self::solid(fill), None, &laid_out.outline);
        }
        #[cfg(test)]
        {
            // The text's measured box (cut by its clip), turned, in CSS pixels: what the mirror of Auto looks under.
            let whole = Rect::new(0.0, 0.0, size.width, size.height);
            let local = clip.map_or(whole, |(x0, y0, x1, y1)| whole.intersect(Rect::new(x0, y0, x1, y1)));
            let b = (Affine::translate((p.x, p.y)) * Affine::rotate(rotation.to_radians()) * Affine::translate((dx, dy))).transform_rect_bbox(local);
            let on = self.draw_notes.under(PlotterRect::new(b.x0, b.y0, b.width(), b.height()));
            // The exact device position of its first inked glyph's pen (where the renderer rounds from).
            let pen = laid_out.layout.clusters().iter().find(|c| c.has_ink()).map(|c| {
                let o = place * codebrix_webgpu_animation::kurbo::Point::new(c.origin().x as f64, c.origin().y as f64);
                (o.x, o.y)
            });
            self.drawn_texts.push(DrawnText { text: text.to_string(), rendering, on, pen });
            self.note_draw(b);
        }
        self.stats.texts += 1;
        if clip.is_some() {
            self.scene.pop_layer();
        }
    }

    fn measure_text(&mut self, text: &str, font_family: Option<&str>, font_size: f64, font_weight: f64) -> PlotterSize {
        match self.measurer.measure_text(text, font_family, font_size, font_weight) {
            Ok(size) => size,
            Err(e) => {
                self.fail(e);
                PlotterSize::EMPTY
            }
        }
    }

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
    ) {
        let values = [src_x, src_y, src_width, src_height, dest_x, dest_y, dest_width, dest_height];
        if values.iter().any(|v| !v.is_finite()) || ![src_width, src_height, dest_width, dest_height, opacity].into_iter().all(is_positive) {
            return;
        }
        let data = self.image_data(source);
        let sampler = ImageSampler { quality: if interpolate { ImageQuality::Medium } else { ImageQuality::Low }, alpha: opacity.min(1.0) as f32, ..ImageSampler::default() };
        let brush = Brush::Image(ImageBrush { image: data, sampler });
        // Picture pixels -> the destination rectangle (CSS pixels): the source rectangle fills it.
        let place = Affine::translate((dest_x, dest_y)) * Affine::scale_non_uniform(dest_width / src_width, dest_height / src_height) * Affine::translate((-src_x, -src_y));
        let area = Rect::new(dest_x, dest_y, dest_x + dest_width, dest_y + dest_height);
        let device = self.device();
        self.scene.fill(Fill::NonZero, device, &brush, Some(place), &area);
        self.stats.images += 1;
        #[cfg(test)]
        self.note_draw(area);
    }

    fn push_clip(&mut self, clipping_rectangle: PlotterRect) {
        // Clips sit on device-pixel edges, so that the plot area's border is not cut in half.
        let placement = Placement { sharp: true, ratio: self.ratio };
        let rect = clamped_rect(clipping_rectangle).map(|r| Rect::new(placement.fill_coordinate(r.x0), placement.fill_coordinate(r.y0), placement.fill_coordinate(r.x1), placement.fill_coordinate(r.y1))).unwrap_or(Rect::ZERO);
        let device = self.device();
        self.scene.push_clip_layer(device, &rect);
        self.clip_depth += 1;
        self.stats.clips += 1;
        // The effective clip (inside the one before) bounds the geometry drawn until it is popped.
        let limited = limited_rect(clipping_rectangle).unwrap_or_default();
        let effective = match self.clips.last() {
            Some(outer) => outer.intersect(limited),
            None => limited,
        };
        self.clips.push(effective);
    }

    fn pop_clip(&mut self) {
        if self.clip_depth > 0 {
            self.scene.pop_layer();
            self.clip_depth -= 1;
            self.clips.pop();
        }
    }

    fn clip_count(&self) -> usize {
        self.clip_depth
    }

    fn clean_up(&mut self) {
        // A plot that left a clip open would leave the scene unbalanced: close it here.
        while self.clip_depth > 0 {
            self.pop_clip();
        }
    }

    fn take_error(&mut self) -> Option<PlotterError> {
        self.error.take()
    }
}
