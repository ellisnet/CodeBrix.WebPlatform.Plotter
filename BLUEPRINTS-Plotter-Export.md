# CodeBrix.WebPlatform.Plotter Blueprints: Exporting plots as PNG and SVG

These recipes cover turning a plot shown on the page into a file the visitor
downloads: a PNG drawn on the GPU at twice the plot's CSS size and an SVG
document whose text is either `<text>` elements naming the font family or the
glyph outlines as paths. They show why the exporting component has to live
inside a `WebGpuBoundary`, how a model passes through a component property by
identity, a model that holds what an exporter has to get right, and how to
wait in `on_layer` for the plot's first frame before exporting, since the
layer knows its size only then.

Two recipes read an export back: the Animation crate's SVG reader parses the
document with the same font files the plots use and reports what it could not
draw, and a still drawing session is shown on a canvas whose clock never runs,
so the picture costs no frame after the first. Reach for this file when a plot
needs a Download button, or when you want to see in the browser that an
exported document is complete.

This file is one of the CodeBrix.WebPlatform.Plotter blueprints. The [index](BLUEPRINTS-Index.md)
lists every recipe across all of the blueprint files and explains the
conventions the code blocks follow.

## Recipes in this file

- [Put the GPU part of a page inside the boundary and pass the model by identity](#put-the-gpu-part-of-a-page-inside-the-boundary-and-pass-the-model-by-identity)
- [Download a plot as a PNG drawn on the GPU at twice its CSS size](#download-a-plot-as-a-png-drawn-on-the-gpu-at-twice-its-css-size)
- [Download a plot as an SVG document with its text as text elements or as glyph outlines](#download-a-plot-as-an-svg-document-with-its-text-as-text-elements-or-as-glyph-outlines)
- [Build a model that exercises an export](#build-a-model-that-exercises-an-export)
- [Export from on_layer once the plot has drawn its first frame](#export-from-on_layer-once-the-plot-has-drawn-its-first-frame)
- [Read an SVG export back with the Animation crate's SVG reader](#read-an-svg-export-back-with-the-animation-crates-svg-reader)
- [Show a drawing session on a canvas that never runs its clock](#show-a-drawing-session-on-a-canvas-that-never-runs-its-clock)

## Related blueprints

- [BLUEPRINTS-Plotter-TestingPlots.md](BLUEPRINTS-Plotter-TestingPlots.md) - the self-test checks of SVG structure, PNG pixels and text edges
- [BLUEPRINTS-Plotter-AnimationAndInteraction.md](BLUEPRINTS-Plotter-AnimationAndInteraction.md) - animations, which an export skips to their final state
- [BLUEPRINTS-Plotter-LegendsAnnotationsAndText.md](BLUEPRINTS-Plotter-LegendsAnnotationsAndText.md) - how text is drawn, coverage or outlines
- [BLUEPRINTS-Plotter-GettingStarted.md](BLUEPRINTS-Plotter-GettingStarted.md) - the fonts every export measures its text with
- [BLUEPRINTS-NotYetCovered.md](BLUEPRINTS-NotYetCovered.md) - exports sent to the backend, SVG tool tips and drawing outside the browser, which no sample shows yet

---

## PNG and SVG downloads

### Put the GPU part of a page inside the boundary and pass the model by identity

**Also seen in.** `frontend/src/pages/live/mod.rs` (`LiveHandles` with
`Rc::ptr_eq`)

**When you want this.** A page whose plot needs `use_gpu()` (PNG export, a canvas
of your own) and whose model must pass through a component property without
being compared by content.

**The shape.** The page builds its `SharedPlotModel` once in `use_hook`, waits for
its fonts, and renders a `WebGpuBoundary` with a fallback message around the
GPU component. The model goes in a one-field wrapper whose `PartialEq` is
`SharedPlotModel::ptr_eq`, so the child re-renders only when it is handed a
different model.

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/export.rs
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
```

**Watch for.** `SharedPlotModel` itself already compares by identity
(AGENT-README "THE VIEW"); the wrapper here makes that explicit for a private
property type.

### Download a plot as a PNG drawn on the GPU at twice its CSS size

**Also seen in.** AGENT-README "OUTPUT: PNG AND SVG" (ExportablePlot)

**When you want this.** A "Download PNG" button for a plot shown on the page,
sharper than the screen (more pixels per CSS pixel).

**The shape.** The exporting component lives inside a `WebGpuBoundary` so
`use_gpu()` has the page's GPU context. `PlotCanvas`'s `on_layer` stores the
plot's `PlotLayer`. The click spawns an async task:
`export_png(&layer, &gpu, &measurer, &exporter).await` draws the layer's model
into a texture with the Animation crate's offscreen renderer, reads it back and
encodes it; `offer_download(&bytes, "plot.png", "image/png")` hands the file to
the browser. `PngExporter::new(0.0, 0.0)` means "the layer's size"; `scale: 2.0`
doubles the pixels with the same layout. The `FontTextMeasurer` is made from
the same `FontRegistry` the plot draws with.

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/export.rs
/// The PNG's pixels per CSS pixel (the exports take the live plot's size, 640 x 400 CSS pixels).
pub const PNG_SCALE: f64 = 2.0;
```

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/export.rs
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
```

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/export.rs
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
```

**Watch for.**
- `export_png` outside a `WebGpuBoundary` has no context: put the exporting
  component inside one (AGENT-README COMMON PITFALLS). `PlotCanvas` has a
  boundary of its own, which does not help `use_gpu` in its parent.
- The export draws the axes at their target ranges and the series' own values,
  even in the middle of an animation, and leaves the live view as it was.
- JPEG and PDF are not in the crate; AGENT-README OUTPUT describes sending the PNG
  or the data to the application's own backend for those.

### Download a plot as an SVG document with its text as text elements or as glyph outlines

**When you want this.** A vector export of the plot, either small (text as
`<text>` naming the font family, so the viewer needs the font) or exact anywhere
(glyph outlines as paths).

**The shape.** A small closure makes an `SvgExporter` with the plot's
`FontTextMeasurer` and `text_mode` set from a checkbox
(`SvgTextMode::Text` or `SvgTextMode::Outlines`); `SvgExporter::new(0.0, 0.0)`
takes the layer's size. `export_svg(&layer, &exporter)` returns the document as
a `String`, and `offer_text_download(&doc, "plot.svg", "image/svg+xml")` offers
it. The export is synchronous and needs no GPU.

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/export.rs
    let svg_exporter = {
        let measurer = measurer.clone();
        move |outlines: bool| SvgExporter { text_measurer: Some(measurer.clone()), text_mode: if outlines { SvgTextMode::Outlines } else { SvgTextMode::Text }, ..SvgExporter::new(0.0, 0.0) }
    };
```

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/export.rs
    let on_svg = {
        let layer = layer.clone();
        let svg_exporter = svg_exporter.clone();
        move |_| {
            let Some(l) = layer.borrow().clone() else { return };
            let outcome = export_svg(&l, &svg_exporter(outlines())).and_then(|doc| offer_text_download(&doc, "plot.svg", "image/svg+xml").map(|_| format!("plot.svg offered ({} bytes)", doc.len())));
            status.set(outcome.unwrap_or_else(|e| format!("SVG export failed: {e}")));
        }
    };
```

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/export.rs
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
```

**Watch for.** Without a `text_measurer` the SVG has no text (reported). Give it
the measurer made from the plot's own registry so the document's text is
measured as the plot's is.

### Build a model that exercises an export

**When you want this.** Checking an export pipeline end to end: the model should
contain what an exporter has to get right - a dashed line, markers, an outside
legend, a text annotation and a horizontal line annotation with a label.

**The shape.** A plain builder function; `as_in_the_catalogue` (pages/mod.rs) sets
a white background and the "Roboto" default font, so the exported picture has an
opaque background.

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/export.rs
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
```

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/mod.rs
/// What the catalogue's harness sets on EVERY model before it is drawn: a white background and the default font
/// "Roboto" (the reference pictures are drawn that way).
pub fn as_in_the_catalogue(mut model: PlotModel) -> PlotModel {
    model.background = codebrix_plotter::PlotterColors::WHITE;
    model.default_font = "Roboto".into();
    model
}
```

### Export from on_layer once the plot has drawn its first frame

**When you want this.** An export (or any measurement) should run as soon as the
plot appears, but the layer knows its size only after its first frame.

**The shape.** In `on_layer` the page stores the layer, then spawns a task that
polls `layer.stats().frames_drawn` every 20 ms (up to five seconds) and runs the
export when the first frame is in.

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/export.rs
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
```

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/export.rs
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
```

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/export.rs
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
```

**Watch for.** The loop gives up after its limit (250 polls of 20 ms) and runs
the export anyway.

## Reading an export back

### Read an SVG export back with the Animation crate's SVG reader

**When you want this.** Checking that an SVG export is well-formed and complete
in the browser, or showing an exported document on a canvas next to the live
plot.

**The shape.** The SVG reader takes font BYTES, so the page fetches the same font
files the plots use with the generated `font_file_bytes` call into an
`SvgFonts` wrapper (compared by `Rc::ptr_eq`). `read_back` parses the document
with `DrawingSvg::from_svg`, keeps the reader's `report()` of what it did not
draw, answers the shape's `image_requests()` for embedded PNG pictures with
`ImageSource::from_png`, and draws the shape into a `DrawingSession` sized to the
document's bounds.

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/export.rs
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
```

**See also.** The WebGpu.Animation AGENT-README for `DrawingSvg`,
`DrawingSvgShape`, `DrawingSession`.

### Show a drawing session on a canvas that never runs its clock

**When you want this.** A still picture (here the SVG read back) drawn by the
Animation renderer, costing no frame after the first.

**The shape.** The component builds the session once in `use_hook`, wraps it in
`AnimationLayer::for_session` inside `CanvasLayers::single`, makes a
`CanvasClock` that is paused at once, and gives the `WebGpuCanvas`
`idle_when_paused: true` and `transparent: true`. A `key` on the component (the
export count) makes a new export replace the old component. The reader's report
is listed under the canvas.

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/export.rs
            div {
                p { class: "mb-1 text-sm font-semibold", "The SVG export, read back" }
                if let Some((n, doc)) = shown() {
                    SvgReadBackView { key: "{n}", document: doc, fonts: svg_fonts.clone() }
                } else {
                    div { class: "h-[400px] w-[640px] outline outline-1 outline-slate-200" }
                }
            }
```

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/export.rs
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
```
