//! The export page: one plot, "Download PNG" and "Download SVG" (the package's `export_png` / `export_svg` over the
//! plot's layer, offered with `offer_download`), and the exported SVG document shown back BESIDE the live plot -
//! read by the Animation package's SVG reader (`DrawingSvg`) and drawn by its renderer on a canvas of its own, with
//! the reader's report of what it could not draw below it. The SVG text can be written as `<text>` (the default) or
//! as glyph outlines.

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;

use codebrix_plotter::annotations::{LineAnnotation, LineAnnotationType, TextAnnotation};
use codebrix_plotter::axes::{AxisCommon, AxisPosition, LinearAxis};
use codebrix_plotter::browser::{export_png, export_svg, offer_download, offer_text_download, PlotCanvas, PlotLayer};
use codebrix_plotter::legends::{Legend, LegendPlacement, LegendPosition};
use codebrix_plotter::rendering::{FontTextMeasurer, PngExporter, SvgExporter, SvgTextMode};
use codebrix_plotter::series::LineSeries;
use codebrix_plotter::{DataPoint, LineStyle, MarkerType, PlotModel, SharedPlotModel};
use codebrix_webgpu::{use_gpu, CanvasClock, CanvasLayers, GpuUnavailable, RendererHandle, WebGpuBoundary, WebGpuCanvas};
use codebrix_webgpu_animation::images::ImageSource;
use codebrix_webgpu_animation::rendering::AnimationLayer;
use codebrix_webgpu_animation::svg::{DrawingSvg, DrawingSvgAspect, DrawingSvgOptions, DrawingSvgShape, SvgImageSource};
use codebrix_webgpu_animation::text::FontRegistry;
use codebrix_webgpu_animation::{DrawingSession, DrawingSessionOptions, RectangleF};
use dioxus::prelude::*;

use crate::fonts::{use_fonts, FontsPending};
use crate::generated::api::fonts;
use crate::pages::as_in_the_catalogue;

/// The PNG's pixels per CSS pixel (the exports take the live plot's size, 640 x 400 CSS pixels).
pub const PNG_SCALE: f64 = 2.0;

/// The plot of the export page: two lines (one dashed, with markers), an outside legend, a text and a line annotation.
pub fn export_model() -> PlotModel {
    let mut m = PlotModel { title: "Exported plot".into(), subtitle: "PNG and SVG from the same model".into(), ..Default::default() };
    m.axes.push(LinearAxis { axis: AxisCommon { position: AxisPosition::Bottom, title: "x".into(), major_gridline_style: LineStyle::Solid, ..Default::default() }, ..Default::default() });
    m.axes.push(LinearAxis { axis: AxisCommon { position: AxisPosition::Left, title: "y".into(), major_gridline_style: LineStyle::Dot, ..Default::default() }, ..Default::default() });
    for (title, phase, style) in [("sin(x)", 0.0, LineStyle::Solid), ("cos(x)", std::f64::consts::FRAC_PI_2, LineStyle::Dash)] {
        let mut s = LineSeries::from_points((0..=60).map(|i| {
            let x = i as f64 * 0.1;
            DataPoint::new(x, (x + phase).sin())
        }));
        s.title = title.into();
        s.line_style = style;
        s.marker_type = MarkerType::Circle;
        m.series.push(s);
    }
    m.legends.push(Legend::new(LegendPosition::RightTop, LegendPlacement::Outside));
    m.annotations.push(TextAnnotation::new("peak", DataPoint::new(1.57, 0.8)));
    let mut l = LineAnnotation { annotation_type: LineAnnotationType::Horizontal, y: -0.5, ..Default::default() };
    l.text = "y = -0.5".into();
    m.annotations.push(l);
    as_in_the_catalogue(m)
}

/// The font files the SVG reader lays the document's `<text>` out with: their BYTES (the reader takes bytes, as the
/// plotter does), the same files the plots are drawn in.
pub async fn load_svg_fonts() -> Result<SvgFonts, String> {
    let mut list = Vec::new();
    for file in ["roboto-regular.ttf", "roboto-bold.ttf"] {
        let bytes = fonts::font_file_bytes(file).await.map_err(|e| format!("The font {file} could not be read from the backend: {}", e.message()))?;
        list.push(Arc::new(bytes));
    }
    Ok(SvgFonts(Rc::new(list)))
}

/// Font bytes for the SVG reader (compared by identity, so that a component taking them re-renders only for other
/// bytes).
#[derive(Clone)]
pub struct SvgFonts(pub Rc<Vec<Arc<Vec<u8>>>>);

impl PartialEq for SvgFonts {
    fn eq(&self, other: &SvgFonts) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}

/// An SVG document read back by the Animation package's reader: a drawing session showing it (pictures in the
/// document handed over from their embedded PNG bytes) and the reader's report.
pub struct SvgReadBack {
    /// The session drawing the document over its whole box.
    pub session: DrawingSession,
    /// What the reader reports it did not draw or play, one line each (and what the page did about pictures).
    pub report: Vec<String>,
    /// The document's box (width, height).
    pub size: (f32, f32),
}

/// Reads `document` with the Animation package's SVG reader, in `fonts`.
pub fn read_back(document: &str, fonts: &SvgFonts) -> Result<SvgReadBack, String> {
    let options = DrawingSvgOptions { fonts: fonts.0.as_ref().clone(), ..Default::default() };
    let svg = Arc::new(DrawingSvg::from_svg(document, &options)?);
    let mut report = svg.report();
    let b = svg.bounds();
    let mut shape = DrawingSvgShape::new(svg.clone(), RectangleF::new(0.0, 0.0, b.width, b.height), DrawingSvgAspect::Meet);
    for request in shape.image_requests() {
        match &request {
            SvgImageSource::Encoded { format: "png", bytes } => match ImageSource::from_png(bytes) {
                Ok(picture) => {
                    shape.set_image(&request, picture);
                    report.push("(page) the embedded PNG picture was decoded and handed to the reader".to_string());
                }
                Err(e) => report.push(format!("(page) an embedded PNG picture could not be decoded: {e}")),
            },
            other => report.push(format!("(page) a picture the page does not supply: {other:?}")),
        }
    }
    let mut session = DrawingSession::new(DrawingSessionOptions { calibration_size: (b.width.round().max(1.0) as u32, b.height.round().max(1.0) as u32), layer_opacity: 255, ..Default::default() });
    session.draw_svg_shape(shape);
    Ok(SvgReadBack { session, report, size: (b.width, b.height) })
}

/// The page.
#[component]
pub fn ExportPage() -> Element {
    let model = use_hook(|| SharedPlotModel::new(export_model()));
    let svg_fonts = use_resource(load_svg_fonts);
    let Some(fonts) = use_fonts() else { return rsx! { FontsPending {} } };
    let state = svg_fonts.read();
    let svg_fonts = match &*state {
        Some(Ok(f)) => f.clone(),
        Some(Err(message)) => return rsx! { p { id: "svg-fonts-failed", class: "text-red-700", "{message}" } },
        None => return rsx! { FontsPending {} },
    };
    rsx! {
        h1 { id: "page-title", class: "text-2xl font-semibold", "Export" }
        p { class: "mt-1 max-w-3xl text-slate-600",
            "The plot as a PNG file (drawn through WebGPU into a texture of its own and read back, at twice the CSS size) and as an SVG document. Right: the SVG export read back by the Animation package's SVG reader and drawn by its renderer."
        }
        WebGpuBoundary {
            fallback: move |reason: GpuUnavailable| rsx! { p { id: "webgpu-unavailable", class: "mt-3 rounded border border-amber-400 bg-amber-50 p-4 text-amber-900", "{reason}" } },
            ExportOnGpu { model: ModelHandle(model.clone()), fonts, svg_fonts }
        }
    }
}

/// The page's model, as a component property (compared by identity).
#[derive(Clone)]
struct ModelHandle(SharedPlotModel);

impl PartialEq for ModelHandle {
    fn eq(&self, other: &ModelHandle) -> bool {
        SharedPlotModel::ptr_eq(&self.0, &other.0)
    }
}

/// The page's part that needs the GPU (inside the boundary: the PNG export draws on the page's context).
#[component]
fn ExportOnGpu(model: ModelHandle, fonts: FontRegistry, svg_fonts: SvgFonts) -> Element {
    let model = model.0;
    let gpu = use_gpu();
    let layer = use_hook(|| Rc::new(RefCell::new(None::<PlotLayer>)));
    let mut status = use_signal(String::new);
    let mut outlines = use_signal(|| false);
    let mut shown = use_signal(|| None::<(u64, String)>);
    let mut exports = use_signal(|| 0u64);
    let measurer = FontTextMeasurer::new(fonts.clone());
    let svg_exporter = {
        let measurer = measurer.clone();
        move |outlines: bool| SvgExporter { text_measurer: Some(measurer.clone()), text_mode: if outlines { SvgTextMode::Outlines } else { SvgTextMode::Text }, ..SvgExporter::new(0.0, 0.0) }
    };
    let mut show_export = {
        let layer = layer.clone();
        let svg_exporter = svg_exporter.clone();
        move || {
            let Some(l) = layer.borrow().clone() else { return };
            match export_svg(&l, &svg_exporter(outlines())) {
                Ok(doc) => {
                    let n = exports() + 1;
                    exports.set(n);
                    shown.set(Some((n, doc)));
                }
                Err(e) => status.set(format!("SVG export failed: {e}")),
            }
        }
    };
    let on_png = {
        let layer = layer.clone();
        let gpu = gpu.clone();
        let measurer = measurer.clone();
        move |_| {
            let Some(l) = layer.borrow().clone() else { return };
            let (gpu, measurer) = (gpu.clone(), measurer.clone());
            status.set("Drawing the PNG...".to_string());
            spawn(async move {
                let exporter = PngExporter { scale: PNG_SCALE, ..PngExporter::new(0.0, 0.0) };
                let outcome = match export_png(&l, &gpu, &measurer, &exporter).await {
                    Ok(bytes) => offer_download(&bytes, "plot.png", "image/png").map(|_| format!("plot.png offered ({} bytes)", bytes.len())),
                    Err(e) => Err(e),
                };
                status.set(outcome.unwrap_or_else(|e| format!("PNG export failed: {e}")));
            });
        }
    };
    let on_svg = {
        let layer = layer.clone();
        let svg_exporter = svg_exporter.clone();
        move |_| {
            let Some(l) = layer.borrow().clone() else { return };
            let outcome = export_svg(&l, &svg_exporter(outlines())).and_then(|doc| offer_text_download(&doc, "plot.svg", "image/svg+xml").map(|_| format!("plot.svg offered ({} bytes)", doc.len())));
            status.set(outcome.unwrap_or_else(|e| format!("SVG export failed: {e}")));
        }
    };
    let on_layer = {
        let layer = layer.clone();
        let show_export = show_export.clone();
        move |l: PlotLayer| {
            *layer.borrow_mut() = Some(l.clone());
            // The first read-back once the plot has drawn a frame (it then knows its size).
            let mut first = show_export.clone();
            let drawn = l.clone();
            spawn(async move {
                for _ in 0..250 {
                    if drawn.stats().frames_drawn > 0 {
                        break;
                    }
                    crate::web::sleep_ms(20.0).await;
                }
                first();
            });
        }
    };
    rsx! {
        div { class: "mt-3 flex flex-wrap items-center gap-3 text-sm",
            button { id: "download-png", class: "rounded bg-indigo-600 px-3 py-1 text-white", onclick: on_png, "Download PNG" }
            button { id: "download-svg", class: "rounded bg-indigo-600 px-3 py-1 text-white", onclick: on_svg, "Download SVG" }
            label { class: "flex items-center gap-1",
                input { id: "svg-outlines", r#type: "checkbox", checked: outlines(), onchange: move |e: FormEvent| outlines.set(e.checked()) }
                "SVG text as glyph outlines"
            }
            button { id: "show-svg", class: "rounded border border-slate-300 px-3 py-1", onclick: move |_| show_export(), "Read the SVG export back" }
            span { id: "export-status", class: "text-slate-600", "{status}" }
        }
        div { class: "mt-3 flex flex-wrap gap-6",
            div {
                p { class: "mb-1 text-sm font-semibold", "Live plot" }
                div { class: "h-[400px] w-[640px] outline outline-1 outline-slate-200",
                    PlotCanvas {
                        model: model.clone(),
                        fonts: fonts.clone(),
                        on_layer,
                        id: "export-plot",
                        label: "The plot that is exported",
                        class: "h-full w-full",
                    }
                }
            }
            div {
                p { class: "mb-1 text-sm font-semibold", "The SVG export, read back" }
                if let Some((n, doc)) = shown() {
                    SvgReadBackView { key: "{n}", document: doc, fonts: svg_fonts.clone() }
                } else {
                    div { class: "h-[400px] w-[640px] outline outline-1 outline-slate-200" }
                }
            }
        }
    }
}

/// The exported SVG read back and drawn on a canvas of its own, with the reader's report below.
#[component]
fn SvgReadBackView(document: String, fonts: SvgFonts) -> Element {
    let gpu = use_gpu();
    let built = use_hook(|| {
        read_back(&document, &fonts).map(|read| {
            let session = Rc::new(RefCell::new(read.session));
            let layers = CanvasLayers::single(RendererHandle::new(AnimationLayer::for_session(session)));
            (layers, read.report, read.size)
        })
    });
    let clock = use_hook(|| {
        let clock = CanvasClock::new();
        clock.pause();
        clock
    });
    match built {
        Err(e) => rsx! { p { id: "svg-readback-failed", class: "text-red-700", "The SVG reader refused the document: {e}" } },
        Ok((layers, report, size)) => rsx! {
            div { class: "h-[400px] w-[640px] outline outline-1 outline-slate-200",
                WebGpuCanvas {
                    context: gpu,
                    layers,
                    clock,
                    transparent: true,
                    id: "svg-readback",
                    label: "The SVG export, drawn by the SVG reader",
                    class: "h-full w-full",
                    idle_when_paused: true,
                }
            }
            div { id: "svg-report", class: "mt-2 text-xs text-slate-600", "data-lines": "{report.len()}",
                "{document.len()} bytes, a box of {size.0} x {size.1}. The reader's report: "
                if report.is_empty() {
                    "(nothing)"
                }
                for line in report.iter() {
                    p { "{line}" }
                }
            }
        },
    }
}
