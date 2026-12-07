# CodeBrix.WebPlatform.Plotter Blueprints: Getting started with plots

These recipes cover the set-up every plot in a CodeBrix.WebPlatform frontend
shares: the crates the frontend names in its Cargo.toml, the fonts the plotter
draws its text in - handed over as bytes from the backend, registered once and
shared by every plot - and the `PlotCanvas` component that shows a
`SharedPlotModel` in a page at the size its surrounding element gives it. They
go on to the way the PlotterDemo sample keeps many charts in order: a
registry of plain builder functions grouped into pages, one helper that gives
every model the same background and default font, and a small seeded generator
for data that looks noisy but is the same on every run.

The last recipes are about the `PlotModel` itself: the smallest useful plot
(two titled linear axes and one line), the struct-literal forms that keep each
series type's own defaults, the title and subtitle, and the padding, frame,
background and fixed margins of the plot area. Reach for this file first when
you add plotting to a frontend, and come back to it whenever a plot draws no
text, has no size, or looks different from its neighbours.

This file is one of the CodeBrix.WebPlatform.Plotter blueprints. The [index](BLUEPRINTS-Index.md)
lists every recipe across all of the blueprint files and explains the
conventions the code blocks follow.

## Recipes in this file

- [Name the plotter crates and their companions in a frontend's Cargo.toml](#name-the-plotter-crates-and-their-companions-in-a-frontends-cargotoml)
- [Register the plot fonts once and share them with every plot](#register-the-plot-fonts-once-and-share-them-with-every-plot)
- [Show a plot model in a page with PlotCanvas](#show-a-plot-model-in-a-page-with-plotcanvas)
- [Keep many charts in a registry: one file per page, one line per page](#keep-many-charts-in-a-registry-one-file-per-page-one-line-per-page)
- [Give every model the same background and default font](#give-every-model-the-same-background-and-default-font)
- [Make repeatable pseudo-random data for demo and test plots](#make-repeatable-pseudo-random-data-for-demo-and-test-plots)
- [Draw the basic plot: two titled linear axes and one line](#draw-the-basic-plot-two-titled-linear-axes-and-one-line)
- [Write series and axis literals that keep each type's own defaults](#write-series-and-axis-literals-that-keep-each-types-own-defaults)
- [Style the plot title and subtitle](#style-the-plot-title-and-subtitle)
- [Set padding, the plot-area frame and background, and fixed margins](#set-padding-the-plot-area-frame-and-background-and-fixed-margins)

## Related blueprints

- [BLUEPRINTS-Plotter-Axes.md](BLUEPRINTS-Plotter-Axes.md) - every axis setting the basic plot leaves at its default
- [BLUEPRINTS-Plotter-LineAreaAndScatterSeries.md](BLUEPRINTS-Plotter-LineAreaAndScatterSeries.md) - the series types to put on those axes
- [BLUEPRINTS-Plotter-LegendsAnnotationsAndText.md](BLUEPRINTS-Plotter-LegendsAnnotationsAndText.md) - legends, notes and how the text is drawn
- [BLUEPRINTS-Plotter-AnimationAndInteraction.md](BLUEPRINTS-Plotter-AnimationAndInteraction.md) - pan, zoom, the tracker and the controller behind PlotCanvas
- [BLUEPRINTS-Plotter-LiveData.md](BLUEPRINTS-Plotter-LiveData.md) - changing a shown model while data streams in
- [BLUEPRINTS-ApplicationAndBuild.md](BLUEPRINTS-ApplicationAndBuild.md) - the build program, the backend that serves the fonts, and the rest of the application around the plots
- [BLUEPRINTS-NotYetCovered.md](BLUEPRINTS-NotYetCovered.md) - dark plots, font resolvers and several plots on one canvas, which no sample shows yet

---

## The crates, the fonts and the canvas

### Name the plotter crates and their companions in a frontend's Cargo.toml

**When you want this.** You add plotting to a CodeBrix.WebPlatform frontend and
need to know which crates to name, which to leave alone, and what pins the
platform expects.

**The shape.** The frontend names `codebrix-plotter` (from the Plotter package's
crate bundle), `codebrix-webgpu-animation` (its FontRegistry), and
`codebrix-webgpu` only when it uses the canvas host or the GPU context itself (this
sample does, for the self-test's input values and PNG export). `time`, `web-sys`,
`js-sys`, `wasm-bindgen` and `wasm-bindgen-futures` are named at exactly the
versions the platform's crate set carries. The release profile optimises for size
and does not strip. The application's own project file is the source of truth for
the versions.

**Code.**

```toml
# Adapted from CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/Cargo.toml
[dependencies]
# The platform's shared crate (the one set-up call, REST transport), written into `platform/` by the build program;
# the generated client code (src/generated) uses it.
codebrix-webplatform = { path = "platform/codebrix-webplatform" }
dioxus = { version = "...", default-features = false, features = ["minimal", "web", "router", "document", "mounted", "asset"] }
serde = { version = "...", features = ["derive"] }
serde_json = "..."
# The plotter, from the CodeBrix.WebPlatform.Plotter package's crate bundle (the build program registers it, and with it
# the WebGpu and Animation bundles it builds on).
codebrix-plotter = "..."
# The canvas host and the GPU context (the WebGpu package's crate), for the self-test's synthetic canvas input.
codebrix-webgpu = "..."
# The font registry the plots' text is drawn with (the Animation package's crate).
codebrix-webgpu-animation = "..."
# Dates and times, at the version the platform's crate set carries (the one the plotter's date and time-span axes
# take): the date gallery's data, and reading the station's RFC 3339 reading times (`parsing`).
time = { version = "...", features = ["parsing"] }
# The browser bindings, at the versions the platform's crate set carries: ...
web-sys = { version = "...", features = ["AddEventListenerOptions", "CssStyleDeclaration", "Document", "DomRect", "Element", "Event", "EventInit", "EventTarget", "FontFace", "FontFaceSet", "HtmlCanvasElement", "HtmlElement", "KeyboardEvent", "KeyboardEventInit", "Location", "MouseEvent", "MouseEventInit", "Performance", "WheelEvent", "WheelEventInit", "Window", "console"] }
js-sys = "..."
wasm-bindgen = "..."
wasm-bindgen-futures = "..."
```

```toml
# From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/Cargo.toml
[features]
# Hot reload for `dx serve`; never enabled for a build that ships.
devtools = ["dioxus/devtools"]

[profile.release]
opt-level = "z"
lto = true
codegen-units = 1
panic = "abort"
# No `strip`: wasm-bindgen needs the custom sections the linker writes; wasm-opt shrinks the file afterwards.
```

**Watch for.**
- Do not name colorous, kurbo, peniko, wgpu or the binding crates for plotting:
  the plotter uses them through its dependencies (AGENT-README THE FRONTEND SIDE).
- `codebrix-webgpu` is needed only for the canvas host itself (PNG output,
  several plots on one canvas, a layer of your own, or synthetic input as here).
  A frontend that only shows `PlotCanvas` components leaves it out.
- A version requirement the carried crate meets is enough for the codebrix-*
  crates (`"x.y"`); `time` must be exactly the platform's version.
- No `strip` in the release profile: wasm-bindgen needs the custom sections the
  linker writes; wasm-opt shrinks the file afterwards.
- The `devtools` feature is for `dx serve` hot reload only: the build program's
  `ServeFeatures = { "devtools" }` switches it on for `serve`, and no other build
  does.

**See also.** "Register the Plotter crate bundle in the build program before
anything is materialized" in BLUEPRINTS-ApplicationAndBuild.md; AGENT-README
"THE BUILD PROGRAM SIDE" and "THE FRONTEND SIDE".

### Register the plot fonts once and share them with every plot

**Also seen in.** `CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/main.rs` (the same font fetch, as the file's comment says)

**When you want this.** Every plot draws text (titles, tick labels, legends,
the tracker), and the plotter draws only in fonts the application hands it as
bytes: no system font, no fallback. Load them once at start-up and give the same
registry to every `PlotCanvas`.

**The shape.** The backend serves the font files (here through a generated REST
call, `font_file_bytes`). `load_fonts` fetches each file and registers it under
a family name in one `FontRegistry` (the Animation crate's type). The root
component runs it as a `use_resource` and provides the resource as context;
pages read it with `use_fonts()` and show `FontsPending` until it is ready.

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/fonts.rs
//! WHERE THE FONTS ARE REGISTERED: the plots' text is drawn in fonts the application gives the plotter as BYTES (never a
//! system font, no fallback font). This sample keeps them on its backend (PlotterDemo.Assets/Fonts/, each family with
//! its OFL.txt) and fetches them once at start-up with the generated `font_file_bytes` call, the way the GraphicsDemo
//! sample does, into ONE `FontRegistry` every plot shares:
//!
//!   "Roboto"       roboto-regular.ttf   (the catalogue's default font: registered first, so it is also the default)
//!   "Roboto Bold"  roboto-bold.ttf      (weights of 600 and more resolve to "<family> Bold": titles)
//!   "Open Sans"    opensans-regular.ttf

use codebrix_webgpu_animation::text::FontRegistry;
use dioxus::prelude::*;

use crate::generated::api::fonts;

/// The fonts: the backend's file name and the family name the registry knows it by, in registration order.
pub const FONT_FILES: [(&str, &str); 3] = [("roboto-regular.ttf", "Roboto"), ("roboto-bold.ttf", "Roboto Bold"), ("opensans-regular.ttf", "Open Sans")];

/// Fetches and registers the fonts.
pub async fn load_fonts() -> Result<FontRegistry, String> {
    let registry = FontRegistry::new();
    for (file, family) in FONT_FILES {
        let bytes = fonts::font_file_bytes(file).await.map_err(|e| format!("The font {family} ({file}) could not be read from the backend: {}", e.message()))?;
        registry.register_font(bytes, Some(family))?;
    }
    Ok(registry)
}

/// The page's font registry, once the fonts are in (a context the application provides).
pub fn use_fonts() -> Option<FontRegistry> {
    let fonts: Resource<Result<FontRegistry, String>> = use_context();
    let state = fonts.read();
    match &*state {
        Some(Ok(registry)) => Some(registry.clone()),
        _ => None,
    }
}

/// Shows what the fonts are doing while they are not there yet.
#[component]
pub fn FontsPending() -> Element {
    let fonts: Resource<Result<FontRegistry, String>> = use_context();
    let state = fonts.read();
    match &*state {
        Some(Err(message)) => rsx! { p { id: "fonts-failed", class: "text-red-700", "{message}" } },
        _ => rsx! { p { id: "fonts-pending", class: "text-sm text-slate-500", "Loading the fonts..." } },
    }
}
```

The root component starts the download and puts the resource (not its value)
into context; "Start the frontend: set-up call, fonts as a shared resource,
stylesheet, icon and router" in BLUEPRINTS-ApplicationAndBuild.md shows the
whole of it:

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/main.rs
    // The fonts, fetched once from the backend (fonts.rs) and shared by every plot.
    let fonts: Resource<Result<FontRegistry, String>> = use_resource(fonts::load_fonts);
    use_context_provider(|| fonts);
```

A page waits for the fonts like this:

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/shell.rs
    let Some(fonts) = use_fonts() else { return rsx! { FontsPending {} } };
```

**Watch for.**
- The FIRST registered font is the default family (an element with no font,
  and a model with an empty `default_font`, use it).
- Register the bold face as "<family> Bold": a weight of 600 or more (plot
  titles are 700) resolves to it. With an empty family it is the bold face of
  the first family, so bold titles are bold without setting `default_font`.
- Until a font is registered, text is not drawn and the model reports it
  through `get_last_plot_error()`; fonts registered later are used from the
  next scene, so invalidate the model after registering them.
- Name `codebrix-webgpu-animation` in the frontend's Cargo.toml: the registry
  is that crate's type.
- `FontRegistry` is a cheap handle: cloning it into each `PlotCanvas` shares the
  same registry.

**See also.** "Serve font files from an embedded asset library with entity
tags and caching" in BLUEPRINTS-ApplicationAndBuild.md; "Use the plot's font
files as web fonts of the page too" in BLUEPRINTS-ApplicationAndBuild.md;
AGENT-README "FONTS: FROM BYTES, NEVER FROM THE SYSTEM".

### Show a plot model in a page with PlotCanvas

**Also seen in.** `samples/PlotterDemo/frontend/src/pages/interaction.rs`, `samples/PlotterDemo/frontend/src/pages/export.rs`, `samples/PlotterDemo/frontend/src/pages/station.rs`, `samples/PlotterDemo/frontend/src/pages/animation.rs`, `samples/PlotterDemo/frontend/src/pages/text_rendering/mod.rs`, `samples/PlotterDemo/frontend/src/custom/mod.rs`; AGENT-README "THE MINIMUM VIABLE PLOT"

**When you want this.** Any page that draws a chart. This is the one set-up
every plot page shares: a model built once per mounted component, wrapped in a
`SharedPlotModel`, handed to the package's `PlotCanvas` component with the
font registry, and sized by the CSS classes of the element around the canvas.

**The shape.** A function returns a plain `PlotModel` (axes, series,
annotations, legends). The component keeps it in `use_hook` as a
`SharedPlotModel` (a cheap handle: clones are the same model), so the canvas
keeps the same model across renders. `PlotCanvas` takes the model, the
`FontRegistry`, and a `class` that is the size; `id` and `label` (the accessible
name) say what the plot is; `unavailable_class` styles the box shown in a browser
without WebGPU.

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/shell.rs
/// One plot of a gallery page: its catalogue id and description above it, the live plot (800 x 500 CSS pixels, the
/// size of the reference pictures) and, when the reference pictures were chosen, the picture of the same id beside it.
/// The plots take the web bindings, but leave the plain wheel to the page (a gallery page is long and scrolls): zoom
/// with Ctrl + wheel, drag to pan, double-click to reset.
#[component]
fn PlotCard(id: &'static str, fonts: codebrix_webgpu_animation::text::FontRegistry) -> Element {
    let Some(entry): Option<&'static PlotEntry> = crate::pages::entry(id) else {
        return rsx! { p { "There is no plot \"{id}\"." } };
    };
    let model = use_hook(|| SharedPlotModel::new((entry.build)()));
    let picture = reference::picture(id);
    rsx! {
        figure { id: "card-{id}", class: "rounded border border-slate-200 p-3",
            figcaption { class: "mb-2",
                span { class: "font-mono text-sm font-semibold text-slate-800", "{id}" }
                span { class: "ml-2 text-sm text-slate-600", "{entry.description}" }
            }
            div { class: "flex flex-wrap gap-4",
                div { class: "flex flex-col gap-1",
                    if picture.is_some() {
                        span { class: "text-xs text-slate-500", "Live (this library, WebGPU)" }
                    }
                    PlotCanvas { model, fonts, id: "plot-{id}", label: "Catalogue plot {id}", leave_wheel_to_page: true, class: "h-[500px] w-[800px]", unavailable_class: "w-[800px] rounded border border-amber-400 bg-amber-50 p-4 text-amber-900" }
                }
                if let Some(src) = picture {
                    div { class: "flex flex-col gap-1",
                        span { class: "text-xs text-slate-500", "Reference ({id}.png)" }
                        img { id: "reference-{id}", src, width: "800", height: "500", alt: "The reference picture of {id}", class: "h-[500px] w-[800px] border border-slate-200" }
                    }
                }
            }
        }
    }
}
```

The gallery page that holds the cards waits for the fonts first and passes the
same registry to every card:

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/shell.rs
/// A gallery page: the reference-picture chooser, then every plot of the registered page, each in a canvas of its own
/// at the catalogue's size (800 x 500), with its id and description.
#[component]
pub fn Gallery(slug: GallerySlug) -> Element {
    let slug = slug.0;
    let Some(found) = page(&slug) else {
        return rsx! { p { id: "page-missing", "There is no gallery page \"{slug}\"." } };
    };
    let Some(fonts) = use_fonts() else { return rsx! { FontsPending {} } };
    rsx! {
        h1 { id: "page-title", class: "text-2xl font-semibold", "{found.title}" }
        p { class: "mt-1 text-slate-600", "{found.description}" }
        ReferenceChooser {}
        div { class: "mt-4 flex flex-col gap-6",
            for entry in found.plots.iter() {
                PlotCard { key: "{entry.id}", id: entry.id, fonts: fonts.clone() }
            }
        }
    }
}
```

**Watch for.**
- The size comes from the element around the canvas (`class: "h-[500px]
  w-[800px]"`); the canvas fills it. Give it a height, or the plot has none.
  A plot that follows the page's width uses `w-full` with a fixed height
  (interaction.rs: `"mt-3 h-[480px] w-full rounded border border-slate-200"`).
- `leave_wheel_to_page: true` is for a page that scrolls (a long list of
  plots): the plain wheel scrolls the page, Ctrl + wheel zooms the plot. Without
  it the wheel over the plot zooms (AGENT-README, PlotCanvas properties).
- `fonts`, `controller`, `display_only`, `layer`, `layers_below`,
  `layers_above` and `clock` are taken at the first render (change the bindings
  through the shared controller); a different `model` handle replaces the
  shown model.
- The model's `background` is the canvas background; left Undefined, the page
  shows through.
- Nothing watches the model: after changing it through the handle
  (`model.update(|m| ..)`) call `model.invalidate_plot(true)` when the data
  changed, `false` when only the look or layout did.

**See also.** AGENT-README "THE VIEW" (PlotCanvas properties, SharedPlotModel)
and "THE MINIMUM VIABLE PLOT"; "Keep many charts in a registry: one file per
page, one line per page" for where the cards' models come from; "Choose
coverage text or outline text for a plot" in
BLUEPRINTS-Plotter-LegendsAnnotationsAndText.md for the canvas's
`text_rendering` and `on_layer` properties.

## Organising many plots

### Keep many charts in a registry: one file per page, one line per page

**Also seen in.** `samples/PlotterDemo/frontend/src/shell.rs` (Home lists PAGES), `samples/PlotterDemo/frontend/src/layout.rs` (navigation from PAGES), `samples/PlotterDemo/frontend/src/selftest/checks_render.rs` (the "every plot renders" check)

**When you want this.** An application with many charts (a dashboard, a
gallery, a report with dozens of figures). Instead of a route and a component
per chart, each chart is a `fn() -> PlotModel` with an id and a description,
grouped into pages; navigation, routing and tests all read the one registry.

**The shape.** `PlotEntry { id, description, build }` and `GalleryPage { slug,
title, description, plots }` are plain static data. Each page file exports a
`pub const PAGE`. `PAGES` lists them in navigation order; `page(slug)` and
`entry(id)` look them up. Adding a page is one file plus a `mod` line and a
registry line.

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/mod.rs
//! ADDING A PAGE = ONE FILE + ONE LINE: write `pages/<group>.rs` with
//! `pub const PAGE: GalleryPage = GalleryPage { slug, title, description, plots: &[PlotEntry { id, description, build }, ..] }`
//! (each `build` makes the catalogue's model with the library's types and ends with [`as_in_the_catalogue`]), then add
//! `mod <group>;` and `&<group>::PAGE,` to [`PAGES`] below (the `mod` line and the registry line sit together). The
//! navigation, the page's route (`/gallery/<slug>`), the reference-picture viewer and the self-test's "every plot
//! renders" check pick it up from the registry.

mod annotations_line;
mod annotations_shapes;
mod annotations_text;
mod axes_category;
mod axes_datetime;
mod axes_linear;
mod axes_log;
mod axes_timespan;
mod axis_extras;
mod colour_axes;
mod legends;
mod palettes;
mod polar_plot_types;
mod rendering_extras;
mod series_area;
mod series_bar;
mod series_bar_family;
mod series_financial;
mod series_grid;
mod series_line;
mod series_line_family;
mod series_pie;
mod series_scatter;
mod series_statistical;
mod showcases;

pub mod animation;
pub mod export;
pub mod interaction;
pub mod live;
pub mod station;
pub mod text_rendering;

use codebrix_plotter::{DataPoint, PlotModel};

/// One plot of the gallery: its catalogue id, the catalogue's one-line description and the function that builds its
/// model.
pub struct PlotEntry {
    /// The catalogue id (`linear-basic`); the plot's element id is `plot-<id>`, its reference picture `<id>.png`.
    pub id: &'static str,
    /// What the model shows (the catalogue's description).
    pub description: &'static str,
    /// Builds the model exactly as the catalogue describes it.
    pub build: fn() -> PlotModel,
}

/// One gallery page: a feature group.
pub struct GalleryPage {
    /// The page's address below /gallery/ (the catalogue's group name, `axes-linear`).
    pub slug: &'static str,
    /// The title in the navigation and on the page.
    pub title: &'static str,
    /// One sentence about the page.
    pub description: &'static str,
    /// The plots, in the catalogue's order.
    pub plots: &'static [PlotEntry],
}

/// Every gallery page, in the navigation's order (the catalogue's order of its groups).
pub static PAGES: &[&GalleryPage] = &[
    &axes_linear::PAGE,
    &axes_log::PAGE,
    &axes_category::PAGE,
    &axes_datetime::PAGE,
    &axes_timespan::PAGE,
    &series_line::PAGE,
    &series_area::PAGE,
    &series_scatter::PAGE,
    &series_bar::PAGE,
    &series_pie::PAGE,
    &legends::PAGE,
    &annotations_text::PAGE,
    &annotations_line::PAGE,
    &series_line_family::PAGE,
    &series_bar_family::PAGE,
    &series_statistical::PAGE,
    &series_grid::PAGE,
    &colour_axes::PAGE,
    &palettes::PAGE,
    &series_financial::PAGE,
    &polar_plot_types::PAGE,
    &annotations_shapes::PAGE,
    &axis_extras::PAGE,
    &showcases::PAGE,
    &rendering_extras::PAGE,
];

/// The page of a slug.
pub fn page(slug: &str) -> Option<&'static GalleryPage> {
    PAGES.iter().copied().find(|p| p.slug == slug)
}

/// The registered plot of a catalogue id.
pub fn entry(id: &str) -> Option<&'static PlotEntry> {
    PAGES.iter().flat_map(|p| p.plots.iter()).find(|e| e.id == id)
}
```

A page file is the `PAGE` constant and its builders:

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/axes_log.rs
//! Catalogue group `axes-log`: logarithmic axes.

use codebrix_plotter::axes::{AxisCommon, AxisPosition, LinearAxis, LogarithmicAxis};
use codebrix_plotter::series::LineSeries;
use codebrix_plotter::{DataPoint, LineStyle, MarkerType, PlotModel};

use super::{as_in_the_catalogue, GalleryPage, PlotEntry};

/// The page.
pub const PAGE: GalleryPage = GalleryPage {
    slug: "axes-log",
    title: "Logarithmic axes",
    description: "Logarithmic axes: base 10 on one or both axes, and base 2.",
    plots: &[
        PlotEntry { id: "log-y", description: "Logarithmic y axis (base 10) over a linear x axis; y = 10^x.", build: log_y },
        PlotEntry { id: "log-log", description: "Log-log plot with two power laws.", build: log_log },
        PlotEntry { id: "log-base2", description: "Logarithmic axis with base 2; y = 2^x with circle markers.", build: log_base2 },
    ],
};
```

**Watch for.**
- `build` is a plain `fn() -> PlotModel`, so the registry is `'static` data;
  the card component calls it once inside `use_hook`
  (`SharedPlotModel::new((entry.build)())`).
- Because the element id of each plot is `plot-<id>`, a test can find any chart
  by its registry id.

### Give every model the same background and default font

**Also seen in.** every builder in `samples/PlotterDemo/frontend/src/pages/` ends with `as_in_the_catalogue(m)`

**When you want this.** All plots of an application should look alike: one
background colour and one font family, without repeating the two fields in
every builder. This is the simplest theming hook a plot has.

**The shape.** One function takes the finished model and sets `background` and
`default_font`; every builder ends with it.

**Code.**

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

**Watch for.**
- `background` is not painted by the model itself: the view clears with it (the
  plot layer, the PNG and the SVG output do). Undefined lets the page show
  through the canvas.
- `default_font` must be a registered family name; empty means the registry's
  first font.
- An opaque `background` also matters for text quality: coverage text corrects
  its edges for the fill that holds it (AGENT-README "TEXT RENDERING").

### Make repeatable pseudo-random data for demo and test plots

**Also seen in.** `samples/PlotterDemo/frontend/src/pages/series_scatter.rs`, `samples/PlotterDemo/frontend/src/pages/series_statistical.rs`, `samples/PlotterDemo/frontend/src/pages/series_line.rs` (line_decimator), `samples/PlotterDemo/frontend/src/pages/series_financial.rs`

**When you want this.** A chart needs noisy-looking data that is the same on
every run (so pictures and tests can be compared). A tiny linear congruential
generator, seeded per plot, gives that with no crate.

**The shape.** `Lcg(seed)` with `u()` (uniform in [0, 1)) and `n()` (roughly
normal: twelve uniforms minus 6).

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/mod.rs
/// Data points from (x, y) pairs.
pub fn pts(values: impl IntoIterator<Item = (f64, f64)>) -> Vec<DataPoint> {
    values.into_iter().map(|(x, y)| DataPoint::new(x, y)).collect()
}

/// The catalogue's only pseudo-random source, a 32-bit linear congruential generator:
/// `state = (state * 1664525 + 1013904223) mod 2^32`; `u()` steps the state and returns `state / 2^32` (in [0, 1));
/// `n()` is the sum of twelve successive `u()` minus 6. The seed is the initial state.
pub struct Lcg(pub u32);

impl Lcg {
    /// The next uniform value in [0, 1).
    pub fn u(&mut self) -> f64 {
        self.0 = self.0.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        self.0 as f64 / 4_294_967_296.0
    }

    /// The next roughly normal value (twelve uniform values summed, minus 6).
    pub fn n(&mut self) -> f64 {
        (0..12).map(|_| self.u()).sum::<f64>() - 6.0
    }
}
```

## The model itself

### Draw the basic plot: two titled linear axes and one line

**Also seen in.** AGENT-README "THE MINIMUM VIABLE PLOT"

**When you want this.** The starting point of almost every chart: a title, an
x axis at the bottom and a y axis on the left with titles, and one titled line
series.

**The shape.** `PlotModel { title, ..Default::default() }`, two `LinearAxis`
values pushed onto `axes`, one `LineSeries` pushed onto `series`. The series
uses the default axes (empty keys), so nothing links them by name.

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/axes_linear.rs
fn axis(position: AxisPosition, common: AxisCommon) -> LinearAxis {
    LinearAxis { axis: AxisCommon { position, ..common }, ..Default::default() }
}

fn titled(position: AxisPosition, title: &str) -> LinearAxis {
    axis(position, AxisCommon { title: title.into(), ..Default::default() })
}

fn points(range: std::ops::RangeInclusive<i32>, f: impl Fn(i32) -> (f64, f64)) -> Vec<DataPoint> {
    range.map(|i| {
        let (x, y) = f(i);
        DataPoint::new(x, y)
    }).collect()
}

/// The model linear-basic.
pub fn linear_basic() -> PlotModel {
    let mut m = PlotModel { title: "Linear axes".into(), ..Default::default() };
    m.axes.push(titled(AxisPosition::Bottom, "x"));
    m.axes.push(titled(AxisPosition::Left, "y"));
    let mut s = LineSeries::from_points(points(0..=100, |i| (0.1 * i as f64, (0.1 * i as f64).sin())));
    s.title = "sin(x)".into();
    m.series.push(s);
    as_in_the_catalogue(m)
}
```

**Watch for.**
- Settings are public fields; a `LinearAxis` holds `axis: AxisCommon` and
  dereferences to it, so a literal nests one level (`LinearAxis { axis:
  AxisCommon { position, .. }, ..Default::default() }`) while `s.title = ..`
  works directly.
- Write every literal with `..Default::default()`: the structs gain fields.
- Without any axes, `model.update` creates a bottom and a left `LinearAxis` for
  an XY series; push them yourself when you set anything on them.

### Write series and axis literals that keep each type's own defaults

**Also seen in.** `samples/PlotterDemo/frontend/src/pages/series_bar.rs` (`titled`), `samples/PlotterDemo/frontend/src/pages/series_statistical.rs` (histogram_collect), `samples/PlotterDemo/frontend/src/pages/series_grid.rs` (`..HeatMapSeries::new(..)`), `samples/PlotterDemo/frontend/src/pages/legends.rs` (`Legend { legend: LegendBaseCommon { .. }, .. }`)

**When you want this.** Building elements as struct literals (compact, one
expression per series) without losing defaults that the series type sets in
its common struct, or the data a constructor filled in.

**The shape.** Every element holds a common struct (`series: SeriesCommon`,
`axis: AxisCommon`, `legend: LegendBaseCommon`) and dereferences to it, so a
literal nests one level. Three forms appear in the sample:
`SeriesCommon { .., ..XSeries::default().series }` keeps the series type's own
common defaults (a bar series' tracker format, for example);
`XSeries { field: .., ..XSeries::from_values(..) }` (or `::new(..)`) keeps what
the constructor filled; and a small helper that returns the common struct
(`titled`) when only the title differs.

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/series_bar_family.rs
fn interval_series(title: &str, fill: PlotterColor, items: [(f64, f64); 4]) -> IntervalBarSeries {
    IntervalBarSeries {
        series: SeriesCommon { title: title.into(), ..IntervalBarSeries::default().series },
        fill_color: fill,
        label_format_string: "{0}-{1}".into(),
        items: items.iter().map(|&(a, b)| IntervalBarItem::new(a, b)).collect(),
        ..Default::default()
    }
}
```

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/series_bar.rs
fn titled(title: &str, values: impl IntoIterator<Item = f64>) -> BarSeries {
    BarSeries { series: SeriesCommon { title: title.into(), ..Default::default() }, ..BarSeries::from_values(values) }
}
```

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/series_line.rs
fn titled(title: &str) -> SeriesCommon {
    SeriesCommon { title: title.into(), ..Default::default() }
}
```

**Watch for.**
- `SeriesCommon { title, ..Default::default() }` inside a bar-family literal
  replaces the bar tracker format with the XY one: the bar types' `Default`
  sets `tracker_format_string` in their `SeriesCommon` (see the crate's
  `bar_series.rs`). The bar page's `titled` helper above takes that XY format.
- Never set the `computed` field in a literal other than through
  `..Default::default()` (AGENT-README "CONVENTIONS").
- Every literal ends in `..Default::default()` (or another struct-update
  source): the public structs gain fields as the crate grows.

### Style the plot title and subtitle

**When you want this.** The title should be centred on the whole view rather
than the plot area, or coloured and sized for a theme, with a subtitle under it.

**The shape.** Model fields: `title`, `subtitle`,
`title_horizontal_alignment`, `title_color`, `title_font_size`,
`subtitle_color`, `subtitle_font_size` (also `title_font`, `subtitle_font`, the
weights and `title_padding`).

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/axes_linear.rs
fn linear_title_subtitle() -> PlotModel {
    let mut m = PlotModel {
        title: "A title centred within the view".into(),
        subtitle: "and a grey subtitle".into(),
        title_horizontal_alignment: TitleHorizontalAlignment::CenteredWithinView,
        title_color: PlotterColors::DARK_BLUE,
        title_font_size: 20.0,
        subtitle_color: PlotterColors::GRAY,
        subtitle_font_size: 14.0,
        ..Default::default()
    };
    m.axes.push(LinearAxis::new(AxisPosition::Bottom));
    m.axes.push(titled(AxisPosition::Left, "A long left axis title"));
    m.series.push(LineSeries::from_points([(0.0, 1.0), (1.0, 4.0), (2.0, 2.0), (3.0, 5.0), (4.0, 3.0)].map(|(x, y)| DataPoint::new(x, y))));
    as_in_the_catalogue(m)
}
```

**Watch for.** The default alignment is `CenteredWithinPlotArea`. Titles are
weight 700, so they need a registered "<family> Bold" face to be bold.

### Set padding, the plot-area frame and background, and fixed margins

**When you want this.** The plot sits too tight in its box, the plot area needs
a tinted background or a heavier frame, the data needs breathing room inside
the axes, or several plots must line up exactly (fixed margins).

**The shape.** Model: `padding` (around everything), `plot_area_border_thickness`,
`plot_area_border_color`, `plot_area_background`, `plot_margins` (NaN on a
side = automatic). Axis: `minimum_padding` / `maximum_padding` (fractions of
the range, default 0.01).

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/axes_linear.rs
fn linear_padding() -> PlotModel {
    let mut m = PlotModel {
        title: "Padding and plot area".into(),
        padding: PlotterThickness::new(40.0, 20.0, 40.0, 20.0),
        plot_area_border_thickness: PlotterThickness::uniform(2.0),
        plot_area_border_color: PlotterColors::DARK_GRAY,
        plot_area_background: PlotterColor::from_rgb(250, 245, 230),
        ..Default::default()
    };
    m.axes.push(axis(AxisPosition::Bottom, AxisCommon { minimum_padding: 0.1, maximum_padding: 0.1, ..Default::default() }));
    m.axes.push(axis(AxisPosition::Left, AxisCommon { minimum_padding: 0.1, maximum_padding: 0.1, ..Default::default() }));
    let mut s = LineSeries::from_points([(0.0, 0.0), (1.0, 2.0), (2.0, 1.0), (3.0, 3.0), (4.0, 2.0), (5.0, 4.0)].map(|(x, y)| DataPoint::new(x, y)));
    s.marker_type = MarkerType::Square;
    m.series.push(s);
    as_in_the_catalogue(m)
}
```

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/axes_linear.rs
fn linear_plot_margins() -> PlotModel {
    let mut m = PlotModel { title: "Fixed plot margins".into(), plot_margins: PlotterThickness::new(100.0, 40.0, 60.0, 80.0), ..Default::default() };
    m.axes.push(titled(AxisPosition::Bottom, "x"));
    m.axes.push(titled(AxisPosition::Left, "y"));
    m.series.push(LineSeries::from_points(points(0..=100, |i| {
        let x = 0.1 * i as f64;
        (x, 0.5 * x + (2.0 * x).sin())
    })));
    as_in_the_catalogue(m)
}
```

**Watch for.** `PlotterThickness::new(left, top, right, bottom)`. Fixed
`plot_margins` do not follow the size of the labels and titles, so the plot
area stays where you put it.
