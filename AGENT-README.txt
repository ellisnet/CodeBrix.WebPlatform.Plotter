================================================================================
AGENT-README: CodeBrix.WebPlatform.Plotter
A Guide for AI Coding Agents - CONSUMING the
CodeBrix.WebPlatform.Plotter.ApacheLicenseForever NuGet package
================================================================================


OVERVIEW
========
CodeBrix.WebPlatform.Plotter brings charts, graphs and plots to the Rust-to-WebAssembly frontend of
a CodeBrix.WebPlatform application, for .NET 10 or later. It brings the Rust crate codebrix-plotter
to the frontend as a CRATE BUNDLE that the application's build program registers, so that the
frontend still builds offline, with nothing to download. The plots are drawn through WebGPU by the
WebGpu.Animation package's renderer, in fonts the application supplies as bytes.

The crate has the names and concepts of the .NET library CodeBrix.Plotter (a developer who knows it
finds the same types, members and behaviour, in Rust form - see C# TO RUST, SIDE BY SIDE):
  - a PlotModel holding four collections - axes, series, annotations, legends - with update (data
    or layout) and render into a rectangle; geometry readable afterwards; errors captured, never
    thrown;
  - every axis type (linear, logarithmic, category, date/time, time span, the polar angle and
    magnitude axes with their full-plot-area variants, the linear, logarithmic, category and range
    colour axes), tiers and start / end positions for stacked sub-plots;
  - every series type (line, area, the two- and three-colour lines and area, extrapolation line,
    stair step, stem, linear bar, function, scatter, scatter error, bar - one transposable series
    for bars and columns -, error bar, interval bar, tornado bar, rectangle bar, box plot,
    histogram with binning helpers, heat map, contour, rectangle, vector, high/low, candlestick,
    volume, pie), stacking, smoothing, markers, labels, a decimator;
  - every annotation type (text, arrow, line, function, polyline, polygon, rectangle, ellipse,
    point, image) in three layers; legends with their twelve positions inside or outside;
  - one drawing trait (RenderContext) with the WebGPU implementation, a recording one, an SVG
    writer, math text (sub- and superscripts) and a hand-drawn style;
  - the input model: event arguments, gestures, commands, a PlotController with bind / unbind,
    manipulators; the tracker; hit-testing and selection; PNG and SVG output;
  - and, as the one component of the package, the VIEW: PlotCanvas (a Dioxus component: one plot
    on a canvas of its own, with its controller and input) and PlotLayer (a layer of the
    codebrix-webgpu canvas host: several plots on one canvas, or a plot beside other layers).

The crate has three parts: a BROWSER-FREE CORE (everything but the drawing on the GPU and the
browser calls: plain Rust); `rendering` (the WebGPU render context, the PNG and SVG output); and
`browser` (the layer and its input translation, the PlotCanvas component and the browser calls -
cursor, clipboard, downloads). All of it compiles for the browser and for the machine that builds
the application; outside a browser the component draws its waiting state and the browser calls
answer that there is no window (BROWSER SPECIFICS, prerendered pages).

What the package carries:
  - codebrix-plotter, the first-party crate of the repository, in vendored form;
  - colorous, the one third-party crate no package it depends on provides (the perceptual colour
    maps of the palettes);
  - the generated third-party notices of those crates;
  - the .NET assembly CodeBrix.WebPlatform.Plotter with one registration call
    (PlotterCrates.Register()) and the paths, notices and identity around it.
Every other crate codebrix-plotter builds on - the drawing, text and canvas crates of the
WebGpu.Animation and WebGpu packages, and the platform's crates - reaches the frontend through
those packages' bundles, which PlotterCrates.Register() registers first.


THE RULES OF THE PACKAGE
========================
  - A FRONTEND-ONLY LIBRARY. Nothing of it runs on a backend, and no backend package of the
    family knows about plots: there is no plot-description format and no backend part. The
    application's backend sends its data as any data - its own request and response types,
    SignalR streams - and the frontend code puts that data into a PlotModel (DATA FROM A BACKEND).
  - EXACT PINS. The package depends on CodeBrix.WebPlatform.Core and on
    CodeBrix.WebPlatform.WebGpu.Animation (and through it CodeBrix.WebPlatform.WebGpu), each at
    EXACTLY the version it was built against. Use it with the platform and WebGpu packages of
    those versions; NuGet reports a conflict otherwise.
  - NO ASP.NET. The package's assembly references Core only (and the Animation package).
  - NO JAVASCRIPT. The crate reaches the browser through web-sys only.
  - THE CRATE NEVER FETCHES AND KEEPS NOTHING. The application hands it data and font bytes it
    downloaded itself; nothing is stored.
  - FONTS FROM BYTES ONLY. No system font is ever used and there is no fallback font: until a font
    is registered, text is not drawn and the model reports it (FONTS).
  - WEBGPU ONLY. No WebGL or CPU fallback: a browser without WebGPU shows the family's "WebGPU is
    not available" message where the plot would be.


INSTALLATION
============
PackageId:  CodeBrix.WebPlatform.Plotter.ApacheLicenseForever

    dotnet add package CodeBrix.WebPlatform.Plotter.ApacheLicenseForever

Add it to the application's BUILD PROGRAM - the program that references
CodeBrix.WebPlatform.FrontendBuilder and materializes the frontend. That is where the crates are
needed: the package copies its plotter-crates/ folder (the archive and the notices) into the
build program's output folder, and the registration call opens the archive from there. The
backend and the frontend do not reference the package.

IMPORTANT: the NuGet package id is CodeBrix.WebPlatform.Plotter.ApacheLicenseForever (NOT
"CodeBrix.WebPlatform.Plotter" - that suffix exists only to make the package license obvious
forever). The assembly name and primary namespace are CodeBrix.WebPlatform.Plotter.

NuGet dependencies (each exact): CodeBrix.WebPlatform.Core.ApacheLicenseForever and
CodeBrix.WebPlatform.WebGpu.Animation.ApacheLicenseForever (which brings
CodeBrix.WebPlatform.WebGpu.ApacheLicenseForever). Take the FrontendBuilder package of the version
of the Core this package pins.

License: Apache License 2.0 (SPDX: Apache-2.0) for the code of the repository, codebrix-plotter
included. colorous keeps its own licence (Apache-2.0, with the notices of d3-scale-chromatic and
ColorBrewer); see NOTICES FOR A BUILT SITE.

Requirements: those of a CodeBrix.WebPlatform application (the .NET SDK, Rust with its
WebAssembly target), and a browser with WebGPU for the frontend.


KEY NAMESPACES / USINGS
=======================
The build program:

    using CodeBrix.WebPlatform.Plotter;          // PlotterCrates, PlotterRustCrate

The frontend's Rust source (the crate's modules follow the .NET namespaces):

    use codebrix_plotter::{...};                 // THE CRATE ROOT: PlotModel, SharedPlotModel, the value
                                                 //   types (DataPoint, ScreenPoint, PlotterRect, ...),
                                                 //   PlotterColor(s), PlotterPalette(s), PlotterPen,
                                                 //   LineStyle, MarkerType, the alignments, PlotType,
                                                 //   hit-test types, TrackerHitResult, PlotterError, and
                                                 //   (re-exported, as in .NET's root namespace) the
                                                 //   input model and the controller
    use codebrix_plotter::axes::{...};           // the Axis trait, AxisCommon, every axis type, the
                                                 //   colour axes, AxisPosition, TickStyle, AxisLayer,
                                                 //   AxisUtilities, the `defaults` module for custom axes
    use codebrix_plotter::series::{...};         // the Series trait, SeriesCommon, every series and item
                                                 //   type, LabelPlacement, the splines, the decimator,
                                                 //   HistogramHelpers; `series::tracking` for custom series
    use codebrix_plotter::annotations::{...};    // the Annotation trait, AnnotationCommon, every
                                                 //   annotation type, AnnotationLayer
    use codebrix_plotter::legends::{...};        // Legend, LegendBase, LegendPosition, LegendPlacement ...
    use codebrix_plotter::rendering::{...};      // RenderContext, WebGpuRenderContext, FontTextMeasurer,
                                                 //   RecordingRenderContext, SvgExporter, PngExporter,
                                                 //   math text, the hand-drawn decorator, `clipping`
    use codebrix_plotter::utilities::{...};      // the .NET format-string translators, date / time-span
                                                 //   conversions, ValueGrid, contours, helper utilities
    use codebrix_plotter::input::{...};          // (also at the root) event arguments, gestures, keys
    use codebrix_plotter::controller::{...};     // (also at the root) PlotController, PlotCommands,
                                                 //   manipulators, PlotView, SharedPlotModel
    use codebrix_plotter::animation::{...};      // PlotAnimationOptions, AnimationCurve, EntranceOptions,
                                                 //   EasingKind, AnimationViewId (opt-in plot animation)
    use codebrix_plotter::browser::{...};        // PlotCanvas, PlotLayer, export_png, export_svg,
                                                 //   offer_download, the tracker looks,
                                                 //   PlotCanvasSettings (a canvas of your own)

The font registry is the WebGpu.Animation package's: `codebrix_webgpu_animation::text::FontRegistry`
(name that crate in the frontend's Cargo.toml). The canvas host, `use_gpu` and the clock are
codebrix-webgpu's (needed only for PNG output, several plots on one canvas, or a layer of your own).


THE BUILD PROGRAM SIDE
======================
    1. Reference CodeBrix.WebPlatform.Plotter.ApacheLicenseForever from the build program.
    2. Call PlotterCrates.Register() in the build program BEFORE MaterializeAsync (and before any
       build or serve that materializes). It registers the WebGpu.Animation package's bundle -
       which registers the WebGpu package's first - and then this package's bundle "plotter".
       Nothing registers itself: a package that is only referenced adds no crate.
    3. Materialize as usual. MaterializeResult.CrateBundles has one CrateBundleOutcome per bundle;
       the one named "plotter" lists in AddedCrates the crates it added (codebrix-plotter and
       colorous).

    using CodeBrix.WebPlatform.FrontendBuilder;
    using CodeBrix.WebPlatform.Plotter;

    PlotterCrates.Register();                    // before anything is materialized
    var frontend = new PlatformFrontend(options);
    var result = await frontend.MaterializeAsync(cancellationToken);

Calling Register() again (or after AnimationCrates.Register()) changes nothing. In the default
crate mode the crates are unpacked into the frontend's vendor folder beside the platform's, and
the frontend builds offline. In CrateMode.ApplicationAddsCrates codebrix-plotter works the same
way; a crate the application adds that asks for another version of a crate this package, the
WebGpu packages or the platform provide is refused with an explanation (the platform's
AGENT-README, THE PLATFORM'S CRATES, has the whole account).


THE FRONTEND SIDE
=================
The frontend names the crate in its own Cargo.toml, beside the Animation crate whose FontRegistry
it fills (and codebrix-webgpu when it uses the canvas host itself):

    [dependencies]
    codebrix-plotter = "<the version in the package's archive>"
    codebrix-webgpu-animation = "<the version in the WebGpu.Animation package's archive>"
    codebrix-webgpu = "<the version in the WebGpu package's archive>"     # only when needed

(the versions are the codebrix-* folders in the archives; MaterializeResult.CrateBundles lists
them). A version requirement that the carried crate meets is enough (`"x.y"`). Do not name
colorous, kurbo, peniko, wgpu or the binding crates for plotting: the crate uses them through its
dependencies. Dates and time spans on the date and time-span axes are the `time` crate's types: to
name `time` yourself, use exactly the platform's version (`time = { version = "=<that version>",
features = [...] }`; the `parsing` feature reads RFC 3339 text).


FONTS: FROM BYTES, NEVER FROM THE SYSTEM
=========================================
Every text of a plot - titles, labels, legends, annotations, the tracker - is drawn in fonts of
ONE FontRegistry (the Animation crate's) that the application fills from the BYTES of TrueType or
OpenType files it downloaded itself (from its backend, with the platform's generated client, for
example). The crate never fetches a font and never uses a system font, and there is no fallback
font.

WHICH FONTS is the application's choice: it may supply and use fonts of its own (any font whose
licence lets it ship them), carrying each font file with its licence file and naming it in its own
notices. The package ships no font. The examples here name Roboto and Open Sans, the fonts of the
CodeBrix.Platform.Fonts.Roboto and CodeBrix.Platform.Fonts.OpenSans packages, which the PlotterDemo
sample carries.

    use codebrix_webgpu_animation::text::FontRegistry;

    /// Fetches the font files (the application's own call: its backend, its generated client ...) and
    /// registers them once; every plot shares the registry.
    pub async fn load_fonts() -> Result<FontRegistry, String> {
        let fonts = FontRegistry::new();
        fonts.register_font(fetch_bytes("fonts/Roboto-Regular.ttf").await?, Some("Roboto"))?; // first = the default font
        fonts.register_font(fetch_bytes("fonts/Roboto-Bold.ttf").await?, Some("Roboto Bold"))?; // weight 600 and more
        Ok(fonts)
    }

HOW A FONT IS CHOSEN. Every element has a `font` (C# Font; empty = the model's `default_font`)
and a `font_weight`; the model has `default_font` (empty = the registry's FIRST registered font).
The default resolution (FontTextMeasurer::new):
  - the family as named; an empty family is the registry's first font;
  - a weight of 600 or more uses a registered "<family> Bold" when there is one (so register the
    bold face under that name). With an EMPTY family it is the bold face of the registry's FIRST
    family: first font "Roboto" -> "Roboto Bold", so bold titles are bold without setting the
    model's `default_font`. Measuring and drawing (the WebGPU context, the SVG writer) resolve
    alike;
  - an unknown family is not drawn: the context reports it.
A resolver closure replaces that rule completely (the twin of the .NET TypefaceResolver contract;
nothing is ever looked up anywhere else):

    use std::rc::Rc;
    use codebrix_plotter::rendering::FontTextMeasurer;

    pub fn measurer_with_resolver(fonts: FontRegistry) -> FontTextMeasurer {
        // Every family the plot names goes to the closure; None = the registry's first font.
        FontTextMeasurer::with_resolver(
            fonts,
            Rc::new(|_registry: &FontRegistry, family: Option<&str>, weight: f64| match (family, weight >= 600.0) {
                (Some("Headline"), _) => Some("Open Sans".to_string()),
                (_, true) => Some("Roboto Bold".to_string()),
                _ => Some("Roboto".to_string()),
            }),
        )
    }

Give such a measurer to a layer with PlotLayer::with_measurer (and pass the layer to PlotCanvas's
`layer` property), and to the exporters.

WHAT IF THERE IS NO FONT. The plot is drawn without its text, and model.get_last_plot_error()
(or PlotLayer::last_plot_error()) says what is missing. A character the font lacks is drawn as the
font's missing-glyph box and reported ONCE per font and character, the same way. Fonts registered
later are used from the next scene: invalidate the model after registering them. Text is shaped
with kerning; one direction per line (no bidirectional reordering). Text adds to the .wasm file the
size of the Animation crate's text engine (every plot has text, so a plotting frontend always
carries it).

TEXT RENDERING: COVERAGE TEXT BY DEFAULT, OUTLINES ON REQUEST
=============================================================
Every text the plot draws on a canvas - and in a PNG export - is COVERAGE TEXT by default: the
WebGpu.Animation package's crisp small text (its AGENT-README: COVERAGE TEXT). Each glyph is
rasterised ONCE into the renderer's glyph atlas at its size in DEVICE pixels (exact area coverage,
256 levels), placed on whole device pixels (the baseline on a pixel row, the pen at the nearest
quarter of a device pixel) and drawn texel for texel in the text's colour, its partly covered
pixels given the weight a browser's own text has. WHY IT IS THE DEFAULT HERE: a plot is small text
- tick labels, legend entries, read-outs at 10 to 14 px - upright, the same size from frame to
frame and drawn again many times; filled outlines (4x multisampling) make such text thinner and
rougher than the page's text beside the plot.

THE ONE SETTING (layout is the same either way: every text is measured, aligned, turned and
clipped exactly as before; only how its glyphs reach the pixels changes):
    PlotCanvas { model, fonts, text_rendering: TextRendering::Outlines, .. }   // plot and tracker
    layer.set_text_rendering(TextRendering::Outlines)          // a PlotLayer (scene built again)
    PngExporter { text_rendering: TextRendering::Outlines, ..PngExporter::new(w, h) }
    context.set_text_rendering(TextRendering::Outlines)        // a WebGpuRenderContext of your own
  TextRendering::COVERAGE (the default everywhere in this library) is
  TextRendering::Coverage(CoverageBackground::Auto); TextRendering::Outlines fills the glyph
  outlines through the vector renderer, one fill per text (the library's text before coverage
  text); Coverage(CoverageBackground::Color(c)) / Coverage(FromTint) correct every text for one
  background of your choice. `codebrix_plotter::rendering::{TextRendering, CoverageBackground}`
  are the Animation crate's types, named again there. With a `layer` of your own given to
  PlotCanvas, the layer's setting counts (PlotCanvas's property is for the layer it makes).

THE BACKGROUND (what the edge weight is worked out for): the library asks for
CoverageBackground::Auto for every text and passes NO colour of its own - never the page's (on a
transparent canvas the browser blends the canvas over the page itself; a page colour would correct
the text twice). The WebGpu.Animation renderer decides per text:
  - OVER A BOX OR BACKGROUND OF THE PLOT: the topmost earlier solid fill at least 90 % opaque that
    HOLDS the whole text decides - the edges are corrected for its colour. Draws that only CROSS
    the text are passed over: a box's own outline, gridlines, series lines, markers, other text.
    The plot layer fills the model's `background` into its scene, so an opaque model background (a
    dark theme included) lies under every text of the plot that no nearer box holds; so do the plot
    area's background, a legend's or text annotation's box (with or without an outline), the
    tracker's box (white at 0xF2: nearly opaque, so it counts) and a bar under a label.
  - SOMETHING OF THE PLOT UNDER THE TEXT BUT NO FILL HOLDING IT (a transparent plot's legend entry
    over its gridlines and series lines): corrected as the tint implies (white behind dark text,
    black behind light text).
  - NOTHING OF THE PLOT UNDER THE TEXT: the BACKDROP, which both of the layer's renderers (the
    plot's and the tracker's) are given each frame from the canvas: on PlotCanvas's transparent
    canvas the PAGE (plain coverage: exactly the browser's blend over any page colour - the title
    and axis labels of a plot with no model background); on an opaque canvas its clear colour.
  - THE APPROXIMATIONS (the WebGpu.Animation package documents them): where a crossing draw lies
    under the text (a gridline through a label, a thick line behind a legend entry) those pixels
    are corrected for the fill under it, not for that draw; what shows through a nearly opaque box
    is left out; a 64-pixel area crowded with thousands of draws is taken as "something under the
    text" (the tint).
  - PNG EXPORT: the exporter tells its renderer the export's background (its texture is cleared to
    it outside the renderer): an OPAQUE background as the backdrop colour (corrected for it); a
    see-through one as the page (plain coverage, which an image viewer or a page compositing the
    PNG's straight-alpha sRGB pixels in encoded values turns into exactly a browser's blend over
    what lies under the picture). PngExporter::text_backdrop_for(background) says which.

FALLS BACK TO OUTLINES BY ITSELF (the renderer decides; RenderStats::coverage_fallbacks counts
each): a text turned by an angle that is not a quarter turn (axis labels at 45 degrees; the
y axis's title at -90, and 90 and 180, stay coverage text, drawn turned), a glyph above
COVERAGE_TEXT_MAX_SIZE (64) DEVICE pixels (a 40 px title at a pixel ratio of 2), a session paint
look, text in a mask. Nothing breaks: those texts look as with Outlines.

PIXEL RATIO: the glyphs are rasterised for the ratio the scene is drawn at (1, 1.25, 2: a new
size, never a scaled picture); a PNG at scale 2 is rasterised at twice the size.

POSITIONS: each glyph is rounded ONCE from its exact device position - its baseline to a pixel
row, its pen to the nearest quarter pixel - so no glyph is more than half a device pixel across
and an eighth along the line from its exact place. MATH TEXT is one text per piece, each rounded
so: a superscript or subscript against its base is off by under one device pixel across the line
(measured: at most 0.50 px across and 0.125 px along from its exact place; 0.95 px across and
0.23 px along between neighbouring pieces, at ratios 1 to 2 and sizes 10 to 14). The hand-drawn
style draws its text through the same context unchanged.

WHAT IT COSTS: each renderer keeps its own atlas, made on first use (a plot layer has two
renderers, the plot's and the tracker's; a PNG export one): pages of one byte a texel, 256 x 256
growing to 1024 x 1024, at most 4; a still plot rasterises and uploads nothing from frame to frame;
a NEW glyph (a new label, size or ratio) costs one CPU rasterisation. Read it in
PlotLayer::last_render_stats(): coverage_glyphs, coverage_fallbacks, glyphs_rasterized,
glyph_atlas_pages, glyph_atlas_bytes, glyph_upload_bytes; and in PlotLayer::scene_stats():
WebGpuRenderStats::coverage_texts (the texts handed over as coverage text) beside texts.

SVG OUTPUT is unchanged: SvgTextMode::Text (<text> naming the family) or Outlines (glyph paths);
coverage text exists only where the WebGPU renderer draws pixels.


THE MINIMUM VIABLE PLOT
=======================
A model in a SharedPlotModel, the fonts, and a size from the page's CSS:

    use codebrix_plotter::axes::{AxisPosition, LinearAxis};
    use codebrix_plotter::browser::PlotCanvas;
    use codebrix_plotter::series::LineSeries;
    use codebrix_plotter::{DataPoint, PlotModel, SharedPlotModel};
    use codebrix_webgpu_animation::text::FontRegistry;
    use dioxus::prelude::*;

    #[component]
    pub fn SinePlot(fonts: FontRegistry) -> Element {
        // One model per mounted component (use_hook): the canvas keeps it; the page changes it.
        let model = use_hook(|| {
            let mut m = PlotModel { title: "A sine wave".into(), ..Default::default() };
            m.axes.push(LinearAxis::new(AxisPosition::Bottom));
            m.axes.push(LinearAxis::new(AxisPosition::Left));
            m.series.push(LineSeries::from_points((0..=200).map(|i| {
                let x = i as f64 * 0.05;
                DataPoint::new(x, x.sin())
            })));
            SharedPlotModel::new(m)
        });
        rsx! {
            // Size the element around the canvas: the canvas fills it.
            PlotCanvas { model: model.clone(), fonts, class: "h-96 w-full" }
        }
    }

That plot pans with a drag, zooms with the wheel over the plot area (Ctrl + wheel finer), draws a
zoom rectangle with Shift + drag, resets with a double-click, shows the snapping tracker while the
pointer hovers, and on touch pans, pinches and tracks (THE WEB DEFAULT BINDINGS). It idles: a
frame is drawn only when something changed. To change the data:

    model.update(|m| { /* change m */ });
    model.invalidate_plot(true);        // true: the data changed; false: only the look or layout


================================================================================
THE CRATE codebrix-plotter: API REFERENCE BY AREA
================================================================================
The crate's own doc comments are the full reference (`cargo doc` in a materialized frontend):
every public item says its C# name and its default, `(C# Foo, default 3)`. This section is the map, with what an agent needs to write
correct code first time.


CONVENTIONS (read this first)
=============================
  - C# TYPE NAMES ARE KEPT (PlotModel, LinearAxis, LineSeries, BarItem, PlotterColor, ...); enum
    names AND members are kept (AxisPosition::Bottom, MarkerType::Circle, LineStyle::DashDot,
    LegendPosition::RightTop). MEMBERS ARE snake_case with the same argument order
    (MajorGridlineStyle -> major_gridline_style, GetNearestPoint -> get_nearest_point). Overloads
    get suffixed names: pan / pan_points, zoom (a scale) / zoom_range (x0, x1), from_hsv /
    from_hsv_array. C# static classes are unit structs (PlotterColors::STEEL_BLUE,
    PlotterPalettes::jet(5), AxisUtilities::calculate_minor_interval).
  - C# PROPERTIES ARE PUBLIC FIELDS with the C# defaults; a C# `null` string is an EMPTY String
    (title, key, unit, font, string_format); NaN keeps its C# meaning: "automatic" for axis
    minimum / maximum / steps and font sizes, "undefined" for a data point (a NaN point breaks a
    line).
  - INHERITANCE BECOMES ONE TRAIT PER FAMILY (Axis, Series, Annotation, LegendBase) plus a COMMON
    STRUCT the element holds as a named field and DEREFERENCES TO: `LinearAxis { axis:
    AxisCommon, .. }`, `LineSeries { series: SeriesCommon, .. }`; each common struct dereferences
    in turn to PlotElementCommon (font, text colour, selection, tag ...). So `axis.minimum = 0.0`,
    `line.title = "a".into()` and `axis.font_size = 14.0` work directly. A STRUCT LITERAL NESTS
    ONE LEVEL:
        LinearAxis { axis: AxisCommon { position: AxisPosition::Left, key: "y".into(), ..Default::default() }, ..Default::default() }
    Every type also has a short constructor (LinearAxis::new(position), LineSeries::from_points(..),
    BarSeries::from_values(..), TextAnnotation::new(text, point), Legend::new(position, placement)).
    Types that C# derives from a CONCRETE type hold it and deref to it (TwoColorLineSeries holds
    `line: LineSeries`; TwoColorAreaSeries holds `area: AreaSeries`; LogarithmicColorAxis holds
    `log: LogarithmicAxis`; CategoryColorAxis holds `category: CategoryAxis`).
  - WHAT THE LIBRARY COMPUTES (C#'s read-only ActualMinimum, ScreenMin, Scale, PlotArea,
    ActualColor ...) is read through GETTERS: axis.actual_minimum(), series.x_axis_index(),
    model.plot_area(), line.actual_color(). It lives in a `pub computed` field whose contents are
    private (the field is public only so that `..Default::default()` compiles outside the crate);
    never set it in a literal other than through `..Default::default()`.
  - WRITE EVERY LITERAL WITH `..Default::default()`: public structs gain fields as the crate grows.
  - CLOSURES are `Rc<dyn Fn ...>` in an Option (label formatters, filters, decorators, function
    series, tracker looks): `y.label_formatter = Some(Rc::new(|v| format!("{v:.1}")))`. No Send or
    Sync anywhere: the browser has one thread.
  - WHERE C# THROWS, Rust returns Result<_, PlotterError> (or Option) whose message says what to
    do. Where C# CAPTURES during update or render, the model records it: get_last_plot_error().
    The library never panics on data (a panic aborts a WebAssembly page). What does panic is
    what panics in any Rust code - indexing a collection out of range (`model.axes[9]`; get(i)
    gives an Option) - and the RefCell rule of SharedPlotModel (THE VIEW), which has `try_` twins.
  - SCREEN UNITS are CSS pixels as f64, top-left origin, y downwards (the .NET library's screen
    units); the device pixel ratio is the renderer's business. Colours are straight-alpha sRGB
    bytes.
  - NO CHANGE NOTIFICATION (as .NET): after changing a model, call invalidate_plot (or update the
    model yourself before rendering it).


THE PLOT MODEL
==============
PlotModel (crate root) - the root object (C# PlotModel). A plain owned value: build it, change it,
render it; share it with a view through SharedPlotModel.

    let mut model = PlotModel { title: "Readings".into(), ..Default::default() };   // or PlotModel::new()
    model.axes.push(LinearAxis::new(AxisPosition::Bottom));     // ElementCollection<dyn Axis>
    model.series.push(LineSeries::from_points(points));         // ElementCollection<dyn Series>
    model.annotations.push(TextAnnotation::new("peak", p));     // ElementCollection<dyn Annotation>
    model.legends.push(Legend::new(LegendPosition::RightTop, LegendPlacement::Inside));  // dyn LegendBase

MEMBERS (public fields, C# defaults):
    title, subtitle, title_tool_tip, title_font, subtitle_font, default_font      String
    title_font_size 18, title_font_weight 700, subtitle_font_size 14,
    subtitle_font_weight 400, default_font_size 12, title_padding 6,
    title_clipping_length 0.9, axis_tier_distance 4                                f64
    clip_title true, assign_colors_to_invisible_series true, is_legend_visible true  bool
    title_color, subtitle_color (Automatic: the text colour), text_color black,
    background (Undefined), plot_area_background (Undefined: none),
    plot_area_border_color black, selection_color yellow                           PlotterColor
    title_horizontal_alignment       TitleHorizontalAlignment (CenteredWithinPlotArea)
    padding (8 each side), plot_margins (all NaN = automatic),
    plot_area_border_thickness (1)   PlotterThickness
    plot_type                        PlotType::XY | Cartesian | Polar
    edge_rendering_mode              EdgeRenderingMode (Automatic)
    default_colors                   Vec<PlotterColor> (the automatic colour cycle; DEFAULT_COLORS)
    rendering_decorator              Option<RenderingDecorator> (wraps the render context)
    axes, series, annotations, legends    the four collections

`default_font` is the family every element without a font of its own uses (empty: the registry's
first font). `background` is NOT painted by the model (as in C#: the view clears with it; the plot
layer, the PNG and the SVG output do).

UPDATE AND RENDER (C# IPlotModel.Update / Render, here plain methods - no cast):
    model.update(update_data: bool)
        true when the DATA changed (series re-read their points, axes re-range), false when only
        the layout or look did. It also creates the default axes: an XY series and no horizontal
        (vertical) XY axis -> a LinearAxis Bottom (Left) is pushed onto `axes`; a bar-family
        series without a vertical axis gets a CategoryAxis on the left; a polar plot gets a
        MagnitudeAxis and an AngleAxis.
    model.render(&mut rc, PlotterRect::new(0.0, 0.0, width, height))
        lays the model out for the rectangle and draws it through any RenderContext. A model that
        was never updated is updated first.
    model.layout(&mut rc, rect)
        only the layout (margins, plot area, axis transforms), no drawing.

GEOMETRY (after a render or layout): plot_bounds(), plot_and_axis_area(), plot_area(),
title_area(), actual_plot_margins(), width(), height().

DEFAULT AND KEYED ELEMENTS:
    default_x_axis() / default_y_axis() / default_color_axis() / default_angle_axis() /
    default_magnitude_axis() -> Option<&dyn Axis>, and the `_index` twins -> Option<usize>
    get_axis(key) -> Result<&dyn Axis, PlotterError>; get_axis_mut(key); get_axis_index(key)
    get_axis_as::<LinearAxis>(key) / get_axis_as_mut::<T>(key) -> Option<&T>
    get_axis_or_default(key, default) ; get_legend(key) / get_legend_mut / get_legend_as::<T>
    get_default_color() (the next colour of the cycle); get_default_line_style()

VIEW AND QUERIES (C# PanAllAxes ...): reset_all_axes(), pan_all_axes(dx, dy),
zoom_all_axes(factor), get_axes_from_point(p) -> (Option<usize>, Option<usize>),
get_series_from_point(p, limit) -> Option<usize>, hit_test(&args) / hit_test_first(&args),
clear_selection(), element(ElementRef) / element_mut(ElementRef) -> the element's
PlotElementCommon, context() -> PlotContext (what elements read outside a render), defaults().

ERRORS (C# GetLastPlotException): model.get_last_plot_error() -> Option<&PlotterError> - the first
render error of the last render, else the update error (an unknown axis key, a bar series whose
category axis is not a category axis ...), else an untranslatable format string. The rest of the
plot is still drawn; an update error draws "Plotter error" and the message in the plot instead.

    model.update(true); // data changed: series re-read their points, axes re-range
    let mut rc = RecordingRenderContext::new(); // any RenderContext: WebGPU, SVG, a recording
    model.render(&mut rc, PlotterRect::new(0.0, 0.0, 800.0, 500.0));
    if let Some(error) = model.get_last_plot_error() {
        // render errors are captured, never thrown (and never a panic)
        eprintln!("the plot could not be drawn completely: {error}");
    }
    let plot_area = model.plot_area(); // geometry is readable after the render (or layout)
    let x_axis = model.default_x_axis().expect("a default x axis");
    let (shown_min, shown_max) = (x_axis.common().actual_minimum(), x_axis.common().actual_maximum());

ElementCollection<T> (C# ElementCollection<T>): push(element) -> index (takes the element or a
Box<dyn Trait>), insert, remove(i) -> Option<Box<T>>, clear, len, is_empty, get / get_mut,
iter / iter_mut, indexing (`model.axes[0]`), and TYPED ACCESS: get_as::<E>(i), get_as_mut::<E>(i),
position_of::<E>(). On a `&dyn Axis` (and the other traits) `downcast_ref::<E>()` /
`downcast_mut::<E>()`.

    let index = model.series.push(LineSeries::from_points([DataPoint::new(0.0, 1.0)]));
    if let Some(line) = model.series.get_as_mut::<LineSeries>(index) {
        line.color = PlotterColors::CRIMSON; // typed access by index
    }
    for series in model.series.iter_mut() {
        series.common_mut().is_visible = true; // the members every series has
    }
    if let Some(y) = model.get_axis_as_mut::<LinearAxis>("y") {
        y.maximum = 30.0; // typed access by key
    }

PlotElementCommon (C# PlotElement + Element) - every element has, through Deref: font (empty =
the model's), font_size (NaN = the model's), font_weight (400; FontWeights::NORMAL / BOLD),
text_color (Automatic), edge_rendering_mode, tool_tip, tag (Option<ElementTag>: an
`Rc<dyn Any>` of yours, C# Tag), selectable (true), selection_mode (SelectionMode::All | Single |
Multiple), and the selection methods (TRACKER, HIT-TESTING AND SELECTION). actual_font(defaults),
actual_font_size(defaults), actual_text_color(defaults), selectable_color(color, defaults) and
selectable_item_color(color, index, defaults) are the helpers an element of your own draws with.

THE ORDER OF DRAWING (as .NET, call for call): plot-area background; annotations of layer
BelowAxes; the axes of layer BelowSeries (minor pass of all, then major pass of all); annotations
BelowSeries; the visible series, each clipped to its axes' rectangle; annotations AboveSeries;
title and subtitle; the plot-area border; the axes AboveSeries; the legends. A pie-only model (no
axes) draws no plot-area background or border.


AXES
====
All axis types are in `codebrix_plotter::axes` and implement the trait `Axis`; each holds
`axis: AxisCommon` and dereferences to it.

    LinearAxis                 evenly spaced numbers; format_as_fractions, fraction_unit,
                               fraction_unit_symbol (C# FormatAsFractions ...)
    LogarithmicAxis            base (10), power_padding (true); with_base(position, base),
                               actual_base(), log(v); LOWEST_VALID_ROUNDTRIP_VALUE
    CategoryAxis               labels: Vec<String> (one per category, in order), gap_width (1),
                               is_tick_centered (false); with_labels(position, labels),
                               category_count(), actual_labels(), actual_label(i), get_value(x)
                               (the label at a value; None for NaN or outside)
    DateTimeAxis               values are DAY NUMBERS (as .NET's OLE automation dates);
                               interval_type / minor_interval_type (DateTimeIntervalType::Auto |
                               Manual | Milliseconds | Seconds | Minutes | Hours | Days | Weeks |
                               Months | Years), calendar_week_rule (FirstFourDayWeek),
                               first_day_of_week (Monday), date_time_precision (1 ms), time_zone
                               (Option<time::UtcOffset>: a FIXED offset; moves labels, not ticks);
                               new(position), with_interval(position, interval, format)
    TimeSpanAxis               values are SECONDS; to_double(Duration), to_time_span(v),
                               format_span(v, format)
    AngleAxis, AngleAxisFullPlotArea           polar: start_angle (0), end_angle (360), and the
                               fraction members; new(), with_range(min, max, start_angle,
                               end_angle, major_step)
    MagnitudeAxis, MagnitudeAxisFullPlotArea   polar: the radius (the full-plot-area variant has
                               midshift_h / midshift_v); new(), with_range(min, max), mid_point(),
                               radius()
    LinearColorAxis            value -> colour: palette (PlotterPalettes::viridis(256)), high_color,
                               low_color, invalid_number_color (gray), render_as_image (false);
                               new(position, palette), get_low_value(i), get_high_value(i)
    LogarithmicColorAxis       the same on a logarithmic scale (holds `log: LogarithmicAxis`)
    CategoryColorAxis          a colour per category: palette, invalid_category_color (holds
                               `category: CategoryAxis`); new(position, labels, palette)
    RangeColorAxis             colours for value ranges: add_range(lower, upper, colour),
                               clear_ranges(), ranges, high_color, low_color, invalid_number_color

AxisCommon - the members every axis has (C# Axis), public fields:
    position (Left), position_tier (0), key, title, unit, string_format (a linear axis: "g6"),
    title_format_string ("{0} [{1}]")
    minimum, maximum (NaN = from the data), absolute_minimum / absolute_maximum (f64::MIN / MAX:
    hard pan and zoom limits), minimum_range (0), maximum_range (infinite)
    major_step, minor_step (NaN = automatic), minimum_major_step, minimum_minor_step,
    minimum_major_interval_count (2), maximum_major_interval_count, interval_length (60 screen
    units per major step, roughly)
    minimum_padding, maximum_padding (0.01 of the range), minimum_margin, maximum_margin,
    minimum_data_margin, maximum_data_margin
    major_gridline_style / minor_gridline_style / axisline_style (LineStyle::None: none),
    extra_gridline_style (Solid); their colours (major #40000000, minor #20000000, axis line,
    tick line, minor tick line, extra gridline), thicknesses (1), major_tick_size (7),
    minor_tick_size (4), extra_gridlines (Vec<f64>), tick_style (Outside), layer (BelowSeries)
    is_axis_visible, is_pan_enabled, is_zoom_enabled (true), position_at_zero_crossing,
    crop_gridlines, clip_title, use_super_exponential_format
    start_position (0), end_position (1) - fractions of the plot area (stacked sub-plots);
    angle (label rotation), axis_distance, axis_tick_to_label_distance (4),
    axis_title_distance (4), title_position (0.5), title_clipping_length (0.9), title_font,
    title_font_size, title_font_weight
    label_formatter: Option<LabelFormatter>  (Rc<dyn Fn(f64) -> String>; wins over string_format)
    filter_function: Option<FilterFunction>  (Rc<dyn Fn(f64) -> bool>), filter_min_value,
    filter_max_value
  Computed, read through getters: actual_minimum(), actual_maximum(), actual_major_step(),
  actual_minor_step(), actual_string_format(), actual_title(), clip_minimum(), clip_maximum(),
  data_minimum(), data_maximum(), screen_min(), screen_max(), desired_margin(), scale(), offset(),
  view_range(); is_horizontal(), is_vertical(), is_reversed() (READ-ONLY: a reversed axis is
  start_position 1, end_position 0, as observed in .NET); AxisCommon::at(position) makes one.

The Axis trait (C# Axis' virtual members) - call these on any axis, `&dyn Axis` included:
    transform(x) -> screen, inverse_transform(sx) -> value; on dyn Axis: transform_xy(x, y,
    y_axis) -> ScreenPoint and inverse_transform_xy(sx, sy, y_axis) -> DataPoint (they handle a
    vertical x axis - transposition - and polar axes)
    is_valid_value(v), is_logarithmic(), is_xy_axis() (false for polar and colour axes),
    format_value(x) -> the label text, get_value(x) -> the tracker's value (a date on a date axis)
    pan(delta) / pan_points(previous, current), zoom(scale) / zoom_range(x0, x1),
    zoom_at(factor, x) / zoom_at_center(factor), reset()
    as_color_axis(), as_category_axis(), polar_axis_kind(), polar_frame()

    if let Some(x) = model.axes.get_mut(0) {
        x.zoom_range(2.0, 4.0); // show 2..4 (C# Zoom(x0, x1))
        x.pan(-50.0); // the content moves 50 screen units (C# Pan(delta))
        x.reset(); // back to the automatic range (C# Reset())
    }
    model.zoom_all_axes(1.5); // every axis, about its middle
    model.reset_all_axes();

A meaningless pan or zoom (a NaN or zero factor, a zero-width range, a range that is not
representable) is ignored. Pan and zoom honour is_pan_enabled / is_zoom_enabled and the absolute
limits. After a pan or zoom done by your code, invalidate the plot (false).

AxisUtilities: calculate_minor_interval(major), create_tick_values(from, to, step, max_ticks) ->
Result, filter_redundant_minor_ticks(major, minor) (MAX_TICKS is the tick cap; over it every k-th
multiple is kept across the whole range).

EXAMPLES

    let mut y = LogarithmicAxis::new(AxisPosition::Left); // base 10
    y.title = "Frequency".into();
    y.unit = "Hz".into();
    y.major_gridline_style = LineStyle::Solid;
    y.minor_gridline_style = LineStyle::Dot;

    let mut c = CategoryAxis::with_labels(AxisPosition::Bottom, ["North", "South", "East", "West"]);
    c.key = "regions".into();
    c.gap_width = 0.5;

    let mut y = LinearAxis::new(AxisPosition::Left);
    y.label_formatter = Some(Rc::new(|v: f64| format!("{:.0} k", v / 1000.0)));

DATES AND TIME SPANS. A date axis plots DAY NUMBERS (.NET's: days since 1899-12-30, fractions for
the time of day); convert with the axis' functions over the `time` crate's types:
DateTimeAxis::to_double(PrimitiveDateTime), to_double_utc(OffsetDateTime), to_date_time(v,
precision) -> Option<PrimitiveDateTime>, create_data_point(date, y), create_data_point_dates,
create_data_point_value_date; convert_to_date_time(v) / get_value(v) on an axis (its precision).
A time-span axis plots SECONDS: TimeSpanAxis::to_double(Duration), to_time_span(v).
string_format takes the .NET date / time-span format strings (FORMAT STRINGS).

    use time::macros::datetime;   // or OffsetDateTime::parse(text, &Rfc3339) with the `parsing` feature
    use time::Duration;

    let mut model = PlotModel::new();
    let mut x = DateTimeAxis::with_interval(AxisPosition::Bottom, DateTimeIntervalType::Days, "yyyy-MM-dd");
    x.key = "time".into();
    model.axes.push(x);
    model.axes.push(LinearAxis::new(AxisPosition::Left));
    let start = datetime!(2026-01-01 0:00);
    model.series.push(LineSeries {
        series: SeriesCommon { x_axis_key: "time".into(), ..Default::default() },
        points: (0..30).map(|day| DateTimeAxis::create_data_point(start + Duration::days(day), (day as f64).sqrt())).collect(),
        ..Default::default()
    });

    let mut x = TimeSpanAxis::new(AxisPosition::Bottom);
    x.string_format = "h:mm".into(); // the axis escapes ':' and '.' itself
    let points: Vec<DataPoint> = (0..=8).map(|i| DataPoint::new(TimeSpanAxis::to_double(Duration::minutes(15 * i)), i as f64)).collect();

STACKED SUB-PLOTS AND TIERS. Several axes on one side share it by start_position / end_position
(fractions of the plot area) or stack outwards by position_tier (axis_tier_distance apart); a
series picks its axes by KEY (x_axis_key, y_axis_key; empty = the default axis of that
orientation):

    model.axes.push(LinearAxis::new(AxisPosition::Bottom));
    model.axes.push(LinearAxis { axis: AxisCommon { position: AxisPosition::Left, key: "upper".into(), start_position: 0.55, end_position: 1.0, ..Default::default() }, ..Default::default() });
    model.axes.push(LinearAxis { axis: AxisCommon { position: AxisPosition::Left, key: "lower".into(), start_position: 0.0, end_position: 0.45, ..Default::default() }, ..Default::default() });
    model.series.push(LineSeries { series: SeriesCommon { y_axis_key: "upper".into(), ..Default::default() }, points: upper_points, ..Default::default() });
    model.series.push(LineSeries { series: SeriesCommon { y_axis_key: "lower".into(), ..Default::default() }, points: lower_points, ..Default::default() });

COLOUR AXES. A colour axis maps a value to a colour for the heat map, contour, rectangle, vector,
scatter, scatter-error series; a series finds it by `color_axis_key` or, failing that, takes the
model's first colour axis. No colour axis is an XY axis (none becomes a default x or y axis). The
trait ColorAxis: get_palette_index(v) -> i32, get_color_by_index(i) (C# GetColor(paletteIndex)),
get_color(v) (C# the GetColor(value) extension), mapping_key(). find_color_axis(&model.axes, key)
-> Result<Option<usize>>. A colour axis at a position draws its colour bar there (render_as_image:
one cached picture).

    let mut model = PlotModel::new();
    model.axes.push(LinearColorAxis::new(AxisPosition::Right, PlotterPalettes::viridis(200)));
    model.series.push(ScatterSeries::from_points((0..100).map(|i| {
        let x = i as f64 / 10.0;
        ScatterPoint::new(x, x.sin()).with_value(x) // the value picks the colour
    })));

POLAR PLOTS. Set `plot_type: PlotType::Polar`; give an AngleAxis and a MagnitudeAxis (or let the
model create them). POLAR POINTS ARE DataPoint(x = MAGNITUDE, y = ANGLE in the angle axis' units),
the magnitude axis being the series' x axis; line, area and scatter series draw in a polar plot
unchanged. Pan and zoom are off on the polar axes by default, as in .NET (the full-plot-area
magnitude axis pans).

    let mut model = PlotModel { plot_type: PlotType::Polar, ..Default::default() };
    model.axes.push(AngleAxis::with_range(0.0, 360.0, 0.0, 360.0, 45.0)); // degrees, a spoke every 45
    model.axes.push(MagnitudeAxis::new());
    model.series.push(LineSeries::from_points((0..=360).map(|a| DataPoint::new(a as f64 / 36.0, a as f64))));

PlotType::Cartesian gives the default axes the same scale (equal units on x and y).

LABELS. The label text is the label_formatter's, else string_format through the .NET number
format translator (or the date / time-span translator on those axes). use_super_exponential_format
writes 1.5·10^{4} (superscripts drawn as math text); format_as_fractions writes fractions of
fraction_unit (π for example: fraction_unit = PI, fraction_unit_symbol = "π"). Labels, titles and
units are drawn as MATH TEXT: x^{2} and H_{2}O work in an axis title.

THE VIEW RANGE. A pan or zoom sets an axis' VIEW range, which wins over minimum / maximum and the
data until reset(). axis.common_mut().set_view_range(min, max) -> bool sets it directly (no
is_zoom_enabled gate, no absolute limits; false and no change for a range that cannot be shown);
view_range() reads it. An axis type of your own needs to override only transform,
inverse_transform and update_transform: the trait's default pan, zoom and reset go through ITS
transform (WRITING A CUSTOM SERIES, AXIS OR ANNOTATION).


SERIES
======
All series are in `codebrix_plotter::series` and implement the trait `Series`. THE MOST COMMON
MISTAKE IS GUESSING THE MEMBER YOU FILL, so this table pairs every series with what you fill and
its item type (C# ItemsSource / DataFieldX / Mapping do not exist: fill these directly, e.g.
`data.iter().map(|d| DataPoint::new(d.t, d.v)).collect()`):

    SERIES                   FILL THIS                          ITEM TYPE / CONSTRUCTOR
    -----------------------  ---------------------------------  -------------------------------------
    LineSeries               points                             DataPoint; from_points(iter)
    AreaSeries               points (+ points2 or constant_y2)  DataPoint; from_points(iter)
    TwoColorLineSeries       points, limit                      DataPoint (holds `line: LineSeries`)
    TwoColorAreaSeries       points (+ points2), limit          DataPoint (holds `area: AreaSeries`)
    ThreeColorLineSeries     points, limit_lo, limit_hi         DataPoint (holds `line`)
    ExtrapolationLineSeries  points, intervals                  DataPoint, DataRange (holds `line`)
    StairStepSeries          points                             DataPoint (holds `line`)
    StemSeries               points, base                       DataPoint (holds `line`)
    LinearBarSeries          points                             DataPoint
    FunctionSeries           (constructor)                      new(f, x0, x1, dx, title),
                                                                with_count(f, x0, x1, n, title),
                                                                parametric(fx, fy, t0, t1, dt, title),
                                                                parametric_with_count, resample()
    ScatterSeries            points                             ScatterPoint::new(x, y).with_size(s)
                                                                .with_value(v).with_tag(t)
    ScatterErrorSeries       points                             ScatterErrorPoint::new(x, y, ex, ey)
    BarSeries                items                              BarItem::new(v) / with_category(v, i)
    ErrorBarSeries           items                              ErrorBarItem::new(v, error)
    IntervalBarSeries        items                              IntervalBarItem::new(start, end) /
                                                                with_title(start, end, title)
    TornadoBarSeries         items                              TornadoBarItem::new(min, max) /
                                                                with_base(min, max, base); from_pairs
    RectangleBarSeries       items                              RectangleBarItem::new(x0, y0, x1, y1)
                                                                .with_title(t).with_color(c)
    BoxPlotSeries            items                              BoxPlotItem::new(x, lower_whisker,
                                                                box_bottom, median, box_top,
                                                                upper_whisker).with_mean(m)
                                                                .with_outliers(iter)
    HistogramSeries          items                              HistogramItem::new(start, end, area,
                                                                count); HistogramHelpers::collect
    HeatMapSeries            data, x0, x1, y0, y1               ValueGrid; new(x0, x1, y0, y1, data)
    ContourSeries            data, column_coordinates,          ValueGrid, Vec<f64>;
                             row_coordinates                    new(data, columns, rows)
    RectangleSeries          items                              RectangleItem::new(x1, x2, y1, y2, v)
    VectorSeries             items                              VectorItem::new(origin, direction, v)
    HighLowSeries            items                              HighLowItem::new(x, high, low, open,
                                                                close) / high_low(x, high, low)
    CandleStickSeries        items                              HighLowItem
    VolumeSeries             items (or append(item))            OhlcvItem::new(x, open, high, low,
                                                                close, buy_volume, sell_volume)
    PieSeries                slices                             PieSlice::new(label, value);
                                                                from_slices([(label, value), ..])

Most series also have `from_items(iter)` / `from_points(iter)`.

SeriesCommon - the members every series has (C# Series + ItemsSeries + XYAxisSeries):
    title (in the legend), is_visible (true), render_in_legend (true), legend_key (which legend:
    the legend whose key EQUALS it - empty matches only empty), series_group_name, tracker_key,
    tracker_format_string (XY series "{0}\n{1}: {2}\n{3}: {4}"), background, x_axis_key,
    y_axis_key (empty = the default axis of that orientation)
  Computed: x_axis_index(), y_axis_index() (the resolved axes), min_x(), max_x(), min_y(),
  max_y() (the data extent).

COLOURS AND STYLES THAT ARE "AUTOMATIC". A colour left at PlotterColors::AUTOMATIC (the default of
`color`, `fill`, `marker_fill` ...) takes the next colour of the model's `default_colors` cycle at
update (and LineStyle::Automatic the cycle's line style: after the colours run out, the cycle goes
round again dashed). Read what was chosen with `actual_color()` and its siblings after an update.

TRANSPOSITION IS DRIVEN BY THE AXES: a series whose x axis is vertical (Left / Right) is drawn
transposed. This is how a BarSeries draws columns or bars (below).

THE LINE FAMILY
  LineSeries: points, color, stroke_thickness (2), line_style, dashes (Option<Vec<f64>>, in
  multiples of the thickness), line_join (Bevel), broken_line_color / broken_line_style /
  broken_line_thickness (how a NaN gap is bridged; Undefined colour = a real gap), marker_type
  (None), marker_outline (MarkerType::Custom), marker_size (3), marker_fill, marker_stroke,
  marker_stroke_thickness, marker_resolution, minimum_segment_length (2 screen units),
  interpolation_algorithm (smoothing: InterpolationAlgorithms::canonical_spline(),
  catmull_rom_spline(), uniform_catmull_rom_spline(), chordal_catmull_rom_spline(), or
  CanonicalSpline::new(tension) / CatmullRomSpline::new(alpha) in an Rc), decimator,
  label_format_string ({0} x, {1} y; also {X}, {Y}), label_margin (6), line_legend_position
  (LineLegendPosition::None | Start | End: the title at the line's end),
  can_tracker_interpolate_points (true). A line is culled to the visible x-window by binary search when its x values are sorted.

    LineSeries {
        series: SeriesCommon { title: "Measured".into(), ..Default::default() },
        points: vec![DataPoint::new(0.0, 1.0), DataPoint::new(1.0, 3.0), DataPoint::new(2.0, 2.0)],
        color: PlotterColors::STEEL_BLUE,   // AUTOMATIC (the default) takes the model's next colour
        line_style: LineStyle::Dash,
        marker_type: MarkerType::Circle,
        marker_size: 4.0,
        interpolation_algorithm: Some(InterpolationAlgorithms::canonical_spline()), // smoothing
        label_format_string: "{1:0.0}".into(), // a label at every point: {0} x, {1} y
        ..Default::default()
    }

  Many points: the decimator draws one segment per pixel column.

    let mut s = LineSeries::from_points(samples.iter().enumerate().map(|(i, v)| DataPoint::new(i as f64, *v)));
    s.decimator = Some(Rc::new(Decimator::decimate)); // one segment per pixel column
    s.marker_type = MarkerType::None;

  AreaSeries: the LineSeries look plus points2 (a second line; reverse2 true) or constant_y2 (a
  baseline, 0), color2, fill (Automatic: the line colour at alpha 100). TwoColorLineSeries: limit
  (0), color2 (Blue), line_style2, dashes2 - above / below the limit. TwoColorAreaSeries: limit, fill2,
  marker_fill2, marker_stroke2, line_style2, dashes2. ThreeColorLineSeries: limit_lo (-5),
  limit_hi (5), color_lo (Blue), color_hi (Red), line_style_lo / hi, dashes_lo / hi.
  ExtrapolationLineSeries: intervals (Vec<DataRange>: where the line is extrapolated),
  extrapolation_color, extrapolation_line_style, extrapolation_dashes,
  ignore_extraplotation_for_scaling (the .NET spelling). StairStepSeries: vertical_stroke_thickness,
  vertical_line_style. StemSeries: base (0). LinearBarSeries: bar_width (5 screen units),
  base_value, base_line, fill_color, stroke_color, negative_fill_color, negative_stroke_color,
  stroke_thickness. The composed series reach the LineSeries members through Deref
  (`stair.color = ...`); their literal nests one level more: `TwoColorLineSeries { line:
  LineSeries { points, ..Default::default() }, limit: 0.5, ..Default::default() }` - the short
  constructors are the easy route.

    let mut area = AreaSeries::from_points((0..50).map(|i| DataPoint::new(i as f64, (i as f64 / 5.0).sin() + 2.0)));
    area.constant_y2 = 0.0; // filled down to y = 0 (or fill `points2` for a band)
    let mut two = TwoColorLineSeries::from_points((0..50).map(|i| DataPoint::new(i as f64, (i as f64 / 5.0).sin())));
    two.limit = 0.0; // above in `color`, below in `color2`
    two.color = PlotterColors::RED;
    two.color2 = PlotterColors::BLUE;

  FunctionSeries samples a function into its line (FunctionRef = Rc<dyn Fn(f64) -> f64>):

    let explicit = FunctionSeries::new(|x| (-x * x).exp(), -3.0, 3.0, 0.01, "exp(-x²)");
    let circle = FunctionSeries::parametric(f64::cos, f64::sin, 0.0, std::f64::consts::TAU, 0.01, "circle");

SCATTER
  ScatterSeries: points (ScatterPoint: x, y, size (NaN = marker_size), value (NaN = no colour
  value), tag), marker_type (Square), marker_size (5), marker_fill, marker_stroke,
  marker_stroke_thickness, color_axis_key (with a colour axis the value picks the fill),
  bin_size (0: every point drawn; > 0: one marker per screen cell), label_format_string,
  label_margin. ScatterErrorSeries adds error_x / error_y per point (the bar's WHOLE length),
  error_bar_color, error_bar_stroke_thickness, error_bar_stop_width (4), minimum_error_size.
  Tracker arguments: {0} title, {1} x-axis title, {2} x, {3} y-axis title, {4} y, {5} the colour
  axis' title (or "Value"), {6} the value.

    let mut s = ScatterSeries::from_points((0..200).map(|i| {
        let t = i as f64 * 0.1;
        ScatterPoint::new(t.cos() * t, t.sin() * t).with_size(2.0 + (i % 5) as f64)
    }));
    s.marker_type = MarkerType::Diamond;

THE BAR FAMILY
  BarSeries is ONE transposable series for bars and columns. Its X AXIS IS THE VALUE AXIS and its
  Y AXIS THE CATEGORY AXIS (as in .NET): put the CategoryAxis at the bottom for columns, on the left
  for bars. Members: items (BarItem: value, category_index (-1: the item's position), color),
  bar_width (1), fill_color, negative_fill_color, stroke_color, stroke_thickness, base_value (0),
  base_line, is_stacked, stack_group, overlaps_stack, label_format_string ({0} the value),
  label_placement (LabelPlacement::Outside | Inside | Middle | Base), label_margin, label_angle,
  label_color. Bar series on one category axis share each category's slot side by side; stacked
  series of one stack_group stack. A bar series with no vertical axis gets a CategoryAxis on the
  left; a default linear axis beside a category axis has no minimum padding.

    let mut model = PlotModel::new();
    // Columns: the categories at the bottom; bars: put the category axis on the left instead.
    let mut quarters = CategoryAxis::with_labels(AxisPosition::Bottom, ["Q1", "Q2", "Q3", "Q4"]);
    quarters.key = "q".into();
    model.axes.push(quarters);
    model.axes.push(LinearAxis { axis: AxisCommon { position: AxisPosition::Left, key: "v".into(), minimum_padding: 0.0, ..Default::default() }, ..Default::default() });
    for (title, values) in [("2025", [5.0, 7.0, 6.0, 8.0]), ("2026", [6.0, 8.0, 7.5, 9.0])] {
        model.series.push(BarSeries {
            // A bar series' x axis is its VALUE axis, its y axis the CATEGORY axis (as in .NET).
            series: SeriesCommon { title: title.into(), x_axis_key: "v".into(), y_axis_key: "q".into(), ..Default::default() },
            items: values.iter().map(|v| BarItem::new(*v)).collect(),
            is_stacked: true,               // the two series stack per quarter
            label_format_string: "{0}".into(),
            label_placement: LabelPlacement::Inside,
            ..Default::default()
        });
    }

  ErrorBarSeries: the BarSeries members plus error per item, error_stroke_thickness (1),
  error_width (0.4). IntervalBarSeries: items with start / end / title (default label "{2}", the
  item's title). TornadoBarSeries: items with minimum / maximum (and a base value each),
  minimum_fill_color / maximum_fill_color, two label formats. RectangleBarSeries: free rectangles
  (x0, y0, x1, y1) on two value axes (not category based). A bar series of your own takes part in
  the shared layout by implementing BarLayoutParticipant (bar_width, stacking, base_value,
  bar_items, bar_layout_mut) and returning it from Series::as_bar_layout_participant.

    ErrorBarSeries::from_items([ErrorBarItem::new(4.0, 0.5), ErrorBarItem::new(6.0, 1.0), ErrorBarItem::new(5.0, 0.3)])

STATISTICAL
  BoxPlotSeries: items (BoxPlotItem), box_width (0.3), whisker_width (0.5), stroke_thickness,
  median_point_size, median_thickness, mean_point_size, mean_thickness, outlier_size, show_box,
  show_median_as_dot, show_mean_as_dot, fill, stroke, line_style, outlier_type (Circle),
  outlier_outline, outlier_tracker_format_string. HistogramSeries: items (HistogramItem:
  range_start, range_end, area, count, color), fill_color, stroke_color, stroke_thickness,
  negative_fill_color, negative_stroke_color, base_value, base_line, color_mapping
  (Rc<dyn Fn(&HistogramItem) -> PlotterColor>), label_format_string, label_margin,
  label_placement. HistogramHelpers::create_uniform_bins(start, end, count) and
  HistogramHelpers::collect(samples, breaks, &BinningOptions) (BinningOptions::new(outlier mode,
  interval type, extreme-value mode)) make the items; both return Result.

    let bins = HistogramHelpers::create_uniform_bins(0.0, 10.0, 20)?;
    let options = BinningOptions::new(BinningOutlierMode::CountOutliers, BinningIntervalType::InclusiveLowerBound, BinningExtremeValueMode::IncludeExtremeValues);
    let histogram = HistogramSeries::from_items(HistogramHelpers::collect(samples.iter().copied(), bins, &options)?);
    let boxes = BoxPlotSeries::from_items([
        BoxPlotItem::new(0.0, 1.0, 2.5, 3.0, 3.8, 5.0).with_mean(3.1).with_outliers([6.5, 7.0]),
        BoxPlotItem::new(1.0, 0.5, 2.0, 2.6, 3.0, 4.0),
    ]);

GRID AND FIELD
  The grids are utilities::ValueGrid, indexed `grid[(i, j)]` with i ALONG X (the C# double[,]
  index order): ValueGrid::new(width, height), from_fn(w, h, |i, j| ..), from_columns(columns)
  (the C# literal `new double[,] { { 1, 2 }, { 3, 4 } }` is `from_columns(vec![vec![1.0, 2.0],
  vec![3.0, 4.0]])`), get / set, min_max(). ArrayBuilder::create_vector(x0, x1, n) and
  ArrayBuilder::evaluate(f, &xs, &ys) build axes and fields.
  HeatMapSeries: x0, x1, y0, y1 (the data's corners), data, interpolate (true), color_axis_key,
  coordinate_definition (HeatMapCoordinateDefinition::Center | Edge), render_method
  (HeatMapRenderMethod::Bitmap - one picture, rebuilt only when the data changes (update(true) or
  invalidate()), never on a pan or zoom - | Rectangles), label_format_string ("0.00"),
  label_font_size (0: no labels; a fraction of the cell height).
  ContourSeries: data, column_coordinates, row_coordinates, contour_levels (explicit) or
  contour_level_step (NaN: automatic), contour_colors, color, line_style, stroke_thickness,
  label_format_string, label_background, label_spacing, label_step, multi_label;
  calculate_contours() / contours() give the traced ContourLines (utilities::calculate_contour_lines
  works on any grid). RectangleSeries: items (RectangleItem: corners a, b and a value) coloured by a
  colour axis. VectorSeries: items (VectorItem: origin, direction, value), arrow_head_length,
  arrow_head_width, arrow_head_position, arrow_veeness, arrow_start_position, arrow_label_position.

    let mut model = PlotModel::new();
    model.axes.push(LinearColorAxis::new(AxisPosition::Right, PlotterPalettes::jet(100)));
    let xs = ArrayBuilder::create_vector(-3.0, 3.0, 61);
    let ys = ArrayBuilder::create_vector(-3.0, 3.0, 61);
    let peaks = ArrayBuilder::evaluate(|x, y| (-(x * x + y * y)).exp() * (2.0 * x).cos(), &xs, &ys);
    // data[i, j]: i runs along x, j along y.
    model.series.push(HeatMapSeries::new(-3.0, 3.0, -3.0, 3.0, peaks.clone()));
    let mut contours = ContourSeries::new(peaks, xs, ys);
    contours.contour_level_step = 0.2;
    contours.color = PlotterColors::BLACK;
    model.series.push(contours);

FINANCIAL
  HighLowSeries and CandleStickSeries (both of HighLowItem): color, line_style, line_join, dashes,
  stroke_thickness, tick_length (4); candles add increasing_color (dark green), decreasing_color
  (red), candle_width (0: 0.8 of the smallest x step). VolumeSeries (OhlcvItem): volume_style
  (VolumeStyle::None | Combined | Stacked | PositiveNegative), positive_color, negative_color,
  positive_hollow, negative_hollow, intercept_color / intercept_line_style /
  intercept_stroke_thickness, stroke_intensity, bar_width; append(item) for streaming (sorted by
  x, else Err). Items sorted by x are culled to the visible window.

    let mut s = CandleStickSeries::from_items((0..30).map(|day| {
        let x = day as f64;
        let open = 100.0 + (x / 3.0).sin() * 5.0;
        let close = open + (x / 2.0).cos() * 2.0;
        HighLowItem::new(x, open.max(close) + 1.0, open.min(close) - 1.0, open, close)
    }));
    s.increasing_color = PlotterColors::SEA_GREEN;

PIE
  PieSeries (not an XY series: no axes): slices (PieSlice: label, value, fill (Automatic),
  is_exploded), start_angle (0), angle_span (360; negative: counter-clockwise), angle_increment,
  diameter (1), inner_diameter (0; above 0: a doughnut), exploded_distance, stroke (white),
  stroke_thickness, inside_label_color, inside_label_format ("{1}"), outside_label_format
  ("{2:0} %"), inside_label_position, are_inside_labels_angled, tick_distance, tick_radial_length,
  tick_horizontal_length, tick_label_distance. Label arguments: {0} the value, {1} the label, {2}
  the percentage. Tracker: "{1}: {2:0.###} ({3:P1})".

    let mut model = PlotModel { title: "Share".into(), ..Default::default() };
    let mut pie = PieSeries::from_slices([("Rust", 45.0), ("C#", 35.0), ("Other", 20.0)]);
    pie.inner_diameter = 0.4; // a doughnut
    pie.slices[0].is_exploded = true;
    pie.exploded_distance = 0.1;
    model.series.push(pie); // no axes: a pie is not an XY series

MARKERS (MarkerType::None | Circle | Square | Diamond | Triangle | Cross | Plus | Star | Custom):
Cross, Plus and Star are stroke-only; with the automatic marker_stroke they are drawn in the
series' colour (see DELIBERATE DIFFERENCES). Custom draws `marker_outline` (points around 0, 0 in
multiples of the marker size). rendering::draw_marker / draw_markers draw them for a series of
your own.

TRACKER FORMAT STRINGS are .NET composite formats ({index[,alignment][:format]}); the default per
series is the constant beside it (DEFAULT_TRACKER_FORMAT_STRING, BAR_SERIES_DEFAULT_..., ...).
Some series also take NAMED placeholders for their items' members ({X}, {Y}, {Value}, {Error} ...;
each series' doc comment lists them).


ANNOTATIONS
===========
All annotations are in `codebrix_plotter::annotations` and implement the trait `Annotation`. They
are drawn in data coordinates through their axes (x_axis_key / y_axis_key; empty = the default
axes), so they pan and zoom with the plot.

AnnotationCommon (every annotation): layer (AnnotationLayer::BelowAxes | BelowSeries |
AboveSeries, the default), x_axis_key, y_axis_key, clip_by_x_axis / clip_by_y_axis (true: clipped
to that axis' range; false: not - still clipped to the model's area), and PlotElementCommon.
The family bases, each dereferencing to the one before (so `arrow.text` and `line.color` work):
  TextualAnnotationCommon: text, text_position (DataPoint; its meaning depends on the type),
  text_horizontal_alignment, text_vertical_alignment, text_rotation (degrees).
  PathAnnotationCommon (line, function, polyline): color (blue), line_style (Dash), line_join,
  stroke_thickness (1), minimum_x / maximum_x / minimum_y / maximum_y (limits), text_margin (12),
  text_padding, text_line_position (1: the far end; 0 the start), text_orientation
  (AnnotationTextOrientation::AlongLine | Horizontal | Vertical), border_padding,
  border_background, border_stroke, border_stroke_thickness, minimum_segment_length.
  ShapeAnnotationCommon (rectangle, ellipse, polygon, point): fill (light blue), stroke (black),
  stroke_thickness (0).

    TextAnnotation      new(text, position): background, stroke (black), stroke_thickness (1),
                        offset (ScreenVector), padding (4 each side); a black 1-pixel box by
                        default (as .NET; stroke_thickness 0 for none)
    LineAnnotation      horizontal(y), vertical(x), linear(slope, intercept); annotation_type
                        (LineAnnotationType; C# Type), x, y, slope, intercept
    FunctionAnnotation  new(FunctionAnnotationType::EquationX | EquationY, f); EquationX draws
                        y = f(x) across the x axis, EquationY x = f(y); resolution (400)
    PolylineAnnotation  from_points(iter): points, interpolation_algorithm (smoothing)
    ArrowAnnotation     new(start, end) or by_direction(end, ScreenVector): color (blue),
                        head_length (10), head_width (3), veeness, stroke_thickness (2),
                        line_style, line_join
    RectangleAnnotation new(min_x, max_x, min_y, max_y): an infinite (or NaN) bound is the axis'
                        end (a vertical band: NEG_INFINITY..INFINITY in y)
    EllipseAnnotation   new(x, y, width, height) (centre and size in data units)
    PolygonAnnotation   from_points(iter): points, line_style, line_join
    PointAnnotation     new(x, y): size (4), marker_type (C# Shape; Circle), custom_outline,
                        text_margin
    ImageAnnotation     new(image, x, y) with PlotLength positions: offset_x / offset_y, width /
                        height (NaN = the picture's size), horizontal / vertical alignment,
                        opacity, interpolate. PlotLength::new(value, PlotLengthUnit::Data |
                        ScreenUnits | RelativeToViewport | RelativeToPlotArea); an image in screen
                        or relative units is not clipped

    let mut limit = LineAnnotation::horizontal(0.8);
    limit.text = "limit".into(); // the text members come through Deref (Path -> Textual)
    limit.color = PlotterColors::RED;
    limit.line_style = LineStyle::Solid;
    model.annotations.push(limit);

    let mut band = RectangleAnnotation::new(2.0, 4.0, f64::NEG_INFINITY, f64::INFINITY); // infinite = the axis' end
    band.fill = PlotterColor::from_argb(40, 30, 144, 255);
    band.layer = AnnotationLayer::BelowSeries;
    model.annotations.push(band);

    model.annotations.push(TextAnnotation::new("peak", DataPoint::new(1.57, 1.0)));

    let mut arrow = ArrowAnnotation::new(DataPoint::new(3.0, -0.5), DataPoint::new(4.71, -1.0));
    arrow.text = "minimum".into();
    model.annotations.push(arrow);

    // EquationX draws y = f(x) across the x axis' range.
    model.annotations.push(FunctionAnnotation::new(FunctionAnnotationType::EquationX, |x| 0.1 * x));

PICTURES (ImageAnnotation, and any context's draw_image) are PlotterImage values: decoded RGBA
pixels, straight alpha, shared between clones (PlotterImage::from_rgba(width, height, pixels) ->
Result). Decode a PNG or JPEG file with codebrix-webgpu's decode_png / decode_jpeg (the library
has no codecs of its own):

    let picture = PlotterImage::from_rgba(width, height, rgba)?; // decoded pixels, straight alpha
    let mut logo = ImageAnnotation::new(
        picture,
        PlotLength::new(1.0, PlotLengthUnit::RelativeToPlotArea),
        PlotLength::new(0.0, PlotLengthUnit::RelativeToPlotArea),
    );
    logo.horizontal_alignment = HorizontalAlignment::Right;
    logo.vertical_alignment = VerticalAlignment::Top;
    logo.opacity = 0.6;

Text annotations draw their text as math text (x^{2}); path and shape annotations draw it plain
(as .NET).


LEGENDS
=======
`codebrix_plotter::legends`: Legend (the one legend type, C# Legend) implements the trait
LegendBase; a model shows each legend in `model.legends` while `model.is_legend_visible`. A series
belongs to every legend whose `key` EQUALS its `legend_key` (empty matches only empty); a series
with render_in_legend false or an empty title takes no entry.

Legend::new(position, placement); the members (LegendBaseCommon, C# defaults): key, legend_title,
legend_font, legend_title_font, is_legend_visible (true), allow_use_full_extent,
show_invisible_series (true), legend_position (LegendPosition::TopLeft | TopCenter | TopRight |
BottomLeft | BottomCenter | BottomRight | LeftTop | LeftMiddle | LeftBottom | RightTop (default) |
RightMiddle | RightBottom), legend_placement (Inside (default) | Outside: space is taken from the
plot), legend_orientation (Vertical | Horizontal; a side position lays out vertically),
legend_item_order (Normal | Reverse), legend_symbol_placement (Left | Right), legend_item_alignment,
legend_background, legend_border, legend_text_color, legend_title_color, legend_border_thickness
(1), legend_padding (8), legend_margin (8), legend_item_spacing (24), legend_line_spacing,
legend_column_spacing (8), legend_symbol_length (16), legend_symbol_margin (4), legend_font_size,
legend_font_weight, legend_title_font_size, legend_title_font_weight (700), legend_max_width,
legend_max_height; Legend adds group_name_font, group_name_font_size, group_name_font_weight,
series_invisible_text_color. Series of one `series_group_name` are listed under that name.
Legend text uses the legend's font, size and colour (not the series' own font). A hit test on a
legend entry answers the legend with `item` = that series' index in model.series (TRACKER,
HIT-TESTING AND SELECTION).

    let mut legend = Legend::new(LegendPosition::BottomCenter, LegendPlacement::Outside);
    legend.legend_orientation = LegendOrientation::Horizontal;
    legend.legend_title = "Probes".into();
    legend.legend_background = PlotterColor::from_argb(200, 255, 255, 255);
    legend.legend_border = PlotterColors::GRAY;
    model.legends.push(legend); // every series with an empty legend_key belongs to it

legends::legend_layout (available_legend_size, legend_rectangle, actual_orientation) is the
arithmetic a legend of your own can reuse; it sets its area with set_legend_area / set_legend_size.


VALUE TYPES, COLOURS, PALETTES AND STYLES
=========================================
Crate root, all Copy unless said:
    DataPoint { x, y }            data coordinates; DataPoint::UNDEFINED (NaN), is_defined()
    DataVector { x, y }           length(), is_defined()
    ScreenPoint { x, y }          screen units; distance_to(p), is_undefined()
    ScreenVector { x, y }         length(), normalized()
    PlotterRect { left, top, width, height }   new (a negative size becomes 0), create(x0, y0, x1,
                                  y1), from_points, right(), bottom(), center(), contains(x, y),
                                  contains_point(p), inflate, deflate(thickness), intersect, offset,
                                  clip, PlotterRect::EVERYTHING
    PlotterSize { width, height } EMPTY, include, rotated_bounds(angle)
    PlotterThickness { left, top, right, bottom }   uniform(t), new(l, t, r, b)
    PlotLength { value, unit }    PlotLengthUnit::Data | ScreenUnits | RelativeToViewport |
                                  RelativeToPlotArea
    DataRange { minimum, maximum } contains(v), intersects_with(r)
    HorizontalAlignment (Left | Center | Right), VerticalAlignment (Top | Middle | Bottom),
    EdgeRenderingMode (Automatic | Adaptive | PreferSharpness | PreferSpeed |
    PreferGeometricAccuracy), PlotType, TitleHorizontalAlignment, SelectionMode, CursorType,
    FontWeights::NORMAL (400) / BOLD (700)

PlotterColor { a, r, g, b } - straight-alpha sRGB bytes. Constructors: from_rgb, from_argb (alpha
first, as C#), from_a_color, from_uint32 (0xAARRGGBB), from_hsv(h, s, v) / from_hsv_array, parse
("#RGB", "#RRGGBB", "#AARRGGBB", "r,g,b", "a,r,g,b", "none", and the colour names) -> Result.
Helpers (the C# extension methods, as methods): interpolate(c1, c2, t), change_intensity,
change_saturation, change_opacity, complementary, to_hsv, to_uint, to_byte_string,
get_color_name, color_difference, hue_difference, to_rgba32; is_undefined(), is_automatic(),
is_invisible() (alpha 0: nothing is drawn), is_visible(), get_actual_color(default).
THE SENTINELS: PlotterColors::UNDEFINED ("none": no fill, no stroke) and PlotterColors::AUTOMATIC
("take it from the model's colour cycle" for a series, "the text colour" for a text). The named
colours are PlotterColors::STEEL_BLUE, ::CRIMSON, ... (SCREAMING_SNAKE forms of the C# names).

    let a = PlotterColor::from_rgb(30, 144, 255);
    let b = PlotterColor::parse("#80FF0000")?; // #AARRGGBB; also #RGB, #RRGGBB, "r,g,b", names
    let mid = PlotterColor::interpolate(a, b, 0.5);
    let see_through = a.change_opacity(0.5);

TRANSLUCENT COLOURS BLEND IN LINEAR LIGHT. The canvas host of the WebGpu family blends in linear
light (its documented convention), so a see-through fill over white looks paler than the same
colour blended the way the .NET library's renderer does (in sRGB values): argb(60, 255, 215, 0)
over white is (255, 246, 227) here and (255, 246, 195) in the .NET pictures. Every partly
transparent colour shows it (area fills, sized scatter points, legend and annotation backgrounds);
the PNG output blends the same way; an SVG viewer blends as it does. Give a fill more alpha (or an
opaque lighter colour) where a match matters.

PlotterPalette { colors } and PlotterPalettes (each `(number_of_colors)` unless said):
black_white_red, blue_white_red, cool, gray, hot, hue, hue_distinct, jet, rainbow, viridis,
inferno, magma, plasma, cividis; blue_white_red31(), hot64(), hue64(). PlotterPalette::new(colors),
PlotterPalette::interpolate(size, &stops), palette.reverse(). The perceptual maps (viridis,
inferno, magma, plasma, cividis) come from the colorous crate: viridis to plasma within a step or
two of the .NET values per channel; CIVIDIS is a fitted curve there and differs more (several
steps; by eye, close).

    PlotterPalettes::viridis(256)
    PlotterPalettes::jet(64).reverse()
    PlotterPalette::interpolate(100, &[PlotterColors::NAVY, PlotterColors::WHITE, PlotterColors::DARK_RED])

PlotterPen { color, thickness, line_style, line_join, dash_array }: PlotterPen::new(..),
PlotterPen::create(..) -> Option (None for an invisible pen), actual_dash_array().
LineStyle: Solid | Dash | Dot | DashDot | DashDashDot | DashDotDot | DashDashDotDot | LongDash |
LongDashDot | LongDashDotDot | None | Automatic (dash_array() gives the pattern, in multiples of
the thickness). LineJoin: Miter | Round | Bevel. MarkerType: see SERIES.


FORMAT STRINGS
==============
.NET format strings are kept - axis string_format, label_format_string, tracker_format_string,
title_format_string - and translated by the library itself under the INVARIANT culture (there is
no Culture: `.` decimal point, `,` group separator). A string it cannot translate is an ERROR that
names it (reported through get_last_plot_error; the plot is still drawn), never a guess; a
label_formatter closure is the full escape. `codebrix_plotter::utilities`:

    format_number(v, fmt)          the standard formats F N E G P R (either case, with a precision)
                                   and custom formats (0 # . , % ‰ E+0 'literal' \x and ;sections),
                                   with .NET's rounding. REFUSED: C (currency - it depends on a
                                   culture), D X B (integer formats, which .NET refuses for a
                                   double too), unknown letters
    format_date_time(PrimitiveDateTime, fmt), format_offset_date_time(OffsetDateTime, fmt)
                                   custom (d dd ddd dddd M MM MMM MMMM y.. h hh H HH m mm s ss
                                   f.. F.. t tt g K z zz zzz : / 'text' \c %c) and standard
                                   (d D f F g G m M o O r R s t T u U y Y) date formats. REFUSED:
                                   what .NET refuses (an unknown single letter, a lone % or \, an
                                   unclosed quote, more than seven f), and z / zz / zzz on a date
                                   without an offset (format an OffsetDateTime)
    format_time_span(Duration, fmt) c t T g G and custom (d.. h hh m mm s ss f.. F.. 'text' \c
                                   %c); as in .NET every other character - ':' and '.' too - must
                                   be quoted or escaped (the time-span AXIS escapes them itself)
    format_composite(fmt, &[&arg]) {index[,alignment][:format]}, {{ and }}; numbers, strings,
                                   dates and durations are FormatArguments

    assert_eq!(format_number(1234.5678, "N2")?, "1,234.57");
    assert_eq!(format_number(0.125, "0.00")?, "0.13");
    assert_eq!(format_date_time(datetime!(2026-03-04 05:06:07), "yyyy-MM-dd HH:mm")?, "2026-03-04 05:06");
    assert_eq!(format_time_span(Duration::seconds(3725), "hh\\:mm\\:ss")?, "01:02:05");
    assert_eq!(format_composite("{0}: {1:0.0} °C", &[&"Probe", &21.456])?, "Probe: 21.5 °C");
    assert!(format_number(5.0, "C2").is_err()); // currency depends on a culture: refused, with a message

The date axis' DEFAULT formats per interval type are .NET's
(DateTimeIntervalType::default_string_format). utilities also has the date conversions
(date_time_to_double ...), FractionHelper, the contour tracer, ValueGrid and the helper utilities
of the .NET library that make sense in Rust (ArrayBuilder, ArrayExtensions, ScreenPointHelper,
StringHelper, Helpers).


RENDERING
=========
`codebrix_plotter::rendering`. Everything the library draws goes through ONE trait.

THE RenderContext TRAIT (C# IRenderContext; members, order and arguments are C#'s; slices for
lists): draw_ellipse(s), draw_line (a polyline), draw_line_segments (pairs of points),
draw_polygon(s), draw_rectangle(s), draw_text(p, text, fill, font_family, size, weight, rotation,
h_align, v_align, max_size), measure_text(text, family, size, weight) -> PlotterSize,
draw_image(image, src rect, dest rect, opacity, interpolate), set_tool_tip, push_clip / pop_clip /
clip_count, clean_up, renders_to_screen, take_error. The conventions: screen units (CSS pixels);
an INVISIBLE colour (alpha 0, the sentinels included) = no fill / no stroke; dash arrays in
MULTIPLES OF THE THICKNESS (None = solid); a font family of None = the registry's first font;
text rotation in degrees clockwise about the anchor (alignment first); drawing returns nothing -
a context that cannot do something keeps the first error for take_error(), which the model
reports as its last plot error. The batch methods (draw_ellipses ...) have default bodies.

THE IMPLEMENTATIONS
  WebGpuRenderContext (the live plot's and the PNG output's): turns every call into kurbo shapes
  and peniko brushes in an Animation `VectorScene`, in device pixels. new(fonts) /
  with_measurer(measurer); begin(pixel_ratio) before a plot is drawn into it; scene() to draw;
  stats() (WebGpuRenderStats: fills, strokes, sharp_strokes, texts, coverage_texts, images,
  clips, culled, solid_for_too_many_dashes, points); set_visible_area; set_text_rendering /
  text_rendering (COVERAGE TEXT by default: TEXT RENDERING). EDGES: PreferSharpness and
  PreferSpeed (and Adaptive for shapes of horizontal and vertical edges only) SNAP to device pixels and draw a
  FIXED-WIDTH stroke a whole number of device pixels wide (a 1-unit gridline is one crisp pixel on
  any screen; a thin sharp fill keeps at least one device pixel); Automatic and
  PreferGeometricAccuracy draw the exact geometry, anti-aliased. Text is laid out once per text,
  size and font and kept; pictures are uploaded once per pixel buffer. Keep ONE context per plot.
  A safety net bounds geometry far off screen (a dashed stroke that would exceed
  MAX_DASHES_PER_STROKE dashes is drawn solid).
  FontTextMeasurer: measures with the same FontRegistry the context draws with (so what is
  measured is what is drawn; Roboto at 12 px is 14.0625 high, as in .NET); keeps measured sizes;
  new(fonts), with_resolver(fonts, resolver), measure_text(..) -> Result, resolve_family(..),
  fonts(), measurements().
  SvgRenderContext (behind SvgExporter, OUTPUT): writes an SVG document.
  RecordingRenderContext: lists every call (`calls: Vec<DrawCall>`, texts(), lines(), measured,
  record_tool_tips) and measures text as 0.6 x 1.2 of the size (SimpleTextMeasurer): the context
  for tests of your own elements and models, on the host.
  ClippingRenderContext and the module `rendering::clipping`: PlotModel::render draws through
  one, so geometry far outside the view is cut before it reaches the context (draw_line_clipped,
  draw_polygon_clipped, ClipBuffers, inflated_clip for code that draws outside model.render).

    let mut rc = RecordingRenderContext::new(); // lists every draw call; measures 0.6 x 1.2 of the size
    model.render(&mut rc, PlotterRect::new(0.0, 0.0, 400.0, 300.0));
    let texts: Vec<String> = rc.texts().into_iter().map(str::to_string).collect();

HELPERS for elements of your own: draw_line_pen, draw_line_segments_pen, fill_rectangle,
draw_rectangle_thickness, draw_circle, reduce_points, draw_marker / draw_markers (MarkerStyle,
MarkerSizes, MarkerBuffers).

MATH TEXT (C# MathRenderingExtensions). `x^{2}` is a superscript and `H_{2}O` a subscript; the
BRACES ARE REQUIRED (`x^2` stays literal); braces do not nest; there is no escape. Scripts are
drawn at 0.62 of the size. The model's title and subtitle, axis titles and labels (every axis),
legend titles, group names and entries, and text annotations are drawn as math text; path and
shape annotations, series labels, heat-map and contour labels and the tracker are plain. In your
own element call draw_math_text / measure_math_text with draw_text's arguments, the context first
(they turn the markup into plain draw_text calls, so every context shows it):

    draw_math_text(rc, ScreenPoint::new(10.0, 10.0), "r^{2} = 0.97", PlotterColor::from_rgb(0, 0, 0), None, 12.0, 400.0, 0.0, HorizontalAlignment::Left, VerticalAlignment::Top, None);

  Titles, axis titles, labels and text-annotation boxes are MEASURED as the plain markup string
  (as .NET does), so a box around "x^{2}" is a little wider than its text.

THE HAND-DRAWN STYLE (C# XkcdRenderingDecorator): lines, polygons, rectangles and ellipses drawn
wobbly, through the Animation crate's sketched paths; the wobble is seeded per shape from its
geometry, so a still plot never shimmers.

    model.use_hand_drawn_style(XkcdRenderingOptions { distortion_factor: 5.0, ..Default::default() });

  XkcdRenderingOptions: distortion_factor (7), interpolation_distance (10), font_family (None:
  the fonts are left as they are - register a hand-written font and name it to change them),
  thickness_scale (2), seed, passes. XkcdRenderingDecorator::decorator(options) gives the hook
  itself; XkcdRenderingDecorator::new(rc) / with_options(rc, options) wrap a context.
  BOUNDED WORK: the decorator keeps its own clip stack and cuts every shape to the clip (grown by
  the clipping margin) BEFORE sketching it, so a rectangle or ellipse zoomed far in costs what can
  be seen of it; with no clip pushed it cuts to +-1,000,000 units. The sketch is capped:
  XkcdRenderingDecorator::MAX_SKETCH_SAMPLES_PER_SHAPE samples a shape (a long one gets longer
  wobbles) and MAX_SKETCH_SAMPLES_PER_FRAME between two clean_up calls (each shape takes at most a
  quarter of what is left, so a frame of very many long shapes thins out gracefully). A shape
  whose own corners alone exceed its share - a dense zigzag of thousands of points - is drawn as
  it is (its own points, thicker, unroughened): a 20,000-point zigzag costs its 20,000 points.

A DECORATOR OF YOUR OWN (C# RenderingDecorator): `model.rendering_decorator = Some(decorator)`,
a `RenderingDecorator` = `Rc<dyn for<'a> Fn(&'a mut dyn RenderContext) -> Box<dyn RenderContext +
'a>>`: the model wraps the context it is drawn into. A decorator implements RenderContext and
passes on what it does not change (the required members: draw_ellipse, draw_line,
draw_line_segments, draw_polygon, draw_rectangle, draw_text, measure_text, draw_image, push_clip,
pop_clip, clip_count; pass take_error on too):

    pub fn grey_decorator() -> RenderingDecorator {
        // A decorator wraps the context the plot is drawn into (C# RenderingDecorator).
        Rc::new(|inner: &mut dyn RenderContext| Box::new(GreyText { inner }) as Box<dyn RenderContext + '_>)
    }

    /// Draws every text in grey and passes everything else on.
    struct GreyText<'a> {
        inner: &'a mut dyn RenderContext,
    }

    impl RenderContext for GreyText<'_> {
        fn draw_ellipse(&mut self, e: PlotterRect, fill: PlotterColor, stroke: PlotterColor, t: f64, m: EdgeRenderingMode) {
            self.inner.draw_ellipse(e, fill, stroke, t, m)
        }
        fn draw_line(&mut self, p: &[ScreenPoint], stroke: PlotterColor, t: f64, m: EdgeRenderingMode, dashes: Option<&[f64]>, j: LineJoin) {
            self.inner.draw_line(p, stroke, t, m, dashes, j)
        }
        fn draw_line_segments(&mut self, p: &[ScreenPoint], stroke: PlotterColor, t: f64, m: EdgeRenderingMode, dashes: Option<&[f64]>, j: LineJoin) {
            self.inner.draw_line_segments(p, stroke, t, m, dashes, j)
        }
        fn draw_polygon(&mut self, p: &[ScreenPoint], fill: PlotterColor, stroke: PlotterColor, t: f64, m: EdgeRenderingMode, dashes: Option<&[f64]>, j: LineJoin) {
            self.inner.draw_polygon(p, fill, stroke, t, m, dashes, j)
        }
        fn draw_rectangle(&mut self, r: PlotterRect, fill: PlotterColor, stroke: PlotterColor, t: f64, m: EdgeRenderingMode) {
            self.inner.draw_rectangle(r, fill, stroke, t, m)
        }
        fn draw_text(&mut self, p: ScreenPoint, text: &str, _fill: PlotterColor, family: Option<&str>, size: f64, weight: f64, rotation: f64, ha: HorizontalAlignment, va: VerticalAlignment, max: Option<PlotterSize>) {
            self.inner.draw_text(p, text, PlotterColor::from_rgb(110, 110, 110), family, size, weight, rotation, ha, va, max)
        }
        fn measure_text(&mut self, text: &str, family: Option<&str>, size: f64, weight: f64) -> PlotterSize {
            self.inner.measure_text(text, family, size, weight)
        }
        fn draw_image(&mut self, s: &PlotterImage, sx: f64, sy: f64, sw: f64, sh: f64, dx: f64, dy: f64, dw: f64, dh: f64, o: f64, i: bool) {
            self.inner.draw_image(s, sx, sy, sw, sh, dx, dy, dw, dh, o, i)
        }
        fn push_clip(&mut self, r: PlotterRect) {
            self.inner.push_clip(r)
        }
        fn pop_clip(&mut self) {
            self.inner.pop_clip()
        }
        fn clip_count(&self) -> usize {
            self.inner.clip_count()
        }
        fn take_error(&mut self) -> Option<codebrix_plotter::PlotterError> {
            self.inner.take_error()
        }
    }

A CONTEXT OF YOUR OWN (another drawing target - a canvas 2D context, a PDF writer of your own,
a test): implement RenderContext the same way; `model.render(&mut yours, rect)` draws through it.
Its measure_text must measure what its draw_text draws: every layout decision is made with it.


THE VIEW: PlotCanvas, PlotLayer, SharedPlotModel
================================================
`codebrix_plotter::browser` and SharedPlotModel at the root.

SharedPlotModel (C#'s model / IPlotView pair) - the one model a view and the application both
hold: a cheap handle (clones are the SAME model) around a RefCell<PlotModel>.
    SharedPlotModel::new(model) (or `model.into()`)
    update(|m| ..) -> R        change it (mutable borrow for the closure)
    read(|m| ..) -> R          read it
    borrow() / borrow_mut()    RefCell borrows
    try_update / try_read / try_borrow / try_borrow_mut   the same, never panicking (below)
    invalidate_plot(update_data)   THE .NET RULE: nothing watches the model; after a change call
                               it - true when the DATA changed, false for the look or layout. It
                               marks the model and asks the views for a frame; the view runs
                               model.update(..) once before it draws, for any number of calls.
    is_invalidated(), take_invalidation(), update_if_invalidated() (what a view of your own calls
    before it draws), add_redraw_request / remove_redraw_request (RedrawToken: several views of
    one model), redraw_request_count() (one per view that shows the model), ptr_eq(a, b); `==`
    compares by identity too (PartialEq = ptr_eq), so a handle is a Dioxus component property:
    `#[component] fn Chart(model: SharedPlotModel) -> Element`

    pub fn add_point(shared: &SharedPlotModel, x: f64, y: f64) {
        shared.update(|m| {
            if let Some(line) = m.series.get_as_mut::<LineSeries>(0) {
                line.points.push(DataPoint::new(x, y));
            }
        });
        shared.invalidate_plot(true); // true: the data changed; false: only the look or layout
    }

THE RULE FOR CLOSURES THAT TOUCH THEIR OWN MODEL. While the model is drawn (or updated, or inside
`update`), it is mutably borrowed. A closure the model calls during that time - a label formatter,
a filter, a rendering decorator, a function series' function, your own series' code - must NOT
reach the model through its SharedPlotModel with read / update / borrow / borrow_mut: they PANIC
then (with a message naming the try_ methods), which aborts the page. Use try_read / try_update /
try_borrow / try_borrow_mut there (None / Err while it is busy), or give the closure what it needs
by value. invalidate_plot never borrows, so it may be called from anywhere.

    let handle = shared.clone();
    let formatter = Rc::new(move |v: f64| {
        // runs INSIDE the model while it is drawn: read() would panic here; try_read gives None
        let unit = handle.try_read(|m| m.subtitle.clone()).unwrap_or_default();
        format!("{v:.1} {unit}")
    });
    shared.update(|m| {
        if let Some(y) = m.axes.get_mut(1) {
            y.common_mut().label_formatter = Some(formatter);
        }
    });
    shared.invalidate_plot(false);

PlotCanvas - THE COMPONENT: a WebGpuCanvas with one PlotLayer, a controller and the input
wiring, inside its own WebGpuBoundary (no WebGPU: the family's "WebGPU is not available" message).
Its properties (PlotCanvasProps):
    model: SharedPlotModel        required; a different handle replaces the shown model
    fonts: FontRegistry           required; register fonts BEFORE the plot shows (or invalidate)
    controller: Option<Rc<RefCell<PlotController>>>   default PlotController::new() (the web
                                  table); share it to change bindings at any time
    display_only: bool            a still plot: no controller, no input, the page keeps the wheel
    on_tracker: Option<EventHandler<Option<TrackerHitResult>>>   the tracker's hit as it shows or
                                  moves, None when it hides - also when a new model hides it (it
                                  is drawn in the canvas either way)
    leave_wheel_to_page: bool     true: the plain wheel scrolls the page; Ctrl + wheel, a pinch
                                  and the keys zoom (default false: the wheel over the plot zooms)
    layer: Option<PlotLayer>      a layer you built (own looks, a measurer with a resolver); model,
                                  fonts and controller are then the layer's
    on_layer: Option<EventHandler<PlotLayer>>   the layer, once (export, stats, the tracker)
    clock: Option<CanvasClock>    the application's clock to drive the plot's animation (default:
                                  a clock of the canvas' own, run only while something animates)
    layers_below, layers_above: Vec<RendererHandle>   layers of your own drawn below / above the
                                  plot (an Animation session, a 3D scene behind it); the canvas's
                                  list is below, the plot, above; each gets the canvas's input too
    class                         THE SIZE: the classes of the element around the canvas (the
                                  canvas fills it)
    id, label (the accessible name, default "Plot": say what it shows), unavailable_class
    pending: Option<Element>      what stands in the plot's place while the browser has not answered
                                  whether it has WebGPU (default: nothing). For a page that is
                                  prepared as HTML: BROWSER SPECIFICS, prerendered pages
`fonts`, `controller`, `display_only`, `layer`, `layers_below`, `layers_above` and `clock` are
taken at the FIRST render. The canvas IDLES:
its clock stays paused and a frame is drawn only when something changed (an invalidation, a
resize, input; the canvas's own clock runs only while one of the model's animations runs). The model's `background` is the canvas background (Undefined: the page shows
through).

    #[component]
    pub fn InteractivePlot(fonts: FontRegistry) -> Element {
        let model = use_hook(|| SharedPlotModel::new(readings_model()));
        let controller = use_hook(|| Rc::new(RefCell::new(PlotController::new()))); // the web table
        let mut tracked = use_signal(|| Option::<TrackerHitResult>::None);
        let desktop = {
            let controller = controller.clone();
            move |_| controller.borrow_mut().bind_desktop_defaults() // the .NET table, at any time
        };
        let text = tracked().map(|hit| hit.text).unwrap_or_default();
        rsx! {
            button { onclick: desktop, "Desktop bindings" }
            PlotCanvas {
                model: model.clone(),
                fonts,
                controller: controller.clone(),
                leave_wheel_to_page: true,                 // the plain wheel scrolls the page; Ctrl + wheel zooms
                on_tracker: move |hit| tracked.set(hit),   // also drawn in the canvas
                label: "Temperature over the last hour",
                class: "h-[500px] w-[800px]",
            }
            p { "{text}" }
        }
    }

  A still plot:

    rsx! { PlotCanvas { model: model.clone(), fonts, display_only: true, class: "h-12 w-48" } }

PlotLayer - a layer of the codebrix-webgpu canvas host that draws a SharedPlotModel into a
rectangle of a canvas (the whole canvas by default). Use it to put SEVERAL PLOTS ON ONE CANVAS, or
a plot beside other layers (an Animation session over or under it, a 3D scene of the Graphics
package behind it - give the canvas `transparent: true` and order the layers in CanvasLayers).
    PlotLayer::new(model, fonts)                  a still picture
    PlotLayer::interactive(model, fonts, controller)
    PlotLayer::with_measurer(model, measurer)     fonts through a FontTextMeasurer (a resolver)
    handle() -> RendererHandle (for CanvasLayers), attach(&layers) (every invalidate_plot of the
    model then asks THAT canvas for a frame - needed for an idling canvas), detach(),
    detach_from(&layers), is_attached()
    set_area(Some(rect)) (CSS pixels of the canvas), client_area(), set_model, model(),
    set_controller / set_shared_controller / controller(), set_keyboard / has_keyboard,
    set_leave_wheel_to_page, set_tracker_look / set_zoom_rectangle_look,
    set_tracker_callback(callback) (the hit as it shows or moves, None when it hides - also when
    set_model / set_controller hide it), set_cursor_handler, set_clipboard_handler, tracker(),
    zoom_rectangle(), cursor(), stats() (PlotLayerStats: frames_drawn, scenes_built,
    overlays_built, inputs, inputs_handled), scene_stats(), last_render_stats() (the Animation
    renderer's RenderStats for the plot's scene at the last frame drawn: draws, culled, cache hits
    and misses, vertices, passes, CPU time; None before the first frame), last_plot_error(),
    uses_content_sized_targets() (true for a layer with an area of its own: its renderer sizes
    its internal targets to the plot's drawing; one that fills the canvas uses canvas-sized ones),
    canvas_settings() and keeps_button_from_browser(button) (for a canvas of your own, below),
    invalidate() (rebuild for a change the model does not know:
    fonts registered, a look changed), pointer_left() (call it from the element's pointerleave
    when you host the layer yourself), handle_input(&CanvasInput) (to drive it in a test)
  WHEN IT DRAWS: it keeps the scene it last built and submits it again each frame; it builds a new
  one only after an invalidation of the model, a change of its rectangle or pixel ratio, or
  invalidate(). The tracker and zoom rectangle are a second small scene over the plot.
  INPUT: only the events on its own rectangle (a press inside owns that pointer until release).
  KEYBOARD: a layer that fills its canvas has it from the start; a layer with an area of its own
  gets it at the first press on it (so a key acts on one plot of several).
  LIFETIME: keep a PlotLayer handle while the plot is shown (PlotCanvas does); when the last of
  your handles drops, the layer detaches itself.
  COST: each layer has its own renderer (and a small one for the tracker). A layer with an area
  sizes the renderer's internal targets to its drawing (so four quarter-canvas plots hold about
  one canvas of targets); a layer that fills the canvas keeps canvas-sized targets.

    /// Two plots side by side on ONE canvas (a 1000 x 400 CSS-pixel element), each with its own controller.
    #[component]
    pub fn TwoPlots(fonts: FontRegistry) -> Element {
        rsx! {
            WebGpuBoundary {
                fallback: move |reason: GpuUnavailable| rsx! { WebGpuUnavailable { reason } },
                TwoPlotsOnGpu { fonts }
            }
        }
    }

    #[component]
    fn TwoPlotsOnGpu(fonts: FontRegistry) -> Element {
        let gpu = use_gpu(); // inside the boundary: the page's GPU context
        let plots = use_hook(|| {
            let a = PlotLayer::interactive(SharedPlotModel::new(pressure_model()), fonts.clone(), PlotController::new());
            let b = PlotLayer::interactive(SharedPlotModel::new(flow_model()), fonts.clone(), PlotController::new());
            a.set_area(Some(PlotterRect::new(0.0, 0.0, 500.0, 400.0)));   // CSS pixels of the canvas
            b.set_area(Some(PlotterRect::new(500.0, 0.0, 500.0, 400.0)));
            (a, b)
        });
        let layers = use_hook(|| {
            let layers = CanvasLayers::new(vec![plots.0.handle(), plots.1.handle()]);
            plots.0.attach(&layers); // every invalidate_plot of a model now asks this canvas for a frame
            plots.1.attach(&layers);
            layers
        });
        let clock = use_hook(|| {
            let clock = CanvasClock::new();
            clock.pause(); // with idle_when_paused: a still plot draws nothing per frame
            clock
        });
        rsx! {
            div { class: "h-[400px] w-[1000px]",
                WebGpuCanvas {
                    context: gpu,
                    layers: layers.clone(),
                    clock: clock.clone(),
                    transparent: true,
                    idle_when_paused: true,
                    suppress_context_menu: false, // the web bindings leave the right button to the browser
                    label: "Two plots",
                }
            }
        }
    }

  (codebrix_webgpu::{use_gpu, CanvasClock, CanvasLayers, GpuUnavailable, WebGpuBoundary,
  WebGpuCanvas, WebGpuUnavailable}; the WebGpu package's AGENT-README documents the canvas host.)
  A canvas of your own gets what PlotCanvas does through small helpers on the layer:
  layer.canvas_settings() -> PlotCanvasSettings { interactive, suppress_context_menu,
  idle_when_paused } (the WebGpuCanvas properties PlotCanvas would set - taken once by the canvas
  host), and, on the element around the canvas: `oncontextmenu: move |e|
  layer.handle_context_menu(&e)` (the browser keeps its menu unless the controller binds the right
  button, decided per right-click - then give the canvas `suppress_context_menu: false`, as above)
  and `onmousedown` / `onmouseup: move |e| layer.handle_extra_button(&e)` (Back / Forward kept from
  the browser only while the extra buttons are bound). The pointerleave call and the cursor
  handler stay yours. Use PlotCanvas unless you need the canvas (its layers_below / layers_above
  put layers of your own around the plot without one).

THE TRACKER AND ZOOM-RECTANGLE LOOKS are drawn in the canvas: draw_default_tracker (cross-hair
lines across the series' area, a ring on the point, the text in a light box) and
draw_default_zoom_rectangle, or your own (TrackerLook = Rc<dyn Fn(&mut dyn RenderContext,
&TrackerHitResult, &OverlayContext)>; OverlayContext: client_area, plot_area, font, font_size,
text_color, font_family()):

    layer.set_tracker_look(Some(Rc::new(|rc: &mut dyn RenderContext, hit, ctx| {
        // A marker ring of our own, then the default box and lines.
        let p = hit.position;
        rc.draw_ellipse(PlotterRect::new(p.x - 8.0, p.y - 8.0, 16.0, 16.0), PlotterColors::UNDEFINED, PlotterColor::from_rgb(220, 20, 60), 2.0, EdgeRenderingMode::Automatic);
        draw_default_tracker(rc, hit, ctx);
    })));

  An application that wants an HTML tooltip of its own takes the hit from PlotCanvas's on_tracker
  (PlotLayer::set_tracker_callback) and sets a look that draws nothing; the library ships no HTML
  widget.

THE PlotView TRAIT (C# IPlotView) - for hosting a model your own way (another canvas, a test):
actual_model() and client_area() are required; invalidate_plot, show_tracker / hide_tracker,
show_zoom_rectangle / hide_zoom_rectangle, set_cursor_type, set_clipboard_text have defaults. The
controller acts on a view: `controller.handle_mouse_down(&mut view, &mut args)` (INPUT). Such a
host calls `model.update_if_invalidated()` and renders the model into a WebGpuRenderContext (or
any context) when it draws.

CURSORS map to CSS cursors on the canvas (css_cursor: Default "default", Pan "grabbing",
ZoomRectangle "crosshair", ZoomHorizontal "ew-resize", ZoomVertical "ns-resize"). THE CLIPBOARD:
PlotView::set_clipboard_text on the plot layer writes through navigator.clipboard by default (a
clipboard handler replaces that); the browser may refuse (no user gesture, an insecure page):
browser::last_clipboard_error() then says why. No command of the library writes the clipboard.


INPUT: THE CONTROLLER, BINDINGS AND COMMANDS
============================================
The input model is browser-free (crate root; modules `input` and `controller`): event arguments,
gestures, commands, PlotController with its bindings, manipulators. The plot layer translates the
canvas's pointer, wheel and key events into these arguments and hands them to its controller;
everything else - what each gesture does - is the controller's, so it is tested on the host.

THE WEB DEFAULT BINDINGS (PlotController::new(), and what PlotCanvas uses). A web user's
expectations, not the .NET table (that one is a preset, below):

    GESTURE                                        COMMAND
    ---------------------------------------------  --------------------------------------------
    pointer over the plot (no button)              HoverSnapTrack (the tracker follows, snapping)
    left drag                                      PanAt
    Shift + left drag                              ZoomRectangle
    left double-click                              ResetAt (the axes under the pointer)
    wheel / Ctrl + wheel                           ZoomWheel / ZoomWheelFine (over the plot only)
    touch                                          PanZoomTrackByTouch (one finger pans, a pinch
                                                   zooms about its centre, a tap or hold shows
                                                   the snapping tracker)
    A; Home                                        Reset
    arrows; Ctrl + arrows                          PanLeft/Right/Up/Down; the Fine four
    Add (+ and = on the main keyboard, keypad +);  ZoomIn / ZoomOut;
    Subtract (-, keypad -); Ctrl + either          ZoomInFine / ZoomOutFine
    right, middle, XButton1, XButton2              (nothing: the browser keeps its context menu,
                                                   auto-scroll, Back and Forward)
    PageUp / PageDown (and with Ctrl)              (nothing: page scrolling and tab switching)

THE DESKTOP PRESET: PlotController::with_desktop_bindings() (or bind_desktop_defaults() on an
existing controller; bind_web_defaults() goes back) - the .NET library's default table, less
CopyCode (no source code is emitted) and Shake (nothing in a browser raises it):

    left                     SnapTrack           middle; Ctrl + right; Ctrl + Alt + left
    Ctrl + left              Track                                       ZoomRectangle
    Shift + left             PointsOnlyTrack     their double-clicks     ResetAt
    right; Alt + left        PanAt               XButton1 / XButton2     ZoomInAt / ZoomOutAt
    wheel / Ctrl + wheel     ZoomWheel / Fine    touch                   PanZoomTrackByTouch
    A; Home                  Reset               arrows (Ctrl: Fine)     Pan...
    Add; PageUp              ZoomIn              Subtract; PageDown      ZoomOut (Ctrl: the Fine pair)

THE STEPS (as observed in .NET): a wheel notch (delta 120) zooms by 1.12, Ctrl + wheel by a tenth
of that step; ZoomIn / ZoomOut zoom by 1 +- 0.12 about the middle (Fine 0.012); the arrows pan
by a tenth of the plot area (Fine a hundredth); ZoomInAt / ZoomOutAt step 0.05; a zoom rectangle
of 10 units or less zooms nothing (over a non-zoomable axis it spans the plot area); the tracker
finds a series within 20 units (fires_distance); touch: a slop of 10 units, a pinch's scale
limited to 0.5..2 per move.

PlotCommands (C# PlotCommands; each a function returning the command): reset, reset_at, pan_at,
pan_left / pan_right / pan_up / pan_down and the _fine four, zoom_rectangle, zoom_wheel,
zoom_wheel_fine, zoom_in_at, zoom_out_at, zoom_in, zoom_out, zoom_in_fine, zoom_out_fine, track,
snap_track, points_only_track, hover_track, hover_snap_track, hover_points_only_track,
pan_zoom_by_touch, snap_track_touch, points_only_track_touch, pan_zoom_track_by_touch.

BINDING AND UNBINDING (C# BindMouseDown ...): bind(gesture, command) -> Result,
bind_mouse_down(button, cmd), bind_mouse_down_modifiers(button, modifiers, cmd),
bind_mouse_down_clicks(button, modifiers, click_count, cmd), bind_key_down(key, cmd),
bind_key_down_modifiers(key, modifiers, cmd), bind_mouse_enter(cmd),
bind_mouse_enter_modifiers, bind_mouse_wheel(cmd), bind_mouse_wheel_modifiers, bind_touch_down;
unbind_gesture(gesture), unbind_command(cmd), unbind_all(), and the unbind_ twins of each bind_.
input_command_bindings() lists them; get_command(gesture) looks one up.
PlotterModifierKeys::NONE / CONTROL / ALT / SHIFT / WINDOWS (combine with |);
PlotterMouseButton::Left / Middle / Right / XButton1 / XButton2; PlotterKey (letters, digits,
named keys, keypad, F1-F12).

    let web = PlotController::new(); // the web table (the default)
    let desktop = PlotController::with_desktop_bindings(); // the .NET table, as a preset
    let mut own = PlotController::without_bindings(); // nothing bound: build your own table
    own.bind_mouse_down(PlotterMouseButton::Left, PlotCommands::zoom_rectangle());
    own.bind_mouse_down_clicks(PlotterMouseButton::Left, PlotterModifierKeys::NONE, 2, PlotCommands::reset_at());
    own.bind_mouse_wheel(PlotCommands::zoom_wheel());
    own.bind_key_down_modifiers(PlotterKey::R, PlotterModifierKeys::CONTROL, PlotCommands::reset());

    controller.unbind_mouse_down(PlotterMouseButton::Left); // drag no longer pans
    controller.bind_mouse_down(PlotterMouseButton::Left, PlotCommands::snap_track()); // a press shows the tracker
    controller.unbind_mouse_enter(); // no tracker on hover
    controller.unbind_command(PlotCommands::reset()); // every gesture bound to Reset

A COMMAND OF YOUR OWN (C# DelegatePlotCommand<T>): DelegatePlotCommand::new(name, |view,
controller, args| ..), bound like any command (the argument type decides the gesture kind):

    // A command of the application's own: Space puts the view back and redraws.
    let home = DelegatePlotCommand::new("Home view", |view: &mut dyn PlotView, _controller: &mut PlotController, args: &mut PlotterKeyEventArgs| {
        if let Some(model) = view.actual_model() {
            model.update(|m| m.reset_all_axes());
            view.invalidate_plot(false);
        }
        args.handled = true;
    });
    controller.bind_key_down(PlotterKey::Space, home);

EVENT ARGUMENTS (for a host of your own and for tests): PlotterMouseEventArgs::new(position,
modifiers), PlotterMouseDownEventArgs::new(position, button, click_count, modifiers),
PlotterMouseWheelEventArgs::new(position, delta, modifiers) (delta_from_web_wheel(delta_y, mode)),
PlotterKeyEventArgs::new(key, modifiers) / from_web_key(key, code, modifiers),
PlotterTouchEventArgs::from_touches(current, previous); `handled` on each. The controller:
handle_mouse_down / move / up / enter / leave / cancel, handle_mouse_wheel, handle_touch_started /
delta / completed / cancelled, handle_key_down - each takes the view and returns "handled".
Gestures: PlotterMouseDownGesture, PlotterMouseEnterGesture, PlotterMouseWheelGesture,
PlotterKeyGesture, PlotterTouchGesture, PlotterShakeGesture (kept as a type; nothing raises it),
in the enum PlotterInputGesture. MANIPULATORS (PanManipulator, ZoomRectangleManipulator,
ZoomStepManipulator, ResetManipulator, TrackerManipulator, TouchManipulator,
TouchTrackerManipulator, TouchPanZoomTrackerManipulator; trait ManipulatorBase: started, delta,
completed, cancelled, refresh) are what the commands start; a command of yours can start one with
controller.add_mouse_manipulator / add_hover_manipulator / add_touch_manipulator.

    /// A view of one's own (another host than the plot layer): the controller talks to it.
    pub struct MyView {
        pub model: SharedPlotModel,
        pub size: (f64, f64),
        pub tracker: Option<TrackerHitResult>,
    }

    impl PlotView for MyView {
        fn actual_model(&self) -> Option<SharedPlotModel> {
            Some(self.model.clone())
        }
        fn client_area(&self) -> PlotterRect {
            PlotterRect::new(0.0, 0.0, self.size.0, self.size.1)
        }
        fn show_tracker(&mut self, hit: TrackerHitResult) {
            self.tracker = Some(hit);
        }
        fn hide_tracker(&mut self) {
            self.tracker = None;
        }
    }

    pub fn drive(view: &mut MyView, controller: &mut PlotController) {
        // Event arguments as a host builds them (positions in the view's screen units).
        let mut press = PlotterMouseDownEventArgs::new(ScreenPoint::new(300.0, 200.0), PlotterMouseButton::Left, 1, PlotterModifierKeys::NONE);
        controller.handle_mouse_down(view, &mut press);
        let mut moved = PlotterMouseEventArgs::new(ScreenPoint::new(340.0, 200.0), PlotterModifierKeys::NONE);
        controller.handle_mouse_move(view, &mut moved);
        controller.handle_mouse_up(view, &mut moved);
        let mut wheel = PlotterMouseWheelEventArgs::new(ScreenPoint::new(300.0, 200.0), 120, PlotterModifierKeys::NONE);
        controller.handle_mouse_wheel(view, &mut wheel); // one notch zooms in by 1.12
    }

  (The axes must have been laid out - the model rendered once - before a pan or zoom acts.)

THE BROWSER SPECIFICS (what the plot layer and PlotCanvas do in a page):
  - THE WHEEL is claimed (the page does not scroll, the browser does not page-zoom) only where it
    would act: over the plot area, or over an axis that can zoom, while a wheel binding exists
    for the modifiers held. Elsewhere on the canvas - the title, the padding, a legend outside -
    the page scrolls. With leave_wheel_to_page the plain wheel always goes to the page and only
    Ctrl + wheel zooms (and is claimed).
  - THE CONTEXT MENU stays with the browser unless the controller binds the right button (the
    desktop preset does); PlotCanvas decides at each right-click, so rebinding counts at once.
    (A WebGpuCanvas of your own suppresses the menu unless `suppress_context_menu: false`; give it
    that and PlotLayer::handle_context_menu on its element, or layer.canvas_settings().)
  - BACK AND FORWARD (XButton1, XButton2): PlotCanvas keeps the browser from navigating while the
    controller binds them (the desktop preset) and the press is over the plot (a canvas of your own:
    PlotLayer::handle_extra_button). Back was checked in Chrome; Forward goes through the same code
    and was not checked.
  - AUTO-SCROLL of the middle button: the canvas host keeps it from an interactive canvas.
  - KEYS act while the canvas has the focus (it takes the focus when pressed), and only the keys
    the controller binds are kept from the page (bound arrows do not scroll the page; unbound keys
    do what the page does). Keys that type a symbol ignore the Shift that typed it: "+" is Add on
    the main keyboard and the keypad, "=" is Add, "-" Subtract.
  - WHAT THE BROWSER KEEPS: Ctrl + PageUp / Ctrl + PageDown (tab switching) never reach a page in
    Chrome, so the desktop preset's two fine-zoom bindings on them do nothing there (the bindings
    stay in the table).
  - TOUCH: an interactive canvas has `touch-action: none`; the touch arguments are built from ALL
    active touch pointers in the order they went down. Mouse and pen pointers act as the mouse. A
    pointer the browser CANCELS ends its gesture without acting (no zoom from a cancelled drag). A
    touch, like a press, decides which of several plots on a canvas has the keyboard.
  - THE TRACKER is drawn in the canvas and handed to on_tracker (set_tracker_callback); a hover
    tracker hides when the pointer leaves the plot area (and when set_model / set_controller hide
    it - the callback is told None then too), and every shown tracker looks again after the plot
    changed (data, a pan, a zoom).
  - PRERENDERED PAGES (the platform's PreRender; its AGENT-README, PRERENDERED PAGES). The machine
    that draws such pages compiles the whole application for itself, and everything of this crate
    exists there: name PlotCanvas and the browser calls as always, with no
    #[cfg(target_arch = "wasm32")] and no stand-in. In the page's HTML, and in the browser until the
    application is attached to it, a PlotCanvas draws its WAITING STATE: the `pending` element, or
    nothing (not its sized element, and no "not available" message). Then the canvas appears;
    nothing of the plot is laid out, drawn or asked of the browser before that. SAY WHAT THE PLOT
    SHOWS in `pending` - its caption is the natural text, a canvas has none to read - and give it the
    canvas's size, so that the page does not move:

        PlotCanvas {
            model: model.clone(),
            fonts,
            label: "Temperature over the last hour",
            class: "h-96 w-full",
            unavailable_class: "h-96 w-full",
            pending: rsx! {
                div { class: "h-96 w-full",
                    p { "Temperature over the last hour: between 18 and 21 degrees, rising since noon." }
                    WebGpuPending {}                    // codebrix_webgpu: the standard text
                }
            },
        }

    (WebGpuPending may stand once in a page, it has an id: with several plots, give the others the
    caption alone.) Words or a table of numbers that are to STAY belong beside the PlotCanvas.
    OUTSIDE A BROWSER (that machine, a test of your own): SharedPlotModel, PlotModel, PlotLayer,
    PlotController, FontRegistry and CanvasClock are made and work as in a browser, so a hook may make
    them in the first draw; offer_download and offer_text_download return an error ("there is no
    window"); a text for the clipboard is refused, and last_clipboard_error() says so;
    handle_context_menu and handle_extra_button decide by the bindings and reach no browser; the
    reduced-motion setting is not known, which counts as not asked for.
    Fetch the fonts only after codebrix_webplatform::browser::attached().await: the attach waits for
    files that are being fetched. A page that is only the plot and has no caption worth finding: mark
    its route #[pre_render(off)].


TRACKER, HIT-TESTING AND SELECTION
==================================
TrackerHitResult (crate root): series (index), data_point, item (index), index (f64, fractional
between points), position (ScreenPoint), text (the series' tracker_format_string filled in),
line_extents (the rectangle the cross-hair spans), x_axis, y_axis (indices). A series answers
`get_nearest_point(&ctx, point, interpolate)` (true: on the line between points; false: the
nearest data point); model.get_series_from_point(point, limit) finds the series nearest a point.

    pub fn tracker_text(model: &PlotModel, point: ScreenPoint) -> Option<String> {
        let series = model.get_series_from_point(point, 20.0)?; // index of the nearest series
        let ctx = model.context(); // what elements read outside a render
        let hit = model.series[series].get_nearest_point(&ctx, point, true)?;
        Some(hit.text) // the series' tracker_format_string filled in
    }

HIT-TESTING (valid after a render: elements answer from what they drew last):
model.hit_test(&HitTestArguments::new(point, tolerance)) -> Vec<HitTestResult>, topmost first;
model.hit_test_first(&args) -> Option<HitTestResult>. HitTestResult { element: ElementRef
(Axis(i) | Series(i) | Annotation(i) | Legend(i)), nearest_hit_point, item, index }. Series and
annotations answer (as .NET); a legend answers its items (the series' index as `item`); axes and
the title do not.

SELECTION (C# Select / SelectItem): on every element's PlotElementCommon - select(), unselect(),
select_item(i), unselect_item(i), clear_selection(), is_selected(), is_item_selected(i),
get_selected_items(); `selectable` and `selection_mode` (All: the whole element; Single /
Multiple: items). A selected element (or item) is drawn in model.selection_color.
model.element_mut(ElementRef) reaches it; model.clear_selection() clears every element.

    pub fn select_under(model: &mut PlotModel, point: ScreenPoint) -> Option<ElementRef> {
        // Valid after a render: elements answer from what they drew last; topmost first.
        let hit = model.hit_test_first(&HitTestArguments::new(point, 10.0))?;
        model.clear_selection();
        let element = model.element_mut(hit.element)?; // the PlotElementCommon of what was hit
        match (element.selection_mode, hit.item) {
            (SelectionMode::All, _) | (_, None) => element.select(),
            (_, Some(item)) => element.select_item(item), // one bar, one point ...
        }
        Some(hit.element) // drawn in model.selection_color at the next render
    }

  In a page: a command of your own (a DelegatePlotCommand of PlotterMouseDownEventArgs) bound to
  the plain left click replaces the default left-drag pan (a gesture holds one command). To keep
  the pan, the sample's custom-elements page selects from DOM handlers on a wrapper around the
  PlotCanvas: onmousedown notes where the button went down, and onclick (a drag ends in a click
  too) selects only when the pointer has not moved - the steps of select_under, inside
  model.try_update(..) - then invalidate_plot(false).


OUTPUT: PNG AND SVG
===================
Two formats, both drawn from the model the way the live plot is drawn.

SVG - rendering::SvgExporter (C# SvgExporter), browser-free (works on the host too):
    width, height (CSS pixels; 0 = the layer's size in browser::export_svg), is_document (true: a
    standalone file with the XML declaration), text_measurer (Option<FontTextMeasurer>: GIVE IT,
    so that the document's text is measured as the plot's; None = no text, reported), text_mode
    (SvgTextMode::Text: <text> naming the font family - small, but the viewer needs the font;
    SvgTextMode::Outlines: glyph outlines as paths - exact anywhere), background (None = the
    model's), id_prefix, write_tool_tips (as <title>: a tool tip covers what is drawn after it up to
    the next one, also inside a clip pushed meanwhile - never what a later element draws)
    export_to_string(&mut model) / export_to_bytes(&mut model) (they update the model with its
    data first, as every .NET exporter does, and show every plot animation's final state),
    create_render_context()
  Lines, polygons, rectangles and ellipses become SVG elements, dashes in user units, crisp edges
  where the live plot snaps, clips as clipPath groups, pictures embedded as base64 PNG.

    pub fn svg_document(model: &mut PlotModel, text_measurer: FontTextMeasurer) -> String {
        let exporter = SvgExporter {
            text_measurer: Some(text_measurer), // measured as the live plot measures (None: no text, reported)
            text_mode: SvgTextMode::Text,       // <text> naming the family; Outlines = glyph paths (exact anywhere)
            ..SvgExporter::new(800.0, 500.0)
        };
        exporter.export_to_string(model) // updates the model with its data first, as every exporter does
    }

PNG - rendering::PngExporter (C# PngExporter): width, height (CSS pixels), scale (pixels per CSS
pixel; C#'s Dpi / 96 - 2 makes a picture twice as wide and high with the same layout), background
(None = the model's; an invisible colour = a see-through picture). It draws the model with the
WebGPU render context into a texture with the Animation crate's offscreen renderer, reads it back
and encodes it (the WebGpu package's png crate): ASYNCHRONOUS and on the GPU, so it needs the
page's GpuContext (`use_gpu()` inside a WebGpuBoundary) and a FontTextMeasurer:
    exporter.export(&gpu, &mut model, &measurer).await -> Result<Vec<u8>, PlotterError>
    exporter.export_to_image(..).await -> PlotterImage; record(..) + render_scene(..) (the two
    halves, for a model held in a SharedPlotModel); encode(&image); pixel_size()
  The pixels are straight-alpha sRGB with an sRGB chunk and a resolution chunk (96 dpi x scale);
  translucent colours blend as on the canvas (in linear light).

FROM A PLOT LAYER (browser): export_svg(&layer, &exporter) -> Result<String> and
export_png(&layer, &gpu, &measurer, &exporter).await -> Result<Vec<u8>> draw the layer's model
at the exporter's size (0 = the layer's rectangle) and invalidate it afterwards so that the layer
lays it out at its own size again. DOWNLOADS: offer_download(&bytes, file_name,
content_type) and offer_text_download(&text, file_name, content_type) hand the browser a file to
save. To send the bytes to the backend instead, post them with the platform's generated client as
any upload.

    /// The page part: the GPU boundary that `use_gpu` needs (the plot canvas inside has one of its own).
    #[component]
    pub fn ExportPage(fonts: FontRegistry) -> Element {
        rsx! {
            WebGpuBoundary {
                fallback: move |reason: GpuUnavailable| rsx! { WebGpuUnavailable { reason } },
                ExportablePlot { fonts }
            }
        }
    }

    #[component]
    fn ExportablePlot(fonts: FontRegistry) -> Element {
        let model = use_hook(|| SharedPlotModel::new(readings_model()));
        let gpu = use_gpu(); // the page's GPU context (inside a WebGpuBoundary)
        let mut layer = use_signal(|| Option::<PlotLayer>::None);
        let measurer = use_hook(|| FontTextMeasurer::new(fonts.clone()));

        let svg_measurer = measurer.clone();
        let save_svg = move |_| {
            let Some(l) = layer() else { return };
            let exporter = SvgExporter { text_measurer: Some(svg_measurer.clone()), text_mode: SvgTextMode::Text, ..SvgExporter::new(0.0, 0.0) }; // 0: the layer's size
            if let Err(e) = export_svg(&l, &exporter).and_then(|doc| offer_text_download(&doc, "plot.svg", "image/svg+xml")) {
                web_log(e.message());
            }
        };
        let save_png = move |_| {
            let (Some(l), gpu, measurer) = (layer(), gpu.clone(), measurer.clone()) else { return };
            spawn(async move {
                let exporter = PngExporter { scale: 2.0, ..PngExporter::new(0.0, 0.0) }; // twice the CSS size in pixels
                match export_png(&l, &gpu, &measurer, &exporter).await {
                    Ok(bytes) => {
                        let _ = offer_download(&bytes, "plot.png", "image/png");
                    }
                    Err(e) => web_log(e.message()),
                }
            });
        };
        rsx! {
            button { onclick: save_png, "Download PNG" }
            button { onclick: save_svg, "Download SVG" }
            PlotCanvas { model: model.clone(), fonts, on_layer: move |l| layer.set(Some(l)), class: "h-96 w-[640px]" }
        }
    }

  (`readings_model` and `web_log` stand for the application's own model builder and logging.)

JPEG AND PDF ARE NOT IN THE CRATE (a browser has no PDF route, and nothing here encodes JPEG).
If an application needs them, its OWN BACKEND CODE makes them - nothing of this package or of the
platform on a backend knows about plots. Two routes, both the application's choice:
  - from the PNG: send the PNG bytes from export_png to an endpoint of your own and convert or
    embed them there with any .NET imaging or PDF library you choose;
  - from the data: send the plotted data (your own wire types, as you already do for the live
    plot) to an endpoint of your own that draws it again with a .NET plotting library - for
    example the .NET library CodeBrix.Plotter, whose exporters write PNG, JPEG, PDF and SVG -
    and returns the file. The two libraries share their concepts and names, so a model built in
    Rust has an obvious C# twin; there is no automatic translation (no plot-description format).
The SVG output can also go to a backend that converts SVG to PDF.


DATA FROM A BACKEND: YOUR OWN WIRE TYPES -> A PlotModel
=======================================================
The backend sends data, never plots: its ordinary API - a request for history, a SignalR stream of
new values - in the application's OWN wire types, through the platform's generated client. The
frontend puts that data into a PlotModel and invalidates it. No package on the backend knows
about plots, and no plot description travels.

THE BACKEND (C#, the application's own - EXCERPTS of the sample's PlotterDemo.Station and
PlotterDemo.Api; the full files are in samples/PlotterDemo/backend):

    [WireRequired]
    public sealed class SensorReading
    {
        public long Sequence { get; set; }
        public DateTimeOffset TakenAt { get; set; }
        public double TemperatureCelsius { get; set; }
        public double HumidityPercent { get; set; }
        public double DewPointCelsius { get; set; }
    }

    [HttpGet("history")]                               // in an [ApiController] StationController
    [ProducesResponseType(typeof(ReadingBatch), StatusCodes.Status200OK)]
    public IActionResult History([FromQuery] int count) => Ok(station.History(count));

    [WireHub("/api/hubs/station")]
    public sealed class StationHub : Hub<IStationClient>
    {
        public IAsyncEnumerable<SensorReading> Live(long fromSequence, CancellationToken cancellationToken) => ...;
    }

THE FRONTEND puts the generated structs into the model (the generated struct holds a
DateTimeOffset as its RFC 3339 text; `time` with the `parsing` feature reads it):

    pub const WINDOW_SECONDS: f64 = 60.0;

    pub fn station_model() -> PlotModel {
        let mut m = PlotModel { title: "Weather station".into(), ..Default::default() };
        let mut time_axis = DateTimeAxis::with_interval(AxisPosition::Bottom, DateTimeIntervalType::Seconds, "HH:mm:ss");
        time_axis.key = "time".into();
        m.axes.push(time_axis);
        m.axes.push(LinearAxis { axis: AxisCommon { position: AxisPosition::Left, key: "t".into(), title: "Temperature".into(), unit: "°C".into(), ..Default::default() }, ..Default::default() });
        m.series.push(LineSeries {
            series: SeriesCommon { title: "Temperature".into(), x_axis_key: "time".into(), y_axis_key: "t".into(), ..Default::default() },
            ..Default::default()
        });
        m
    }

    /// One reading in: the point appended, the time window moved, old points dropped. False when the
    /// reading's time cannot be read.
    pub fn append(model: &mut PlotModel, reading: &SensorReading) -> bool {
        let Ok(taken) = OffsetDateTime::parse(&reading.taken_at, &Rfc3339) else { return false };
        let x = DateTimeAxis::to_double_utc(taken); // the date axis' data value (a day number)
        let window_start = x - WINDOW_SECONDS / 86_400.0;
        if let Some(line) = model.series.get_as_mut::<LineSeries>(0) {
            line.points.push(DataPoint::new(x, reading.temperature_celsius));
            let keep_from = line.points.iter().position(|p| p.x >= window_start).unwrap_or(0).saturating_sub(1);
            line.points.drain(..keep_from);
        }
        if let Some(axis) = model.axes.get_as_mut::<DateTimeAxis>(0) {
            axis.minimum = window_start; // explicit limits: no re-ranging from the data each frame
            axis.maximum = x;
        }
        true
    }

and, in the page component, the generated calls feed it - a SKETCH of the sample's
pages/station.rs (which is the complete, compiled version):

    // the history, once
    let batch = station::history(240).await?;               // generated REST call
    model.update(|m| for r in &batch.readings { append(m, r); });
    model.invalidate_plot(true);
    // then the live stream
    let mut stream = hub.live(next_sequence);               // generated SignalR client
    while let Some(Ok(reading)) = stream.next().await {
        if model.update(|m| append(m, &reading)) {
            model.invalidate_plot(true);
        }
    }

(`station`, `hub` and SensorReading are the names the platform generates for the sample's own
API; the sample spawns the stream loop as a task and keeps the handle to stop it.)


ANIMATION (OPT-IN, OFF BY DEFAULT)
==================================
Beyond the .NET library (it has no animation): EASED PAN, ZOOM AND RESET, DATA TRANSITIONS and
ENTRANCE EFFECTS, all OPT-IN and OFF by default - with them off the library behaves exactly as
without them. `codebrix_plotter::animation`; the switch is the model's field `animation`:

    PlotAnimationOptions {
        eased_view: Option<AnimationCurve>,       // pan, zoom and reset ease (the controller's and
                                                  //   ease_view_change's)
        data_transitions: Option<AnimationCurve>, // after invalidate_plot(true) the old values
                                                  //   ease into the new
        entrance: Option<EntranceOptions>,        // the first drawing: lines draw on, bars grow ...
        honour_reduced_motion: bool,              // true (default): nothing animates for a visitor
                                                  //   who asks for reduced motion
    }
    PlotAnimationOptions::none() (the default), ::all() (every kind with the default curves),
    DEFAULT_EASED_VIEW (0.25 s CubicOut), DEFAULT_DATA_TRANSITIONS (0.5 s CubicInOut),
    DEFAULT_ENTRANCE (0.8 s CubicOut, no stagger); is_off(), effective(prefers_reduced_motion)
    AnimationCurve::new(duration_seconds, EasingKind::..) (EasingKind is the Animation crate's,
    re-exported); EntranceOptions { duration, easing, stagger (seconds between series) }

    pub fn animate(model: &mut PlotModel) {
        model.animation = PlotAnimationOptions {
            eased_view: Some(PlotAnimationOptions::DEFAULT_EASED_VIEW), // pan, zoom and reset ease (0.25 s)
            data_transitions: Some(AnimationCurve::new(0.4, EasingKind::CubicInOut)), // old data eases into new
            entrance: Some(EntranceOptions { stagger: 0.1, ..PlotAnimationOptions::DEFAULT_ENTRANCE }), // lines draw on, bars grow
            ..Default::default() // honour_reduced_motion: true
        };
    }

    #[component]
    pub fn AnimatedPlot(fonts: FontRegistry) -> Element {
        let model = use_hook(|| {
            let mut m = readings_model();
            m.animation = codebrix_plotter::animation::PlotAnimationOptions::all(); // eased view, transitions, entrance
            SharedPlotModel::new(m)
        });
        // PlotCanvas runs its own clock only while something animates (a still plot: no frames).
        rsx! { PlotCanvas { model: model.clone(), fonts, class: "h-96 w-full" } }
    }

THE RULE OF TIME: NOTHING DRAWN READS A CLOCK. Every animation runs on the model's ANIMATION
CLOCK, which the views move with the frame times of their canvas clocks before each frame
(PlotLayer::set_frame_time does it at every frame). With ONE view the model's clock IS that
view's clock: a paused clock holds the plot still, and a seek shows exactly what playing to that
time shows - while the animation is kept (one that reached its end and was drawn there is
dropped: a seek back before it shows the final state). SEVERAL VIEWS of one model (two
PlotCanvas, each on its own clock) all show the animations running: ONE view at a time drives the
model's clock by the change of its own frame time - the first view that hands a time, then a view
whose input STARTED an animation (the zoom runs on the clock of the canvas the user acted on), or
a view that keeps drawing after the driving view stopped; a detached layer lets go. A view of
your own hands its times with model.advance_animation_clock(view_id, t) (AnimationViewId::new()
per view; take_animation_clock / release_animation_clock), or - as the model's only view -
model.set_animation_time(t). PlotCanvas keeps its own clock PAUSED and runs it only while
something animates (a still plot still costs no frame); give it `clock: Some(your_clock)` to
drive it with the application's clock instead (the plot then never pauses or resumes that clock).
On a PAUSED application clock an eased command starts and waits at its start until the clock
moves (step the clock to watch it), while a drag acts at once. A PlotLayer on a canvas of your own
takes the clock with set_driven_clock(Some(clock)). A model that is never given a time animates
nothing.
EXPORTS SHOW FINAL STATES: SvgExporter, PngExporter and the layer's export_svg / export_png draw
the axes at their target ranges and the series' own values (a line wholly drawn) even in the middle
of an animation, and leave the live view's animation running as it was (neither restarted nor
finished). For a snapshot of your own: model.without_animations(|m| { m.update(true);
m.render(&mut rc, rect); }).

WHAT ANIMATES
  - Eased view: the axis' VIEW holds the UN-ANIMATED target (axis_animation_target(axis) reports
    it) and only the range SHOWN eases - so the end is exactly what the same command gives without
    animation; between frames the axis' actual range is the range SHOWN (a tracker, a hit test and
    a drag act on what is on the screen); wheel notches during an ease add up on the target; a logarithmic axis eases in log space (the point under the pointer stays
    put); a drag freezes the ease and acts one to one. From code: model.ease_view_change(|m|
    m.zoom_all_axes(2.0)) (or m.reset_all_axes(), a pan ...).
  - Data transitions (after invalidate_plot(true)): values of the same length ease point by point;
    a NaN takes its new value at once; points added grow from where the entrance starts (a line
    from its old last point); points removed drop at once. An update whose values did not change
    leaves a running transition alone; new values during one go on from what is drawn. KEEP
    TRANSITIONS OFF FOR STREAMING PLOTS (every batch would start a new transition).
  - Identity: transitions and axis animations stay with THEIR series and axes wherever they move
    in the collections (removing or reordering series starts nothing); an element built anew at
    every update is matched by index to the one of the same type it replaced; an axis of another
    type in its place (a log axis for a linear one) shows its own range at once - a logarithmic
    axis never eases through a range at or below zero.
  - Entrance: line-type series (line, two- and three-colour, extrapolation, stair step, function)
    DRAW ON; stems and linear bars rise from their base; areas rise from their baseline; scatter
    markers grow; bars, error, interval and tornado bars and histograms grow from their base; a pie
    sweeps (and re-apportions on new data). An entrance SURVIVES data updates (a live plot with
    ::all() still gets it): it goes on towards the new values.
  - The tracker during a transition answers for what is DRAWN (the half-moved line, the part of a
    line drawn on so far); between drawings the series hold their own values, which is what the
    application reads. model.with_drawn_values(|m| ..) runs a hit test of your own the same way.
  - NOT animated (they show the new state at once): box plots, high/low, candlesticks, volume,
    heat maps, contours, rectangle series, rectangle bars, vectors, scatter error. A series of your
    own takes part by implementing the Series hooks animated_values, set_animated_values and
    (for an entrance of its own) entrance_values, in AnimatedValues / AnimatedList form
    (animation::series_hooks has list_of, write_list, with_field) - and animated_values_into
    (series_hooks::shape_into + list_into) so that a transition frame allocates nothing.
REDUCED MOTION: with honour_reduced_motion (the default) nothing animates for a visitor who asks
for it. The plot layer reads the browser's `prefers-reduced-motion` unless the application
answers itself: layer.set_reduced_motion_override(Some(true / false)) (None: the browser's);
model.set_prefers_reduced_motion(..) on a model drawn elsewhere.
THE MODEL'S API: set_animation_time(t), advance_animation_clock(view, t),
take_animation_clock(view, t), release_animation_clock(view), animation_clock_driver(),
animation_generation(), animation_time(), is_animating(), has_animations(),
effective_animation(), replay_entrance(), finish_animations() (jump to the ends),
animated_axis_range(axis, t) (t on the model's clock), axis_animation_target(axis),
ease_view_change(change), without_animations(f), with_drawn_values(f). The layer: is_animating(),
replay_entrance(), set_frame_time(t), animation_view_id(), set_driven_clock / driven_clock,
set_reduced_motion_override.

Without the library's animation, a model is plain data: an application can change it every frame
itself (from an Animation layer's frame, with the frame's time) and invalidate it, and a plot is a
layer that can sit beside an Animation session on one canvas with one clock.


LIVE DATA AND PERFORMANCE
=========================
The plot is drawn as vector geometry by the Animation crate's GPU renderer. What the library does
so that a still plot is free and a moving one stays light:
  - A STILL PLOT COSTS NOTHING PER FRAME: PlotCanvas keeps its canvas clock paused with
    idle_when_paused, so a frame is drawn only after an invalidation, a resize or input.
  - A SCENE IS BUILT ONLY WHEN SOMETHING CHANGED (an invalidation, the rectangle, the pixel
    ratio); otherwise the layer submits the scene it kept (the renderer keeps the flattened
    geometry). Many invalidate_plot calls before a frame cost one update and one scene.
  - NO ALLOCATION PER POINT while drawing: series keep their screen buffers between frames.
  - A line whose x values are SORTED is culled to the visible x-window by binary search, so a
    zoomed-in view of a long series draws only what is in view; geometry far outside the view is
    clipped before it reaches the renderer; generated geometry (splines, functions, arcs) is
    bounded to what can be seen.
  - Text is measured once per text, font and size and laid out once; pictures are uploaded once.
  - A heat map drawn as a picture (the default) is rebuilt only when its data changes.

STREAMING (a rolling window, as the sample's station page and the .NET library's oscilloscope
sample do): append the new values to the series' points in place, drop the points that left the
window, set the x axis' minimum and maximum EXPLICITLY to the window (no re-ranging from the
data), keep x sorted, give dense traces a decimator, and call invalidate_plot(true) once per batch
of values. Pausing the canvas clock does not stop a stream (the data does).

THE SAMPLE'S LIVE PAGE (/live) does exactly that on SIMULATED signals (a browser has no device):
four traces (a sine, a square wave, a noisy chirp, a slow drift) at a chosen sample rate and
window length, appended IN PLACE to the line series (capacity reserved once; the points older
than the window moved down with copy_within + truncate - no allocation per frame, x stays
sorted), both axes with EXPLICIT limits, the y axis rescaled WITH HYSTERESIS (it grows at once
and shrinks only after a second under half of its range, from small per-block summaries made
while appending - never a pass over the window), the decimator on or off, the whole window or its
newest 1 %, and PAUSE by the canvas clock (the canvas idles; pan, zoom and the tracker still work
on the paused plot). It is a PlotLayer on a WebGpuCanvas of the page's own between two timing
layers, and has a benchmark button.

MEASURED (the live page's benchmark): headless Chrome on a Linux development laptop with a real
GPU, a plot of 800 x 500 CSS pixels at device pixel ratio 1, release WebAssembly, drawn OFF-SCREEN
(so the display's frame cap hides no cost); every frame appends 0.5 % of the window (the geometry
changes each frame, as while streaming); each row is the MEDIAN of 3 runs of 7 frames; the
machine was loaded by other builds at the time. UPDATE = model.update(true); BUILD = the model
rendered into the WebGPU context (the scene); RENDERER = the Animation renderer's CPU work
(flattening, stroke expansion, encoding); GPU = the latency from submit to "work done" (it has a
floor of several ms and is NOT pure GPU time). Milliseconds (the browser's clock is coarsened to
0.1 ms):

    traces x points  decimator  view    update  build  renderer   GPU  frame  points drawn
    1 x 1,000,000    on         100 %     2.60   5.30      0.20   4.30  12.50           868
    1 x 1,000,000    on           1 %     2.60   0.30      0.20   4.20   7.30           439
    1 x 1,000,000    off        100 %     2.70   4.20      0.30   7.90  15.00         1,815
    4 x 100,000      on         100 %     1.10   2.70      0.70  14.40  19.00         5,029
    4 x 100,000      off        100 %     1.10   3.80     11.60  31.30  50.50        95,238
    4 x 1,000,000    on         100 %    10.50  23.30      0.70   9.10  43.50         5,091
    4 x 1,000,000    on           1 %    10.50   0.60      0.60   6.80  18.60         4,286
    4 x 1,000,000    off        100 %    10.80  38.50    111.60 271.00 433.90       938,431

On the live canvas (its display cap 60 frames a second): 4 traces at 10,000 samples a second in a
2-second window ran at 60 frames a second; at 100,000 samples a second (200,000 points a trace)
about 5,800 points were drawn with the decimator and about 193,000 without, at 20 to 40 frames a
second depending on the machine's load.

WHAT THE NUMBERS SAY
  - CULLING WORKS: a view of the newest 1 % builds in a fraction of the whole window's time (4 x 1e6:
    0.60 ms against 23.30 ms) - keep x sorted.
  - THE DECIMATOR KEEPS THE RENDERER FLAT: with it, what is drawn stays about one segment per pixel
    column whatever the point count; without it, dense NOISY data is drawn point for point and the
    renderer's CPU stroke expansion and the GPU's fill grow with it (4 x 1e6: 938,431 points,
    111.60 ms renderer). Keep the decimator ON for dense noisy data.
  - update(true) WALKS THE DATA ONCE PER FRAME (the data extent, as .NET does - explicit axis limits
    do not avoid that pass): about 2.6 ns a point (10.50 ms for 4 x 1e6). For very long windows,
    update less often than you draw, or keep fewer points.
  - Axes, legend and title cost 0.1 to 0.2 ms: not worth caching.
  - Keep data transitions OFF for streaming plots (ANIMATION).
For axes of your own: answer Axis::linear_transform() -> Some((scale, offset)) when the axis is
linear (LinearAxis, DateTimeAxis and TimeSpanAxis do), and line-type series take the fast path that projects points without
two virtual calls each. series::tracking::point_extent_and_monotonic (PointExtent) gives a
series of your own its extent and sortedness in one pass; WebGpuRenderStats::points (the
context's stats()) counts what was handed to the renderer after culling and decimation.


WRITING A CUSTOM SERIES, AXIS OR ANNOTATION
===========================================
The traits are public and enough: an application can write a series, an axis, an annotation or a
legend of its own, and the model, the controller (pan, zoom, tracker), hit-testing, selection and
every output treat it like the library's own. Each trait requires common(), common_mut(),
as_any(), as_any_mut() (four one-line methods: there is no blanket Any implementation, so that
`model.series[0].as_any()` downcasts the element, not the box) and render(); every other member
has a default. Push it like any element (`model.series.push(MySeries { .. })`) and reach it with
get_as::<MySeries>(i).

A SERIES (trait Series; hold `series: SeriesCommon`): update_max_min (set the data extent with
series.set_data_extent / set_data_extent_from_points), update_axis_max_min (THE AXIS-RANGE
CONTRACT: widen the axes ONLY here, through the sink, and only with values each axis accepts -
include_points / include_xy (points both axes accept), include_values (each axis what it accepts),
include, include_range), set_default_values (take the automatic colour from the cycle:
cycle.next_color(), cycle.current_line_style()), render (read the axes through `ctx.axis(index)`,
transform with x.transform_xy(px, py, y), skip what !is_valid_value, keep buffers, draw through
`rc`), render_legend (the symbol in the legend box), get_nearest_point (the tracker), hit_test
(default: the nearest point within the tolerance), is_xy_series, clipping_rect,
as_bar_layout_participant. The module `series::tracking` has the tracker helpers (format_item with
named placeholders, axis_title_or, hit_result, nearest_index, nearest_on_line, nearest_point_by_x,
nearest_by_x, visible_window, find_window_start_index, defined_extent).

    /// Dots of a fixed screen size at data points: a series of the application's own.
    #[derive(Clone, Debug)]
    pub struct DotSeries {
        pub series: SeriesCommon, // title, axis keys, tracker format, selection ...
        pub points: Vec<DataPoint>,
        pub color: PlotterColor, // AUTOMATIC: the model's next colour
        pub radius: f64,
        actual_color: PlotterColor,
        dots: Vec<PlotterRect>, // kept between frames: no allocation per point while drawing
    }

    impl DotSeries {
        pub fn new(title: &str, points: Vec<DataPoint>) -> DotSeries {
            DotSeries {
                series: SeriesCommon { title: title.into(), ..Default::default() },
                points,
                color: PlotterColors::AUTOMATIC,
                radius: 4.0,
                actual_color: PlotterColors::BLACK,
                dots: Vec::new(),
            }
        }
    }

    impl Series for DotSeries {
        fn common(&self) -> &SeriesCommon {
            &self.series
        }
        fn common_mut(&mut self) -> &mut SeriesCommon {
            &mut self.series
        }
        fn as_any(&self) -> &dyn Any {
            self
        }
        fn as_any_mut(&mut self) -> &mut dyn Any {
            self
        }

        // The data extent (the model asks in update(true)).
        fn update_max_min(&mut self) {
            self.series.set_data_extent_from_points(self.points.iter());
        }

        // THE AXIS-RANGE CONTRACT: widen the axes only here, only with values they accept.
        fn update_axis_max_min(&self, sink: &mut AxisRangeSink<'_>) {
            sink.include_points(self.series.x_axis_index(), self.series.y_axis_index(), self.points.iter());
        }

        fn set_default_values(&mut self, cycle: &mut DefaultValueCycle<'_>) {
            self.actual_color = if self.color.is_automatic() { cycle.next_color() } else { self.color };
        }

        fn render(&mut self, rc: &mut dyn RenderContext, ctx: &PlotContext<'_>) -> Result<(), PlotterError> {
            let c = &self.series;
            let (Some(x), Some(y)) = (ctx.axis(c.x_axis_index()), ctx.axis(c.y_axis_index())) else { return Ok(()) };
            self.dots.clear();
            let r = self.radius;
            for p in &self.points {
                if x.is_valid_value(p.x) && y.is_valid_value(p.y) {
                    let s = x.transform_xy(p.x, p.y, y); // handles transposed and polar axes too
                    self.dots.push(PlotterRect::new(s.x - r, s.y - r, 2.0 * r, 2.0 * r));
                }
            }
            let color = self.series.selectable_color(self.actual_color, &ctx.defaults);
            rc.draw_ellipses(&self.dots, color, PlotterColors::UNDEFINED, 0.0, EdgeRenderingMode::Automatic);
            Ok(())
        }

        fn render_legend(&self, rc: &mut dyn RenderContext, legend_box: PlotterRect, ctx: &PlotContext<'_>) {
            let c = legend_box.center();
            let color = self.series.selectable_color(self.actual_color, &ctx.defaults);
            rc.draw_ellipse(PlotterRect::new(c.x - 3.0, c.y - 3.0, 6.0, 6.0), color, PlotterColors::UNDEFINED, 0.0, EdgeRenderingMode::Automatic);
        }

        fn get_nearest_point(&self, ctx: &PlotContext<'_>, point: ScreenPoint, interpolate: bool) -> Option<TrackerHitResult> {
            if interpolate {
                return None; // nothing between the dots: the tracker asks again with false
            }
            let c = &self.series;
            let (xi, yi) = (c.x_axis_index(), c.y_axis_index());
            let (x, y) = (ctx.axis(xi)?, ctx.axis(yi)?);
            let (i, _) = nearest_index(self.points.iter().enumerate().map(|(i, p)| (i, x.transform_xy(p.x, p.y, y))), point)?;
            let p = self.points[i];
            let (xv, yv) = (x.get_value(p.x), y.get_value(p.y));
            let args: [&dyn FormatArgument; 5] = [&c.title.as_str(), &axis_title_or(x, "X"), &*xv, &axis_title_or(y, "Y"), &*yv];
            let text = format_item(&c.tracker_format_string, &args, &[]).unwrap_or_else(|e| e.message().to_string());
            Some(hit_result(ctx, xi, yi, p, x.transform_xy(p.x, p.y, y), i as f64, Some(i), text))
        }
    }

  (uses: std::any::Any; codebrix_plotter::rendering::RenderContext;
  codebrix_plotter::series::tracking::{axis_title_or, format_item, hit_result, nearest_index};
  codebrix_plotter::series::{AxisRangeSink, DefaultValueCycle, Series, SeriesCommon};
  codebrix_plotter::utilities::FormatArgument; codebrix_plotter::{DataPoint, EdgeRenderingMode,
  PlotContext, PlotterColor, PlotterColors, PlotterError, PlotterRect, ScreenPoint,
  TrackerHitResult}.)
  A series that GENERATES points (splines, a function) must bound that work to what can be seen;
  a series that draws through `rc` inside model.render is clipped by the model.

AN AXIS (trait Axis; hold `axis: AxisCommon`): override what differs - for a non-linear scale
transform, inverse_transform and update_transform - and reuse the default behaviour in
`axes::defaults` (update_transform, apply_intervals, linear_tick_values, measure, render,
label_alignment, coerce_actual_max_min ...). The trait's default ticks, labels, measuring and
drawing call the axis' OWN transform, get_tick_values and format_value; its default pan, zoom
and reset go through the axis' own transform too (the linear arithmetic only for a linear axis),
so the controller's drag, wheel and reset work with no code of the axis' own - and they stop at the
edge of the axis' domain: an end never moves to a value is_valid_value refuses, or one the axis'
transform does not place back where it was asked for (a pan is shortened, never turned into a
zoom; each end of a zoom stops on its own). AxisCommon setters
for computed values: set_actual_max_min, set_actual_steps, set_actual_string_format,
set_actual_title, set_scale_and_offset, set_clip_range, set_screen_extent,
set_data_screen_range, set_screen_length, set_calculated_major_step, set_desired_margin,
set_view_range; data_screen_range(), screen_length(), last_plot_area().

    /// A square-root axis: screen = (sqrt(value) - offset) * scale (a signed root: the transform
    /// and its inverse are monotonic everywhere; values below 0 are not valid).
    #[derive(Clone, Debug)]
    pub struct SqrtAxis {
        pub axis: AxisCommon,
    }

    impl SqrtAxis {
        pub fn new(position: AxisPosition) -> SqrtAxis {
            let mut axis = AxisCommon::at(position);
            axis.absolute_minimum = 0.0; // the padding never reaches below 0
            SqrtAxis { axis }
        }
    }

    impl Axis for SqrtAxis {
        fn common(&self) -> &AxisCommon {
            &self.axis
        }
        fn common_mut(&mut self) -> &mut AxisCommon {
            &mut self.axis
        }
        fn as_any(&self) -> &dyn Any {
            self
        }
        fn as_any_mut(&mut self) -> &mut dyn Any {
            self
        }
        fn is_valid_value(&self, v: f64) -> bool {
            v >= 0.0 && self.axis.is_valid_value_default(v)
        }
        fn update_transform(&mut self, plot_area: PlotterRect) {
            let c = &mut self.axis;
            defaults::update_transform(c, plot_area); // the ends, margins, screen length (linear)
            let (lo, hi) = (c.actual_minimum().max(0.0).sqrt(), c.actual_maximum().max(0.0).sqrt());
            let (da, db) = c.data_screen_range();
            if hi > lo && db != da {
                let scale = (db - da) / (hi - lo);
                c.set_scale_and_offset(scale, lo - da / scale); // then this axis' own scale
            }
            let (min, max) = (c.actual_minimum(), c.actual_maximum());
            c.set_clip_range(min, max);
        }
        fn transform(&self, x: f64) -> f64 {
            (x.signum() * x.abs().sqrt() - self.axis.offset()) * self.axis.scale()
        }
        fn inverse_transform(&self, sx: f64) -> f64 {
            let scale = self.axis.scale();
            let u = if scale != 0.0 { sx / scale + self.axis.offset() } else { self.axis.offset() };
            u * u.abs()
        }
        // Ticks, labels, measuring, drawing, pan, zoom and reset: the trait's defaults, which call
        // THIS axis' transform (pan and zoom stop where an end would leave what is_valid_value allows).
    }

AN ANNOTATION (trait Annotation; hold `annotation: AnnotationCommon`, or one of the family bases
TextualAnnotationCommon / PathAnnotationCommon - fill path.screen_points_mut() and call
render_path / hit_test_path - / ShapeAnnotationCommon): render, and optionally clipping_rect and
hit_test. The model resolves its axis keys.

    /// A vertical marker at an x value with a label at its top.
    #[derive(Clone, Debug)]
    pub struct MarkerLine {
        pub annotation: AnnotationCommon, // layer, axis keys, clipping, font, selection ...
        pub x: f64,
        pub label: String,
    }

    impl Annotation for MarkerLine {
        fn common(&self) -> &AnnotationCommon {
            &self.annotation
        }
        fn common_mut(&mut self) -> &mut AnnotationCommon {
            &mut self.annotation
        }
        fn as_any(&self) -> &dyn Any {
            self
        }
        fn as_any_mut(&mut self) -> &mut dyn Any {
            self
        }
        fn render(&mut self, rc: &mut dyn RenderContext, ctx: &PlotContext<'_>) -> Result<(), PlotterError> {
            let c = &self.annotation;
            let (Some(x), Some(y)) = (ctx.axis(c.x_axis_index()), ctx.axis(c.y_axis_index())) else { return Ok(()) };
            if !x.is_valid_value(self.x) {
                return Ok(());
            }
            let (bottom, top) = (y.common().clip_minimum(), y.common().clip_maximum());
            let (a, b) = (x.transform_xy(self.x, bottom, y), x.transform_xy(self.x, top, y));
            let color = c.selectable_color(PlotterColors::DARK_SLATE_GRAY, &ctx.defaults);
            rc.draw_line(&[a, b], color, 1.0, c.edge_rendering_mode, Some(&[4.0, 2.0]), LineJoin::Miter);
            let font = c.actual_font(&ctx.defaults);
            rc.draw_text(ScreenPoint::new(b.x + 3.0, b.y + 2.0), &self.label, c.actual_text_color(&ctx.defaults), font, c.actual_font_size(&ctx.defaults), c.font_weight, 0.0, HorizontalAlignment::Left, VerticalAlignment::Top, None);
            Ok(())
        }
    }

A LEGEND (trait LegendBase; hold `legend: LegendBaseCommon`): render(rc, ctx, &series) (draw each
series' symbol with series.render_legend(rc, symbol_box, ctx)), reserve_space (an outside
legend's room), is_point_in_legend, hit_test; reuse legends::legend_layout and set the area with
set_legend_area / set_legend_size.

THE SAMPLE'S CUSTOM-ELEMENTS PAGE (samples/PlotterDemo/frontend/src/custom/) is the full proof: a
lollipop series (items with a label each, the axis-range contract, the cycle colour, whole and item
selection, a legend symbol, a tracker with a {Label} placeholder of its own, a hit test), a
square-root axis and a bracket annotation, written against the public API only, in one plot with
the library's line series and legend; pan, zoom, the tracker, reset and selection work on them.


================================================================================
THE .NET SIDE AND THE PROJECT
================================================================================

NOTICES FOR A BUILT SITE
========================
The crates this package brings are compiled into the application's WebAssembly file, so their
notices belong with the site. Neither the platform's notices nor those of the WebGpu packages
cover them. Serve them after the application's own, the platform's and the WebGpu and Animation
packages' (the build program can reach WebGpuCrates and AnimationCrates: this package depends on
them):

    var notices = string.Join(
        "\n\n\n",
        File.ReadAllText("THIRD-PARTY-NOTICES.txt"),     // the application's own
        PlatformCrates.ReadNotices(),
        WebGpuCrates.ReadNotices(),
        AnimationCrates.ReadNotices(),
        PlotterCrates.ReadNotices());
    frontend.WriteBuiltFile("backend/MyApp.Api", "THIRD-PARTY-NOTICES.txt", notices, FrontendConfiguration.Release);

PlotterCrates.ReadNotices() holds colorous' Apache-2.0 licence and its NOTICE file (the notices of
d3-scale-chromatic, BSD-3-Clause, and of the ColorBrewer colour schemes, Apache-2.0).


CORE API REFERENCE: PlotterCrates AND PlotterRustCrate
======================================================
public static class PlotterCrates      (namespace CodeBrix.WebPlatform.Plotter)
---------------------------------------------------------------------------
The crate bundle of the package, and the package's identity.

    public static void Register()
        Registers the WebGpu.Animation package's crates (AnimationCrates.Register(), which
        registers the WebGpu package's first) and then this package's crates as the bundle named
        BundleName (CrateBundles.Register). Call it in the build program before the frontend is
        materialized; calling it again changes nothing. The archive is opened from
        GetArchivePath() when the build needs it; a missing archive then gives a
        FileNotFoundException that says what to do. Throws InvalidOperationException when
        another package, or another version of this package or of one the crate builds on, has
        already registered a bundle of the same name.

    public static string ReadNotices(string applicationBaseDirectory = null)
        The generated third-party notices of the crates this package brings (UTF-8, line feeds).
        Throws FileNotFoundException, with what to do, when the notices are not beside the build
        program.

    public static string GetDirectory(string applicationBaseDirectory = null)
    public static string GetArchivePath(string applicationBaseDirectory = null)
    public static string GetNoticesPath(string applicationBaseDirectory = null)
        <base folder>/plotter-crates, .../plotter-crates.zip and
        .../THIRD-PARTY-NOTICES-PlotterCrates.txt; a null base folder means
        AppContext.BaseDirectory (the build program's folder).

    public const string BundleName       "plotter"
    public const string PackageId        "CodeBrix.WebPlatform.Plotter.ApacheLicenseForever"
    public const string AssemblyName     "CodeBrix.WebPlatform.Plotter" (also the root namespace)
    public const string CrateName        "codebrix-plotter"
    public const string FolderName       "plotter-crates"
    public const string ArchiveFileName  "plotter-crates.zip"
    public const string NoticesFileName  "THIRD-PARTY-NOTICES-PlotterCrates.txt"

    public static string PackageVersion { get; }
        The package's version, read from the assembly: the date-stamp version
        (1.<years>.<day of year>.<minute of day>) in the form NuGet gives a package version. The
        registered bundle names this version.

public static class PlotterRustCrate
    public const string CrateName        "codebrix-plotter" (as a frontend's Cargo.toml names it)
    public const string RustName         "codebrix_plotter" (as Rust source names it)


COMPLETE EXAMPLES
=================
1 - THE BUILD PROGRAM: register, materialize, build, serve the notices.

    using System;
    using System.IO;
    using System.Threading.Tasks;
    using CodeBrix.WebPlatform.FrontendBuilder;
    using CodeBrix.WebPlatform.FrontendBuilder.Crates;
    using CodeBrix.WebPlatform.Plotter;
    using CodeBrix.WebPlatform.WebGpu;
    using CodeBrix.WebPlatform.WebGpu.Animation;

    public static class Program
    {
        public static async Task<int> Main()
        {
            // Before anything is materialized, or the frontend's dependency on codebrix-plotter is
            // "no matching package". It registers the WebGpu and Animation bundles first.
            PlotterCrates.Register();

            var frontend = new PlatformFrontend(new PlatformFrontendOptions
            {
                FrontendDirectory = "frontend",
                BackendAssemblyPath = "backend/MyApp.Api/bin/Release/net10.0/MyApp.Api.dll",
                Output = Console.Out,
            });
            try
            {
                await frontend.MaterializeAsync();
                await frontend.BuildAsync(FrontendConfiguration.Release, "backend/MyApp.Api");
            }
            catch (FrontendBuildException exception)
            {
                Console.Error.WriteLine(exception.Message);
                return 1;
            }

            var notices = string.Join(
                "\n\n\n",
                File.ReadAllText("THIRD-PARTY-NOTICES.txt"),
                PlatformCrates.ReadNotices(),
                WebGpuCrates.ReadNotices(),
                AnimationCrates.ReadNotices(),
                PlotterCrates.ReadNotices());
            frontend.WriteBuiltFile("backend/MyApp.Api", "THIRD-PARTY-NOTICES.txt", notices, FrontendConfiguration.Release);
            return 0;
        }
    }

2 - A FRONTEND APPLICATION: fonts once, a plot, a button that adds data.

    use codebrix_plotter::axes::{AxisPosition, LinearAxis};
    use codebrix_plotter::browser::PlotCanvas;
    use codebrix_plotter::series::LineSeries;
    use codebrix_plotter::{DataPoint, PlotModel, PlotterColors, SharedPlotModel};
    use codebrix_webgpu_animation::text::FontRegistry;
    use dioxus::prelude::*;

    pub fn start() {
        dioxus::launch(App);
    }

    #[component]
    fn App() -> Element {
        // The fonts, fetched once and shared (the plot draws no text before they are in).
        let fonts = use_resource(load_fonts); // load_fonts: see FONTS
        let state = fonts.read();
        match &*state {
            Some(Ok(fonts)) => rsx! { Dashboard { fonts: fonts.clone() } },
            Some(Err(message)) => rsx! { p { "The fonts could not be loaded: {message}" } },
            None => rsx! { p { "Loading..." } },
        }
    }

    #[component]
    fn Dashboard(fonts: FontRegistry) -> Element {
        let model = use_hook(|| {
            let mut m = PlotModel { title: "Samples".into(), background: PlotterColors::WHITE, ..Default::default() };
            m.axes.push(LinearAxis::new(AxisPosition::Bottom));
            m.axes.push(LinearAxis::new(AxisPosition::Left));
            m.series.push(LineSeries::default());
            SharedPlotModel::new(m)
        });
        let add = {
            let model = model.clone();
            move |_| {
                model.update(|m| {
                    if let Some(line) = m.series.get_as_mut::<LineSeries>(0) {
                        let x = line.points.len() as f64;
                        line.points.push(DataPoint::new(x, (x / 4.0).sin()));
                    }
                });
                model.invalidate_plot(true); // the canvas draws one new frame
            }
        };
        rsx! {
            button { onclick: add, "Add a point" }
            PlotCanvas { model: model.clone(), fonts, class: "h-[480px] w-full" }
        }
    }

3 - A MODEL ON THE HOST (a test of your own, an SVG on a backend-free tool, a check of a layout):

    use codebrix_plotter::axes::{AxisCommon, AxisPosition, LinearAxis};
    use codebrix_plotter::rendering::RecordingRenderContext;
    use codebrix_plotter::series::{LineSeries, SeriesCommon};
    use codebrix_plotter::{DataPoint, LineStyle, PlotModel, PlotterColors, PlotterRect, PlotterThickness};

    pub fn styled_model() -> PlotModel {
        let mut model = PlotModel {
            title: "Readings".into(),
            subtitle: "last hour".into(),
            default_font: "Roboto".into(),       // a family registered in the FontRegistry
            default_font_size: 12.0,
            background: PlotterColors::WHITE,    // the view clears with it (the model does not paint it)
            plot_area_border_color: PlotterColors::GRAY,
            padding: PlotterThickness::uniform(12.0),
            ..Default::default()
        };
        model.axes.push(LinearAxis {
            axis: AxisCommon {
                position: AxisPosition::Left,
                key: "y".into(),
                title: "Temperature".into(),
                unit: "°C".into(),
                major_gridline_style: LineStyle::Solid,
                minimum: 0.0,                    // NaN (the default) = automatic
                ..Default::default()
            },
            ..Default::default()
        });
        model.axes.push(LinearAxis::new(AxisPosition::Bottom));
        model.series.push(LineSeries {
            series: SeriesCommon { title: "Probe 1".into(), y_axis_key: "y".into(), ..Default::default() },
            points: vec![DataPoint::new(0.0, 20.5), DataPoint::new(1.0, 21.0), DataPoint::new(2.0, f64::NAN), DataPoint::new(3.0, 22.4)],
            stroke_thickness: 1.5,
            ..Default::default()
        });
        model
    }

    pub fn texts_of_the_styled_model() -> Vec<String> {
        let mut model = styled_model();
        model.update(true);
        let mut rc = RecordingRenderContext::new();
        model.render(&mut rc, PlotterRect::new(0.0, 0.0, 800.0, 500.0));
        assert!(model.get_last_plot_error().is_none());
        rc.texts().into_iter().map(str::to_string).collect() // title, subtitle, axis titles, labels
    }

4 - AN SVG WITH REAL TEXT METRICS on the host (the same measurer the live plot uses):

    use codebrix_plotter::rendering::{FontTextMeasurer, SvgExporter, SvgTextMode};
    use codebrix_plotter::PlotModel;
    use codebrix_webgpu_animation::text::FontRegistry;

    pub fn measurer(roboto_regular: Vec<u8>, roboto_bold: Vec<u8>) -> Result<FontTextMeasurer, String> {
        let fonts = FontRegistry::new();
        fonts.register_font(roboto_regular, Some("Roboto"))?; // the first font is the default
        fonts.register_font(roboto_bold, Some("Roboto Bold"))?; // weight >= 600 of "Roboto" uses it
        Ok(FontTextMeasurer::new(fonts))
    }

    pub fn svg_with_outlines(model: &mut PlotModel, regular: Vec<u8>, bold: Vec<u8>) -> Result<String, String> {
        let exporter = SvgExporter { text_measurer: Some(measurer(regular, bold)?), text_mode: SvgTextMode::Outlines, ..SvgExporter::new(800.0, 500.0) };
        Ok(exporter.export_to_string(model))
    }

More: the interactive plot, two plots on one canvas, PNG and SVG downloads (THE VIEW, OUTPUT),
the backend-data route (DATA FROM A BACKEND), the custom series, axis and annotation (WRITING A
CUSTOM ...). The sample PlotterDemo has every series, axis and annotation type on a gallery page.


MINIMUM VIABLE PROJECT TEMPLATE
===============================
The build program's project file (the application's other projects do not reference the
package):

    <Project Sdk="Microsoft.NET.Sdk">

      <PropertyGroup>
        <OutputType>Exe</OutputType>
        <TargetFramework>net10.0</TargetFramework>
      </PropertyGroup>

      <ItemGroup>
        <PackageReference Include="CodeBrix.WebPlatform.FrontendBuilder.ApacheLicenseForever" Version="<the platform version this package pins>" />
        <PackageReference Include="CodeBrix.WebPlatform.Plotter.ApacheLicenseForever" Version="<the package version>" />
      </ItemGroup>

    </Project>

and in the frontend's Cargo.toml:

    [dependencies]
    codebrix-plotter = "<the version in the package's archive>"
    codebrix-webgpu-animation = "<the version in the WebGpu.Animation package's archive>"
    dioxus = { version = "<the platform's dioxus version>", default-features = false, features = [...] }


PERFORMANCE TIPS
================
  - Build the model ONCE (use_hook) and change it; invalidate_plot(true) once per batch of new
    values, not per value (the view updates once per frame however many calls came).
  - invalidate_plot(false) when only the look or the view changed (no data re-read; a contour
    series traces its contours again on every update(true)).
  - Keep x SORTED in line-type series: the visible window is then found by binary search.
  - For dense lines set a decimator (`Some(Rc::new(Decimator::decimate))`) and no markers; for
    dense scatter plots a bin_size.
  - Streaming: explicit axis minimum / maximum for the window, append in place, drop old points.
  - Prefer solid lines for very long traces: dashes are expanded into many small strokes.
  - Heat maps: keep the Bitmap render method (one picture, rebuilt only with the data); call the
    series' invalidate() only when its data changed.
  - Several plots on one canvas: give each layer an area (its renderer's targets then fit its
    drawing).
  - Keep one FontTextMeasurer / one WebGpuRenderContext per plot: they keep measured and laid-out
    text and uploaded pictures.
  - A still plot costs nothing per frame (the canvas idles): do not run the canvas clock for a
    static dashboard.
  - Register() only records the bundle; the archive is read when the build needs it.
See LIVE DATA AND PERFORMANCE for the measured numbers.


COMMON PITFALLS TO AVOID
========================
  - Referencing the package from the backend or a library instead of the BUILD PROGRAM: the
    plotter-crates/ folder is copied beside the program that references the package. Fix:
    reference it from the build program.
  - Calling PlotterCrates.Register() after MaterializeAsync, or not at all: the frontend's
    `codebrix-plotter = ...` is then "no matching package" for cargo. Fix: register first.
  - A FrontendBuilder of another platform version than the Core the package pins: NuGet reports a
    conflict. Fix: the platform packages of the version the package (and its WebGpu.Animation)
    pins.
  - Using the package id as a namespace (`using CodeBrix.WebPlatform.Plotter.ApacheLicenseForever;`
    does not compile). Fix: `using CodeBrix.WebPlatform.Plotter;`.
  - No text in the plot: no font registered yet, or a family name that is not registered. The
    plot draws without text and says so in model.get_last_plot_error() / layer.last_plot_error().
    Fix: register fonts (from bytes) before the plot shows, or invalidate after registering; name
    registered families only.
  - Bold titles drawn regular: no "<family> Bold" is registered for the family they resolve to
    (with an empty default_font, the registry's first family). Fix: register the bold face as
    "<family> Bold" ("Roboto Bold" beside "Roboto"), or give a resolver.
  - Changing the model and seeing nothing: there is no change notification. Fix: invalidate_plot
    (true for data, false for the look) after every change.
  - A PANIC "the shared plot model is borrowed just now": a closure that runs inside the model (a
    label formatter, a decorator, your series' code) called read / update / borrow on its own
    SharedPlotModel. Fix: try_read / try_update there, or capture what it needs by value.
  - Building the model in the component body instead of use_hook: every render makes a new model
    and the canvas replaces the shown one (the view resets). Fix: `let model = use_hook(||
    SharedPlotModel::new(build()))`.
  - A SharedPlotModel as a #[component] property that "does not update": handles are equal by
    IDENTITY (PartialEq is SharedPlotModel::ptr_eq), so the component renders again when it is
    handed another model, not when the model it shows changes. Fix: invalidate_plot after a
    change (the plot redraws by itself); hand a new handle only to show another model.
  - An invisible plot: PlotCanvas fills the element its `class` sizes; a parent of no height
    shows nothing. Fix: give the class a height (h-96, h-[500px]).
  - Struct literals that do not compile: the common members are one level down. Fix:
    `LinearAxis { axis: AxisCommon { position: AxisPosition::Left, ..Default::default() },
    ..Default::default() }`, or LinearAxis::new(AxisPosition::Left) and set fields.
  - Reading actual_minimum(), plot_area() or actual_color() before an update / render: NaN or
    empty. Fix: model.update(true) (and render or layout for geometry) first.
  - A bar series with x_axis_key naming the category axis: an update error. In .NET and here a
    BarSeries' X axis is the VALUE axis and its Y axis the CATEGORY axis; put the category axis at
    the bottom for columns, on the left for bars.
  - Polar points as (angle, radius): they are DataPoint(x = MAGNITUDE, y = ANGLE).
  - Math text as `x^2`: the braces are required, `x^{2}`.
  - Date axis values as Unix seconds: a DateTimeAxis plots DAY NUMBERS (DateTimeAxis::to_double /
    to_double_utc / create_data_point); a TimeSpanAxis plots seconds (TimeSpanAxis::to_double).
  - A format string the translator refuses ("C2", "D", "X", an unclosed quote, `z` on a date
    without an offset): reported as the plot's error, the label falls back. Fix: a translatable
    .NET format, or a label_formatter closure.
  - Hit-testing a model that was never rendered: elements answer from what they drew last, so
    nothing hits. Fix: render (the plot layer does) before hit-testing.
  - A plot inside a long scrolling page "stealing" the wheel: it claims the wheel over the plot
    area. Fix: leave_wheel_to_page (Ctrl + wheel then zooms).
  - A PlotLayer on a canvas of your own that never redraws after a change: the canvas idles and
    nobody asked for a frame. Fix: layer.attach(&layers). On your own canvas also take the
    canvas's properties from layer.canvas_settings() (the canvas host's own default suppresses the
    context menu, which the web bindings leave to the browser), call layer.pointer_left() from
    pointerleave, and layer.handle_context_menu / handle_extra_button from the element's
    contextmenu / mousedown / mouseup (VIEW). Or keep PlotCanvas and give it layers_below /
    layers_above for layers of your own.
  - export_png outside a WebGpuBoundary: use_gpu() has no context there. Fix: put the component
    that exports inside a WebGpuBoundary (OUTPUT shows it).
  - An SVG without text: SvgExporter's text_measurer was None. Fix: give it the plot's
    FontTextMeasurer.
  - Eased commands that seem to do nothing on a page that PAUSED its own canvas clock: an eased
    command waits at its start until that clock moves (drags act at once). Fix: resume or step the
    clock, or turn eased_view off while the clock is paused.
  - Two views of one model driven with set_animation_time from two clocks: the model's clock jumps
    between them and animations end at once. Fix: each view its own AnimationViewId and
    advance_animation_clock (the plot layer does this).
  - Translucent fills paler than in the .NET pictures: the WebGpu family blends in linear light.
    Fix (where it matters): more alpha, or an opaque lighter colour.
  - Waiting for events (C# had a few legacy ones): there are none. Use on_tracker
    (set_tracker_callback), commands of your own, and the hit test.
  - Copying a .NET model with Cross / Plus / Star markers and an automatic stroke: .NET draws
    nothing for them; here they are drawn in the series' colour. Fix: MarkerType::None if you
    relied on that.
  - Values a logarithmic axis cannot show (<= 0) are left out of its range and not drawn; a
    category axis with a non-integer value names no category.
  - Treating PackageVersion as SemVer: it is a date stamp; its parts say nothing about API
    compatibility.


C# TO RUST, SIDE BY SIDE
========================
For a developer coming from the .NET library CodeBrix.Plotter (the porting rule: C# type names
kept; members snake_case; the same argument order; C# default arguments are struct fields with
Default; where C# throws, Rust returns Result or Option and the error says what to do).

  C# (CodeBrix.Plotter)                               Rust (codebrix_plotter)
  var model = new PlotModel { Title = "T" };          let mut model = PlotModel { title: "T".into(), ..Default::default() };
  model.Axes.Add(new LinearAxis {                     model.axes.push(LinearAxis { axis: AxisCommon {
      Position = AxisPosition.Left, Key = "y" });         position: AxisPosition::Left, key: "y".into(), ..Default::default() },
                                                          ..Default::default() });   (or LinearAxis::new(AxisPosition::Left))
  new LineSeries { Title = "a", YAxisKey = "y" }      LineSeries { series: SeriesCommon { title: "a".into(), y_axis_key: "y".into(),
                                                          ..Default::default() }, ..Default::default() }
  series.Points.Add(new DataPoint(x, y))              series.points.push(DataPoint::new(x, y))
  series.ItemsSource = data; DataFieldX = "T" ...     series.points = data.iter().map(|d| DataPoint::new(d.t, d.v)).collect()
  new BarSeries { ItemsSource = d, ValueField = "V" } BarSeries { items: d.iter().map(|x| BarItem::new(x.v)).collect(), .. }
  categoryAxis.Labels.Add("Q1")                       CategoryAxis::with_labels(AxisPosition::Bottom, ["Q1", ..]) / axis.labels.push(..)
  ((IPlotModel)model).Update(true)                    model.update(true)
  ((IPlotModel)model).Render(rc, rect)                model.render(&mut rc, rect)
  model.InvalidatePlot(true)                          shared.invalidate_plot(true)   (SharedPlotModel; PlotView::invalidate_plot)
  model.GetLastPlotException()                        model.get_last_plot_error()   (Option<&PlotterError>)
  model.GetAxis("y")                                  model.get_axis("y")? / get_axis_as::<LinearAxis>("y")
  axis.ActualMinimum, axis.Scale                      axis.actual_minimum(), axis.scale()   (getters)
  axis.IsReversed (read-only)                         axis.is_reversed()   (start_position > end_position)
  axis.Transform(x, y, yAxis)                         x_axis.transform_xy(x, y, y_axis)   (on &dyn Axis)
  axis.Zoom(x0, x1); axis.Pan(delta); axis.Reset()    axis.zoom_range(x0, x1); axis.pan(delta); axis.reset()
  axis.LabelFormatter = v => $"{v:0} k"               axis.label_formatter = Some(Rc::new(|v| format!("{v:.0} k")))
  model.Culture = CultureInfo.InvariantCulture        (no Culture: always the invariant culture; a label_formatter for anything else)
  axis.StringFormat = "0.00"                          axis.string_format = "0.00".into()   (the .NET format, translated)
  DateTimeAxis.ToDouble(dateTime)                     DateTimeAxis::to_double(primitive_date_time) / to_double_utc(offset_date_time)
  DateTimeAxis.CreateDataPoint(t, v)                  DateTimeAxis::create_data_point(t, v)   (t: time::PrimitiveDateTime)
  TimeSpanAxis.ToDouble(timeSpan)                     TimeSpanAxis::to_double(time::Duration)
  new double[,] { { 1, 2 }, { 3, 4 } }                ValueGrid::from_columns(vec![vec![1.0, 2.0], vec![3.0, 4.0]])?
  PlotterColor.FromArgb(a, r, g, b)                   PlotterColor::from_argb(a, r, g, b)
  PlotterColors.SteelBlue; PlotterColors.Automatic    PlotterColors::STEEL_BLUE; PlotterColors::AUTOMATIC
  color.ChangeIntensity(1.2) (extension)              color.change_intensity(1.2)   (method)
  PlotterPalettes.Viridis(256); PlotterPalettes.Hot64 PlotterPalettes::viridis(256); PlotterPalettes::hot64()
  FontWeights.Bold                                    FontWeights::BOLD
  element.Tag = obj                                   element.tag = Some(ElementTag(Rc::new(obj)))
  series.XAxis (resolved)                             series.x_axis_index() + ctx.axis(index) / model.axes[index]
  class MySeries : XYAxisSeries { override Render }   struct MySeries { series: SeriesCommon, .. } + impl Series { fn render .. }
  base.Render(rc) in an override                      the free functions of axes::defaults (axes); series::tracking (series)
  IRenderContext                                      trait RenderContext   (same members; slices; Option for null)
  SkiaRenderContext                                   WebGpuRenderContext   (over the Animation crate's VectorScene)
  context.TypefaceResolver = (family, weight) => ..   FontTextMeasurer::with_resolver(fonts, Rc::new(|registry, family, weight| ..))
  model.RenderingDecorator = rc => new Xkcd...(rc)    model.use_hand_drawn_style(XkcdRenderingOptions::default())
  rc.DrawMathText(p, "x^{2}", ...)                    draw_math_text(rc, p, "x^{2}", ...)
  PngExporter.Export(model, stream, w, h, dpi)        PngExporter { width, height, scale: dpi / 96.0, .. }.export(&gpu, &mut model, &measurer).await?
  new SvgExporter { Width, Height }.Export(m, s)      SvgExporter { text_measurer: Some(m), ..SvgExporter::new(w, h) }.export_to_string(&mut model)
  JpegExporter, PdfExporter                           (not in the crate: the application's own backend - OUTPUT)
  model.ToCode(); PlotCommands.CopyCode               (not present: no source code is emitted)
  new PlotController()                                PlotController::with_desktop_bindings()   (PlotController::new() is the WEB table)
  controller.BindMouseDown(PlotterMouseButton.Left,   controller.bind_mouse_down(PlotterMouseButton::Left, PlotCommands::pan_at())
      PlotCommands.PanAt)
  controller.UnbindAll()                              controller.unbind_all()
  new DelegatePlotCommand<PlotterKeyEventArgs>(       DelegatePlotCommand::new("name", |view, controller, args: &mut PlotterKeyEventArgs| ..)
      (v, c, a) => ..)
  IPlotView / IView / IController                     trait PlotView (a view of your own); PlotLayer and PlotCanvas are the shipped view
  a PlotView control of a UI framework                PlotCanvas { model, fonts, class }   (Dioxus) or a PlotLayer on a WebGpuCanvas
  model.SyncRoot, lock (...)                          (none: one thread; SharedPlotModel's RefCell borrows, and the try_ methods)
  plotView.ShowTracker / TrackerChanged handlers      PlotCanvas on_tracker / PlotLayer::set_tracker_callback   (no public events, as in .NET)
  model.HitTest(args); element.Select()               model.hit_test(&args) / hit_test_first; model.element_mut(r)?.select()
  HistogramHelpers.Collect(samples, bins, options)    HistogramHelpers::collect(samples, bins, &options)?
  new FunctionSeries(Math.Sin, 0, 10, 0.1, "sin")     FunctionSeries::new(f64::sin, 0.0, 10.0, 0.1, "sin")
  Decimator.Decimate                                  Decimator::decimate   (series.decimator = Some(Rc::new(Decimator::decimate)))
  the library's own PNG / BMP / JPEG codecs           codebrix-webgpu's decode_png / decode_jpeg -> PlotterImage::from_rgba; no BMP
  throws (ArgumentException ...)                      Err(PlotterError) with a message saying what to do; data never panics

FORMAT STRINGS: the .NET number, date, time-span and composite formats are TRANSLATED by the
library itself (FORMAT STRINGS); what it cannot translate - the currency format C, the integer
formats D X B, unknown letters, an offset (z) of a date that has none - is an error that says so,
never a silent guess.


DELIBERATE DIFFERENCES FROM THE .NET LIBRARY
============================================
Where the .NET library's observed behaviour was a defect for a reader of the plot, or does not fit
a real-time browser library, this library does what is best for itself. Each line: what .NET does
-> what this library does. (Names, concepts and, unless listed, every observed layout and draw
order are the .NET library's.)

THE WEB AND THE BROWSER
  - Default bindings: the .NET table -> a WEB table; the .NET table is the one-call preset
    with_desktop_bindings() (less CopyCode and Shake).
  - The wheel: a view takes every turn -> claimed only where it would zoom (plot area, a zoomable
    axis), and never with leave_wheel_to_page unless Ctrl is held.
  - Pinch: zooms about the FIRST finger and pans by it -> zooms about the CENTRE of the touches
    and pans by the centre's move (as the .NET documents say).
  - Touch tracker: hidden at the first move of the finger -> follows the finger.
  - Hover tracker outside the plot area: stays where it was -> hides.
  - A tracker on a series with nothing between its points (scatter; a line without
    interpolation): none -> the nearest data point.
  - Trackers after a pan, zoom or new data: stale -> they look again.
  - Entering with Shift or Ctrl held: no hover tracker -> the binding without modifiers runs
    (an exact binding still wins).
  - Keys that type a symbol: the Shift counts -> it is dropped ("+" and "=" are Add).
  - A cancelled pointer: (no such event) -> ends its gesture without acting.
  - A new hover or touch while one is still in progress: -> the old one is completed first.
  - Two touches on one spot, or a touch event with no touches: -> scale 1, a still event.
  - The tracker and the zoom rectangle: the host's controls -> drawn in the canvas, default looks
    of this library's own, replaceable by a closure.
  - Copy code (Ctrl + Alt + C) and Shake: bound -> absent / unbound.

TEXT, FONTS AND COLOUR
  - Fonts: system lookup unless a resolver -> fonts from bytes only, never a system font; no font
    -> no text, reported as a plot error; a missing glyph reported once per font and character.
  - Translucent colours: blended in sRGB values -> in LINEAR LIGHT (the WebGpu family's canvas
    convention): see-through fills look paler (argb(60, 255, 215, 0) over white: (255, 246, 195)
    -> (255, 246, 227)); the PNG output blends the same way.
  - Perceptual palettes: tables -> the colorous maps: viridis, inferno, magma and plasma within a
    step or two per channel; CIVIDIS a fitted curve, several steps off in places (by eye, close).
  - Simple palettes: a few entries one step off at exact integer boundaries.
  - Colour interpolation outside 0..1: wraps -> saturates.
  - PlotterColor::parse: no colour names -> colour names accepted too.
  - Text on the screen and in PNG files: Skia's text -> the Animation crate's COVERAGE TEXT by
    default (glyph masks on whole device pixels with a browser's edge weight; a glyph moves up to
    half a device pixel; turns that are not quarter turns and glyphs above 64 device pixels as
    outlines), or glyph outlines with TextRendering::Outlines (TEXT RENDERING).
  - Math text: rotation with 5-decimal sine and cosine -> exact (runs differ by up to 1e-3 units).
  - Hand-drawn style: font "Humor Sans" by default -> no font change by default (none is
    bundled); wobble pseudo-random -> seeded per shape (a still plot never shimmers; hiding one
    series does not move the others); the seed and the number of passes are options; every shape
    sketched over its whole length -> cut to the clip first and the sketch capped per shape and per
    frame (a very long or very dense shape gets lazier wobbles, or is drawn unroughened).
  - Text in the output: optionally unshaped -> always shaped.
  - Bold text with no family named: the default typeface's bold -> "<first registered family> Bold".
  - Hand-drawn corners and ends: -> corners sharper than 30 degrees kept, ends jittered slightly;
    sketched strokes are never snapped to pixels.
  - A thin sharp fill (PreferSharpness): may vanish -> keeps at least one device pixel.
  - A dashed stroke of more than MAX_DASHES_PER_STROKE dashes: every dash -> drawn solid.

AXES
  - A logarithmic axis ending exactly at 1000: labelled 900 -> 1000.
  - pan(delta) on a logarithmic axis: shifts the linear ends by a log amount -> pans in log space.
  - A non-integer logarithmic base at low density: some powers unlabelled -> every power labelled.
  - Year intervals: minor ticks every 31 years -> yearly (the minor step).
  - DateTimeAxis minor_interval_type: no effect -> sets the minor unit.
  - Week numbers (ww / w): also inside quotes -> only outside quotes.
  - Date format K / zzz: the machine's time zone -> the axis' time_zone offset; z on a date without
    an offset: the machine's offset -> an error. U: converts local to UTC -> no conversion.
  - Time-span labels: '.' and an escaped "\:" fail -> accepted.
  - A date out of range: throws -> no value (an empty label); a zero precision rounds nothing.
  - Ticks near zero: "-0" or "5.55e-17" -> exactly 0.
  - More ticks than the cap: the first 1000 kept (a long category axis labelled part way) -> every
    k-th multiple kept across the whole range.
  - A zoom or pan to a meaningless or unrepresentable range: odd ranges -> ignored.
  - Pan and zoom: the offset stays stale until the next layout -> scale and offset at once.
  - Default pan and zoom of an axis with a transform of its own: any end -> an end the axis can
    show and place back (a pan is shortened, never turned into a zoom).
  - Empty minor-tick draw calls: made -> not made (no visible difference).
  - A huge integer logarithmic base: a minor tick per mantissa (slow) -> none.
  - CategoryAxis.GetValue(NaN): the first label -> none.
  - Colour axes: some answer IsXyAxis true (could become a default x axis) -> no colour axis is an
    XY axis.
  - LinearColorAxis +infinity without a high colour: index 1 -> the nearer end; LogarithmicColorAxis
    +infinity: the first colour -> the last; band ends of a logarithmic colour axis: linear -> on
    the log scale.
  - CategoryColorAxis NaN: category 0 -> the invalid colour. RangeColorAxis: a value equal to the
    top bound is invalid -> the high colour (when set); an index outside the ranges throws -> the
    invalid colour.
  - Polar angle axis: drawn in both passes -> once (spokes, then labels); spokes misplaced when the
    start angle is not 0 or for a sector -> at the label values; labels centred only straight up or
    down; the inverse transform and an interpolated tracker answer radians -> the axis' units; an
    automatic angle range draws no labels -> draws them; axes given the other way round throw ->
    drawn.
  - Full-plot-area polar plots: corner points beyond the maximum culled -> the clip reaches the
    farthest corner; over-panning sticky -> the mid shift held within +-0.5; whole rings clipped to
    the plot area; rings drawn over at most 36,000 degrees.
  - Polar tracker line_extents: -> the plot area; a 0-thickness border: drawn -> not drawn.
  - PlotterRect with a negative size: throws -> clamped to 0.
  - An untranslatable label format: the plot fails -> reported, the plot drawn.
  - A model rendered before any update: wrong or empty -> updated first.

SERIES
  - Cross, Plus and Star markers with the automatic stroke: nothing drawn -> drawn in the series'
    (marker) colour (line, scatter, point annotation).
  - Splines: the canonical spline leaves out the first point; Catmull-Rom can stop a step short ->
    every curve from the first point to the last.
  - The decimator: the last point of the final column left out -> kept.
  - line_legend_position: at the first / last point even when undefined -> the first / last valid.
  - Legend symbol of a line with LineStyle::None: a line -> the marker only.
  - A broken area (NaN points): not filled at all -> filled run by run.
  - AreaSeries: has labels / line legend / broken-line pen / decimator -> not offered.
  - Scatter points without a value beside a colour axis: left out -> drawn in the marker fill (as
    the .NET documents say); infinite coordinates left out of the extent; +infinity without a high
    colour -> the last colour; min / max value with no values -> NaN.
  - The tracker on a smoothed line: on the curve -> on the raw polyline.
  - Two- and three-colour lines: line_style2 / dashes2 / the lo / hi styles ignored -> honoured (a
    None style leaves that band out); a limit the axis cannot place: the whole line in color2 ->
    below every value.
  - Two-colour area: a None style still draws -> draws no line; smoothed chunks meet at the limit;
    the limit crossing on a log axis is found on the screen segment (no bent line); an unplaceable
    limit or constant baseline goes to the axis' end (the fill is kept).
  - Extrapolation line: ordinary bands in the raw colour (automatic: invisible) -> the actual
    colour; an automatic extrapolation colour / style drawn as their actual values; an undefined
    interval skipped.
  - A stem of no length: -> counts by its point (tracker, hit test).
  - Labels out of view: formatted -> not formatted.
  - Stair step: a None style draws solid -> draws nothing (None vertical style: no verticals).
  - Linear bars: width from the smallest SIGNED step in data order -> from the smallest distance
    between distinct x (measured on screen on a log axis).
  - FunctionSeries / FunctionAnnotation: a zero, infinite or wrong-way step or a count below 2 hang
    or run out of memory -> sample the start alone; samples are start + i x step (no drift); NaN
    samples left out; at most FunctionSeries::MAX_SAMPLES and FunctionAnnotation::MAX_RESOLUTION
    samples.
  - Bars: label_color without effect -> colours the labels; a NaN item shifts later bars to other
    categories -> they keep their categories; stacked series of different base values may leave the
    value range -> stay inside it; a label or tracker format with a missing argument replaces the
    drawing or throws -> an error is reported.
  - Error bars: NaN breaks the extent -> leaves it alone; a stacked extent roughly doubled -> the
    stack plus each error.
  - Interval bars: the default label "{2}" threw and stopped the plot -> "{2}" is the item's title.
  - Tornado bars: selection not drawn -> drawn; drawn over bar series in one slot -> a slot of its
    own; an empty label draws nothing.
  - Rectangle bars: NaN items break the extent -> left out; a log-unshowable coordinate at screen -1
    -> at the clip minimum; tracker point the rectangle's centre and names the axes.
  - Box plots: invalid items drawn through NaN -> not drawn; automatic median / mean dots invisible
    -> the stroke colour; tracker index the item's.
  - Histograms: NaN / zero-width items drawn and the extent broken -> left out; selection colour
    drawn; empty min / max -> NaN; the tracker names the axes.
  - Scatter error: an unshowable error end at screen -1 -> at the clip minimum.
  - Heat maps: the picture ignores reversed axes -> follows them; NaN cells grey when interpolating
    -> the invalid colour; label colour by HSV value -> by contrast; Edge coordinates: labels and
    tracker at the cell centres; a single row or column gets a width; empty data throws -> draws
    nothing; labels drawn only for visible cells and capped in size.
  - Contours: CONREC (cells in four triangles) -> marching squares (the same contours, other points,
    each one joined line); a NaN stops every contour -> only the lines beside it; explicit levels
    labelled too; labels at the middle of each line, only where visible; a count mismatch is a clear
    error.
  - Rectangle series: label_font_size absolute -> relative to the rectangle's height, as documented;
    tracker and hit test return nothing -> work (on drawn items).
  - Vector series: the shaft runs to the end and back when the head is before the end -> stops at
    the head; zero-length or non-finite items skipped; a NaN value no longer makes min_value NaN; the
    tracker names the item.
  - High/low and candles: dashes ignored -> honoured; an explicit line style replaced when the
    colour is automatic -> kept; NaN candles / volume bars drawn at NaN -> skipped; culled to the
    visible window (candles and volume widened by half a bar); trackers more than one x step away ->
    none; the volume tracker at the close price -> at the bar's top; OhlcvItem.FindIndex with guess
    -1 answers 0 -> no such guess.
  - Pie: a null and an empty label format differ -> both draw nothing; a negative angle_span draws
    nothing visible -> counter-clockwise slices; an arc can sweep forever for values that nearly
    cancel -> at most 360 degrees per slice; the tracker item is the slice index.
  - Out-of-view geometry (no visible difference): a polyline leaving the inflated clip reaches the
    context as several lines (dash phase kept), polygons gain edges along the inflated rectangle,
    invisible segments and wholly outside geometry are not drawn; an infinite coordinate stands for
    the clip edge (reached parallel to the axis when only one coordinate is infinite); huge
    coordinates do not overflow.

ANNOTATIONS AND LEGENDS
  - clip_by_x_axis / clip_by_y_axis = false: no visible effect -> not clipped by that axis (still by
    the model's area).
  - A path annotation's hit test: a point exactly on the line at tolerance 0 misses, the text box
    never hits -> both hit.
  - A sloped line annotation: ignores minimum_y / maximum_y, its text can end off screen -> limited
    to them and the y axis' range.
  - An empty text annotation: throws -> draws its box; a hidden text annotation can be hit -> only
    where visible.
  - A point annotation: Cross / Plus / Star invisible; text_position ignored; selection not drawn ->
    drawn / honoured / recoloured.
  - A polygon with LineStyle::None: no polygon -> the fill without an outline; the centroid ignores
    undefined corners; no area -> no text.
  - An ellipse without a size: drawn at NaN -> nothing. A smoothed polyline starts at its first
    point. A polyline through an undefined point still draws its text.
  - A transposed image annotation with one data coordinate: placed at NaN -> placed.
  - A horizontal legend with legend_max_width: rows below the second cut off -> as high as its
    rows. A group of hidden series takes a row -> none. Side positions rewrite legend_orientation ->
    laid out vertically, the field kept as set. The legend answers no hit test -> its items do.

OUTPUT
  - PNG: Dpi -> scale (a resolution chunk of 96 x scale); synchronous to a stream -> asynchronous
    bytes, on the GPU, with a GpuContext and a FontTextMeasurer.
  - SVG: needs no measurer -> takes the plot's FontTextMeasurer (none: no text, reported); added
    text_mode (text or glyph outlines), background, id_prefix, write_tool_tips; no stream overloads,
    no DOCTYPE.
  - JPEG, PDF, BMP: exporters / codecs -> none (OUTPUT says how a backend of yours makes them).

THE MODEL AND THE API
  - Math text is MEASURED as .NET measures it (the markup string for titles, axis titles, labels
    and text-annotation boxes), so boxes around math text are a little wide - kept for layout
    parity.
  - Culture, SyncRoot, ToCode / CopyCode, reflection binding (ItemsSource, DataField*, Mapping),
    the legacy events, IView / IController / ControllerBase, the PDF machinery for measuring text,
    ComparerHelper, HashCodeBuilder, ReflectionPath, ListBuilder and the stream / XML helpers: absent.
  - ArrayBuilder.CreateVector(x0, x1, 1): [NaN] -> [x0]; CreateVector with a step that does not
    reach: hangs -> an error; FindNearestPointOnPolyline of no points: (0, 0) -> None; ArgMin of
    no items -> None; values rounded to 15 significant digits (what .NET returns).

ANIMATION (none in .NET; these rules have no .NET counterpart)
  - None in .NET -> eased pan / zoom / reset, data transitions and entrances, opt-in and off by
    default (off: identical to the still library).
  - Several views of one model: one animation clock per model, moved by one driving view at a time.
  - Exports (SVG, PNG) in the middle of an animation: -> the final states; the live view goes on.
  - The tracker during a transition: -> answers for what is drawn, not the series' new values.
  - An eased command on a paused application clock: -> waits at its start until the clock moves.
  - A seek back before an animation that ended and was drawn: -> the final state.


WHAT THIS PACKAGE DOES NOT DO
=============================
  - No backend part and no plot-description format: nothing on a backend knows about plots; the
    application's own types carry its data.
  - No WebGL or CPU fallback: WebGPU only ("WebGPU is not available" otherwise).
  - No system fonts and no fallback font: text is drawn in fonts the application supplies as
    bytes.
  - No bidirectional text reordering within a line (one direction per line, the Animation crate's
    limit).
  - No JPEG or PDF output (an application's own backend can make those - OUTPUT); no BMP; no image
    codecs of its own (pictures come in decoded, through codebrix-webgpu's PNG / JPEG decoders).
  - No reflection binding: series are filled with values, not bound to objects.
  - No source-code generation of any kind (no ToCode, no CopyCode).
  - The .NET default bindings are not the default (they are a one-call preset).
  - No threads, no Send / Sync, no public events (the tracker callback and commands are the hooks).
  - No HTML widgets: the tracker and the zoom rectangle are drawn in the canvas.
  - No 3D plots, no maps, no plot import (as .NET).
  - No change notification: the caller invalidates (as .NET).
  - It fetches nothing and stores nothing; it carries no JavaScript.


BROWSERS: WHAT WAS AND WAS NOT RUN
==================================
  - GOOGLE CHROME ON LINUX, WITH WEBGPU (a real GPU, headless): the sample's self-test page - every
    gallery plot drawn without a plot error, the interaction at the controller seam and through the
    canvas's real listeners (the wheel claimed or left to the page, keys kept or not, the context
    menu, a REAL press of the Back button over the plot), the custom-elements page, the backend-data
    page (a request and a SignalR stream), PNG and SVG export with their downloads, and the
    clipboard's refusal on an insecure page. All passed.
  - COVERAGE TEXT in Chrome (the self-test, from the renderer's stats): every gallery plot hands
    all its texts over as coverage text and a gallery plot draws coverage glyphs from its atlas;
    the text-rendering page's coverage plots draw coverage glyphs with no fallback (their -90
    degree axis titles included) and its outline plots none (no atlas made); a still plot's scene
    built again rasterises and uploads no glyph; labels at 45 degrees fall back to outlines; the
    PNG export's pixel checks (its background, a flat colour, a see-through pixel) hold with
    coverage text at scale 2, coverage text and outlines differ in a PNG where the text is and
    only there, and partly covered text pixels of an opaque-background PNG lie on the browser's
    blend line of text and background colour. ON THE PAGE (the composited page read back by the
    test tool): partly covered text pixels of a plot with no model background over the page's own
    colour, and of a plot with an opaque model background, lie on the browser's blend line
    within a few steps; so do those of a legend entry of the text-rendering page's coverage plot
    (inside the plot area, lines crossing behind the legend). HOW it looks is judged by people (the sample's /text page compares the
    two settings with the browser's own text); no picture comparison exists.
  - Forward (XButton2) prevention: same code as Back, NOT checked. Ctrl + PageUp / PageDown: left
    to the browser, NOT exercised.
  - FIREFOX on Linux has no WebGPU: it shows the family's "WebGPU is not available" message where a
    plot would be; the sample was NOT run in it.
  - Other browsers (Chrome on Windows, macOS or Android, Edge, Safari): NOT run.
  - TOUCH ON A REAL DEVICE: NOT run. Pan, pinch, the touch tracker and a cancelled touch are tested
    on the host at the event-argument seam, with the canvas host's own input values.
  - LOOKS are judged by people beside the .NET reference pictures; no automated picture
    comparison exists.
  - NOT PROVEN IN A BROWSER: PlotCanvas's layers_below / layers_above (compiled only); a PlotLayer
    on a canvas of your own with canvas_settings, handle_context_menu and handle_extra_button (the
    sample's live page uses them; not confirmed in a browser); the values of last_render_stats;
    offer_download's answer when the browser refuses a download and the PNG readback's
    out-of-memory report; the layer drawing its kept scene when a new scene cannot be built
    (host-tested only); a real touch cancel on a device; the GPU memory a layer with its own area
    saves; panning or zooming the backend-data page's plot while it streams; an SVG in text mode
    opened in a viewer that lacks the fonts. PNG export runs only in a browser (the host build has
    no GPU backend), so it is tested there only.
    Coverage text: the edge colours where a crossing draw lies under the text, and the tracker's
    text (the in-layer checks are a legend entry and text on a model background); a real
    screen of pixel ratio 1.25 or 2 (pages were captured at ratio 2 by emulation only); the CPU
    time of rasterising glyphs in wasm; atlas eviction on a real GPU; tiling and mobile GPUs.

  - ANIMATION in Chrome: the self-test checks that animation off draws one frame, that an eased
    zoom ends exactly at the animation-off range and the canvas then idles, that a notch during an
    ease ends at the two-notch result, that a paused clock holds and a seek shows the state for its
    time, and that transitions and entrances end at the still drawing; two canvases of one model
    both ease (each drives when the user acts on it); an SVG export in the middle of a transition
    equals the still plot's. The feel (durations, easings) is judged by people; the browser's
    reduced-motion setting itself was NOT exercised (only the application's override); data
    transitions on large data were NOT measured.
  - LIVE DATA in Chrome: the live page streams, rolls its window in place without reallocating,
    pauses (no frame) and resumes from the paused time, rescales with hysteresis, and every one of
    its benchmark configurations ran (the numbers in LIVE DATA AND PERFORMANCE). A screen of pixel
    ratio 2 was NOT measured; true GPU time was not available (no timestamp queries on that
    device).


WORKING EXAMPLES ON GITHUB
==========================
The sample PlotterDemo - a gallery page per feature group (every series, axis and annotation
type), the interaction page, the backend-data page, the custom-elements page, PNG / SVG export and
a self-test:
    https://github.com/ellisnet/CodeBrix.WebPlatform.Plotter/tree/main/samples/PlotterDemo
    https://github.com/ellisnet/CodeBrix.WebPlatform.Plotter/tree/main/samples/PlotterDemo/frontend/src/pages
The backend-data route (your own wire types -> a PlotModel):
    https://github.com/ellisnet/CodeBrix.WebPlatform.Plotter/blob/main/samples/PlotterDemo/frontend/src/pages/station.rs
    https://github.com/ellisnet/CodeBrix.WebPlatform.Plotter/tree/main/samples/PlotterDemo/backend/PlotterDemo.Station
A series, an axis and an annotation of an application's own:
    https://github.com/ellisnet/CodeBrix.WebPlatform.Plotter/tree/main/samples/PlotterDemo/frontend/src/custom
PNG and SVG output and downloads:
    https://github.com/ellisnet/CodeBrix.WebPlatform.Plotter/blob/main/samples/PlotterDemo/frontend/src/pages/export.rs
Where the fonts are registered:
    https://github.com/ellisnet/CodeBrix.WebPlatform.Plotter/blob/main/samples/PlotterDemo/frontend/src/fonts.rs
Registration, paths and notices; a real frontend materialized with the bundle and built offline:
    https://github.com/ellisnet/CodeBrix.WebPlatform.Plotter/blob/main/tests/CodeBrix.WebPlatform.Plotter.Tests/PlotterCratesTests.cs
    https://github.com/ellisnet/CodeBrix.WebPlatform.Plotter/tree/main/tests/CodeBrix.WebPlatform.Plotter.Tests/Materialize
The crate's own unit tests (host), beside each module:
    https://github.com/ellisnet/CodeBrix.WebPlatform.Plotter/tree/main/src/CodeBrix.WebPlatform.Plotter/Rust/codebrix-plotter/src


QUICK REFERENCE CARD
====================
    // Build program (references the package):
    using CodeBrix.WebPlatform.Plotter;
    PlotterCrates.Register();                       // before MaterializeAsync (registers WebGpu + Animation first)
    string notices = PlotterCrates.ReadNotices();   // serve beside the platform's, WebGpu's, Animation's

    # Frontend Cargo.toml:
    codebrix-plotter = "<version in the archive>"
    codebrix-webgpu-animation = "<version in its archive>"       # FontRegistry

    // Fonts (bytes, once):
    let fonts = FontRegistry::new();
    fonts.register_font(bytes, Some("Roboto"))?;     // first = default; "Roboto Bold" for weight >= 600

    // A model:
    let mut m = PlotModel { title: "T".into(), default_font: "Roboto".into(), ..Default::default() };
    m.axes.push(LinearAxis::new(AxisPosition::Bottom));
    m.axes.push(LinearAxis { axis: AxisCommon { position: AxisPosition::Left, key: "y".into(), ..Default::default() }, ..Default::default() });
    m.series.push(LineSeries { series: SeriesCommon { title: "a".into(), y_axis_key: "y".into(), ..Default::default() }, points, ..Default::default() });
    m.legends.push(Legend::new(LegendPosition::RightTop, LegendPlacement::Inside));

    // Show it (Dioxus):
    let model = use_hook(|| SharedPlotModel::new(m));
    rsx! { PlotCanvas { model: model.clone(), fonts, class: "h-96 w-full" } }
    // Text: coverage text by default; glyph outlines instead:
    PlotCanvas { .., text_rendering: TextRendering::Outlines }      // layer.set_text_rendering(..), PngExporter { text_rendering, .. }

    // Change it:
    model.update(|m| { /* .. */ });  model.invalidate_plot(true);    // false: look / layout only
    // Inside a closure the model calls (formatter, decorator, own series): try_read / try_update

    // Input:
    PlotController::new()                     // web table (hover track, drag pan, Shift+drag zoom box, dbl-click reset, wheel)
    PlotController::with_desktop_bindings()   // the .NET table
    controller.bind_mouse_down(PlotterMouseButton::Left, PlotCommands::snap_track());
    PlotCanvas { .., controller, leave_wheel_to_page: true, on_tracker: move |hit| .. }
    PlotCanvas { .., pending: rsx! { p { "what the plot shows" } WebGpuPending {} } }   // a prerendered page

    // Query:
    model.get_last_plot_error();  model.plot_area();  model.hit_test_first(&HitTestArguments::new(p, 10.0));
    model.get_series_from_point(p, 20.0);  axis.common().actual_minimum();  model.reset_all_axes();

    // Output:
    SvgExporter { text_measurer: Some(measurer), ..SvgExporter::new(w, h) }.export_to_string(&mut model)
    export_png(&layer, &gpu, &measurer, &PngExporter { scale: 2.0, ..PngExporter::new(0.0, 0.0) }).await?
    offer_download(&bytes, "plot.png", "image/png")?

    // Remember: bar x axis = VALUE, y axis = CATEGORY; polar points (magnitude, angle);
    // dates are day numbers; math text x^{2}; NaN = automatic / undefined; "" = C# null.

Target: .NET 10 or later
License: Apache-2.0 (colorous under its own Apache-2.0 licence with its NOTICE)


================================================================================
END OF AGENT-README
================================================================================
