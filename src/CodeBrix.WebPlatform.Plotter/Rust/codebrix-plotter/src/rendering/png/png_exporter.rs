//! `PngExporter`: a whole plot as a PNG file, drawn through WebGPU (C# `PngExporter` of the
//! Skia namespace).

use codebrix_webgpu::GpuContext;
use codebrix_webgpu_animation::rendering::{OffscreenRenderer, TextBackdrop, VectorScene};
use codebrix_webgpu_animation::text::TextRendering;

use super::pixels::encode_png;
use super::readback::{render_and_read, EXPORT_FORMAT};
use crate::rendering::{FontTextMeasurer, WebGpuRenderContext};
use crate::{PlotModel, PlotterColor, PlotterError, PlotterImage, PlotterRect};

/// Writes a plot model as a PNG file (C# `PngExporter`): it updates the model with its data
/// (`update(true)`, as every C# exporter does), draws it with the [`WebGpuRenderContext`] - the
/// live plot's context, so the picture is what the canvas shows - into a texture of
/// `width x scale` by `height x scale` pixels with the Animation crate's `OffscreenRenderer`,
/// reads the texture back, and encodes it with the WebGpu package's `png` crate.
///
/// ASYNCHRONOUS, as every readback in a browser is: `exporter.export(&gpu, &mut model,
/// &measurer).await`. It needs the page's GPU context - `use_gpu()` inside a `WebGpuBoundary`
/// (the plot canvas is inside one), or the one the application asked for. A model held in a
/// `SharedPlotModel` is drawn with [`record`](Self::record) while it is borrowed and read back
/// with [`render_scene`](Self::render_scene) after the borrow is let go (the plot layer's
/// [`export_png`](crate::browser::export_png) does that).
///
/// THE PIXELS are straight-alpha sRGB (PNG's form): the texture is an sRGB target cleared to the
/// background, the renderer blends in linear light (the canvas host's convention - see-through
/// colours over a background look as they do on the canvas), and see-through pixels of a
/// transparent background are un-premultiplied. The file carries an sRGB chunk and, for the
/// scale, a resolution chunk (96 dots per inch times the scale).
///
/// TEXT is drawn as the live plot draws it: COVERAGE TEXT by default
/// ([`text_rendering`](Self::text_rendering)), rasterised at the export's scale (a scale of 2 makes
/// glyphs of twice the size in pixels, never scaled pictures), with the automatic background
/// (`CoverageBackground::Auto`): over a box the plot filled, corrected for that box; elsewhere over
/// the export's background, which the renderer is told (its texture is cleared to it outside the
/// renderer): an OPAQUE background as `TextBackdrop::Color`, so the edges are corrected for it; a
/// see-through one as `TextBackdrop::Page` - plain coverage, which an image viewer or a page that
/// composites the PNG's straight-alpha sRGB pixels in encoded values (as browsers do) turns into
/// exactly a browser's blend over whatever lies under the picture. `TextRendering::Outlines` fills
/// the glyph outlines.
///
/// PLOT ANIMATIONS (`crate::animation`): the picture shows every FINAL state, as an SVG export
/// does, and a live view's running animation goes on undisturbed.
///
/// ERRORS: a size the device cannot make (0, or a side above its largest texture), the GPU
/// refusing the work, the readback failing - `Err` with what to do. What the model could not draw
/// (no font registered, for example) is left out and reported by `model.get_last_plot_error()`,
/// as in C#. AFTERWARDS the model is laid out for the export's size (see
/// [`SvgExporter`](crate::rendering::SvgExporter)).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PngExporter {
    /// The plot's width in CSS pixels (C# `Width`, default 600).
    pub width: f64,
    /// The plot's height in CSS pixels (C# `Height`, default 400).
    pub height: f64,
    /// Pixels per CSS pixel (C# `Dpi` / 96; default 1): 2 makes a picture twice as wide and high
    /// with the same layout, as a screen of pixel ratio 2 shows it.
    pub scale: f64,
    /// The background (no C# counterpart: C# paints the model's). `None` (the default): the
    /// model's `background`; an invisible colour: a see-through picture.
    pub background: Option<PlotterColor>,
    /// How the text is drawn (no C# counterpart): `TextRendering::COVERAGE` (the default, as the
    /// live plot) or `TextRendering::Outlines` - see
    /// [`WebGpuRenderContext::set_text_rendering`].
    pub text_rendering: TextRendering,
}

impl Default for PngExporter {
    fn default() -> PngExporter {
        PngExporter::new(600.0, 400.0)
    }
}

impl PngExporter {
    /// An exporter for a plot of `width` x `height` CSS pixels at scale 1 with the model's
    /// background.
    pub fn new(width: f64, height: f64) -> PngExporter {
        PngExporter { width, height, scale: 1.0, background: None, text_rendering: TextRendering::COVERAGE }
    }

    /// The scale used: the given one, or 1 when it is not a positive number.
    pub fn actual_scale(&self) -> f64 {
        if self.scale.is_finite() && self.scale > 0.0 {
            self.scale
        } else {
            1.0
        }
    }

    /// The picture's size in pixels: the size times the scale, rounded (`Err` when a side would
    /// be less than one pixel or is not a number).
    pub fn pixel_size(&self) -> Result<(u32, u32), PlotterError> {
        let s = self.actual_scale();
        let (w, h) = ((self.width * s).round(), (self.height * s).round());
        if !(w >= 1.0 && h >= 1.0) || w > u32::MAX as f64 || h > u32::MAX as f64 {
            return Err(PlotterError::new(format!("cannot export a plot of {} x {} CSS pixels at scale {s}: give it a width and a height of at least one pixel", self.width, self.height)));
        }
        Ok((w as u32, h as u32))
    }

    /// The background a model is exported on: [`background`](Self::background), else the
    /// model's.
    pub fn background_for(&self, model: &PlotModel) -> PlotterColor {
        self.background.unwrap_or(model.background)
    }

    /// Draws the model (after `update(true)`) into `context`'s scene, in device pixels of the
    /// export's scale - the synchronous half of an export. `context` is begun anew, with this
    /// exporter's [`text_rendering`](Self::text_rendering). Keep one context for several exports
    /// (it keeps its laid-out texts and pictures).
    pub fn record(&self, model: &mut PlotModel, context: &mut WebGpuRenderContext) {
        context.set_text_rendering(self.text_rendering);
        context.begin(self.actual_scale());
        let area = PlotterRect::new(0.0, 0.0, self.width.max(0.0), self.height.max(0.0));
        context.set_visible_area(Some(area));
        // The final state of every plot animation; a live view's running animation is left as it is.
        model.without_animations(|model| {
            model.update(true);
            model.render(context, area);
        });
    }

    /// Draws a recorded scene (device pixels, at this exporter's scale) over the background and
    /// reads it back: the picture's pixels (the asynchronous half of an export).
    pub async fn render_scene(&self, gpu: &GpuContext, scene: &VectorScene, background: PlotterColor) -> Result<PlotterImage, PlotterError> {
        let (w, h) = self.pixel_size()?;
        let mut renderer = OffscreenRenderer::new(gpu, EXPORT_FORMAT);
        renderer.set_text_backdrop(Self::text_backdrop_for(background));
        let pixels = render_and_read(gpu, &mut renderer, scene, w, h, background).await?;
        PlotterImage::from_rgba(w, h, pixels)
    }

    /// What coverage text lies over where the plot leaves the picture's background (see the type's
    /// TEXT): an opaque background, that colour; a see-through one, plain coverage (`Page`).
    pub fn text_backdrop_for(background: PlotterColor) -> TextBackdrop {
        if background.a == 255 {
            TextBackdrop::Color(codebrix_webgpu_animation::Color::from_rgb(background.r, background.g, background.b))
        } else {
            TextBackdrop::Page
        }
    }

    /// The model as a picture (decoded pixels, straight-alpha sRGB).
    pub async fn export_to_image(&self, gpu: &GpuContext, model: &mut PlotModel, text_measurer: &FontTextMeasurer) -> Result<PlotterImage, PlotterError> {
        self.pixel_size()?;
        let mut context = WebGpuRenderContext::with_measurer(text_measurer.clone());
        self.record(model, &mut context);
        let background = self.background_for(model);
        self.render_scene(gpu, context.scene(), background).await
    }

    /// The model as the bytes of a PNG file (C# `Export(model, stream)`).
    pub async fn export(&self, gpu: &GpuContext, model: &mut PlotModel, text_measurer: &FontTextMeasurer) -> Result<Vec<u8>, PlotterError> {
        let image = self.export_to_image(gpu, model, text_measurer).await?;
        self.encode(&image)
    }

    /// A picture as the bytes of a PNG file with this exporter's resolution chunk.
    pub fn encode(&self, image: &PlotterImage) -> Result<Vec<u8>, PlotterError> {
        let pixels_per_meter = (96.0 * self.actual_scale() / 0.0254).round();
        let ppm = (pixels_per_meter >= 1.0 && pixels_per_meter < u32::MAX as f64).then_some(pixels_per_meter as u32);
        encode_png(image.width(), image.height(), image.pixels(), ppm)
    }
}
