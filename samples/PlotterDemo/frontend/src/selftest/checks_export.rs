//! Group "export": the plot of a shown layer exported as SVG (text and glyph outlines) - a well-formed, non-trivial
//! document - and read back by the Animation package's SVG reader (its report is printed); the layer's plot as a
//! PNG file of the requested pixel size; and the PNG route's pixels: a flat background colour, a flat plot-area colour
//! and a see-through one on a transparent picture, end to end through the GPU, the readback and the encoder.

use codebrix_plotter::axes::{AxisCommon, AxisPosition, LinearAxis};
use codebrix_plotter::browser::{export_png, export_svg};
use codebrix_plotter::rendering::{FontTextMeasurer, PngExporter, SvgExporter, SvgTextMode};
use codebrix_plotter::series::LineSeries;
use codebrix_plotter::{DataPoint, PlotModel, PlotterColor, PlotterColors, PlotterImage};
use codebrix_webgpu::{decode_png, GpuContext};
use codebrix_webgpu_animation::text::FontRegistry;

use super::{verdict, Report, Stage};
use crate::pages::export::{export_model, load_svg_fonts, read_back};

/// A small structural check of an SVG document: the declaration, one root `<svg>` closed at the end, every `<g` closed,
/// no unescaped `&` (each `&` starts an entity); the counts of a few elements.
fn structure(doc: &str) -> Result<String, String> {
    if !doc.starts_with("<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"no\"?>\n<svg ") || !doc.trim_end().ends_with("</svg>") {
        return Err("no declaration, or the document is not one <svg> element".to_string());
    }
    let opened = doc.matches("<g").count() - doc.matches("<g/>").count();
    let closed = doc.matches("</g>").count();
    if opened != closed {
        return Err(format!("{opened} groups opened, {closed} closed"));
    }
    let bad_amp = doc.match_indices('&').filter(|(i, _)| {
        let rest = &doc[*i..];
        !["&amp;", "&lt;", "&gt;", "&quot;", "&apos;", "&#"].iter().any(|e| rest.starts_with(e))
    });
    if let Some((i, _)) = bad_amp.into_iter().next() {
        return Err(format!("an unescaped & at byte {i}"));
    }
    let count = |tag: &str| doc.matches(tag).count();
    Ok(format!("{} bytes; {} <text>, {} <path>, {} <polyline>, {} <rect>, {} <clipPath>, groups balanced ({opened})", doc.len(), count("<text"), count("<path"), count("<polyline"), count("<rect"), count("<clipPath")))
}

/// The pixel at (x, y).
fn pixel(image: &PlotterImage, x: u32, y: u32) -> [u8; 4] {
    let i = ((y * image.width() + x) * 4) as usize;
    let p = image.pixels();
    [p[i], p[i + 1], p[i + 2], p[i + 3]]
}

fn near(a: [u8; 4], b: [u8; 4], tolerance: i32) -> bool {
    a.iter().zip(b).all(|(x, y)| (*x as i32 - y as i32).abs() <= tolerance)
}

/// A model whose plot area is one flat colour at its centre: no gridlines, one short line along the bottom.
fn flat_model(plot_area: PlotterColor) -> PlotModel {
    let mut m = PlotModel { background: PlotterColors::WHITE, plot_area_background: plot_area, default_font: "Roboto".into(), ..Default::default() };
    m.axes.push(LinearAxis::new(AxisPosition::Bottom));
    m.axes.push(LinearAxis { axis: AxisCommon { position: AxisPosition::Left, minimum: -1.0, maximum: 10.0, ..Default::default() }, ..Default::default() });
    m.series.push(LineSeries::from_points([DataPoint::new(0.0, 0.0), DataPoint::new(1.0, 0.0)]));
    m
}

/// Runs the group.
pub async fn run(report: &mut Report, mut stage: Stage, fonts: FontRegistry) {
    let measurer = FontTextMeasurer::new(fonts);
    let Some((layer, model)) = stage.show(export_model(), None).await else {
        report.check("export: the plot is shown", Err("no frame was drawn within 8 s".to_string()));
        return;
    };
    // SVG, text as <text>, then as outlines.
    let mut text_document = String::new();
    for mode in [SvgTextMode::Text, SvgTextMode::Outlines] {
        let exporter = SvgExporter { text_measurer: Some(measurer.clone()), text_mode: mode, ..SvgExporter::new(0.0, 0.0) };
        let name = format!("export: SVG ({mode:?}) is well-formed and non-trivial");
        match export_svg(&layer, &exporter) {
            Err(e) => report.check(&name, Err(e.to_string())),
            Ok(doc) => {
                let error = model.read(|m| m.get_last_plot_error().map(|e| e.to_string()));
                let shape = structure(&doc);
                let enough = match mode {
                    SvgTextMode::Text => doc.matches("<text").count() >= 10,
                    SvgTextMode::Outlines => doc.matches("<text").count() == 0 && doc.matches("<path").count() >= 10,
                };
                let ok = shape.is_ok() && enough && doc.len() > 5_000 && doc.matches("<polyline").count() >= 2 && error.is_none();
                report.check(&name, verdict(ok, format!("{}; plot error: {}", shape.unwrap_or_else(|e| e), error.as_deref().unwrap_or("none"))));
                if mode == SvgTextMode::Text {
                    text_document = doc;
                }
            }
        }
    }
    // The SVG reader's report of the text document.
    match load_svg_fonts().await {
        Err(e) => report.check("export: the SVG reader reads the export back", Err(e)),
        Ok(svg_fonts) => match read_back(&text_document, &svg_fonts) {
            Err(e) => report.check("export: the SVG reader reads the export back", Err(e)),
            Ok(read) => {
                report.line(format!("SVG reader report ({} lines): {:?}", read.report.len(), read.report));
                report.check("export: the SVG reader reads the export back", verdict(read.report.is_empty() && read.size.0 > 0.0, format!("a box of {} x {}; report: {:?}", read.size.0, read.size.1, read.report)));
            }
        },
    }
    // PNG of the layer (its own size, scale 2), through the page's way of getting a GPU context.
    let gpu = match GpuContext::request().await {
        Ok(gpu) => gpu,
        Err(e) => {
            report.check("export: a GPU context for the PNG export", Err(format!("{e}")));
            return;
        }
    };
    let area = layer.client_area();
    let want = ((area.width * 2.0).round() as u32, (area.height * 2.0).round() as u32);
    let exporter = PngExporter { scale: 2.0, ..PngExporter::new(0.0, 0.0) };
    match export_png(&layer, &gpu, &measurer, &exporter).await {
        Err(e) => report.check("export: PNG of the layer at its size, scale 2", Err(e.to_string())),
        Ok(bytes) => match decode_png(&bytes) {
            Err(e) => report.check("export: PNG of the layer at its size, scale 2", Err(format!("not a PNG file: {e}"))),
            Ok(d) => {
                let corner = [d.rgba[0], d.rgba[1], d.rgba[2], d.rgba[3]];
                report.check(
                    "export: PNG of the layer at its size, scale 2",
                    verdict((d.width, d.height) == want && bytes.starts_with(b"\x89PNG\r\n\x1a\n") && corner == [255, 255, 255, 255], format!("{} x {} (wanted {} x {}), {} bytes, top-left pixel {corner:?}", d.width, d.height, want.0, want.1, bytes.len())),
                );
            }
        },
    }
    // Known flat colours end to end.
    let blue = PlotterColor::from_rgb(30, 144, 255);
    let mut m = flat_model(blue);
    let exporter = PngExporter::new(400.0, 300.0);
    match exporter.export_to_image(&gpu, &mut m, &measurer).await {
        Err(e) => report.check("export: PNG pixels - background and plot area", Err(e.to_string())),
        Ok(image) => {
            let pa = m.plot_area();
            let (cx, cy) = ((pa.left + pa.width / 2.0) as u32, (pa.top + pa.height / 2.0) as u32);
            let (corner, centre) = (pixel(&image, 1, 1), pixel(&image, cx, cy));
            report.check(
                "export: PNG pixels - background and plot area",
                verdict((image.width(), image.height()) == (400, 300) && corner == [255, 255, 255, 255] && near(centre, [30, 144, 255, 255], 1), format!("400 x 300: {} x {}; corner {corner:?} (white); plot-area centre ({cx}, {cy}) {centre:?} (30, 144, 255)", image.width(), image.height())),
            );
        }
    }
    let half_red = PlotterColor::from_argb(128, 255, 0, 0);
    let mut m = flat_model(half_red);
    let exporter = PngExporter { background: Some(PlotterColors::UNDEFINED), ..PngExporter::new(400.0, 300.0) };
    match exporter.export_to_image(&gpu, &mut m, &measurer).await {
        Err(e) => report.check("export: PNG pixels - transparent background, see-through plot area", Err(e.to_string())),
        Ok(image) => {
            let pa = m.plot_area();
            let (cx, cy) = ((pa.left + pa.width / 2.0) as u32, (pa.top + pa.height / 2.0) as u32);
            let (corner, centre) = (pixel(&image, 1, 1), pixel(&image, cx, cy));
            report.check(
                "export: PNG pixels - transparent background, see-through plot area",
                verdict(corner == [0, 0, 0, 0] && near(centre, [255, 0, 0, 128], 2), format!("corner {corner:?} (0, 0, 0, 0); plot-area centre {centre:?} (255, 0, 0, 128) - un-premultiplied"), ),
            );
        }
    }
}
