//! Exporting the plot a [`PlotLayer`] shows: the layer's shared model drawn by the
//! [`SvgExporter`] or the [`PngExporter`] at the layer's size (or the exporter's), the layer then
//! rebuilt at its own size. Additive functions over the layer's public API; they build on the host
//! too (the SVG one is tested there).

use codebrix_webgpu::GpuContext;

use super::PlotLayer;
use crate::rendering::{FontTextMeasurer, PngExporter, SvgExporter, WebGpuRenderContext};
use crate::PlotterError;

/// The exporter's size, or the layer's rectangle where the exporter has none (a width or height
/// that is not a positive number).
fn size_for(layer: &PlotLayer, width: f64, height: f64) -> (f64, f64) {
    let area = layer.client_area();
    let pick = |own: f64, layer: f64| if own.is_finite() && own > 0.0 { own } else { layer };
    (pick(width, area.width), pick(height, area.height))
}

/// The plot of `layer` as an SVG document (see [`SvgExporter`]): at the exporter's size, or at the
/// layer's rectangle when the exporter's width or height is 0. Give the exporter the layer's
/// measurer (`text_measurer`) so that the document's text is measured as the plot's is. The
/// layer's model is borrowed while the document is written (`Err` when it is borrowed elsewhere
/// just now) and invalidated afterwards, so that the layer lays it out at its own size again.
pub fn export_svg(layer: &PlotLayer, exporter: &SvgExporter) -> Result<String, PlotterError> {
    let (width, height) = size_for(layer, exporter.width, exporter.height);
    let exporter = SvgExporter { width, height, ..exporter.clone() };
    let model = layer.model();
    let document = {
        let mut m = model.try_borrow_mut()?;
        exporter.export_to_string(&mut m)
    };
    model.invalidate_plot(false);
    Ok(document)
}

/// The plot of `layer` as the bytes of a PNG file (see [`PngExporter`]): at the exporter's size
/// (or the layer's rectangle when its width or height is 0) and scale, with the text measured and
/// drawn by `text_measurer` (the layer's fonts). ASYNCHRONOUS: the model is borrowed only while
/// its scene is recorded (`Err` when it is borrowed elsewhere just then), then the scene is drawn
/// on `gpu` (the page's context: `use_gpu()` inside a `WebGpuBoundary`) and read back; the model
/// is invalidated so that the layer lays it out at its own size again.
pub async fn export_png(layer: &PlotLayer, gpu: &GpuContext, text_measurer: &FontTextMeasurer, exporter: &PngExporter) -> Result<Vec<u8>, PlotterError> {
    let (width, height) = size_for(layer, exporter.width, exporter.height);
    let exporter = PngExporter { width, height, ..*exporter };
    exporter.pixel_size()?;
    let model = layer.model();
    let mut context = WebGpuRenderContext::with_measurer(text_measurer.clone());
    let background = {
        let mut m = model.try_borrow_mut()?;
        exporter.record(&mut m, &mut context);
        exporter.background_for(&m)
    };
    model.invalidate_plot(false);
    let image = exporter.render_scene(gpu, context.scene(), background).await?;
    exporter.encode(&image)
}
