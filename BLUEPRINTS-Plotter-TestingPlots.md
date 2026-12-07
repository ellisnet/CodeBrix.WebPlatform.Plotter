# CodeBrix.WebPlatform.Plotter Blueprints: Testing plots

These recipes cover proving that plots work, in the place where most of what
can go wrong shows: a real browser with a real GPU. The PlotterDemo sample has
a self-test page that runs every check without a person, writes one PASS or
FAIL line per check with its numbers into the page and the console, and puts a
"DONE n passed, m failed" summary into the page title where a headless browser
can read it. The first section builds that page: picking groups from the
address, waiting with a timer, a stage that shows one plot at a time, mounting
a whole page of the application while a group runs, driving it through element
ids and data attributes, and asking an outside driver for what a page cannot
do itself - a real Back press, a look at the composited pixels.

The sections after it say what each check proves: that every registered plot
draws text and lines, that input through the controller and through the
canvas's DOM listeners does what it should and claims only what it acts on,
that an idle plot draws nothing and wakes when invalidated, that custom
elements are treated like the library's own, that exports have the right
structure, size, pixels and text edges, that animations end exactly where the
still drawing is, and that live and backend data roll, pause, resume and stay
bounded. The last section is the tests that run without a browser: native Rust
tests of the streaming logic and the .NET tests of the backend's libraries.
Reach for this file when you write a check of your own, or need to know what
a passing self-test run actually established.

This file is one of the CodeBrix.WebPlatform.Plotter blueprints. The [index](BLUEPRINTS-Index.md)
lists every recipe across all of the blueprint files and explains the
conventions the code blocks follow.

## Recipes in this file

- [Give the application a self-test page that reports PASS and FAIL lines and a summary in the title](#give-the-application-a-self-test-page-that-reports-pass-and-fail-lines-and-a-summary-in-the-title)
- [Pick the self-test groups to run from the address, before the router drops the query](#pick-the-self-test-groups-to-run-from-the-address-before-the-router-drops-the-query)
- [Wait for a condition in WebAssembly with a timer, at most a given time](#wait-for-a-condition-in-webassembly-with-a-timer-at-most-a-given-time)
- [Show one plot at a time on a test stage and wait for its first frame](#show-one-plot-at-a-time-on-a-test-stage-and-wait-for-its-first-frame)
- [Mount a whole page of the application inside the self-test while one group runs](#mount-a-whole-page-of-the-application-inside-the-self-test-while-one-group-runs)
- [Hand a page's live objects to an in-page self-test](#hand-a-pages-live-objects-to-an-in-page-self-test)
- [Drive a page from the self-test through element ids and data attributes](#drive-a-page-from-the-self-test-through-element-ids-and-data-attributes)
- [Ask the test driver for a real input the page cannot synthesize](#ask-the-test-driver-for-a-real-input-the-page-cannot-synthesize)
- [Let the test tool read the composited page and type its verdict back](#let-the-test-tool-read-the-composited-page-and-type-its-verdict-back)
- [Run a WebGPU self-test headless and read its result](#run-a-webgpu-self-test-headless-and-read-its-result)
- [Check that every registered plot renders, from the layer's frame and scene statistics](#check-that-every-registered-plot-renders-from-the-layers-frame-and-scene-statistics)
- [Drive a plot's controller from code with the canvas host's own input values](#drive-a-plots-controller-from-code-with-the-canvas-hosts-own-input-values)
- [Check the zoom rectangle, the canvas cursor and the hover tracker](#check-the-zoom-rectangle-the-canvas-cursor-and-the-hover-tracker)
- [Prove that an idle plot canvas draws no frames and wakes on an invalidation](#prove-that-an-idle-plot-canvas-draws-no-frames-and-wakes-on-an-invalidation)
- [Probe what the plot canvas keeps from the page with synthetic DOM events](#probe-what-the-plot-canvas-keeps-from-the-page-with-synthetic-dom-events)
- [Check that the wheel and the zoom keys are claimed only where they act](#check-that-the-wheel-and-the-zoom-keys-are-claimed-only-where-they-act)
- [Check that a cancelled drag does nothing and the tracker follows the plot](#check-that-a-cancelled-drag-does-nothing-and-the-tracker-follows-the-plot)
- [Draw a plot on part of its canvas and check its render targets follow](#draw-a-plot-on-part-of-its-canvas-and-check-its-render-targets-follow)
- [Keep a model's redraw request when its canvas is made again](#keep-a-models-redraw-request-when-its-canvas-is-made-again)
- [Check your own series, axis and annotation in a recording context, then on a canvas](#check-your-own-series-axis-and-annotation-in-a-recording-context-then-on-a-canvas)
- [Check that an SVG export is well-formed and reads back](#check-that-an-svg-export-is-well-formed-and-reads-back)
- [Check a PNG export's size and exact pixels](#check-a-png-exports-size-and-exact-pixels)
- [Check that a text setting reaches the exported pixels, and only where the text is](#check-that-a-text-setting-reaches-the-exported-pixels-and-only-where-the-text-is)
- [Check that coverage text edges blend like the browser's own text](#check-that-coverage-text-edges-blend-like-the-browsers-own-text)
- [Read the renderer's statistics to tell coverage text from outlines](#read-the-renderers-statistics-to-tell-coverage-text-from-outlines)
- [Check that an eased zoom ends exactly where the same zoom without animation ends](#check-that-an-eased-zoom-ends-exactly-where-the-same-zoom-without-animation-ends)
- [Check that a plot on the page's own clock pauses, seeks and plays exactly](#check-that-a-plot-on-the-pages-own-clock-pauses-seeks-and-plays-exactly)
- [Show one model in two canvases on two clocks and check both follow an eased zoom](#show-one-model-in-two-canvases-on-two-clocks-and-check-both-follow-an-eased-zoom)
- [Check that data transitions and entrances end at exactly the still drawing](#check-that-data-transitions-and-entrances-end-at-exactly-the-still-drawing)
- [Export a plot in the middle of an animation and get its final state](#export-a-plot-in-the-middle-of-an-animation-and-get-its-final-state)
- [Check a live-streaming page: it streams, rolls in place, pauses and resumes](#check-a-live-streaming-page-it-streams-rolls-in-place-pauses-and-resumes)
- [Check the decimator and the y-axis hysteresis of a dense live plot](#check-the-decimator-and-the-y-axis-hysteresis-of-a-dense-live-plot)
- [Run a performance benchmark from the self-test and log it as table lines](#run-a-performance-benchmark-from-the-self-test-and-log-it-as-table-lines)
- [Check that a streaming plot's time window moves and its point count stays bounded](#check-that-a-streaming-plots-time-window-moves-and-its-point-count-stays-bounded)
- [Check a generated REST call and its error from the page](#check-a-generated-rest-call-and-its-error-from-the-page)
- [Test the rolling window and the rescaler natively](#test-the-rolling-window-and-the-rescaler-natively)
- [Set up a sample's backend test projects with xUnit v3 and SilverAssertions](#set-up-a-samples-backend-test-projects-with-xunit-v3-and-silverassertions)
- [Test a deterministic data source: same input, same reading](#test-a-deterministic-data-source-same-input-same-reading)
- [Test an embedded asset library without a web host](#test-an-embedded-asset-library-without-a-web-host)
- [Find the sample's own folder from a test by walking up to its solution file](#find-the-samples-own-folder-from-a-test-by-walking-up-to-its-solution-file)
- [Compare numbers within a tolerance and dates within a window](#compare-numbers-within-a-tolerance-and-dates-within-a-window)

## Related blueprints

- [BLUEPRINTS-Plotter-LiveData.md](BLUEPRINTS-Plotter-LiveData.md) - the live page the live checks drive
- [BLUEPRINTS-Plotter-AnimationAndInteraction.md](BLUEPRINTS-Plotter-AnimationAndInteraction.md) - the animation and input features the checks prove
- [BLUEPRINTS-Plotter-Export.md](BLUEPRINTS-Plotter-Export.md) - the exports the export checks take apart
- [BLUEPRINTS-Plotter-CustomElements.md](BLUEPRINTS-Plotter-CustomElements.md) - the custom series, axis and annotation under test
- [BLUEPRINTS-Plotter-BackendDataEndToEnd.md](BLUEPRINTS-Plotter-BackendDataEndToEnd.md) - the station page the backend checks drive
- [BLUEPRINTS-ApplicationAndBuild.md](BLUEPRINTS-ApplicationAndBuild.md) - the solution layout the .NET tests sit in
- [BLUEPRINTS-NotYetCovered.md](BLUEPRINTS-NotYetCovered.md) - the self-test driver, native checks of custom elements and backend tests through a web host, which this sample does not show

---

## The in-page self-test

### Give the application a self-test page that reports PASS and FAIL lines and a summary in the title

**Also seen in.** the AudioDemo and GraphicsDemo samples have self-test pages of the same shape.

**When you want this.** Your frontend draws through WebGPU, so most of what can go
wrong only shows in a real browser with a real GPU. A page of the application
itself that runs every check without a person - and leaves its verdict where a
headless browser's debugging protocol can read it - lets a driver open the page,
wait, and read one line.

**The shape.** One route (`/self-test`) renders the `SelfTest` component. Once the
fonts are in it spawns one async task that runs every check group in turn. Each
check returns an `Outcome` (`Ok(details)` for PASS, `Err(details)` for FAIL); the
`Report` writes one line per check into a signal shown in a `<pre>` and into the
browser console, counts passes and failures, and at the end writes
"DONE n passed, m failed" into the page title through the platform's
`codebrix_webplatform::browser::set_title`.

**Code.**

The outcome type, the one helper every check ends with, and the report:

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/selftest/mod.rs
/// What a check reports: Ok(details) for PASS, Err(details) for FAIL.
pub type Outcome = Result<String, String>;

/// Ok when `condition`, with `detail`; else Err with it.
pub fn verdict(condition: bool, detail: String) -> Outcome {
    if condition {
        Ok(detail)
    } else {
        Err(detail)
    }
}
```

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/selftest/mod.rs
/// The running report.
pub struct Report {
    lines: Signal<Vec<String>>,
    /// Checks passed.
    pub passed: usize,
    /// Checks failed.
    pub failed: usize,
    only: Vec<String>,
}

impl Report {
    /// A line in the page and the console.
    pub fn line(&mut self, text: String) {
        web::console_log(&text);
        self.lines.write().push(text);
    }

    /// One check's outcome.
    pub fn check(&mut self, name: &str, outcome: Outcome) {
        match outcome {
            Ok(detail) => {
                self.passed += 1;
                self.line(format!("PASS {name}: {detail}"));
            }
            Err(detail) => {
                self.failed += 1;
                self.line(format!("FAIL {name}: {detail}"));
            }
        }
    }

    /// Whether a group runs (`?only=`).
    pub fn wants(&self, group: &str) -> bool {
        self.only.is_empty() || self.only.iter().any(|o| group.starts_with(o.as_str()))
    }
}
```

The page: it starts by itself once the fonts are in (a `started` signal makes sure
the task is spawned once), runs the groups the address asks for, and writes the
summary into the title:

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/selftest/mod.rs
/// The self-test page: it starts by itself once the fonts are in.
#[component]
pub fn SelfTest() -> Element {
    let lines = use_signal(Vec::<String>::new);
    let counter = use_signal(|| 0u64);
    let station = use_signal(|| false);
    let mut started = use_signal(|| false);
    let fonts = use_fonts();
    if fonts.is_some() && !started() {
        started.set(true);
        let stage = Stage { counter, station };
        let fonts = fonts.clone();
        spawn(async move {
            let only = opened_query_value("only").map(|v| v.split(',').filter(|s| !s.is_empty()).map(str::to_string).collect()).unwrap_or_default();
            let mut report = Report { lines, passed: 0, failed: 0, only };
            report.line("START self-test".to_string());
            if let Some(fonts) = &fonts {
                let names = fonts.get_registered_family_names();
                report.check("fonts registered", verdict(names.len() == 3, format!("{names:?}")));
            }
            if report.wants("render") {
                checks_render::run(&mut report, stage).await;
            }
            if report.wants("interaction") {
                checks_interaction::run(&mut report, stage).await;
            }
            if report.wants("custom") {
                checks_custom::run(&mut report, stage).await;
            }
            if report.wants("station") {
                checks_station::run(&mut report, stage).await;
            }
            if report.wants("export") {
                checks_export::run(&mut report, stage, fonts.clone().unwrap_or_default()).await;
            }
            checks_robustness::run(&mut report, stage).await;
            if report.wants("animation") {
                checks_animation::run(&mut report, stage).await;
            }
            if report.wants("live") {
                checks_live::run(&mut report, fonts.clone().unwrap_or_default()).await;
            }
            if report.wants("text") {
                checks_text::run(&mut report, stage).await;
            }
            if report.wants("reference") {
                report.check("reference pictures: the data-address encoding", verdict(crate::reference::base64_matches_the_standard(), "base64 of RFC 4648's test vectors".to_string()));
            }
            CURRENT.with(|c| *c.borrow_mut() = None);
            let mut counter = stage.counter;
            counter += 1;
            let summary = format!("DONE {} passed, {} failed", report.passed, report.failed);
            report.line(summary.clone());
            set_title(&summary);
        });
    }
```

The page's markup: the title, the stages each group mounts while it runs, and the
log:

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/selftest/mod.rs
    rsx! {
        h1 { id: "page-title", class: "text-2xl font-semibold", "Self-test" }
        if fonts.is_none() {
            FontsPending {}
        }
        CurrentPlot { shown: counter() }
        if station() {
            StationPage {}
        }
        checks_live::LiveStage {}
        checks_animation::AnimationClockStage {}
        checks_text::TextStage {}
        checks_text::PageTextStage {}
        pre { id: "selftest-log", class: "mt-4 whitespace-pre-wrap text-xs",
            for line in lines.read().iter() {
                "{line}\n"
            }
        }
    }
}
```

**Watch for.**
- The fonts check runs every time, before any group: no plot text is drawn until
  fonts are registered, so a missing font would fail every later check for an
  unrelated reason.
- The title is set with the platform's `set_title` (it goes through web-sys), not
  a Dioxus title component: the platform documents that the latter runs script
  text, which the site's Content-Security-Policy forbids.
- Every check line carries its numbers (`detail`) on PASS as well as FAIL, so a
  passing run is a record of what was measured, not just a tick.

**See also.** "Pick the self-test groups to run from the address, before the
router drops the query", "Wait for a condition in WebAssembly with a timer, at
most a given time", MAINTAINER-README.txt THE SELF-TEST.

### Pick the self-test groups to run from the address, before the router drops the query

**When you want this.** A full self-test takes a while; while you work on one area
you want to run only its checks (`/self-test?only=render,interaction`), or switch a
heavier variant on (`?bench=full`). But the router rewrites the address to the
route's own form when it starts, and a route that declares no query loses it.

**The shape.** `main` calls the platform's
`codebrix_webplatform::browser::capture_opened_query()` before `dioxus::launch`;
it keeps `location.search` in a thread-local `OnceCell`. `opened_query_value(name)`
from the same module reads from that copy. The self-test splits `only` on commas,
and `Report::wants(group)` runs a group when no filter was given or when the
group's name starts with one of the filter's entries.

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/main.rs
fn main() {
    // Keeps the query the page was opened with (`?only=`, `?bench=`), before the router rewrites the address to its
    // route and drops the query.
    codebrix_webplatform::browser::capture_opened_query();
    dioxus::launch(App);
}
```

The platform's shared crate keeps the first query it sees and answers single
values from it:

```rust
// From CodeBrix.WebPlatform/src/CodeBrix.WebPlatform.FrontendBuilder/Rust/codebrix-webplatform/src/browser.rs
/// Keeps the query string of the address the page was opened with (`window.location.search`,
/// such as `?view=north&stats`), so that [`opened_query`] and [`opened_query_value`] give it later.
///
/// Call it FIRST in `main`, before `dioxus::launch`: when the router starts, it replaces the
/// browser's address with the route's own form whenever the two differ, and the query of a route
/// that declares none is lost then. Calling it again changes nothing; the first query is kept.
pub fn capture_opened_query() {
    remember_opened_query(current_query);
}

/// The query string the page was opened with, `?` included (`?view=north&stats`), or empty for
/// none: what [`capture_opened_query`] kept. Before any capture it captures the current one, which
/// is the opened one only while the router has not started.
pub fn opened_query() -> String {
    remember_opened_query(current_query)
}

/// One value of the query string the page was opened with ([`opened_query`]), decoded:
/// `Some("north")` for `?view=north`, `Some("")` for a name given without a value (`?stats`),
/// `None` when the name is not there.
pub fn opened_query_value(name: &str) -> Option<String> {
    crate::query::value(&opened_query(), name)
}
```

The self-test reads `only` once, when it starts:

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/selftest/mod.rs
            let only = opened_query_value("only").map(|v| v.split(',').filter(|s| !s.is_empty()).map(str::to_string).collect()).unwrap_or_default();
            let mut report = Report { lines, passed: 0, failed: 0, only };
```

`Report::wants` (in the report above) matches by prefix, so `?only=robustness`
runs both "robustness" and "robustness-clipboard", while
`?only=robustness-clipboard` runs the clipboard check alone:

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/selftest/checks_robustness.rs
/// Runs the groups the page's `?only=` asks for.
pub async fn run(report: &mut Report, stage: Stage) {
    if report.wants("robustness") {
        gpu_checks(report, stage).await;
    }
    if report.wants("robustness-clipboard") {
        clipboard_check(report).await;
    }
}
```

**Watch for.**
- Capture the query FIRST in `main`. `opened_query_value` captures it itself
  when nothing was kept, but by then the router may already have replaced the
  address.
- A name given without a value (`?stats`) answers `Some("")`; an absent name
  answers `None`.

### Wait for a condition in WebAssembly with a timer, at most a given time

**When you want this.** A check changes something (an input, a new model, a click)
and must wait until the page has reacted - a frame drawn, a scene rebuilt, a
stream item received - without blocking the browser's one thread and without
waiting forever.

**The shape.** `web::sleep_ms` wraps `setTimeout` in a `js_sys::Promise` and awaits
it through `wasm_bindgen_futures::JsFuture`. `wait_for(seconds, condition)` polls
the condition every 20 ms against `performance.now()` and answers whether it held
in time (checking once more at the deadline). Each check then reports the boolean
in its detail rather than failing at the wait.

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/web.rs
/// The page's window.
pub fn window() -> web_sys::Window {
    web_sys::window().expect("the frontend runs in a page")
}

/// performance.now(), in milliseconds.
pub fn now_ms() -> f64 {
    window().performance().map_or(0.0, |p| p.now())
}

/// Waits `milliseconds` (a timer; it runs while the page is hidden, at the browser's slower pace).
pub async fn sleep_ms(milliseconds: f64) {
    let promise = js_sys::Promise::new(&mut |resolve, _reject| {
        let _ = window().set_timeout_with_callback_and_timeout_and_arguments_0(&resolve, milliseconds.max(0.0) as i32);
    });
    let _ = JsFuture::from(promise).await;
}
```

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/selftest/mod.rs
/// Waits until `condition` holds (checked every 20 ms), at most `seconds`; true when it held.
pub async fn wait_for(seconds: f64, mut condition: impl FnMut() -> bool) -> bool {
    let until = web::now_ms() + seconds * 1000.0;
    while web::now_ms() < until {
        if condition() {
            return true;
        }
        web::sleep_ms(20.0).await;
    }
    condition()
}
```

A typical use: wait until the plot layer has built and drawn a new scene after an
input (the controller invalidated the model):

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/selftest/checks_interaction.rs
/// Waits until the layer has built the scene again after an invalidation (and drawn it).
pub(super) async fn rebuilt(layer: &PlotLayer, scenes_before: u64) -> bool {
    wait_for(3.0, || layer.stats().scenes_built > scenes_before && !layer.model().is_invalidated()).await
}
```

**Watch for.**
- A timer keeps running while the page is hidden, but at the browser's slower
  pace (the comment on `sleep_ms` says so); a self-test driven headless is not
  affected, one in a background tab is slow.
- Read the state you compare inside the closure each time (the layer's stats, the
  model's ranges); a value captured before the wait never changes.

### Show one plot at a time on a test stage and wait for its first frame

**When you want this.** Many checks each need their own plot on a real canvas, one
after the other, and each needs the `PlotLayer` the canvas made (to drive input,
read stats, export) and the `SharedPlotModel` (to read ranges).

**The shape.** Two thread-locals hold the plot to show (`CURRENT`: model and
optional controller) and the layer the canvas reported (`LAYER`). `Stage::show`
puts a new model in `CURRENT`, clears `LAYER`, bumps a counter signal and waits
(8 s at most) until a layer has drawn a frame. The `CurrentPlot` component renders
a keyed list of ONE element whose key is the counter, so every new plot gets a new
`PlotCanvas` - and a new layer - instead of the old canvas being handed another
model. `on_layer` stores the layer. `None` from `show` means no frame came: no
WebGPU, or a failure.

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/selftest/mod.rs
/// The canvas element's id of the plot under test.
pub const CANVAS_ID: &str = "selftest-plot";

/// The plot the self-test shows (one at a time): its model, its controller, and the layer once the canvas made it.
#[derive(Clone)]
pub struct Shown {
    /// The model.
    pub model: SharedPlotModel,
    /// The controller (None: a still plot).
    pub controller: Option<std::rc::Rc<RefCell<PlotController>>>,
}

thread_local! {
    static CURRENT: RefCell<Option<Shown>> = const { RefCell::new(None) };
    static LAYER: RefCell<Option<PlotLayer>> = const { RefCell::new(None) };
}

/// Shows plots (and the station page) on the self-test page.
#[derive(Clone, Copy)]
pub struct Stage {
    counter: Signal<u64>,
    station: Signal<bool>,
}

impl Stage {
    /// Shows `model` (in place of the plot before) and waits until its layer has drawn a frame; the layer, or None
    /// when no frame came (no WebGPU, a failure).
    pub async fn show(&mut self, model: PlotModel, controller: Option<PlotController>) -> Option<(PlotLayer, SharedPlotModel)> {
        let shared = SharedPlotModel::new(model);
        LAYER.with(|l| *l.borrow_mut() = None);
        CURRENT.with(|c| *c.borrow_mut() = Some(Shown { model: shared.clone(), controller: controller.map(|c| std::rc::Rc::new(RefCell::new(c))) }));
        let mut counter = self.counter;
        counter += 1;
        let drawn = wait_for(8.0, || LAYER.with(|l| l.borrow().as_ref().is_some_and(|layer| layer.stats().frames_drawn > 0))).await;
        if !drawn {
            return None;
        }
        LAYER.with(|l| l.borrow().clone()).map(|layer| (layer, shared))
    }

    /// Shows (true) or removes (false) the station page below the plot under test, and lets the page render.
    pub async fn show_station(&mut self, shown: bool) {
        let mut station = self.station;
        station.set(shown);
        web::sleep_ms(50.0).await;
    }
}
```

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/selftest/mod.rs
/// The plot under test, made anew whenever the stage shows another.
#[component]
fn CurrentPlot(shown: u64) -> Element {
    let Some(fonts) = use_fonts() else { return rsx! {} };
    let Some(current) = CURRENT.with(|c| c.borrow().clone()) else { return rsx! {} };
    let display_only = current.controller.is_none();
    // A keyed list of one: a new key makes a new canvas (and a new layer) for every plot shown.
    rsx! {
        for key in [shown] {
            div { key: "{key}",
            PlotCanvas {
                model: current.model.clone(),
                fonts: fonts.clone(),
                controller: current.controller.clone(),
                display_only,
                on_layer: move |layer: PlotLayer| LAYER.with(|l| *l.borrow_mut() = Some(layer)),
                id: CANVAS_ID,
                label: "The plot the self-test is checking",
                class: "h-[500px] w-[800px] border border-slate-200",
                unavailable_class: "rounded border border-amber-400 bg-amber-50 p-4 text-amber-900",
            }
            }
        }
    }
}
```

A check uses it like this; when no frame comes it tells the reader whether the
browser lacks WebGPU (the family's message element is on the page) or the plot
simply did not draw:

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/selftest/checks_render.rs
pub async fn run(report: &mut Report, mut stage: Stage) {
    for page in PAGES.iter() {
        for entry in page.plots.iter() {
            let name = format!("render {}/{}", page.slug, entry.id);
            match stage.show((entry.build)(), None).await {
                None => {
                    let unavailable = web::element("webgpu-unavailable").is_some();
                    report.check(&name, Err(if unavailable { "WebGPU is not available in this browser (the message shows)".to_string() } else { "no frame was drawn within 8 s".to_string() }));
                }
```

**Watch for.**
- `display_only` follows from "no controller": a still plot gets no input
  wiring and leaves the wheel to the page.
- The keyed list of one is the way to force a fresh canvas. Handing the same
  `PlotCanvas` another model replaces the shown model in the same layer, which is
  not what a check of a fresh mount wants.
- `class` sizes the plot (`h-[500px] w-[800px]`): PlotCanvas fills the element its
  class sizes, and a parent with no height shows nothing (AGENT-README COMMON
  PITFALLS).

### Mount a whole page of the application inside the self-test while one group runs

**When you want this.** Some checks are about a page rather than a single plot -
the live page's engine, the animation page's buttons, the text-rendering page's
six plots, the station page's Start and Stop. The self-test should exercise the
very component a visitor sees, not a copy.

**The shape.** Each such group owns a `GlobalSignal<bool>` (or a counter) and a
small stage component that renders the real page component while it is set. The
self-test's markup always contains the stages; a group sets its signal, waits for
the page's own hooks to report frames, runs its checks, and clears the signal. The
page itself publishes what the checks need through a thread-local "shown" handle
(`shown_model()`, `shown_handles()`, `shown_plots()`), filled in its `use_hook`.

**Code.**

The live group's stage:

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/selftest/checks_live.rs
/// True while the self-test shows the live page.
static LIVE_SHOWN: GlobalSignal<bool> = Signal::global(|| false);

/// The live page on the self-test page, while the group runs.
#[component]
pub fn LiveStage() -> Element {
    rsx! {
        if LIVE_SHOWN() {
            LivePage {}
        }
    }
}
```

The station group switches its page through the `Stage` (a plain `Signal<bool>`
rendered in `SelfTest`, above) and lets the page render:

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/selftest/mod.rs
    /// Shows (true) or removes (false) the station page below the plot under test, and lets the page render.
    pub async fn show_station(&mut self, shown: bool) {
        let mut station = self.station;
        station.set(shown);
        web::sleep_ms(50.0).await;
    }
```

What the station page publishes for the self-test (context; the page belongs to
the station recipes):

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/station.rs
thread_local! {
    static SHOWN: RefCell<Option<SharedPlotModel>> = const { RefCell::new(None) };
}

/// The model of the station page shown last (the self-test reads its time window).
pub fn shown_model() -> Option<SharedPlotModel> {
    SHOWN.with(|s| s.borrow().clone())
}
```

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/station.rs
    let model = use_hook(|| {
        let shared = SharedPlotModel::new(station_model("Weather station"));
        SHOWN.with(|s| *s.borrow_mut() = Some(shared.clone()));
        shared
    });
```

The live group mounts its page and waits until it has drawn more than ten frames:

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/selftest/checks_live.rs
pub async fn run(report: &mut Report, fonts: codebrix_webgpu_animation::text::FontRegistry) {
    *LIVE_SHOWN.write() = true;
    let mounted = wait_for(10.0, || shown_handles().is_some_and(|h| h.engine.borrow().frames > 10)).await;
    let Some(h) = shown_handles().filter(|_| mounted) else {
        report.check("live: the page mounts and draws", Err("no frames from the live page (no WebGPU?)".to_string()));
        *LIVE_SHOWN.write() = false;
        return;
    };
```

**Watch for.**
- Clear the signal on every early return as well as at the end, or the page
  stays mounted under the following groups (each group above does).
- A short `sleep_ms` after clearing the signal lets the page unmount before the
  next group starts.

### Hand a page's live objects to an in-page self-test

**Also seen in.** `frontend/src/pages/animation.rs` (`AnimationHandles`),
`frontend/src/pages/station.rs` (`shown_model`)

**When you want this.** An in-page self-test must drive the page that is showing
now (pause it, change settings, read the engine) without props or context.

**The shape.** The page builds its handles once in `use_hook`, stores a clone in a
`thread_local!` `RefCell<Option<..>>`, and clears it in `use_drop`; a
`shown_handles()` function hands them out. `PartialEq` by `Rc::ptr_eq` lets the
handles be a component property.

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/live/mod.rs
impl PartialEq for LiveHandles {
    /// The same page's handles.
    fn eq(&self, other: &LiveHandles) -> bool {
        Rc::ptr_eq(&self.engine, &other.engine)
    }
}

thread_local! {
    static HANDLES: RefCell<Option<LiveHandles>> = const { RefCell::new(None) };
}

/// The handles of the live page shown now (the self-test drives the page through them).
pub fn shown_handles() -> Option<LiveHandles> {
    HANDLES.with(|h| h.borrow().clone())
}
```

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/live/mod.rs
/// The page.
#[component]
pub fn LivePage() -> Element {
    let Some(fonts) = use_fonts() else { return rsx! { FontsPending {} } };
    let handles = use_hook(|| {
        let settings = LiveSettings::default();
        let mut model = live_model(&settings);
        let mut state = LiveState::new(settings);
        state.restart(&mut model, settings, 0.0);
        let engine = Rc::new(RefCell::new(LiveEngine::new(SharedPlotModel::new(model), state)));
        let handles = LiveHandles { engine, clock: CanvasClock::new(), layers: CanvasLayers::new(Vec::new()), gpu: Rc::new(RefCell::new(None)) };
        HANDLES.with(|h| *h.borrow_mut() = Some(handles.clone()));
        handles
    });
    use_drop(|| {
        HANDLES.with(|h| *h.borrow_mut() = None);
    });
```

### Drive a page from the self-test through element ids and data attributes

**Also seen in.** the ControlGallery sample makes its pages testable the same way for its browser tests.

**When you want this.** A check must press the page's own buttons and read what
the page shows, exactly as a visitor would, without reaching into the page's
private state.

**The shape.** The page gives its controls and read-outs stable `id`s and writes
the numbers a test needs into `data-` attributes beside the text a person reads.
The self-test finds an element by id, clicks it through `HtmlElement::click`, and
parses the attributes.

**Code.**

What the station page renders (context):

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/station.rs
            button { id: "station-start", class: "rounded bg-indigo-600 px-3 py-1 text-white disabled:opacity-50", disabled: current != Phase::Ready, onclick: start, "Start" }
            button { id: "station-stop", class: "rounded border border-slate-300 px-3 py-1 disabled:opacity-50", disabled: current != Phase::Streaming, onclick: stop, "Stop" }
            span { id: "station-state", class: "text-slate-700", "{state}" }
            span { id: "station-counts", class: "text-slate-600", "data-batch": "{from_batch}", "data-streamed": "{streamed}", "From the history: {from_batch}; streamed: {streamed}" }
```

How the self-test reads and clicks:

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/selftest/checks_station.rs
fn counts() -> Option<(usize, usize)> {
    let element = web::element("station-counts")?;
    let read = |name: &str| element.get_attribute(name).and_then(|v| v.parse::<usize>().ok());
    Some((read("data-batch")?, read("data-streamed")?))
}

fn click(id: &str) -> bool {
    match web::element(id).and_then(|e| e.dyn_into::<web_sys::HtmlElement>().ok()) {
        Some(element) => {
            element.click();
            true
        }
        None => false,
    }
}
```

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/web.rs
/// The element of an id, once it is in the page.
pub fn element(id: &str) -> Option<web_sys::Element> {
    window().document()?.get_element_by_id(id)
}
```

Start, wait for eight streamed readings, then Stop and check that nothing more
arrives and the state line says Ready:

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/selftest/checks_station.rs
    let clicked = click("station-start");
    let streamed = wait_for(15.0, || counts().is_some_and(|(_, s)| s >= STREAMED)).await;
    let moved = wait_for(3.0, || seconds(time_window(&model.borrow()).1 - before.1) >= (STREAMED as f64 - 0.5) * 0.25 && !model.is_invalidated()).await;
    let after = time_window(&model.borrow());
    let bounded = model.read(|m| (0..m.series.len()).all(|i| m.series.get_as::<codebrix_plotter::series::LineSeries>(i).is_some_and(|s| s.points.len() <= HISTORY_COUNT as usize + 2)));
    report.check(
        "station page streams and the time window moves",
        verdict(
            clicked && streamed && moved && bounded && (seconds(after.1 - after.0) - WINDOW_SECONDS).abs() < 1e-3 && after.0 > before.0 && model.read(|m| m.get_last_plot_error().is_none()),
            format!(
                "Start clicked {clicked}; counts {:?}; window start moved {:+.3} s, end {:+.3} s, width {:.3} s; points per series bounded {bounded}; plot error {:?}",
                counts(),
                seconds(after.0 - before.0),
                seconds(after.1 - before.1),
                seconds(after.1 - after.0),
                model.read(|m| m.get_last_plot_error().map(|e| e.to_string()))
            ),
        ),
    );

    let stopped_click = click("station-stop");
    web::sleep_ms(400.0).await;
    let at_stop = counts().map_or(0, |(_, s)| s);
    web::sleep_ms(1200.0).await;
    let later = counts().map_or(0, |(_, s)| s);
    let state = web::element("station-state").and_then(|e| e.text_content()).unwrap_or_default();
    report.check("station page Stop ends the stream", verdict(stopped_click && later == at_stop && state.starts_with("Ready"), format!("streamed {at_stop} at Stop + 0.4 s, {later} 1.2 s later; state \"{state}\"")));
    stage.show_station(false).await;
```

**Watch for.**
- Parse numbers from `data-` attributes, never from the sentence a person reads:
  the sentence may change wording without breaking anything.
- `click()` goes through the page's real `onclick`, so the check exercises the
  same handler a visitor's click does.

### Ask the test driver for a real input the page cannot synthesize

**When you want this.** Some browser behaviour only follows real input: a
synthetic mouse event never navigates, so "the Back button over the plot does not
leave the page" cannot be proven from inside the page.

**The shape.** The self-test logs a line in an agreed form (`ACTION back-button X
Y`, the canvas's centre in page coordinates). The driver (a small client of the
browser's debugging protocol, kept outside the repository) watches the console,
performs the real press, and the self-test, after a pause, checks the outcome -
here that the address did not change. Without a driver the check passes
trivially, and its line says so.

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/selftest/checks_interaction.rs
    // The desktop preset binds XButton1 (the browser's Back): a REAL press and release of the Back button over the
    // canvas, made by the driver (a synthetic event never navigates), must not leave the page. Without a driver this
    // waits and passes trivially: the line says so.
    if let Some((x, y)) = canvas_centre() {
        let before_url = web::window().location().href().unwrap_or_default();
        let scenes = layer.stats().scenes_built;
        web::console_log(&format!("ACTION back-button {x} {y}"));
        web::sleep_ms(1500.0).await;
        let after_url = web::window().location().href().unwrap_or_default();
        let zoomed = layer.stats().scenes_built > scenes;
        report.check("desktop preset: the Back button over the plot zooms and does not navigate", verdict(after_url == before_url, format!("still at {after_url}; the plot rebuilt after the press: {zoomed} (false without a driver)")));
    }
```

From the sample's MAINTAINER-README.txt (THE SELF-TEST), what the driver does with
the line: "ACTION back-button X Y - press the Back mouse button there
(Input.dispatchMouseEvent, button "back")"; and open `/` before `/self-test`, "so
that Back has somewhere to go".

**Watch for.**
- Make the line's detail say what a pass without a driver means ("false without a
  driver"), so a reader of the log does not mistake it for proof.
- The page-level text check uses the same channel with an answer typed back into
  the page - see "Let the test tool read the composited page and type its verdict
  back".

### Let the test tool read the composited page and type its verdict back

**When you want this.** Some properties exist only on the composited page: how a
transparent canvas's text pixels land on the page's own background colour. The
page cannot read that back itself; a test tool driving the browser can take a
screenshot of a region.

**The shape.** The self-test shows the plots to measure (with known element ids
and colours), clears and FOCUSES an answer `<input>`, and logs `ACTION page-text
<id>[@x,y,w,h] <background r,g,b> <text r,g,b> ...`. The tool reads each region
through the debugging protocol (a screenshot read as bytes - a probe, never
compared with any other image), measures the partly covered pixels against the
blend line, and types "PASS ..." or "FAIL ..." into the focused input. The page
waits up to 20 s for the answer through the input's `oninput`.

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/selftest/checks_text.rs
/// The page-level check's two plots: (the canvas element's id, the background the text lies over, the text's
/// colour). The first has NO model background: its text reaches the page's own colour (the element's
/// CSS background) through the transparent canvas. The second has an OPAQUE model background (filled in the layer).
pub const PAGE_TEXT_PLOTS: [(&str, [u8; 3], [u8; 3]); 2] = [("page-text-plot-page", [232, 238, 246], [20, 40, 140]), ("page-text-plot-model", [36, 40, 56], [250, 220, 120])];

/// The id of the input the test tool answers the page-level check in.
pub const PAGE_TEXT_ANSWER_ID: &str = "page-text-answer";

/// True while the page-level check's plots are shown.
static PAGE_TEXT_SHOWN: GlobalSignal<bool> = Signal::global(|| false);
/// The test tool's answer.
static PAGE_TEXT_ANSWER: GlobalSignal<String> = Signal::global(String::new);

thread_local! {
    static PAGE_TEXT_LAYERS: RefCell<Vec<PlotLayer>> = const { RefCell::new(Vec::new()) };
}

/// A plot of text only (a title and a subtitle; no axes, no plot-area border), in one colour, over `background`
/// (`None`: no model background).
fn text_only_model(text: [u8; 3], background: Option<[u8; 3]>) -> PlotModel {
    let colour = PlotterColor::from_rgb(text[0], text[1], text[2]);
    PlotModel {
        title: "Coverage text 1247 on the page".into(),
        subtitle: "partly covered pixels on the browser's blend line".into(),
        title_font_size: 22.0,
        subtitle_font_size: 15.0,
        title_color: colour,
        subtitle_color: colour,
        text_color: colour,
        plot_area_border_color: PlotterColors::UNDEFINED,
        background: background.map_or(PlotterColors::UNDEFINED, |b| PlotterColor::from_rgb(b[0], b[1], b[2])),
        default_font: "Roboto".into(),
        ..Default::default()
    }
}

/// The page-level check's plots and the input for the test tool's answer, while the check runs.
#[component]
pub fn PageTextStage() -> Element {
    rsx! {
        if PAGE_TEXT_SHOWN() {
            PageTextFonts {}
        }
        if PAGE_TEXT_SHOWN() || TEXT_SHOWN() {
            input { id: PAGE_TEXT_ANSWER_ID, r#type: "text", class: "mt-2 w-[1064px] border border-slate-300 px-2 py-1 text-xs", oninput: move |e: FormEvent| *PAGE_TEXT_ANSWER.write() = e.value() }
        }
    }
}
```

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/selftest/checks_text.rs
/// ASKS THE TEST TOOL to read the composited page. Only the browser's own compositing shows how a transparent canvas's
/// pixels land on the page, so the TEST TOOL reads it: the self-test focuses the answer input and logs `ACTION
/// page-text <element id>[@x,y,w,h] <background r,g,b> <text r,g,b> ...` (one triple per region; the element is a
/// canvas's own element, `<id>` of PlotCanvas, and the optional rectangle a part of it in CSS pixels); the tool reads
/// each region back through its debugging protocol (a screenshot of the page read as bytes - a probe, never compared
/// with any other image), finds the partly covered pixels (those between the background and the text colour) and
/// measures how far each lies from the browser's sRGB-value blend line `text * a + background * (1 - a)`, then types
/// its verdict into the input ("PASS ..." or "FAIL ..." with its numbers). Without a tool (a person at the page) no
/// answer comes: `None`.
async fn ask_the_tool(regions: &[String]) -> Option<String> {
    *PAGE_TEXT_ANSWER.write() = String::new();
    web::sleep_ms(100.0).await;
    if let Some(input) = web::element(PAGE_TEXT_ANSWER_ID).and_then(|e| e.dyn_into::<web_sys::HtmlElement>().ok()) {
        let _ = input.focus();
    }
    web::console_log(&format!("ACTION page-text {}", regions.join(" ")));
    let answered = wait_for(20.0, || PAGE_TEXT_ANSWER.peek().starts_with("PASS") || PAGE_TEXT_ANSWER.peek().starts_with("FAIL")).await;
    answered.then(|| PAGE_TEXT_ANSWER.peek().clone())
}
```

The two plots: one with no model background over the element's CSS background,
one with an opaque model background:

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/selftest/checks_text.rs
/// The two plots (made anew each time the stage shows) and the answer input.
#[component]
fn PageTextPlots(fonts: codebrix_webgpu_animation::text::FontRegistry) -> Element {
    let models = use_hook(|| {
        PAGE_TEXT_LAYERS.with(|l| l.borrow_mut().clear());
        [SharedPlotModel::new(text_only_model(PAGE_TEXT_PLOTS[0].2, None)), SharedPlotModel::new(text_only_model(PAGE_TEXT_PLOTS[1].2, Some(PAGE_TEXT_PLOTS[1].1)))]
    });
    let keep = |layer: PlotLayer| PAGE_TEXT_LAYERS.with(|l| l.borrow_mut().push(layer));
    rsx! {
        div { class: "mt-4 flex gap-6",
            // The page's own colour (232, 238, 246) behind the transparent canvas.
            PlotCanvas { model: models[0].clone(), fonts: fonts.clone(), display_only: true, on_layer: keep, id: PAGE_TEXT_PLOTS[0].0, label: "Text over the page", class: "h-[120px] w-[520px] bg-[#e8eef6]" }
            PlotCanvas { model: models[1].clone(), fonts: fonts.clone(), display_only: true, on_layer: keep, id: PAGE_TEXT_PLOTS[1].0, label: "Text over its model background", class: "h-[120px] w-[520px] bg-[#ffffff]" }
        }
    }
}
```

**Watch for.**
- Without a tool (a person at the page) no answer comes and the check FAILS with
  a line that says why; a run by hand reports it as such, not as a library fault.
- The MAINTAINER-README (THE SELF-TEST) gives the tool's exact rules: pixels
  between B and C with a blend share of 0.06 to 0.94, at least 100 per region (40
  for a part of an element), all within 3 steps, over half of the region being B.
- A plot with no model background lets the page show through the transparent
  canvas; the library never passes the page colour to the renderer (that would
  correct the text twice - AGENT-README THE BACKGROUND).

### Run a WebGPU self-test headless and read its result

**When you want this.** You want the self-test page run unattended on a machine
with a GPU, as part of a check before publishing.

**The shape.** Build and start the backend (`run`), start Chrome headless with the
machine's GPU and a remote-debugging port, open `/` and then `/self-test`, answer
the ACTION lines, wait for the page title to start with "DONE", read the console.
From the sample's MAINTAINER-README.txt (THE SELF-TEST):

```text
google-chrome --headless=new --enable-features=Vulkan --use-angle=vulkan
              --enable-gpu --remote-debugging-port=<port>
              --user-data-dir=<a scratch folder>
```

The driver is a small client of the debugging protocol kept outside the
repository. The page's side of the bargain is in mod.rs: one PASS/FAIL line per
check in the console, and the summary in the title:

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/selftest/mod.rs
            let summary = format!("DONE {} passed, {} failed", report.passed, report.failed);
            report.line(summary.clone());
            set_title(&summary);
```

**Watch for.**
- A browser without WebGPU (Firefox on Linux) shows the "WebGPU is not available"
  message where each plot would be; the render checks then fail with that reason.
- Stop the browser and the backend you started by their own process ids.

## Checks of rendering and input

### Check that every registered plot renders, from the layer's frame and scene statistics

**When you want this.** You keep a gallery (or a dashboard) of many plots and want
one automatic proof that each one draws: a frame came, the model reported no
error, and the scene really holds text and lines - not a blank canvas that
"succeeded".

**The shape.** The check walks the gallery registry (`PAGES`, each page's `plots`
with their `build` functions), shows each model on the stage, and reads three
things from the `PlotLayer`: `stats()` (PlotLayerStats: `frames_drawn`,
`scenes_built`, ...), `scene_stats()` (the WebGpuRenderStats of the plot's scene
and of the overlay's: `texts`, `coverage_texts`, `sharp_strokes`, `strokes`,
`fills`) and `last_plot_error()`. A final check reads `last_render_stats()` (the
Animation renderer's RenderStats) to see the glyph atlas in use.

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/selftest/checks_render.rs
//! Group "render": every plot of every registered gallery page is drawn - a frame drawn, no plot error, text and
//! lines in its scene, every text handed to the renderer as coverage text (the library's default) - and on the first
//! gallery page the renderer reports coverage glyphs drawn from its glyph atlas.

use super::{verdict, Report, Stage};
use crate::pages::PAGES;
use crate::web;

/// Runs the group.
pub async fn run(report: &mut Report, mut stage: Stage) {
    for page in PAGES.iter() {
        for entry in page.plots.iter() {
            let name = format!("render {}/{}", page.slug, entry.id);
            match stage.show((entry.build)(), None).await {
                None => {
                    let unavailable = web::element("webgpu-unavailable").is_some();
                    report.check(&name, Err(if unavailable { "WebGPU is not available in this browser (the message shows)".to_string() } else { "no frame was drawn within 8 s".to_string() }));
                }
                Some((layer, _model)) => {
                    let stats = layer.stats();
                    let (scene, _) = layer.scene_stats();
                    let error = layer.last_plot_error();
                    let detail = format!("frames {}, scenes {}, {} texts ({} as coverage text), {} sharp + {} smooth strokes, {} fills; plot error: {}", stats.frames_drawn, stats.scenes_built, scene.texts, scene.coverage_texts, scene.sharp_strokes, scene.strokes, scene.fills, error.as_deref().unwrap_or("none"));
                    report.check(&name, verdict(error.is_none() && stats.frames_drawn >= 1 && scene.texts > 0 && scene.coverage_texts == scene.texts && scene.sharp_strokes + scene.strokes > 0, detail));
                }
            }
        }
    }
    // Coverage text in use on a gallery page: the renderer drew glyph masks from its atlas.
    let (page, entry) = (&PAGES[0], &PAGES[0].plots[0]);
    let name = format!("render: coverage text in use on {}/{} (the renderer's stats)", page.slug, entry.id);
    match stage.show((entry.build)(), None).await {
        None => report.check(&name, Err("no frame was drawn within 8 s".to_string())),
        Some((layer, _model)) => {
            let render = layer.last_render_stats();
            let ok = render.is_some_and(|s| s.coverage_glyphs > 0 && s.glyph_atlas_pages > 0 && s.glyph_atlas_bytes > 0);
            let detail = match render {
                Some(s) => format!("{} coverage glyphs, {} fallbacks, {} rasterised, {} atlas pages ({} B), {} B uploaded", s.coverage_glyphs, s.coverage_fallbacks, s.glyphs_rasterized, s.glyph_atlas_pages, s.glyph_atlas_bytes, s.glyph_upload_bytes),
                None => "no frame stats".to_string(),
            };
            report.check(&name, verdict(ok && layer.last_plot_error().is_none(), detail));
        }
    }
}
```

**Watch for.**
- `scene.coverage_texts == scene.texts` proves every text was handed over as
  coverage text, the library's default (AGENT-README TEXT RENDERING); a page that
  sets `TextRendering::Outlines` would fail this on purpose.
- `last_render_stats()` is `None` before the first frame; the check therefore
  shows the plot first and reads it after.
- Because the check comes from the registry, a new gallery page is checked with
  no change to the self-test (pages/mod.rs: "the self-test's 'every plot renders'
  check pick it up from the registry").

### Drive a plot's controller from code with the canvas host's own input values

**When you want this.** You want to check what a drag, a wheel turn, a key or a
double-click does to a plot - in the browser, through the same path the canvas's
listeners take - without a person and without synthesizing DOM pointer events.

**The shape.** `PlotLayer::handle_input(&CanvasInput)` takes the codebrix-webgpu
canvas host's input values (`PointerDown`, `PointerMove`, `PointerUp`, `Wheel`,
`KeyDown`) and hands them to the layer's controller, answering whether it handled
them. Small builders fill in the many fields. After an input the check waits until
the layer has built a new scene (`rebuilt`) and then reads the model's axis ranges.

**Code.**

The builders (`tap_count` 2 is a double-click):

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/selftest/checks_interaction.rs
const NONE: ModifierKeys = ModifierKeys::NONE;
const SHIFT: ModifierKeys = ModifierKeys { shift: true, ctrl: false, alt: false, meta: false };
const CTRL: ModifierKeys = ModifierKeys { shift: false, ctrl: true, alt: false, meta: false };

pub(super) fn down(x: f64, y: f64, button: PointerButton, taps: u32, modifiers: ModifierKeys) -> CanvasInput {
    CanvasInput::PointerDown { x, y, pointer_id: 1, button, buttons: PointerButtons::PRIMARY, kind: PointerKind::Mouse, modifiers, tap_count: taps }
}

pub(super) fn moved(x: f64, y: f64, pressed: bool, modifiers: ModifierKeys) -> CanvasInput {
    let buttons = if pressed { PointerButtons::PRIMARY } else { PointerButtons::NONE };
    CanvasInput::PointerMove { x, y, dx: 0.0, dy: 0.0, pressed, pointer_id: 1, buttons, kind: PointerKind::Mouse, modifiers, movement_x: 0.0, movement_y: 0.0, pointer_locked: false }
}

pub(super) fn up(x: f64, y: f64, button: PointerButton) -> CanvasInput {
    CanvasInput::PointerUp { x, y, pointer_id: 1, button, buttons: PointerButtons::NONE, kind: PointerKind::Mouse, modifiers: NONE, cancelled: false }
}

fn key(code: &str, key: &str) -> CanvasInput {
    CanvasInput::KeyDown { key: key.to_string(), code: code.to_string(), repeat: false, modifiers: NONE }
}

fn x_range(model: &SharedPlotModel) -> (f64, f64) {
    model.read(|m| (m.axes[0].common().actual_minimum(), m.axes[0].common().actual_maximum()))
}

fn span(r: (f64, f64)) -> f64 {
    r.1 - r.0
}
```

A left drag pans: the range moves and its width stays:

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/selftest/checks_interaction.rs
/// Runs the group.
pub async fn run(report: &mut Report, mut stage: Stage) {
    let Some((layer, model)) = stage.show(interaction_model(), Some(PlotController::new())).await else {
        report.check("interaction plot drawn", Err("no frame was drawn within 8 s (is WebGPU available?)".to_string()));
        return;
    };
    let area = layer.client_area();
    report.check("interaction plot drawn", verdict(layer.last_plot_error().is_none() && area.width > 100.0, format!("client area {area:?}, plot error {:?}", layer.last_plot_error())));
    let (cx, cy) = (area.left + area.width / 2.0, area.top + area.height / 2.0);
    let start = x_range(&model);

    // A left drag pans (the web table's PanAt on Left).
    let scenes = layer.stats().scenes_built;
    layer.handle_input(&down(cx, cy, PointerButton::Primary, 1, NONE));
    for i in 1..=5 {
        layer.handle_input(&moved(cx - 20.0 * i as f64, cy, true, NONE));
    }
    layer.handle_input(&up(cx - 100.0, cy, PointerButton::Primary));
    let rebuilt_after_drag = rebuilt(&layer, scenes).await;
    let after_drag = x_range(&model);
    report.check(
        "left drag pans",
        verdict(after_drag.0 > start.0 && (span(after_drag) - span(start)).abs() < 1e-9 * span(start).abs().max(1.0) && rebuilt_after_drag, format!("x {start:?} -> {after_drag:?}, scene rebuilt {rebuilt_after_drag}")),
    );
```

The wheel zooms in about the pointer, and Ctrl + wheel zooms by a smaller step:

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/selftest/checks_interaction.rs
    // The wheel zooms at the pointer; Ctrl + wheel zooms less (fine).
    let scenes = layer.stats().scenes_built;
    let before = x_range(&model);
    let handled = layer.handle_input(&CanvasInput::Wheel { delta_x: 0.0, delta_y: -100.0, x: cx, y: cy, modifiers: NONE });
    rebuilt(&layer, scenes).await;
    let zoomed = x_range(&model);
    report.check("wheel zooms in", verdict(handled && span(zoomed) < span(before), format!("span {:.4} -> {:.4}", span(before), span(zoomed))));
    let scenes = layer.stats().scenes_built;
    let handled_fine = layer.handle_input(&CanvasInput::Wheel { delta_x: 0.0, delta_y: -100.0, x: cx, y: cy, modifiers: CTRL });
    rebuilt(&layer, scenes).await;
    let fine = x_range(&model);
    let coarse_factor = span(zoomed) / span(before);
    let fine_factor = span(fine) / span(zoomed);
    report.check("Ctrl + wheel zooms finer", verdict(handled_fine && fine_factor < 1.0 && fine_factor > coarse_factor, format!("factor {coarse_factor:.4} (wheel), {fine_factor:.4} (Ctrl + wheel)")));
```

Keys act once the plot has the keyboard (a press gave it); an arrow pans, A resets
to the starting range; a double-click resets too:

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/selftest/checks_interaction.rs
    // Keys (the plot has the keyboard after the press above): an arrow pans, A resets.
    let scenes = layer.stats().scenes_built;
    let before = x_range(&model);
    let handled = layer.handle_input(&key("ArrowLeft", "ArrowLeft"));
    rebuilt(&layer, scenes).await;
    let after = x_range(&model);
    report.check("ArrowLeft pans", verdict(handled && after != before, format!("x {before:?} -> {after:?}")));
    let scenes = layer.stats().scenes_built;
    let handled = layer.handle_input(&key("KeyA", "a"));
    rebuilt(&layer, scenes).await;
    let reset = x_range(&model);
    report.check("A resets", verdict(handled && (reset.0 - start.0).abs() < 1e-9 && (reset.1 - start.1).abs() < 1e-9, format!("x {reset:?}, start {start:?}")));
```

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/selftest/checks_interaction.rs
    // A double-click resets.
    let scenes = layer.stats().scenes_built;
    layer.handle_input(&down(cx, cy, PointerButton::Primary, 1, NONE));
    layer.handle_input(&up(cx, cy, PointerButton::Primary));
    layer.handle_input(&down(cx, cy, PointerButton::Primary, 2, NONE));
    layer.handle_input(&up(cx, cy, PointerButton::Primary));
    rebuilt(&layer, scenes).await;
    let reset = x_range(&model);
    report.check("double-click resets", verdict((reset.0 - start.0).abs() < 1e-9 && (reset.1 - start.1).abs() < 1e-9, format!("x {reset:?}, start {start:?}")));
```

**Watch for.**
- Positions are CSS pixels of the canvas; the check takes the middle of
  `layer.client_area()` so it lands on the plot area.
- The axes must have been laid out (the model drawn once) before a pan or zoom
  acts: `Stage::show` waits for the first frame before the check sends input.
- The checks compare ranges with a small tolerance (`1e-9`, relative to the span
  for the pan), not with `==`.

**See also.** AGENT-README INPUT: THE CONTROLLER, BINDINGS AND COMMANDS (the web
table and the steps: a notch zooms by 1.12, Ctrl + wheel by a tenth of that).

### Check the zoom rectangle, the canvas cursor and the hover tracker

**When you want this.** Your page relies on what the plot shows over itself while
the user works - the Shift + drag zoom rectangle, the cursor, the tracker - and
on the tracker reaching your page through the layer's callback.

**The shape.** During a Shift + drag `layer.zoom_rectangle()` is `Some` and the
overlay scene (the second value of `scene_stats()`) has fills; the canvas
element's CSS `cursor` is "crosshair" while zooming and "default" afterwards.
Hovering a data point makes `layer.tracker()` `Some` and the overlay draws text;
`set_tracker_callback` hands every hit (and `None` when it hides) to the page;
`pointer_left()` is what the element's pointerleave calls.

**Code.**

Reading the canvas's CSS cursor:

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/selftest/checks_interaction.rs
/// The canvas element's CSS cursor (its style object's `cursor`).
fn canvas_cursor() -> Option<String> {
    let canvas = web::element(CANVAS_ID)?.dyn_into::<web_sys::HtmlElement>().ok()?;
    canvas.style().get_property_value("cursor").ok()
}
```

Shift + drag:

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/selftest/checks_interaction.rs
    // Shift + drag draws the zoom rectangle (in the overlay), then zooms to it.
    let before = x_range(&model);
    layer.handle_input(&down(cx - 150.0, cy - 100.0, PointerButton::Primary, 1, SHIFT));
    layer.handle_input(&moved(cx + 50.0, cy + 100.0, true, SHIFT));
    let shown = layer.zoom_rectangle();
    let cursor = canvas_cursor();
    let overlay_drawn = wait_for(2.0, || layer.scene_stats().1.fills > 0).await;
    let scenes = layer.stats().scenes_built;
    layer.handle_input(&up(cx + 50.0, cy + 100.0, PointerButton::Primary));
    rebuilt(&layer, scenes).await;
    let after = x_range(&model);
    let cursor_after = canvas_cursor();
    report.check("the canvas's CSS cursor follows the controller", verdict(cursor.as_deref() == Some("crosshair") && cursor_after.as_deref() == Some("default"), format!("while zooming {cursor:?}, after {cursor_after:?}")));
    report.check("Shift + drag zooms a rectangle", verdict(shown.is_some() && overlay_drawn && layer.zoom_rectangle().is_none() && span(after) < span(before), format!("rectangle {shown:?} drawn {overlay_drawn}; x {before:?} -> {after:?}")));
```

Hover over the data point (5, sin 5), found through the axes' `transform`, with a
callback that records what the page would be told:

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/selftest/checks_interaction.rs
    // Hovering shows the tracker (drawn in the overlay) and leaving hides it.
    let hovered = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
    let sink = hovered.clone();
    layer.set_tracker_callback(Some(std::rc::Rc::new(move |hit: Option<&codebrix_plotter::TrackerHitResult>| sink.borrow_mut().push(hit.map(|h| h.text.clone())))));
    let ty = model.read(|m| {
        let x = &m.axes[0];
        let y = &m.axes[1];
        let p = x.transform(5.0);
        let q = y.transform(5f64.sin());
        (p, q)
    });
    layer.handle_input(&moved(ty.0, ty.1, false, NONE));
    layer.handle_input(&moved(ty.0 + 1.0, ty.1, false, NONE));
    let tracker = layer.tracker();
    let tracker_drawn = wait_for(2.0, || layer.scene_stats().1.texts > 0).await;
    layer.pointer_left();
    let seen = hovered.borrow().clone();
    report.check(
        "hover shows the tracker and hands it to the page",
        verdict(tracker.is_some() && tracker_drawn && seen.first().is_some_and(|t| t.is_some()) && layer.tracker().is_none() && seen.last() == Some(&None), format!("tracker {:?}; drawn {tracker_drawn}; callbacks {seen:?}", tracker.as_ref().map(|t| t.text.clone()))),
    );
    layer.set_tracker_callback(None);
```

**Watch for.**
- The hover checks (here and in the custom group) send two moves, one unit
  apart, before reading the tracker.
- Remove the callback afterwards (`set_tracker_callback(None)`): the closure keeps
  whatever it captured alive.

### Prove that an idle plot canvas draws no frames and wakes on an invalidation

**When you want this.** A dashboard of still plots should cost nothing per frame;
you want a check that would catch a plot that keeps its canvas clock running, and
one that would catch a plot that never redraws after its data changed.

**The shape.** Let pending work settle, count `frames_drawn` over one second
(expect no change), call `model.invalidate_plot(false)` and wait for one more
frame and one more scene, then count again over a second (expect no change).

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/selftest/checks_interaction.rs
async fn idle_check(layer: &PlotLayer, model: &SharedPlotModel) -> Outcome {
    // Let anything pending settle, then watch.
    web::sleep_ms(300.0).await;
    let f0 = layer.stats().frames_drawn;
    web::sleep_ms(1000.0).await;
    let f1 = layer.stats().frames_drawn;
    let scenes = layer.stats().scenes_built;
    model.invalidate_plot(false);
    let woke = wait_for(2.0, || layer.stats().frames_drawn > f1 && layer.stats().scenes_built > scenes).await;
    web::sleep_ms(300.0).await;
    let f2 = layer.stats().frames_drawn;
    web::sleep_ms(1000.0).await;
    let f3 = layer.stats().frames_drawn;
    verdict(f1 == f0 && woke && f3 == f2, format!("frames during 1 s idle: {}; after invalidate_plot: woke {woke} ({} new); idle again: {}", f1 - f0, f2 - f1, f3 - f2))
}
```

**Watch for.**
- `invalidate_plot(false)` is the call for a change of look or layout;
  `invalidate_plot(true)` re-reads the data. Either asks every view of the model
  for a frame; nothing watches the model, so without the call nothing redraws.
- PlotCanvas keeps its own clock paused while nothing animates; a plot given the
  application's clock (`clock: Some(..)`) is drawn at that clock's pace instead.

### Probe what the plot canvas keeps from the page with synthetic DOM events

**Also seen in.** checks_robustness.rs (the wheel over the padding, the zoom keys).

**When you want this.** Whether the page scrolls under the wheel, whether the
browser shows its context menu, whether a key reaches the page - these are
decisions the canvas's DOM listeners make. You want to check them as they really
run, not only the controller behind them.

**The shape.** Build a cancelable, bubbling `WheelEvent`, `MouseEvent`
("contextmenu") or `KeyboardEvent` with web-sys, dispatch it on the canvas
element, and read `default_prevented()`: true means the canvas kept the event from
the page. Then change the layer's settings (`set_leave_wheel_to_page`) or the
controller's bindings (`bind_desktop_defaults`) and probe again.

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/selftest/checks_interaction.rs
/// A synthetic DOM event dispatched on the canvas; true when the canvas's listeners prevented its default.
fn dispatch(event: &web_sys::Event) -> Option<bool> {
    let canvas = web::element(CANVAS_ID)?;
    canvas.dispatch_event(event).ok()?;
    Some(event.default_prevented())
}
```

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/selftest/checks_interaction.rs
fn canvas_centre() -> Option<(f64, f64)> {
    let rect = web::element(CANVAS_ID)?.get_bounding_client_rect();
    Some((rect.left() + rect.width() / 2.0, rect.top() + rect.height() / 2.0))
}

fn wheel_prevented(ctrl: bool) -> Option<bool> {
    let (x, y) = canvas_centre()?;
    let init = web_sys::WheelEventInit::new();
    init.set_delta_y(-100.0);
    init.set_client_x(x as i32);
    init.set_client_y(y as i32);
    init.set_ctrl_key(ctrl);
    init.set_bubbles(true);
    init.set_cancelable(true);
    let event = web_sys::WheelEvent::new_with_event_init_dict("wheel", &init).ok()?;
    dispatch(event.unchecked_ref())
}

fn context_menu_prevented() -> Option<bool> {
    let (x, y) = canvas_centre()?;
    let init = web_sys::MouseEventInit::new();
    init.set_button(2);
    init.set_client_x(x as i32);
    init.set_client_y(y as i32);
    init.set_bubbles(true);
    init.set_cancelable(true);
    let event = web_sys::MouseEvent::new_with_mouse_event_init_dict("contextmenu", &init).ok()?;
    dispatch(event.unchecked_ref())
}

fn key_prevented(code: &str, key: &str) -> Option<bool> {
    let init = web_sys::KeyboardEventInit::new();
    init.set_code(code);
    init.set_key(key);
    init.set_bubbles(true);
    init.set_cancelable(true);
    let event = web_sys::KeyboardEvent::new_with_keyboard_event_init_dict("keydown", &init).ok()?;
    dispatch(event.unchecked_ref())
}
```

The expectations of the web bindings, of "leave the wheel to the page", and of
the desktop preset:

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/selftest/checks_interaction.rs
    // The browser side, through the canvas's real listeners (synthetic DOM events).
    report.check("wheel over the plot: the page does not scroll", probe(wheel_prevented(false), true));
    layer.set_leave_wheel_to_page(true);
    report.check("leave the wheel to the page: a plain wheel scrolls the page", probe(wheel_prevented(false), false));
    report.check("leave the wheel to the page: Ctrl + wheel still zooms (not the browser's page zoom)", probe(wheel_prevented(true), true));
    layer.set_leave_wheel_to_page(false);
    report.check("web bindings: the browser keeps its context menu", probe(context_menu_prevented(), false));
    report.check("a bound key (KeyA) is kept from the page", probe(key_prevented("KeyA", "a"), true));
    report.check("an unbound key (KeyQ) is left to the page", probe(key_prevented("KeyQ", "q"), false));

    // The desktop preset: the right button pans, and the context menu stays away from the canvas.
    if let Some(controller) = layer.controller() {
        controller.borrow_mut().bind_desktop_defaults();
    }
    report.check("desktop preset: the context menu is suppressed", probe(context_menu_prevented(), true));
    let scenes = layer.stats().scenes_built;
    let before = x_range(&model);
    layer.handle_input(&CanvasInput::PointerDown { x: cx, y: cy, pointer_id: 2, button: PointerButton::Secondary, buttons: PointerButtons::SECONDARY, kind: PointerKind::Mouse, modifiers: NONE, tap_count: 1 });
    layer.handle_input(&CanvasInput::PointerMove { x: cx + 80.0, y: cy, dx: 80.0, dy: 0.0, pressed: true, pointer_id: 2, buttons: PointerButtons::SECONDARY, kind: PointerKind::Mouse, modifiers: NONE, movement_x: 0.0, movement_y: 0.0, pointer_locked: false });
    layer.handle_input(&CanvasInput::PointerUp { x: cx + 80.0, y: cy, pointer_id: 2, button: PointerButton::Secondary, buttons: PointerButtons::NONE, kind: PointerKind::Mouse, modifiers: NONE, cancelled: false });
    rebuilt(&layer, scenes).await;
    let after = x_range(&model);
    report.check("desktop preset: right drag pans", verdict(after.0 < before.0, format!("x {before:?} -> {after:?}")));
```

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/selftest/checks_interaction.rs
fn probe(prevented: Option<bool>, expected: bool) -> Outcome {
    match prevented {
        None => Err("the canvas element was not found".to_string()),
        Some(p) => verdict(p == expected, format!("defaultPrevented {p}")),
    }
}
```

The web-sys features these probes need are named in the frontend's Cargo.toml
(`WheelEvent`, `WheelEventInit`, `MouseEvent`, `MouseEventInit`,
`KeyboardEvent`, `KeyboardEventInit`, `Event`, `EventInit`, `DomRect`,
`CssStyleDeclaration`).

**Watch for.**
- A synthetic event goes through the canvas's real listeners but has no default
  action of its own: it can tell you whether the default WAS prevented, never
  that the page would have scrolled or navigated. For a real effect (the Back
  button) ask a driver for a real press (next recipe).
- The wheel is claimed only where it would act (over the plot area or a zoomable
  axis); dispatch at the plot area's middle, not at the canvas's corner.
- The web bindings leave the right button, Back and Forward to the browser; only
  the desktop preset binds them, and the canvas decides at each right-click, so a
  rebind counts at once.
- Only BOUND keys are kept from the page: KeyA (Reset) is prevented, KeyQ is not.

### Check that the wheel and the zoom keys are claimed only where they act

**When you want this.** A plot sits in a scrolling page. The wheel over the title
or the padding must scroll the page; over the plot area it must zoom; the keys
"+", "=", keypad "+" and "-" must zoom whichever way the keyboard produced them,
and be kept from the page.

**The shape.** Synthetic DOM events through the canvas's real listeners, placed in
the canvas's own CSS coordinates: a wheel at (2, 2) is left to the page, one at
the plot area's middle is prevented. Each key press is dispatched as the browser
sends it (key, code, Shift) and must be prevented AND change the x span in the
right direction.

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/selftest/checks_robustness.rs
/// A wheel turn at (x, y) in the canvas's own coordinates (CSS pixels from its top left).
fn wheel_prevented_at(x: f64, y: f64) -> Option<bool> {
    let rect = web::element(CANVAS_ID)?.get_bounding_client_rect();
    let init = web_sys::WheelEventInit::new();
    init.set_delta_y(-100.0);
    init.set_client_x((rect.left() + x).round() as i32);
    init.set_client_y((rect.top() + y).round() as i32);
    init.set_bubbles(true);
    init.set_cancelable(true);
    let event = web_sys::WheelEvent::new_with_event_init_dict("wheel", &init).ok()?;
    dispatch(event.unchecked_ref())
}

/// A key press on the canvas as the browser sends it (key, code, Shift).
fn key_prevented(code: &str, key: &str, shift: bool) -> Option<bool> {
    let init = web_sys::KeyboardEventInit::new();
    init.set_code(code);
    init.set_key(key);
    init.set_shift_key(shift);
    init.set_bubbles(true);
    init.set_cancelable(true);
    let event = web_sys::KeyboardEvent::new_with_keyboard_event_init_dict("keydown", &init).ok()?;
    dispatch(event.unchecked_ref())
}
```

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/selftest/checks_robustness.rs
    // The wheel is claimed only where it would zoom.
    let corner = wheel_prevented_at(area.left + 2.0, area.top + 2.0);
    let middle = wheel_prevented_at(cx, cy);
    report.check(
        "robustness: the wheel over the padding / title corner is left to the page, over the plot it is not",
        verdict(corner == Some(false) && middle == Some(true), format!("corner (2, 2) prevented {corner:?}; plot area's middle prevented {middle:?}; plot area {pa:?}")),
    );

    // "+" (Shift + Equal), "=" and "-" through the canvas's real key listener.
    let mut lines = Vec::new();
    let mut ok = true;
    for (code, key, shift, zooms_in) in [("Equal", "+", true, true), ("Equal", "=", false, true), ("NumpadAdd", "+", false, true), ("Minus", "-", false, false)] {
        let scenes = layer.stats().scenes_built;
        let before = x_span(&model);
        let prevented = key_prevented(code, key, shift);
        let drew = rebuilt(&layer, scenes).await;
        let after = x_span(&model);
        let right = prevented == Some(true) && drew && (after < before) == zooms_in && after != before;
        ok &= right;
        lines.push(format!("{key:?} {code}{}: prevented {prevented:?}, span {before:.4} -> {after:.4}", if shift { " + Shift" } else { "" }));
    }
    report.check("robustness: '+' (Shift + Equal), '=', keypad '+' zoom in and '-' zooms out, kept from the page", verdict(ok, lines.join("; ")));
```

**Watch for.**
- "+" typed as Shift + Equal is Add: keys that type a symbol ignore the Shift that
  typed it (AGENT-README THE BROWSER SPECIFICS).
- Read the plot area from the model (`m.plot_area()`) after it has been drawn; the
  client area includes the title and padding.

### Check that a cancelled drag does nothing and the tracker follows the plot

**When you want this.** Browsers cancel pointers (a touch taken over by scrolling,
a lost capture). A cancelled zoom rectangle must zoom nothing. The hover tracker
must look again after the plot moved under it, and hide over an axis.

**The shape.** A Shift + drag ending in `PointerUp { cancelled: true, .. }` must
hide the rectangle and leave the span unchanged. After an ArrowLeft pan the
tracker shows another data point (or none); a move to just left of the plot area
hides it.

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/selftest/checks_robustness.rs
    // A cancelled Shift + drag zooms nothing.
    let scenes = layer.stats().scenes_built;
    let before = x_span(&model);
    layer.handle_input(&CanvasInput::PointerDown { x: cx - 100.0, y: cy - 80.0, pointer_id: 1, button: PointerButton::Primary, buttons: PointerButtons::PRIMARY, kind: PointerKind::Mouse, modifiers: SHIFT, tap_count: 1 });
    layer.handle_input(&mouse_move(cx + 100.0, cy + 80.0, true, SHIFT));
    let shown = layer.zoom_rectangle().is_some();
    layer.handle_input(&CanvasInput::PointerUp { x: cx + 100.0, y: cy + 80.0, pointer_id: 1, button: PointerButton::Other, buttons: PointerButtons::NONE, kind: PointerKind::Mouse, modifiers: NONE, cancelled: true });
    web::sleep_ms(200.0).await;
    let after = x_span(&model);
    report.check(
        "robustness: a cancelled Shift + drag hides its rectangle and zooms nothing",
        verdict(shown && layer.zoom_rectangle().is_none() && after == before, format!("rectangle shown {shown}, hidden after {}; span {before} -> {after}; scenes {} -> {}", layer.zoom_rectangle().is_none(), scenes, layer.stats().scenes_built)),
    );

    // Back to the whole view (the key zooms above moved (5, sin 5) off the canvas).
    let scenes = layer.stats().scenes_built;
    layer.handle_input(&CanvasInput::KeyDown { key: "a".into(), code: "KeyA".into(), repeat: false, modifiers: NONE });
    rebuilt(&layer, scenes).await;
```

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/selftest/checks_robustness.rs
    // The hover tracker after a key pan, and over an axis.
    let shown = layer.tracker();
    let scenes = layer.stats().scenes_built;
    layer.handle_input(&CanvasInput::KeyDown { key: "ArrowLeft".into(), code: "ArrowLeft".into(), repeat: false, modifiers: NONE });
    let drew = rebuilt(&layer, scenes).await;
    web::sleep_ms(100.0).await;
    let after = layer.tracker();
    let moved_on = after.as_ref().is_none_or(|t| Some(t.data_point) != shown.as_ref().map(|s| s.data_point));
    layer.handle_input(&mouse_move(pa.left - 4.0, ty, false, NONE));
    let over_axis = layer.tracker();
    layer.pointer_left();
    report.check(
        "robustness: the hover tracker looks again after a key pan, and hides over an axis",
        verdict(shown.is_some() && drew && moved_on && over_axis.is_none(), format!("before {:?}; after the pan {:?}; over the axis {:?}", shown.map(|t| t.data_point), after.map(|t| t.data_point), over_axis.map(|t| t.data_point))),
    );
```

**Watch for.**
- Reset the view (KeyA) between checks that move it: the sample resets because the
  key zooms moved the probed data point off the canvas.

### Draw a plot on part of its canvas and check its render targets follow

**When you want this.** Several plots share one canvas, each in a rectangle of
its own. Each layer's renderer should size its internal targets to its own
drawing, not to the whole canvas.

**The shape.** `layer.set_area(Some(PlotterRect))` (CSS pixels of the canvas) moves
the plot into that rectangle; `client_area()` reports it, and
`uses_content_sized_targets()` is true while the layer has an area. `set_area(None)`
puts it back on the whole canvas.

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/selftest/checks_robustness.rs
    // The same plot on a part of its canvas (the renderer's targets follow the drawing).
    let frames = layer.stats().frames_drawn;
    layer.set_area(Some(PlotterRect::new(40.0, 30.0, 420.0, 300.0)));
    let drew = wait_for(3.0, || layer.stats().frames_drawn > frames && layer.client_area().width == 420.0).await;
    let sized = layer.uses_content_sized_targets();
    let error = layer.last_plot_error();
    layer.set_area(None);
    let frames = layer.stats().frames_drawn;
    let back = wait_for(3.0, || layer.stats().frames_drawn > frames).await;
    report.check(
        "robustness: a plot on a part of its canvas draws with content-sized targets, and back on the whole canvas",
        verdict(drew && sized && error.is_none() && back && !layer.uses_content_sized_targets(), format!("drew {drew}, content-sized {sized}, plot error {error:?}, back {back}")),
    );
```

**Watch for.**
- `uses_content_sized_targets()` is a plain question about the area (the
  library's doc comment: "a layer with an area of its own does; one that fills
  the canvas draws with canvas-sized targets").

### Keep a model's redraw request when its canvas is made again

**When you want this.** Navigating away and back (or a keyed re-render) makes a
new canvas for a model the application keeps. The new canvas must still wake when
the model is invalidated, and the old one must not leave a stale request behind.

**The shape.** Re-show the SAME `SharedPlotModel` on a fresh canvas (the stage's
counter bump), then check `model.redraw_request_count()` is exactly 1 (one view)
and that `invalidate_plot(false)` makes the idle new canvas draw a frame and a
scene.

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/selftest/checks_robustness.rs
    // The canvas made again (a page change) for the SAME model keeps the model's redraw request.
    let controller = layer.controller();
    LAYER.with(|l| *l.borrow_mut() = None);
    CURRENT.with(|c| *c.borrow_mut() = Some(Shown { model: model.clone(), controller }));
    let mut counter = stage.counter;
    counter += 1;
    let mounted = wait_for(8.0, || LAYER.with(|l| l.borrow().as_ref().is_some_and(|n| n.stats().frames_drawn > 0))).await;
    web::sleep_ms(300.0).await;
    let new_layer = LAYER.with(|l| l.borrow().clone());
    let requests = model.redraw_request_count();
    let (frames, scenes) = new_layer.as_ref().map_or((0, 0), |n| (n.stats().frames_drawn, n.stats().scenes_built));
    model.invalidate_plot(false);
    let woke = match &new_layer {
        Some(n) => wait_for(2.0, || n.stats().frames_drawn > frames && n.stats().scenes_built > scenes).await,
        None => false,
    };
    report.check(
        "robustness: a canvas made again for the same model keeps its redraw request (an idle canvas still wakes)",
        verdict(mounted && requests == 1 && woke, format!("new canvas drew {mounted}; the model's redraw requests {requests}; woke on invalidate_plot {woke}")),
    );
```

**Watch for.**
- `redraw_request_count()` counts one request per view showing the model; two
  after a re-mount would mean the old view did not let go.

### Check your own series, axis and annotation in a recording context, then on a canvas

**Also seen in.** the custom-elements page itself (`frontend/src/custom/`) and the AGENT-README WRITING A CUSTOM SERIES, AXIS OR ANNOTATION.

**When you want this.** You wrote a series, an axis or an annotation of your own
against the plotter's public traits and want proof that the library treats it like
its own: it draws, gets the automatic colour, its transform is right, the legend
shows its symbol, the tracker and hit test find it, selection works, and pan,
zoom and reset act through your transform.

**The shape.** Two halves. First, no GPU: the model is updated and rendered into a
`RecordingRenderContext` (it lists every draw call and measures text as 0.6 x 1.2
of the size), and the check counts the calls it expects (`DrawCall::Ellipses`
extents for the lollipop heads, a `DrawCall::Ellipse` for the legend symbol), the
texts, and the series' `actual_color()` against `DEFAULT_COLORS[0]`. The axis
transform is checked numerically. Second, on a canvas with a `PlotController`:
hover for the tracker, call the page's own hit-test helper, select through it,
then drag, wheel and double-click.

**Code.**

The recorded half:

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/selftest/checks_custom.rs
/// The model drawn into a recording context at 800 x 500 (no GPU): what the custom elements drew.
fn recorded(report: &mut Report) {
    let mut m = custom_model();
    m.update(true);
    let mut rc = RecordingRenderContext::new();
    m.render(&mut rc, PlotterRect::new(0.0, 0.0, 800.0, 500.0));
    let texts: Vec<String> = rc.texts().iter().map(|t| t.to_string()).collect();
    let color = m.series.get_as::<LollipopSeries>(0).map(|s| s.actual_color());
    let heads = rc.calls.iter().filter_map(|c| match c {
        DrawCall::Ellipses { extents, .. } => Some(extents.len()),
        _ => None,
    }).sum::<usize>();
    let legend_symbol = rc.calls.iter().any(|c| matches!(c, DrawCall::Ellipse { .. }));
    let bracket = m.annotations.get_as::<BracketAnnotation>(0).is_some();
    let error = m.get_last_plot_error();
    report.check(
        "custom: recorded drawing of the lollipops, the bracket and the legend symbol",
        verdict(
            error.is_none() && heads == REQUESTS.len() && legend_symbol && bracket && texts.iter().any(|t| t == BRACKET.3) && texts.iter().any(|t| t == "requests") && texts.iter().any(|t| t == "Requests (square-root scale)") && color == Some(DEFAULT_COLORS[0]),
            format!("error {error:?}; {heads} heads; legend symbol {legend_symbol}; automatic colour {color:?}; texts {} (bracket text {})", texts.len(), texts.iter().any(|t| t == BRACKET.3)),
        ),
    );
    // The square-root axis: 2 500 lies half-way between 0 and 10 000; 70 x^2 is a straight line on it.
    let a = &m.axes[1];
    let half = (a.transform(2500.0) - a.transform(0.0)) / (a.transform(10_000.0) - a.transform(0.0));
    let p = |x: f64| screen(&m, x, 70.0 * x * x);
    let (p1, p2, p3) = (p(2.0), p(6.0), p(12.0));
    let slope = |a: ScreenPoint, b: ScreenPoint| (b.y - a.y) / (b.x - a.x);
    let straight = (slope(p1, p2) - slope(p2, p3)).abs();
    report.check("custom: the square-root axis transform", verdict((half - 0.5).abs() < 1e-9 && straight < 1e-9, format!("2500 at {half:.12} of 0..10000; slope difference of 70x² {straight:.2e}")));
}
```

The canvas half: the tracker on one lollipop head and the hit test of each
element; selection through the hit and a redraw:

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/selftest/checks_custom.rs
    // The tracker on the head of the April lollipop (item 3): the series' own tracker text with its item's label.
    let (apr_x, apr_v) = (4.0, REQUESTS[3].1);
    let head = model.read(|m| screen(m, apr_x, apr_v));
    layer.handle_input(&moved(head.x + 1.0, head.y, false, NONE));
    layer.handle_input(&moved(head.x, head.y, false, NONE));
    let tracked = wait_for(2.0, || layer.tracker().is_some()).await;
    let tracker = layer.tracker();
    let text = tracker.as_ref().map(|t| t.text.clone()).unwrap_or_default();
    report.check(
        "custom: hovering a lollipop shows its own tracker text",
        verdict(tracked && tracker.as_ref().is_some_and(|t| t.series == Some(0) && t.item == Some(3)) && text.contains("requests") && text.contains("Apr") && text.contains("1650"), format!("tracker {:?}", tracker.as_ref().map(|t| (t.series, t.item, t.text.clone())))),
    );
    layer.pointer_left();

    // The hit tests: the lollipop head, the bracket's bar, an empty spot; selecting through the hit.
    let (x0, x1, by, text) = BRACKET;
    let (bar, empty) = model.read(|m| (screen(m, (x0 + x1) / 2.0, by), screen(m, 10.5, 9000.0)));
    let (hit_head, head_words) = model.read(|m| hit_under(m, head));
    report.check("custom: the lollipop series answers the hit test (item 3)", verdict(hit_head.is_some_and(|h| h.element == ElementRef::Series(0) && h.item == Some(3)), format!("{hit_head:?} = {head_words}")));
    let (hit_bar, bar_words) = model.read(|m| hit_under(m, bar));
    report.check("custom: the bracket annotation answers the hit test", verdict(hit_bar.is_some_and(|h| h.element == ElementRef::Annotation(0)) && bar_words.contains(text), format!("{hit_bar:?} = {bar_words}")));
    let (hit_empty, empty_words) = model.read(|m| hit_under(m, empty));
    report.check("custom: an empty spot answers no hit", verdict(hit_empty.is_none(), format!("{hit_empty:?} = {empty_words}")));
    let scenes = layer.stats().scenes_built;
    model.update(|m| select_hit(m, hit_head));
    model.invalidate_plot(false);
    let redrawn = rebuilt(&layer, scenes).await;
    let selected = model.read(|m| m.series[0].common().is_item_selected(3) && !m.series[0].common().is_item_selected(2));
    model.update(|m| m.clear_selection());
    model.invalidate_plot(false);
    report.check("custom: a hit selects the lollipop item (drawn in the selection colour)", verdict(selected && redrawn, format!("item 3 selected {selected}, scene rebuilt {redrawn}")));
```

Pan, wheel zoom and reset of the square-root axis, checked in the axis' own space
(the width in square-root units stays under a pan; the value under the pointer
stays put under a zoom):

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/selftest/checks_custom.rs
    // A vertical drag pans the square-root axis: the range moves, its width in square-root space stays.
    let start = y_range(&model);
    let area = layer.client_area();
    let (cx, cy) = (area.left + area.width / 2.0, area.top + area.height / 2.0);
    let scenes = layer.stats().scenes_built;
    layer.handle_input(&down(cx, cy, PointerButton::Primary, 1, NONE));
    for i in 1..=4 {
        layer.handle_input(&moved(cx, cy + 15.0 * i as f64, true, NONE));
    }
    layer.handle_input(&up(cx, cy + 60.0, PointerButton::Primary));
    rebuilt(&layer, scenes).await;
    let panned = y_range(&model);
    let round_trip = model.read(|m| {
        let a = &m.axes[1];
        (a.transform(a.inverse_transform(cy)) - cy).abs()
    });
    report.check(
        "custom: a drag pans the square-root axis in its own space",
        verdict(panned.1 > start.1 && (panned.2 - start.2).abs() < 1e-6 * start.2 && round_trip < 1e-6, format!("y {:.1}..{:.1} -> {:.1}..{:.1}; sqrt width {:.6} -> {:.6}; transform round trip {round_trip:.2e}", start.0, start.1, panned.0, panned.1, start.2, panned.2)),
    );

    // The wheel zooms in about the pointer: the value under it stays there.
    let at = ScreenPoint::new(cx, cy - 40.0);
    let before = model.read(|m| m.axes[1].inverse_transform(at.y));
    let scenes = layer.stats().scenes_built;
    let handled = layer.handle_input(&CanvasInput::Wheel { delta_x: 0.0, delta_y: -100.0, x: at.x, y: at.y, modifiers: NONE });
    rebuilt(&layer, scenes).await;
    let zoomed = y_range(&model);
    let after = model.read(|m| m.axes[1].inverse_transform(at.y));
    report.check(
        "custom: the wheel zooms the square-root axis about the pointer",
        verdict(handled && zoomed.2 < panned.2 && (after - before).abs() < 1e-6 * before.abs().max(1.0), format!("sqrt width {:.4} -> {:.4}; value under the pointer {before:.3} -> {after:.3}", panned.2, zoomed.2)),
    );
```

**Watch for.**
- Read `actual_color()` (and any actual_* value) only after `update(true)`: before
  it the value is not settled (AGENT-README COMMON PITFALLS).
- `get_as::<YourType>(index)` on the model's collections gives your own type back
  from the boxed trait object.
- Hit tests answer from what was drawn last: run them on a model that has been
  rendered (here the canvas drew it).
- The axis passes pan and zoom through the trait's defaults; the check is what
  proves "its own transform, inverse and placement only" is enough.

## Checks of exports and text

### Check that an SVG export is well-formed and reads back

**When you want this.** Users download plots as SVG. You want a cheap structural
check of the document in both text modes, and a second opinion from a real SVG
reader.

**The shape.** `export_svg(&layer, &exporter)` draws the layer's model at the
exporter's size (0 x 0: the layer's own) with the plot's `FontTextMeasurer`. A
small `structure` function checks the declaration, one root `<svg>`, balanced
`<g>` groups and no unescaped `&`, and counts elements. In `SvgTextMode::Text`
the document must have `<text>` elements; in `Outlines` none, and paths instead.
The text document is then read back by the Animation package's SVG reader (the
export page's `read_back`), whose report must be empty.

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/selftest/checks_export.rs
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
```

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/selftest/checks_export.rs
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
```

**Watch for.**
- Give the exporter `text_measurer: Some(..)`: without it the document has no
  text and the export reports it (AGENT-README OUTPUT).
- The SVG reader needs the fonts too (`load_svg_fonts`): an SVG in text mode names
  font families, and a viewer without them substitutes.

**See also.** "Read an SVG export back with the Animation crate's SVG reader" in
BLUEPRINTS-Plotter-Export.md.

### Check a PNG export's size and exact pixels

**When you want this.** PNG output goes through the GPU, a readback and an
encoder. You want an end-to-end check that the picture has the size asked for and
that known colours arrive exactly - including a see-through picture.

**The shape.** `GpuContext::request()` gets a GPU context (the page's way;
`use_gpu()` inside a WebGpuBoundary is the component way). `export_png(&layer,
&gpu, &measurer, &exporter)` exports the shown layer at scale 2 and must decode
(`decode_png`) to twice the client area. `PngExporter::export_to_image` gives a
`PlotterImage` for a model of your own: a model with a flat plot-area colour and
no gridlines is checked at the plot area's centre; with `background:
Some(PlotterColors::UNDEFINED)` the corner is fully transparent and a
half-transparent plot area comes back un-premultiplied.

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/selftest/checks_export.rs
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
```

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/selftest/checks_export.rs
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
```

**Watch for.**
- PNG export needs a GPU context and a FontTextMeasurer and is asynchronous; it
  runs only in a browser (the host build has no GPU backend).
- The PNG's pixels are straight-alpha sRGB: a colour of alpha 128 comes back as
  (255, 0, 0, 128), not premultiplied. Allow a step or two of tolerance for the
  blend (`near(.., 1)` / `near(.., 2)`).
- Use `PlotterColors::UNDEFINED` as the export background for a see-through
  picture.

### Check that a text setting reaches the exported pixels, and only where the text is

**When you want this.** You switch a plot or an export between coverage text and
outline text and want proof the switch took effect - without a picture
comparison against a stored reference.

**The shape.** Export the same model twice at the same size and scale, once with
the default (coverage text) and once with `text_rendering:
TextRendering::Outlines`. Count the pixels that differ: more than none (the
setting reached the pixels), fewer than a twentieth of the picture (only text
changed), and the corners identical.

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/selftest/checks_export.rs
    // The text setting reaches the pixels: the same plot with coverage text and with outlines, at scale 2.
    let mut m = export_model();
    let coverage = PngExporter { scale: 2.0, ..PngExporter::new(400.0, 300.0) };
    let outlines = PngExporter { text_rendering: TextRendering::Outlines, ..coverage };
    let name = "export: PNG text setting - coverage text and outlines differ where the text is, and only there";
    match (coverage.export_to_image(&gpu, &mut m, &measurer).await, outlines.export_to_image(&gpu, &mut m, &measurer).await) {
        (Ok(a), Ok(b)) => {
            let total = (a.width() * a.height()) as usize;
            let differ = a.pixels().chunks(4).zip(b.pixels().chunks(4)).filter(|(p, q)| p != q).count();
            let pa = m.plot_area();
            let (cx, cy) = ((pa.left + pa.width * 0.37) as u32 * 2, (pa.top + pa.height * 0.61) as u32 * 2);
            let (w, h) = (a.width(), a.height());
            let same_away = [(1, 1), (w - 2, h - 2), (1, h - 2)].iter().all(|&(x, y)| pixel(&a, x, y) == pixel(&b, x, y));
            report.check(
                name,
                verdict(w == 800 && differ > 0 && differ < total / 20 && same_away && m.get_last_plot_error().is_none(), format!("{w} x {h}; {differ} of {total} pixels differ; corners alike {same_away}; a plot-area pixel ({cx}, {cy}) {:?} / {:?}", pixel(&a, cx, cy), pixel(&b, cx, cy))),
            );
        }
        (Err(e), _) | (_, Err(e)) => report.check(name, Err(e.to_string())),
    }
```

**Watch for.**
- Layout is the same either way (AGENT-README TEXT RENDERING: "only how its glyphs
  reach the pixels changes"), which is what makes a pixel diff meaningful.
- Struct update syntax (`..coverage`) copies the first exporter's size and scale,
  so the only difference is the text setting.

### Check that coverage text edges blend like the browser's own text

**When you want this.** Plot text should look like the page's text beside it. The
measurable property: every partly covered pixel of text colour C over background B
lies on the browser's blend line `C a + B (1 - a)` in sRGB values.

**The shape.** Export a text-only model (title and subtitle, no axes, no border) in
one colour over an opaque background, find the pixels strictly between the two
colours with a blend share of 0.06 to 0.94, and measure the largest distance from
the blend line (at most 3 steps). Over a see-through background, each partly
covered pixel must be the text's own colour at its alpha (plain coverage, at most
4 steps).

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/selftest/checks_export.rs
/// A plot of text only, in one colour (a title and a subtitle; no axes, no border).
fn text_only(text: [u8; 3], background: PlotterColor) -> PlotModel {
    let c = PlotterColor::from_rgb(text[0], text[1], text[2]);
    PlotModel { title: "Coverage text 1247 in a PNG".into(), subtitle: "edges on the browser's blend line".into(), title_font_size: 22.0, subtitle_font_size: 15.0, title_color: c, subtitle_color: c, text_color: c, plot_area_border_color: PlotterColors::UNDEFINED, background, default_font: "Roboto".into(), ..Default::default() }
}

/// The partly covered pixels of an opaque picture of text `c` over `b` (every channel between the two, the blend's
/// share 0.06 to 0.94) and the largest distance of one from the browser's blend line `c a + b (1 - a)` (steps of 255).
fn blend_line(image: &PlotterImage, b: [u8; 3], c: [u8; 3]) -> (usize, f64) {
    let (mut n, mut worst) = (0usize, 0f64);
    for p in image.pixels().chunks(4) {
        let between = (0..3).all(|k| p[k] >= b[k].min(c[k]) && p[k] <= b[k].max(c[k]));
        let span: Vec<usize> = (0..3).filter(|&k| (c[k] as f64 - b[k] as f64).abs() >= 40.0).collect();
        if !between || span.is_empty() {
            continue;
        }
        let a = span.iter().map(|&k| (p[k] as f64 - b[k] as f64) / (c[k] as f64 - b[k] as f64)).sum::<f64>() / span.len() as f64;
        if !(0.06..=0.94).contains(&a) {
            continue;
        }
        n += 1;
        for k in 0..3 {
            worst = worst.max((p[k] as f64 - (c[k] as f64 * a + b[k] as f64 * (1.0 - a))).abs());
        }
    }
    (n, worst)
}
```

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/selftest/checks_export.rs
    // Coverage text's edges in a PNG, over an opaque background: on the browser's blend line.
    let (b, c) = ([40u8, 70, 120], [255u8, 230, 140]);
    let mut m = text_only(c, PlotterColor::from_rgb(b[0], b[1], b[2]));
    let name = "export: PNG coverage text over an opaque background - partly covered pixels on the browser's blend line";
    let opaque = PngExporter { scale: 2.0, ..PngExporter::new(520.0, 120.0) };
    match opaque.export_to_image(&gpu, &mut m, &measurer).await {
        Err(e) => report.check(name, Err(e.to_string())),
        Ok(image) => {
            let (n, worst) = blend_line(&image, b, c);
            report.check(name, verdict(n >= 100 && worst <= 3.0 && m.get_last_plot_error().is_none(), format!("{n} partly covered pixels; the farthest {worst:.2} steps from the line (3 allowed)")));
        }
    }
    // Over a see-through background: plain coverage - each partly covered pixel the text's own colour at its alpha.
    let mut m = text_only(c, PlotterColors::UNDEFINED);
    let name = "export: PNG coverage text over a see-through background - plain coverage (the text's colour at its alpha)";
    let clear = PngExporter { scale: 2.0, background: Some(PlotterColors::UNDEFINED), ..PngExporter::new(520.0, 120.0) };
    match clear.export_to_image(&gpu, &mut m, &measurer).await {
        Err(e) => report.check(name, Err(e.to_string())),
        Ok(image) => {
            let partly: Vec<&[u8]> = image.pixels().chunks(4).filter(|p| p[3] >= 96 && p[3] < 255).collect();
            let worst = partly.iter().map(|p| (0..3).map(|k| (p[k] as i32 - c[k] as i32).abs()).max().unwrap_or(0)).max().unwrap_or(0);
            report.check(name, verdict(partly.len() >= 100 && worst <= 4, format!("{} pixels of alpha 96 to 254; the farthest {worst} steps from the text's colour (4 allowed)", partly.len())));
        }
    }
```

**Watch for.**
- Over an opaque export background the exporter tells its renderer that colour
  (the edges are corrected for it); a see-through one is treated as the page
  (plain coverage) - `PngExporter::text_backdrop_for(background)` says which
  (AGENT-README TEXT RENDERING, PNG EXPORT).
- Only channels where text and background differ by 40 or more are used to
  estimate the share; a channel that barely changes says nothing about it.

### Read the renderer's statistics to tell coverage text from outlines

**When you want this.** You want to know, in a running page, how a plot's text was
drawn: as coverage text from the glyph atlas, as filled outlines, or as coverage
text that fell back to outlines (a 45-degree label) - and that a still plot
rasterises nothing from frame to frame.

**The shape.** `layer.last_render_stats()` (the Animation renderer's RenderStats)
has `coverage_glyphs`, `coverage_fallbacks`, `glyphs_rasterized`,
`glyph_atlas_pages`, `glyph_atlas_bytes`, `glyph_upload_bytes`; the scene's
WebGpuRenderStats has `texts` and `coverage_texts`. Outline plots draw no coverage
glyph and make no atlas; coverage plots draw glyphs with no fallback;
`layer.invalidate()` rebuilds a still plot's scene, which must then rasterise and
upload nothing. A model whose bottom axis labels have `angle: 45.0` must count at
least three fallbacks, while its -90 degree axis title stays coverage text.

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/selftest/checks_text.rs
/// What the renderer reported for a layer's last frame, as a line.
fn render_line(layer: &PlotLayer) -> String {
    match layer.last_render_stats() {
        Some(s) => format!("{} coverage glyphs, {} fallbacks, {} rasterised, {} B uploaded, {} atlas pages", s.coverage_glyphs, s.coverage_fallbacks, s.glyphs_rasterized, s.glyph_upload_bytes, s.glyph_atlas_pages),
        None => "no frame stats".to_string(),
    }
}

/// A plot whose bottom-axis labels are turned by 45 degrees and whose left axis has a title (turned by -90).
fn turned_labels_model() -> PlotModel {
    let mut m = PlotModel { title: "Turned labels".into(), ..Default::default() };
    m.axes.push(LinearAxis { axis: AxisCommon { position: AxisPosition::Bottom, title: "time (s)".into(), angle: 45.0, ..Default::default() }, ..Default::default() });
    m.axes.push(LinearAxis { axis: AxisCommon { position: AxisPosition::Left, title: "amplitude (V)".into(), ..Default::default() }, ..Default::default() });
    m.series.push(LineSeries::from_points((0..=100).map(|i| DataPoint::new(i as f64 * 0.1, (i as f64 * 0.1).sin()))));
    as_in_the_catalogue(m)
}
```

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/selftest/checks_text.rs
    // What each column drew, from the renderer's stats and the scene's.
    let mut lines = Vec::new();
    let mut ok = true;
    for p in &plots {
        let (scene, _) = p.layer.scene_stats();
        let Some(render) = p.layer.last_render_stats() else {
            ok = false;
            continue;
        };
        match p.column {
            Column::Outline => ok &= scene.texts > 0 && scene.coverage_texts == 0 && render.coverage_glyphs == 0 && render.coverage_fallbacks == 0 && render.glyph_atlas_pages == 0,
            Column::Coverage => ok &= scene.texts > 0 && scene.coverage_texts == scene.texts && render.coverage_glyphs > 0 && render.coverage_fallbacks == 0,
        }
        lines.push(format!("{:?} {} px: {} texts ({} as coverage text); {}", p.column, p.size, scene.texts, scene.coverage_texts, render_line(&p.layer)));
    }
    report.check("text: the right column draws coverage text (no fallback), the left outlines (no coverage glyph, no atlas)", verdict(ok, lines.join("; ")));

    // A still plot's scene built again: every glyph from the atlas, nothing rasterised or uploaded.
    let coverage: Vec<PlotLayer> = plots.iter().filter(|p| p.column == Column::Coverage).map(|p| p.layer.clone()).collect();
    let before: Vec<(u64, u64)> = coverage.iter().map(|l| (l.stats().scenes_built, l.stats().frames_drawn)).collect();
    for layer in &coverage {
        layer.invalidate();
    }
    let again = wait_for(8.0, || coverage.iter().zip(&before).all(|(l, (scenes, frames))| l.stats().scenes_built > *scenes && l.stats().frames_drawn > *frames)).await;
    let still = coverage.iter().all(|l| l.last_render_stats().is_some_and(|s| s.coverage_glyphs > 0 && s.glyphs_rasterized == 0 && s.glyph_upload_bytes == 0));
    let detail: Vec<String> = coverage.iter().map(render_line).collect();
    report.check("text: a still plot's scene built again rasterises and uploads no glyph", verdict(again && still, format!("built again: {again}; {}", detail.join("; "))));
```

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/selftest/checks_text.rs
    // Labels at 45 degrees: the renderer draws them as outlines (a fallback each); the rest stays coverage text.
    match stage.show(turned_labels_model(), None).await {
        None => report.check("text: labels at 45 degrees fall back to outlines", Err("no frame was drawn within 8 s".to_string())),
        Some((layer, _)) => {
            let (scene, _) = layer.scene_stats();
            let fell_back = layer.last_render_stats().is_some_and(|s| s.coverage_glyphs > 0 && s.coverage_fallbacks >= 3 && s.coverage_fallbacks < scene.coverage_texts);
            report.check(
                "text: labels at 45 degrees fall back to outlines, the -90 degree axis title and the rest stay coverage text",
                verdict(fell_back && layer.last_plot_error().is_none(), format!("{} texts ({} as coverage text); {}; plot error {:?}", scene.texts, scene.coverage_texts, render_line(&layer), layer.last_plot_error())),
            );
        }
    }
```

**Watch for.**
- Coverage text falls back to outlines by itself for a text turned by an angle
  that is not a quarter turn, a glyph above 64 device pixels, a paint look, text
  in a mask (AGENT-README FALLS BACK TO OUTLINES BY ITSELF). Nothing breaks.
- `layer.invalidate()` is the call for a change the model does not know (fonts
  registered, a look changed); it is also how a check forces a rebuild.

## Checks of animation

### Check that an eased zoom ends exactly where the same zoom without animation ends

**When you want this.** You turn on eased pan and zoom (`PlotAnimationOptions {
eased_view: Some(curve), .. }`) and want proof that it changes only how the view
gets there: intermediate ranges, then exactly the same end, then an idle canvas.

**The shape.** The same model is shown twice, once with `PlotAnimationOptions::
none()` and once eased, with FIXED plot margins so a notch acts on the same plot
area whatever the labels' widths. With animation off one wheel notch changes the
range within one frame. Eased, `follow` records every x range frame by frame
until `layer.is_animating()` is false; at least three must lie strictly between,
and the last must equal the off-result to 1e-12. A second notch half-way must end
at the two-notch result. Afterwards the plot canvas's own clock
(`layer.driven_clock()`) is paused and no frame is drawn for a second.

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/selftest/checks_animation.rs
/// The group's model: a line and markers over two linear axes, with FIXED plot margins (so that a notch acts on
/// the same plot area whatever the labels' widths - the retarget check compares exact numbers).
fn model(animation: PlotAnimationOptions) -> PlotModel {
    let mut m = PlotModel { title: "Animation self-test".into(), animation, plot_margins: PlotterThickness::new(60.0, 10.0, 20.0, 40.0), ..Default::default() };
    m.axes.push(LinearAxis { axis: AxisCommon { position: AxisPosition::Bottom, ..Default::default() }, ..Default::default() });
    m.axes.push(LinearAxis { axis: AxisCommon { position: AxisPosition::Left, ..Default::default() }, ..Default::default() });
    m.series.push(LineSeries::from_points((0..=50).map(|i| DataPoint::new(i as f64 * 0.2, (i as f64 * 0.2).sin() * 3.0))));
    m.series.push(ScatterSeries::from_points((0..10).map(|i| ScatterPoint::new(i as f64, (i % 3) as f64))));
    as_in_the_catalogue(m)
}
```

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/selftest/checks_animation.rs
fn x(model: &SharedPlotModel) -> (f64, f64) {
    model.try_read(|m| (m.axes[0].common().actual_minimum(), m.axes[0].common().actual_maximum())).unwrap_or((f64::NAN, f64::NAN))
}

fn wheel(delta_y: f64) -> CanvasInput {
    CanvasInput::Wheel { delta_x: 0.0, delta_y, x: 400.0, y: 250.0, modifiers: ModifierKeys::NONE }
}

fn eq(a: (f64, f64), b: (f64, f64)) -> bool {
    let tol = |v: f64| 1e-12 * v.abs().max(1.0);
    (a.0 - b.0).abs() <= tol(b.0) && (a.1 - b.1).abs() <= tol(b.1)
}
```

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/selftest/checks_animation.rs
/// Waits for the next frame the layer draws.
async fn next_frame(layer: &PlotLayer) -> bool {
    let f = layer.stats().frames_drawn;
    wait_for(2.0, || layer.stats().frames_drawn > f).await
}

/// Follows an animation frame by frame until it ends: every x range shown (at most `seconds`).
async fn follow(layer: &PlotLayer, model: &SharedPlotModel, seconds: f64) -> Vec<(f64, f64)> {
    let mut seen = vec![x(model)];
    let until = web::now_ms() + seconds * 1000.0;
    while web::now_ms() < until {
        next_frame(layer).await;
        let r = x(model);
        if seen.last() != Some(&r) {
            seen.push(r);
        }
        if !layer.is_animating() {
            break;
        }
    }
    seen
}
```

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/selftest/checks_animation.rs
/// Runs the group.
pub async fn run(report: &mut Report, mut stage: Stage) {
    let eased = PlotAnimationOptions { eased_view: Some(EASED), ..Default::default() };
    // 1. Off: the range changes within one frame, nothing animates.
    let Some((layer, shared)) = stage.show(model(PlotAnimationOptions::none()), Some(PlotController::new())).await else {
        report.check("animation: the plot shows", Err("no frame was drawn".to_string()));
        return;
    };
    let start = x(&shared);
    layer.handle_input(&wheel(-120.0));
    next_frame(&layer).await;
    let one = x(&shared);
    web::sleep_ms(300.0).await;
    report.check("animation off: a wheel zoom changes the range within one frame", verdict(one != start && x(&shared) == one && !layer.is_animating(), format!("{start:?} -> {one:?}, 300 ms later {:?}", x(&shared))));
    layer.handle_input(&wheel(-120.0));
    next_frame(&layer).await;
    let two = x(&shared);

    // 2. Eased (the plot canvas's own clock): intermediate ranges, exactly the same end, then idle.
    let Some((layer, shared)) = stage.show(model(eased), Some(PlotController::new())).await else {
        report.check("animation eased: the plot shows", Err("no frame".to_string()));
        return;
    };
    let same_start = x(&shared);
    layer.handle_input(&wheel(-120.0));
    let seen = follow(&layer, &shared, 3.0).await;
    let between = seen.iter().filter(|r| r.0 > start.0.min(one.0) && r.0 < start.0.max(one.0) && !eq(**r, one)).count();
    let end = *seen.last().unwrap_or(&start);
    report.check(
        "animation eased: a wheel zoom passes through intermediate ranges",
        verdict(same_start == start && between >= 3, format!("{} ranges shown, {between} strictly between {start:?} and {one:?}", seen.len())),
    );
    report.check("animation eased: it ends exactly at the target of the same wheel without animation", verdict(eq(end, one), format!("end {end:?}, without animation {one:?}")));
    let clock_paused = layer.driven_clock().is_some_and(|c| c.is_paused());
    let f0 = layer.stats().frames_drawn;
    web::sleep_ms(1000.0).await;
    let f1 = layer.stats().frames_drawn;
    report.check("animation eased: idle again after the animation (0 frames in 1 s, the plot's clock paused)", verdict(f1 == f0 && clock_paused, format!("{} frames, clock paused {clock_paused}", f1 - f0)));

    // 3. A second notch mid-way: the end is the accumulated target.
    if let Some((layer, shared)) = stage.show(model(eased), Some(PlotController::new())).await {
        layer.handle_input(&wheel(-120.0));
        let t0 = shared.read(|m| m.animation_time()).unwrap_or(0.0);
        wait_for(2.0, || shared.read(|m| m.animation_time()).is_some_and(|t| t - t0 >= 0.12)).await;
        let mid = x(&shared);
        layer.handle_input(&wheel(-120.0));
        let seen = follow(&layer, &shared, 3.0).await;
        let end = *seen.last().unwrap_or(&mid);
        report.check(
            "animation eased: a notch mid-way retargets and ends at the accumulated target",
            verdict(!eq(mid, one) && !eq(mid, start) && eq(end, two), format!("mid {mid:?}; end {end:?}; two notches without animation {two:?}")),
        );
    }
```

**Watch for.**
- The axis holds the UN-ANIMATED target; only the range shown eases, so the end
  is exact (AGENT-README WHAT ANIMATES). Notches during an ease add up on the
  target.
- `try_read` in the range reader: it may run while the model is busy, and
  `read` would panic there.

### Check that a plot on the page's own clock pauses, seeks and plays exactly

**When you want this.** Your page has a clock of its own (a player, a timeline) and
wants the plot to follow it: paused means still, a seek shows exactly the state for
that time, playing shows the same frames a seek would.

**The shape.** Create a `CanvasClock` and give it to `PlotCanvas { clock:
Some(clock.clone()), .. }`. Pause it, turn the wheel: the eased zoom waits at its
start; `model.axis_animation_target(0)` already holds where it will end. Seek to
several times, forward and back: the shown range equals
`interpolate_range(from, target, curve.eased(start, t), false)`. Resume and record
every frame's (time, range): each must match. Seek back to a played time: exactly
what playing showed. At the end the plot never paused the application's clock.

**Code.**

The stage that shows the plot on the given clock:

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/selftest/checks_animation.rs
    let shown = CLOCK_SHOWN();
    let (Some(fonts), Some((model, clock))) = (fonts, CLOCK_PLOT.with(|c| c.borrow().clone())) else { return rsx! {} };
    if shown == 0 {
        return rsx! {};
    }
    rsx! {
        for key in [shown] {
            div { key: "{key}",
                PlotCanvas {
                    model: model.clone(),
                    fonts: fonts.clone(),
                    clock: Some(clock.clone()),
                    on_layer: move |layer: PlotLayer| CLOCK_LAYER.with(|l| *l.borrow_mut() = Some(layer)),
                    id: "selftest-clock-plot",
                    label: "The animation self-test's plot on the page's clock",
                    class: "h-[500px] w-[800px] border border-slate-200",
                }
            }
        }
    }
```

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/selftest/checks_animation.rs
/// The page-clock checks (a plot whose canvas has the application's clock).
async fn clock_checks(report: &mut Report) {
    let clock = CanvasClock::new();
    let shared = SharedPlotModel::new(model(PlotAnimationOptions { eased_view: Some(SLOW), ..Default::default() }));
    CLOCK_LAYER.with(|l| *l.borrow_mut() = None);
    CLOCK_PLOT.with(|c| *c.borrow_mut() = Some((shared.clone(), clock.clone())));
    *CLOCK_SHOWN.write() += 1;
    let ready = wait_for(8.0, || CLOCK_LAYER.with(|l| l.borrow().as_ref().is_some_and(|l| l.stats().frames_drawn > 3))).await;
    let Some(layer) = CLOCK_LAYER.with(|l| l.borrow().clone()).filter(|_| ready) else {
        report.check("animation clock: the plot on the page's clock shows", Err("no frames".to_string()));
        return;
    };
    clock.pause();
    web::sleep_ms(100.0).await;
    let from = x(&shared);
    layer.handle_input(&wheel(-240.0));
    let start = shared.read(|m| m.animation_time()).unwrap_or(0.0);
    let target = shared.read(|m| m.axis_animation_target(0));
    let f0 = layer.stats().frames_drawn;
    web::sleep_ms(400.0).await;
    let held = x(&shared);
    let frames = layer.stats().frames_drawn - f0;
    report.check(
        "animation clock: a paused clock holds the state (the wheel's animation waits)",
        verdict(held == from && layer.is_animating() && target.is_some() && frames <= 2, format!("shown {held:?} (from {from:?}), target {target:?}, {frames} frames in 400 ms")),
    );
    let Some(target) = target else { return };
    let expected = |t: f64| interpolate_range(from, target, SLOW.eased(start, t), false);
    let mut seek_ok = Vec::new();
    for dt in [0.3, 0.1, 0.45, 0.2, 0.0] {
        clock.seek(start + dt);
        wait_for(2.0, || shared.read(|m| m.animation_time()) == Some(start + dt)).await;
        web::sleep_ms(30.0).await;
        let shown = x(&shared);
        seek_ok.push((dt, eq(shown, expected(start + dt)), shown));
    }
    report.check(
        "animation clock: a seek to t shows the state machine's range for t (forward and back)",
        verdict(seek_ok.iter().all(|s| s.1), format!("{:?}", seek_ok.iter().map(|s| (s.0, s.1)).collect::<Vec<_>>())),
    );
    // Play from the start: every frame shows the range for its time.
    clock.seek(start);
    clock.resume();
    let mut played = Vec::new();
    let until = web::now_ms() + 3000.0;
    while web::now_ms() < until {
        next_frame(&layer).await;
        if let Some(t) = shared.read(|m| m.animation_time()) {
            played.push((t, x(&shared)));
            if t > start + 0.25 {
                break;
            }
        }
    }
    let inside: Vec<&(f64, (f64, f64))> = played.iter().filter(|(t, _)| *t > start && *t < start + SLOW.duration).collect();
    let all_match = inside.iter().all(|(t, r)| eq(*r, expected(*t)));
    // Seek back to a time that was played: exactly what playing showed.
    clock.pause();
    let probe = inside.last().map(|p| **p);
    let mut exact = false;
    let mut sought = None;
    if let Some((t, r)) = probe {
        clock.seek(start + 0.02);
        wait_for(2.0, || shared.read(|m| m.animation_time()) == Some(start + 0.02)).await;
        clock.seek(t);
        let reached = wait_for(2.0, || shared.read(|m| m.animation_time()) == Some(t)).await;
        web::sleep_ms(30.0).await;
        let shown = x(&shared);
        exact = shown == r;
        sought = Some((reached, shared.read(|m| m.animation_time()), shown));
    }
    report.check(
        "animation clock: playing shows the state machine's range at every frame, and a seek back shows EXACTLY what playing showed",
        verdict(
            inside.len() >= 3 && all_match && exact,
            format!("{} frames inside the animation, all match {all_match}; seek to a played time exact {exact} (played {probe:?}; after the seek: time reached, time, shown {sought:?})", inside.len()),
        ),
    );
    clock.resume();
    wait_for(3.0, || !layer.is_animating()).await;
    next_frame(&layer).await;
    let end = x(&shared);
    report.check(
        "animation clock: it ends at the target, and the plot never pauses the application's clock",
        verdict(eq(end, target) && !clock.is_paused(), format!("end {end:?}, target {target:?}, clock paused {}", clock.is_paused())),
    );
    *CLOCK_SHOWN.write() = 0;
    CLOCK_PLOT.with(|c| *c.borrow_mut() = None);
}
```

**Watch for.**
- On a PAUSED application clock an eased command starts and waits until the
  clock moves, while a drag acts at once (AGENT-README THE RULE OF TIME).
- With `clock: Some(..)` the plot never pauses or resumes that clock; without it,
  PlotCanvas runs its own clock only while something animates.
- `model.animation_time()` is the model's animation clock: wait for it to equal
  the sought time before reading the range.

**See also.** "Drive a plot's animation from the page's own clock: pause, step,
seek, slow motion" in BLUEPRINTS-Plotter-AnimationAndInteraction.md.

### Show one model in two canvases on two clocks and check both follow an eased zoom

**When you want this.** The same data appears in two views (an overview and a
detail, two panes). A zoom eased in one view must run on the clock of the canvas
the user acted on, and the other view must show the same frames.

**The shape.** Canvas A gets a page clock that runs all the time; canvas B uses the
plot canvas's own clock (paused while nothing animates). A wheel on B must make B
the driver (`model.animation_clock_driver() == Some(b.animation_view_id())`), pass
through intermediate ranges, end at the target, and A must build scenes meanwhile;
then the same the other way round. B's own clock idles again afterwards.

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/selftest/checks_animation.rs
    if two != 0 {
        let (Some(fonts), Some((model, clock))) = (fonts, TWO_PLOT.with(|c| c.borrow().clone())) else { return rsx! {} };
        // Canvas A on a clock of the page's that runs all the time; canvas B with the plot canvas's own clock (paused
        // while nothing animates): their clocks' times differ.
        return rsx! {
            for key in [two] {
                div { key: "{key}", class: "flex gap-2",
                    PlotCanvas {
                        model: model.clone(),
                        fonts: fonts.clone(),
                        clock: Some(clock.clone()),
                        on_layer: move |layer: PlotLayer| TWO_LAYERS.with(|l| l.borrow_mut()[0] = Some(layer)),
                        id: "selftest-two-a",
                        label: "The animation self-test's first view of a shared model",
                        class: "h-[400px] w-[600px] border border-slate-200",
                    }
                    PlotCanvas {
                        model: model.clone(),
                        fonts: fonts.clone(),
                        on_layer: move |layer: PlotLayer| TWO_LAYERS.with(|l| l.borrow_mut()[1] = Some(layer)),
                        id: "selftest-two-b",
                        label: "The animation self-test's second view of a shared model",
                        class: "h-[400px] w-[600px] border border-slate-200",
                    }
                }
            }
        };
    }
```

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/selftest/checks_animation.rs
/// Two canvases of one model (A on a page clock that keeps running, B on the plot canvas's own clock): a wheel on B
/// eases on B's clock and A shows the same frames; then a wheel on A eases on A's clock and B shows it; both end
/// exactly at the target, and B's own clock idles again afterwards.
async fn two_view_checks(report: &mut Report) {
    let clock = CanvasClock::new();
    let shared = SharedPlotModel::new(model(PlotAnimationOptions { eased_view: Some(EASED), ..Default::default() }));
    TWO_LAYERS.with(|l| *l.borrow_mut() = [None, None]);
    TWO_PLOT.with(|c| *c.borrow_mut() = Some((shared.clone(), clock.clone())));
    *TWO_SHOWN.write() += 1;
    let layers = || TWO_LAYERS.with(|l| l.borrow().clone());
    let ready = wait_for(8.0, || {
        let [a, b] = layers();
        a.is_some_and(|a| a.stats().frames_drawn > 3) && b.is_some_and(|b| b.stats().frames_drawn > 0)
    })
    .await;
    let [Some(a), Some(b)] = layers() else {
        report.check("animation two views: both canvases draw", Err("no frames".to_string()));
        *TWO_SHOWN.write() = 0;
        return;
    };
    if !ready {
        report.check("animation two views: both canvases draw", Err("no frames".to_string()));
        *TWO_SHOWN.write() = 0;
        return;
    }
    // Let A's clock run ahead of B's.
    web::sleep_ms(1200.0).await;
    let b_clock = b.driven_clock();
    let run = |acted: &PlotLayer, other: &PlotLayer| {
        let acted = acted.clone();
        let other = other.clone();
        let shared = shared.clone();
        async move {
            let from = x(&shared);
            let other_built = other.stats().scenes_built;
            acted.handle_input(&wheel(-120.0));
            let target = shared.read(|m| m.axis_animation_target(0));
            let drives = shared.read(|m| m.animation_clock_driver()) == Some(acted.animation_view_id());
            let seen = follow(&acted, &shared, 3.0).await;
            let end = *seen.last().unwrap_or(&from);
            let between = seen.iter().filter(|r| !eq(**r, from) && target.is_some_and(|t| !eq(**r, t))).count();
            let other_scenes = other.stats().scenes_built - other_built;
            (drives, between, target.is_some_and(|t| eq(end, t)), other_scenes, format!("{} ranges shown, {between} between; end {end:?}, target {target:?}; the other canvas built {other_scenes} scenes", seen.len()))
        }
    };
    let (drives, between, at_target, other_scenes, detail) = run(&b, &a).await;
    report.check(
        "animation two views: a wheel on canvas B (its own clock, behind A's) eases on B's clock and A shows it too",
        verdict(drives && between >= 3 && at_target && other_scenes >= 3, format!("B drives the model's clock {drives}; {detail}")),
    );
    let (drives, between, at_target, other_scenes, detail) = run(&a, &b).await;
    report.check(
        "animation two views: a wheel on canvas A (the page's clock) eases on A's clock and B shows it too",
        verdict(drives && between >= 3 && at_target && other_scenes >= 3, format!("A drives the model's clock {drives}; {detail}")),
    );
    wait_for(2.0, || b_clock.as_ref().is_some_and(|c| c.is_paused())).await;
    let f0 = b.stats().frames_drawn;
    web::sleep_ms(700.0).await;
    let f1 = b.stats().frames_drawn;
    report.check(
        "animation two views: canvas B's own clock idles again afterwards (0 frames)",
        verdict(f1 == f0 && b_clock.as_ref().is_some_and(|c| c.is_paused()), format!("{} frames in 700 ms; B's clock paused {:?}", f1 - f0, b_clock.as_ref().map(|c| c.is_paused()))),
    );
    *TWO_SHOWN.write() = 0;
    TWO_PLOT.with(|c| *c.borrow_mut() = None);
    TWO_LAYERS.with(|l| *l.borrow_mut() = [None, None]);
    web::sleep_ms(50.0).await;
}
```

**Watch for.**
- Two views driving one model with `set_animation_time` from two clocks make the
  model's clock jump and animations end at once; the plot layer avoids it by
  giving each view its own AnimationViewId (AGENT-README COMMON PITFALLS).

### Check that data transitions and entrances end at exactly the still drawing

**When you want this.** With data transitions or entrance effects on, the final
frame must be indistinguishable from the same plot drawn with animation off - not
"close".

**The shape.** Render the animated model into a `RecordingRenderContext` once it
stops animating and compare the list of `DrawCall`s with `==` to that of a fresh
model with the same data and `PlotAnimationOptions::none()`. For a transition:
change the bars' items in `shared.update`, `invalidate_plot(true)`, count animated
frames. For an entrance: show the model and wait until it stops animating.

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/selftest/checks_animation.rs
/// What the model draws now into a recording context of the canvas's size (to compare drawings exactly).
fn drawing(model: &SharedPlotModel) -> Vec<DrawCall> {
    model.update(|m| {
        let mut rc = RecordingRenderContext::new();
        m.render(&mut rc, PlotterRect::new(0.0, 0.0, 800.0, 500.0));
        rc.calls
    })
}

fn still_drawing(mut m: PlotModel) -> Vec<DrawCall> {
    m.animation = PlotAnimationOptions::none();
    m.update(true);
    let mut rc = RecordingRenderContext::new();
    m.render(&mut rc, PlotterRect::new(0.0, 0.0, 800.0, 500.0));
    rc.calls
}
```

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/selftest/checks_animation.rs
    // 5. A data transition ends at the still drawing of the new data.
    let data = PlotAnimationOptions { data_transitions: Some(EASED), ..Default::default() };
    if let Some((layer, shared)) = stage.show(bars(&[2.0, 5.0, 3.0], data), None).await {
        let before = shared.read(|m| (m.axes[0].common().actual_maximum(), m.axes[1].common().actual_maximum()));
        shared.update(|m| {
            if let Some(s) = m.series.get_as_mut::<BarSeries>(0) {
                s.items = [6.0, 1.0, 9.0, 4.0].iter().map(|&v| BarItem::new(v)).collect();
            }
        });
        shared.invalidate_plot(true);
        let mut moving = 0;
        let mut ranges = Vec::new();
        let until = web::now_ms() + 3000.0;
        while web::now_ms() < until {
            next_frame(&layer).await;
            ranges.push(shared.read(|m| m.axes[0].common().actual_maximum()));
            if layer.is_animating() {
                moving += 1;
            } else {
                break;
            }
        }
        let after = drawing(&shared);
        let still = still_drawing(bars(&[6.0, 1.0, 9.0, 4.0], PlotAnimationOptions::none()));
        report.check(
            "animation data: bars transition over several frames, their value axis easing with them",
            verdict(moving >= 3 && ranges.windows(2).any(|w| w[0] != w[1]), format!("{moving} animated frames; value axis maximum {before:?} -> {:?}", ranges.last())),
        );
        report.check("animation data: the transition ends at exactly the still drawing of the new data", verdict(after == still, format!("{} draw calls, still {}", after.len(), still.len())));
    }
```

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/selftest/checks_animation.rs
    // 6. The entrance ends at the still drawing.
    let entrance = PlotAnimationOptions { entrance: Some(EntranceOptions { duration: 0.5, easing: EasingKind::CubicOut, stagger: 0.1 }), ..Default::default() };
    if let Some((layer, shared)) = stage.show(model(entrance), None).await {
        let animating_at_first = layer.is_animating();
        let built0 = layer.stats().scenes_built;
        let seen = wait_for(4.0, || !layer.is_animating()).await;
        let built = layer.stats().scenes_built - built0;
        let after = drawing(&shared);
        let still = still_drawing(model(PlotAnimationOptions::none()));
        report.check("animation entrance: the first show draws on over several frames", verdict(animating_at_first && seen && built >= 3, format!("animating at the first frame {animating_at_first}; {built} scenes built")));
        report.check("animation entrance: it ends at exactly the still drawing", verdict(after == still, format!("{} draw calls, still {}", after.len(), still.len())));
    }
```

**Watch for.**
- Keep data transitions OFF for streaming plots: every batch would start a new
  transition (AGENT-README ANIMATION).
- Comparing draw calls exactly works because the recording context measures
  text the same way every time; compare models of the same size (800 x 500 here).

### Export a plot in the middle of an animation and get its final state

**When you want this.** A user presses "Download" while a transition is running.
The file must show where the plot is going, and the live view must carry on
undisturbed.

**The shape.** Start a slow data transition, wait a fifth of a second of
animation time, call `export_svg(&layer, &SvgExporter::new(0.0, 0.0))`, and
compare the document with `SvgExporter::new(w, h).export_to_string(&mut still)`
of the still model with the final data: equal. The layer is still animating
after the export, the y range keeps changing, and the transition ends on time.

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/selftest/checks_animation.rs
    // 5b. An export in the middle of a data transition: the final state; the live transition runs on as planned.
    let data = PlotAnimationOptions { data_transitions: Some(SLOW), ..Default::default() };
    if let Some((layer, shared)) = stage.show(model(data), None).await {
        let double = |m: &mut PlotModel| {
            if let Some(s) = m.series.get_as_mut::<LineSeries>(0) {
                s.points.iter_mut().for_each(|p| p.y *= 2.0);
            }
        };
        shared.update(double);
        shared.invalidate_plot(true);
        next_frame(&layer).await;
        let t0 = shared.read(|m| m.animation_time()).unwrap_or(0.0);
        wait_for(2.0, || shared.read(|m| m.animation_time()).is_some_and(|t| t - t0 >= 0.2)).await;
        let before = x(&shared);
        let mid_y = shared.read(|m| (m.axes[1].common().actual_minimum(), m.axes[1].common().actual_maximum()));
        let exported = export_svg(&layer, &SvgExporter::new(0.0, 0.0));
        let animating_after = layer.is_animating();
        let mut still = model(PlotAnimationOptions::none());
        double(&mut still);
        let area = layer.client_area();
        let expected = SvgExporter::new(area.width, area.height).export_to_string(&mut still);
        let same = exported.as_ref().is_ok_and(|doc| *doc == expected);
        let first_difference = exported.as_ref().ok().and_then(|doc| doc.lines().zip(expected.lines()).find(|(l, r)| l != r)).map(|(l, r)| format!("; first difference: {l} / {r}")).unwrap_or_default();
        let mut ys = vec![mid_y];
        let until = web::now_ms() + 3000.0;
        while web::now_ms() < until && layer.is_animating() {
            next_frame(&layer).await;
            ys.push(shared.read(|m| (m.axes[1].common().actual_minimum(), m.axes[1].common().actual_maximum())));
        }
        let t_end = shared.read(|m| m.animation_time()).unwrap_or(f64::NAN);
        let on_time = t_end - t0 <= SLOW.duration + 0.1;
        let moved_on = ys.windows(2).filter(|w| w[0] != w[1]).count();
        let after = drawing(&shared);
        let mut fin = model(PlotAnimationOptions::none());
        double(&mut fin);
        let end_still = after == still_drawing(fin);
        report.check(
            "animation export: an SVG export mid-transition shows the final state; the live transition goes on and ends as planned",
            verdict(
                same && animating_after && on_time && moved_on >= 2 && end_still && x(&shared) == before,
                format!(
                    "export = the still plot's SVG {same} ({} / {} bytes); animating after it {animating_after}; {moved_on} y-range changes after it; ended {:.3} s after the start (curve {} s); end = still drawing {end_still}{first_difference}",
                    exported.as_ref().map_or(0, |d| d.len()),
                    expected.len(),
                    t_end - t0,
                    SLOW.duration
                ),
            ),
        );
    }
```

**Watch for.**
- Exports draw the axes at their target ranges and the series' own values even
  mid-animation, and leave the live animation as it was (AGENT-README EXPORTS
  SHOW FINAL STATES). For a snapshot of your own, `model.without_animations(..)`.

## Checks of live and backend data

### Check a live-streaming page: it streams, rolls in place, pauses and resumes

**When you want this.** A page streams many samples per second into a rolling
window. You want proof that the window keeps its width and ends at the newest
sample, that the series never reallocate (capacities unchanged), that x stays
sorted, that Pause really stops the frames and the data, and that Resume goes on
from the paused time.

**The shape.** The live page publishes its handles (`shown_handles()`: the
engine, the clock, `apply(settings)`); the check snapshots the engine and the
model (`Snap`), applies settings through the page's own path and waits until
enough frames have used them (`settle`), then compares snapshots over time.
Pause and Resume are pressed through the page's button id.

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/selftest/checks_live.rs
/// A snapshot of what the checks compare.
#[derive(Clone, Debug)]
struct Snap {
    frames: u64,
    streamed: u64,
    data_time: f64,
    appended: u64,
    x_range: (f64, f64),
    in_view: usize,
    held: usize,
    capacities: Vec<usize>,
    sorted: bool,
    drawn: usize,
    error: Option<String>,
    hold_limit: usize,
}

fn snap(e: &LiveEngine) -> Snap {
    let (x_range, in_view, held, capacities, sorted) = e.model.read(|m| {
        let a = m.axes[0].common();
        let lines: Vec<&codebrix_plotter::series::LineSeries> = (0..m.series.len()).filter_map(|i| m.series.get_as::<codebrix_plotter::series::LineSeries>(i)).collect();
        ((a.minimum, a.maximum), LiveState::points_in_view(m), LiveState::held_points(m), lines.iter().map(|s| s.points.capacity()).collect(), lines.iter().all(|s| s.points.windows(2).all(|w| w[0].x < w[1].x)))
    });
    Snap { frames: e.frames, streamed: e.frames_streamed, data_time: e.state.data_time, appended: e.state.appended, x_range, in_view, held, capacities, sorted, drawn: e.points_drawn, error: e.last_error.clone(), hold_limit: e.state.hold_limit() }
}

fn now(h: &LiveHandles) -> Snap {
    snap(&h.engine.borrow())
}

/// Applies settings and waits until `frames` streamed frames have used them.
async fn settle(h: &LiveHandles, settings: LiveSettings, frames: u64) -> bool {
    h.apply(settings);
    let applied = wait_for(5.0, || h.engine.borrow().pending.is_none()).await;
    let from = now(h).streamed;
    applied && wait_for(8.0, || now(h).streamed >= from + frames).await
}
```

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/selftest/checks_live.rs
    let defaults = LiveSettings::default();
    settle(&h, defaults, 5).await;

    // Streams, and the window rolls in place.
    let a = now(&h);
    web::sleep_ms(1500.0).await;
    let b = now(&h);
    let rate = defaults.sample_rate;
    let expected_samples = ((b.data_time - a.data_time) * rate).round() as u64;
    report.check(
        "live: the page streams",
        verdict(
            b.frames >= a.frames + 30 && b.data_time > a.data_time + 1.0 && b.appended - a.appended == expected_samples && b.error.is_none() && b.in_view > 0,
            format!("{} frames and {} streamed in 1.5 s; data time {:.3} -> {:.3} s; {} samples a channel appended (= {expected_samples} at {rate} S/s); {} points per trace in view; plot error {:?}", b.frames - a.frames, b.streamed - a.streamed, a.data_time, b.data_time, b.appended - a.appended, b.in_view, b.error),
        ),
    );
    let width = b.x_range.1 - b.x_range.0;
    // The page starts at time 0: until a whole window has streamed, the window holds the samples since 0.
    let expected_in_view = (defaults.window_points() + 1).min((b.data_time * rate).round() as usize + 1);
    report.check(
        "live: the window rolls in place",
        verdict(
            (width - defaults.window_seconds).abs() < 1e-9 && (b.x_range.1 - b.data_time).abs() < 1e-9 && b.x_range.0 > a.x_range.0 + 1.0 && a.capacities == b.capacities && b.held <= b.hold_limit && b.sorted && b.in_view.abs_diff(expected_in_view) <= 1,
            format!(
                "time axis {:.3}..{:.3} s -> {:.3}..{:.3} s (width {width:.3} s, ends at the newest sample); capacities {:?} -> {:?} (no reallocation); held {} <= {}; sorted {}; in view {} (expected {expected_in_view})",
                a.x_range.0, a.x_range.1, b.x_range.0, b.x_range.1, a.capacities, b.capacities, b.held, b.hold_limit, b.sorted, b.in_view
            ),
        ),
    );

    // Pause holds the frames at 0; Resume goes on from the paused time.
    let clicked = click("live-pause");
    web::sleep_ms(300.0).await;
    let p0 = now(&h);
    web::sleep_ms(1000.0).await;
    let p1 = now(&h);
    report.check(
        "live: Pause holds the frames at 0",
        verdict(clicked && h.clock.is_paused() && p1.frames == p0.frames && p1.data_time == p0.data_time && p1.appended == p0.appended, format!("Pause clicked {clicked}; clock paused {}; frames {} -> {} in 1 s; data time {:.3} -> {:.3} s", h.clock.is_paused(), p0.frames, p1.frames, p0.data_time, p1.data_time)),
    );
    let clicked = click("live-pause");
    web::sleep_ms(1000.0).await;
    let r1 = now(&h);
    let gone_on = r1.data_time - p1.data_time;
    report.check(
        "live: Resume goes on from the paused time",
        verdict(clicked && !h.clock.is_paused() && r1.frames >= p1.frames + 20 && gone_on > 0.5 && gone_on < 1.25 && r1.error.is_none(), format!("Resume clicked {clicked}; frames +{} in 1 s; data time +{gone_on:.3} s (the 1.3 s pause not counted)", r1.frames - p1.frames)),
    );
```

**Watch for.**
- A rolling window that is set by explicit axis minimum and maximum (no
  re-ranging from the data) and appended in place is what makes "capacities
  unchanged" and "ends at the newest sample" hold (AGENT-README STREAMING).
- Pausing the canvas clock does not stop a stream by itself; this page pauses its
  data with its clock, and the check proves both stop.

**See also.** "Append streamed samples to a rolling window in place" and "Pause
and resume a streaming plot with the canvas clock" in
BLUEPRINTS-Plotter-LiveData.md.

### Check the decimator and the y-axis hysteresis of a dense live plot

**When you want this.** Dense noisy traces must stay cheap (the decimator), and the
y axis must not jitter with every frame (grow at once, shrink only after a while).
You want numbers, not impressions.

**The shape.** At 100,000 samples a second in a 2-second window: points drawn with
the decimator must be fewer than points in view; without it more than four times
as many; hiding a channel must draw fewer. The page's read-out element carries
the drawn count in `data-drawn`. Then, at the default settings, the number of
rescales must be under a tenth of the streamed frames; showing only the smallest
channel must not rescale within half a second, must shrink after about a second
of data time, and showing all channels again must grow the range at once.

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/selftest/checks_live.rs
    // The read-out: drawn <= in view, the decimator reduces, a hidden channel draws nothing.
    let busy = LiveSettings { sample_rate: 100_000.0, window_seconds: 2.0, ..defaults };
    let on_ok = settle(&h, busy, 20).await;
    let on = now(&h);
    let off_ok = settle(&h, LiveSettings { decimate: false, ..busy }, 20).await;
    let off = now(&h);
    let hidden_ok = settle(&h, LiveSettings { decimate: false, shown: [true, true, false, true], ..busy }, 20).await;
    let hidden = now(&h);
    let dom = web::element("live-readout").and_then(|e| e.get_attribute("data-drawn")).and_then(|v| v.parse::<usize>().ok());
    let (fps, interval, work) = {
        let e = h.engine.borrow();
        (e.frames_per_second(), e.mean_and_worst(|c| c.interval), e.mean_and_worst(|c| c.work))
    };
    report.check(
        "live: the read-out's numbers agree",
        verdict(
            on_ok && off_ok && hidden_ok && on.in_view.abs_diff(200_001) <= 1 && on.drawn < on.in_view && off.drawn > 4 * on.drawn && off.drawn <= 4 * off.in_view + 5_000 && hidden.drawn < off.drawn && dom.is_some() && fps > 0.0 && interval.1 >= interval.0 && work.1 >= work.0 && off.error.is_none(),
            format!(
                "100 kS/s, 2 s: in view {} a trace; drawn with the decimator {} , without {} , without and channel C hidden {}; read-out shows {:?}; {fps:.1} frames/s, interval mean {:.2} worst {:.2} ms, CPU mean {:.2} worst {:.2} ms",
                on.in_view, on.drawn, off.drawn, hidden.drawn, dom, interval.0, interval.1, work.0, work.1
            ),
        ),
    );
    let zoom_ok = settle(&h, LiveSettings { view_percent: 1.0, ..busy }, 10).await;
    let zoom = now(&h);
    report.check("live: the newest 1 % of the window", verdict(zoom_ok && zoom.in_view > 1_900 && zoom.in_view < 2_100 && zoom.drawn < on.drawn + 2_000, format!("in view {} a trace (1 % of 200,000), drawn {}", zoom.in_view, zoom.drawn)));

    // The y axis: hysteresis (few rescales), and the range holds the shown data.
    settle(&h, defaults, 60).await;
    let (rescales, streamed, range, extent) = {
        let e = h.engine.borrow();
        (e.state.rescaler.rescales, e.frames_streamed, e.state.rescaler.range, e.state.extent())
    };
    let holds = extent.is_some_and(|(lo, hi)| lo >= range.0 && hi <= range.1);
    // Only channel D shown: its data uses less than half the range - the range shrinks only after a second of that
    // (of data time, give or take the frame in which the change was applied);
    // then every channel again: the range grows at once.
    let rescaler = |h: &LiveHandles| {
        let e = h.engine.borrow();
        (e.state.rescaler.rescales, e.state.rescaler.range, e.state.data_time)
    };
    let only_d = LiveSettings { shown: [false, false, false, true], ..defaults };
    h.apply(only_d);
    wait_for(2.0, || h.engine.borrow().pending.is_none()).await;
    let (r0, _, t0) = rescaler(&h);
    web::sleep_ms(500.0).await;
    let (r_half, _, t_half) = rescaler(&h);
    let shrank = wait_for(3.0, || rescaler(&h).0 > r0).await;
    let (r1, small, t1) = rescaler(&h);
    h.apply(defaults);
    let grew = wait_for(1.0, || rescaler(&h).0 > r1).await;
    let (r2, big, t2) = rescaler(&h);
    report.check(
        "live: the y axis rescales with hysteresis",
        verdict(
            holds && rescales * 10 < streamed && r_half == r0 && shrank && t1 - t0 >= 0.95 && grew && t2 - t1 < 0.1 && big.1 - big.0 > small.1 - small.0,
            format!(
                "{rescales} rescales in {streamed} streamed frames, range {:.3}..{:.3} V holds the data {extent:?}; only D shown: no rescale after {:.2} s, shrunk to {:.3}..{:.3} V after {:.2} s of data ({shrank}); all shown again: grew to {:.3}..{:.3} V {:.3} s later ({grew}); rescales {r0} -> {r1} -> {r2}",
                range.0, range.1, t_half - t0, small.0, small.1, t1 - t0, big.0, big.1, t2 - t1
            ),
        ),
    );
```

**Watch for.**
- Keep the decimator ON for dense noisy data: without it the renderer's CPU
  stroke expansion grows with the point count (AGENT-README WHAT THE NUMBERS SAY).
- "Newest 1 %" is the culling check: a sorted x lets the line draw only what is in
  view.

**See also.** "Rescale the y axis with hysteresis from per-block summaries" and
"Change looks without touching the data: visibility and the decimator" in
BLUEPRINTS-Plotter-LiveData.md.

### Run a performance benchmark from the self-test and log it as table lines

**When you want this.** You want frame-time numbers for your plots on a real
machine, collected by the same headless run as the checks, in a form a script can
grep.

**The shape.** The live group pauses the page, takes its GPU context, and runs a
matrix of configurations through the page's benchmark module (`Bench`,
`run_matrix`, `line`, `HEADER`): a quick matrix by default, the whole one with
`?bench=full`. Every row is written to the console prefixed `BENCH` as it is
measured, and to the report; the check passes when no row failed and at least one
was measured.

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/selftest/checks_live.rs
    // The benchmark.
    h.set_paused(true);
    let full = codebrix_webplatform::browser::opened_query_value("bench").as_deref() == Some("full");
    let matrix = if full { bench::full_matrix() } else { bench::quick_matrix() };
    let gpu = h.gpu.borrow().clone();
    let Some(gpu) = gpu else {
        report.check("live: the benchmark", Err("no GPU context".to_string()));
        *LIVE_SHOWN.write() = false;
        return;
    };
    report.line(format!("BENCH {} matrix, {} configurations, device pixel ratio {}", if full { "full" } else { "quick" }, matrix.len(), web::window().device_pixel_ratio()));
    let mut lines = Vec::new();
    let mut bench = Bench::new(gpu, fonts, web::window().device_pixel_ratio());
    report.line(format!("BENCH the device can time GPU work (TIMESTAMP_QUERY): {}", bench.gpu_timing_supported()));
    report.line(format!("BENCH {HEADER}"));
    let outcomes = run_matrix(&mut bench, &matrix, |c, o| {
        let text = line(c, o);
        web::console_log(&format!("BENCH {text}"));
        lines.push(text);
    })
    .await;
    for l in &lines {
        report.line(format!("  {l}"));
    }
    let failed: Vec<&String> = lines.iter().filter(|l| l.contains("FAILED")).collect();
    let measured = outcomes.iter().filter(|(_, o)| matches!(o, BenchOutcome::Measured(_))).count();
    report.check("live: the benchmark runs", verdict(failed.is_empty() && measured > 0, format!("{measured} of {} configurations measured, failed {failed:?}", outcomes.len())));
    *LIVE_SHOWN.write() = false;
    web::sleep_ms(100.0).await;
```

**Watch for.**
- The benchmark draws off-screen, so the display's frame cap hides no cost
  (AGENT-README MEASURED); `gpu_timing_supported()` says whether the device can
  time GPU work at all.
- Log the device pixel ratio with the numbers: the cost depends on it.

### Check that a streaming plot's time window moves and its point count stays bounded

**When you want this.** A plot follows live data in a rolling window. You want
proof that it shows the history first, that the window keeps its width while it
moves forward as readings arrive, and that the series do not grow without bound.

**The shape.** Mount the station page, wait for the history (the counts element)
and for the model to be drawn (`!is_invalidated()`), read the time axis' shown
range with the page's `time_window`, press Start, wait for eight readings, and
compare: the window's end moved by about eight intervals, its width is still
`WINDOW_SECONDS`, and every `LineSeries` holds at most the history count plus two
points.

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/selftest/checks_station.rs
    // The station page: the batch in the plot, Start, the window moves, Stop.
    stage.show_station(true).await;
    let loaded = wait_for(10.0, || counts().is_some_and(|(b, _)| b == HISTORY_COUNT as usize) && shown_model().is_some_and(|m| !m.is_invalidated() && time_window(&m.borrow()).1.is_finite())).await;
    let Some(model) = shown_model() else {
        report.check("station page shows the history", Err("the station page did not mount".to_string()));
        stage.show_station(false).await;
        return;
    };
    // The model is updated by the layer before it draws; wait until it has been (the window ends at reading 239).
    let want_end = last.as_ref().and_then(data_value).unwrap_or(f64::NAN);
    let settled = wait_for(5.0, || (time_window(&model.borrow()).1 - want_end).abs() < 1e-9).await;
    let before = time_window(&model.borrow());
    let points: Vec<usize> = model.read(|m| (0..m.series.len()).filter_map(|i| m.series.get_as::<codebrix_plotter::series::LineSeries>(i).map(|s| s.points.len())).collect());
    report.check(
        "station page shows the history",
        verdict(
            loaded && settled && (seconds(before.1 - before.0) - WINDOW_SECONDS).abs() < 1e-3 && model.read(|m| m.get_last_plot_error().is_none()),
            format!("counts {:?}, window {:.3} s wide ending at reading 239 {settled}, points per series {points:?}, plot error {:?}", counts(), seconds(before.1 - before.0), model.read(|m| m.get_last_plot_error().map(|e| e.to_string()))),
        ),
    );

    let clicked = click("station-start");
    let streamed = wait_for(15.0, || counts().is_some_and(|(_, s)| s >= STREAMED)).await;
    let moved = wait_for(3.0, || seconds(time_window(&model.borrow()).1 - before.1) >= (STREAMED as f64 - 0.5) * 0.25 && !model.is_invalidated()).await;
    let after = time_window(&model.borrow());
    let bounded = model.read(|m| (0..m.series.len()).all(|i| m.series.get_as::<codebrix_plotter::series::LineSeries>(i).is_some_and(|s| s.points.len() <= HISTORY_COUNT as usize + 2)));
    report.check(
        "station page streams and the time window moves",
        verdict(
            clicked && streamed && moved && bounded && (seconds(after.1 - after.0) - WINDOW_SECONDS).abs() < 1e-3 && after.0 > before.0 && model.read(|m| m.get_last_plot_error().is_none()),
            format!(
                "Start clicked {clicked}; counts {:?}; window start moved {:+.3} s, end {:+.3} s, width {:.3} s; points per series bounded {bounded}; plot error {:?}",
                counts(),
                seconds(after.0 - before.0),
                seconds(after.1 - before.1),
                seconds(after.1 - after.0),
                model.read(|m| m.get_last_plot_error().map(|e| e.to_string()))
            ),
        ),
    );
```

**Watch for.**
- The model is updated by the layer just before it draws, so the axis' actual
  range lags an `invalidate_plot` by a frame: wait for the expected value
  ("settled") instead of reading at once.
- A date/time axis plots DAY NUMBERS; the check converts with
  `SECONDS_PER_DAY` before comparing with seconds.
- Points are counted through `get_as::<LineSeries>(i)`; a series of another
  type is skipped, not counted as zero.

### Check a generated REST call and its error from the page

**When you want this.** The frontend reads data through the generated client, and
you want the in-browser proof that the request, the wire types and the backend's
validation answer arrive as the frontend expects.

**The shape.** The self-test calls the generated function (`station::history`)
directly, checks the batch's shape (count, sequence numbers in order, readings
250 ms apart through the page's own `data_value`), then calls it with a count the
backend refuses and checks the `ApiError`: `status()` is 400, with `code()` and
`message()` in the detail.

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/selftest/checks_station.rs
/// Runs the group.
pub async fn run(report: &mut Report, mut stage: Stage) {
    // The history through the generated REST client: the application's own wire types.
    let batch = station::history(HISTORY_COUNT).await;
    let last = match &batch {
        Ok(b) => {
            let times: Vec<Option<f64>> = b.readings.iter().map(data_value).collect();
            let sequences_ok = b.readings.iter().enumerate().all(|(i, r)| r.sequence == i as i64);
            let steps_ok = times.windows(2).all(|w| matches!(w, [Some(a), Some(b)] if (seconds(b - a) - 0.25).abs() < 1e-3));
            report.check(
                "station history by request",
                verdict(
                    b.readings.len() == HISTORY_COUNT as usize && sequences_ok && steps_ok && b.interval_milliseconds == 250 && !b.station_name.is_empty(),
                    format!("\"{}\", {} readings, every {} ms, sequences 0..{} in order {sequences_ok}, times 250 ms apart {steps_ok}, first at {}", b.station_name, b.readings.len(), b.interval_milliseconds, b.readings.len().saturating_sub(1), b.readings.first().map_or("-", |r| r.taken_at.as_str())),
                ),
            );
            b.readings.last().cloned()
        }
        Err(error) => {
            report.check("station history by request", Err(error.message()));
            None
        }
    };
    let refused = station::history(0).await;
    report.check(
        "station history refuses a count of 0",
        match refused {
            Ok(b) => Err(format!("answered {} readings", b.readings.len())),
            Err(error) => verdict(error.status() == Some(400), format!("status {:?}, code {}, \"{}\"", error.status(), error.code(), error.message())),
        },
    );
```

The backend's refusal it checks (StationController):

```csharp
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/backend/PlotterDemo.Api/Controllers/StationController.cs
    /// <summary>The station's first <paramref name="count"/> readings, oldest first.</summary>
    /// <param name="count">How many readings (1 to 10000).</param>
    /// <returns>The batch, or 400 with the standard problem body when the count is out of range.</returns>
    [HttpGet("history")]
    [ProducesResponseType(typeof(ReadingBatch), StatusCodes.Status200OK)]
    public IActionResult History([FromQuery] int count)
    {
        if (count < 1 || count > WeatherStation.MaximumBatchSize)
        {
            return new ApiProblemResult(ApiProblems.Validation("count", "The count must be from 1 to " + WeatherStation.MaximumBatchSize + "."));
        }

        return Ok(station.History(count));
    }
```

**Watch for.**
- The browser logs the refused request in its console as a failed request; the
  sample's MAINTAINER-README calls it "the one failed request the browser logs",
  so a reader of the console is not alarmed.
- `error.message()` is always a sentence fit to show (CodeBrix.WebPlatform
  AGENT-README, ApiError).

## Native Rust tests and .NET tests

### Test the rolling window and the rescaler natively

**When you want this.** The streaming logic is the part most likely to regress
(reallocation, unsorted x, an axis that jitters) and none of it needs a browser.

**The shape.** `signals.rs` uses only the plotter's browser-free model, so its
`#[cfg(test)]` module touches no browser API: the signals
are bit-identical for the same index, 600 frames of appends never change any
series' capacity and keep x strictly increasing, the axis spans exactly the
window, and the rescaler grows at once and shrinks only after a second.

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/live/signals.rs
#[cfg(test)]
mod tests {
    use super::*;

    fn settings(rate: f64, window: f64) -> LiveSettings {
        LiveSettings { sample_rate: rate, window_seconds: window, ..Default::default() }
    }

    #[test]
    fn the_signals_depend_on_the_index_alone() {
        for c in 0..CHANNELS {
            assert_eq!(sample(c, 12_345, 1000.0).to_bits(), sample(c, 12_345, 1000.0).to_bits());
        }
        assert!((sample(0, 0, 1000.0) - 3.0).abs() < 1e-12);
        assert_eq!(sample(1, 0, 1000.0), 1.8);
        assert_eq!(sample(1, 300, 1000.0), 0.2);
    }

    #[test]
    fn the_window_rolls_in_place_without_growing_the_capacity() {
        let s = settings(1000.0, 1.0);
        let mut model = live_model(&s);
        let mut state = LiveState::new(s);
        state.restart(&mut model, s, 1.0);
        let caps: Vec<usize> = (0..4).map(|i| model.series.get_as::<LineSeries>(i).unwrap().points.capacity()).collect();
        let mut t = 1.0;
        for _ in 0..600 {
            t += 1.0 / 60.0;
            state.advance_to(&mut model, t);
            state.set_axes(&mut model);
        }
        for i in 0..4 {
            let s = model.series.get_as::<LineSeries>(i).unwrap();
            assert_eq!(s.points.capacity(), caps[i], "series {i} reallocated");
            assert!(s.points.len() <= state.hold_limit());
            assert!(s.points.windows(2).all(|w| w[0].x < w[1].x));
            assert!(s.points.first().unwrap().x <= t - 1.0);
            assert!((s.points.last().unwrap().x - state.data_time).abs() < 1e-12);
        }
        assert!((model.axes[0].common().maximum - state.data_time).abs() < 1e-12);
        assert!((model.axes[0].common().maximum - model.axes[0].common().minimum - 1.0).abs() < 1e-9);
        assert_eq!(LiveState::points_in_view(&model), 1001);
    }

    #[test]
    fn the_rescaler_grows_at_once_and_shrinks_only_after_a_second() {
        let mut r = Rescaler { range: (-1.0, 1.0), small_since: None, rescales: 0 };
        assert!(!r.observe(Some((-0.9, 0.9)), 0.0));
        assert!(r.observe(Some((-0.9, 2.0)), 0.1));
        let grown = r.range;
        assert!(grown.0 < -0.9 && grown.1 > 2.0);
        assert!(!r.observe(Some((0.0, 0.1)), 0.2));
        assert!(!r.observe(Some((0.0, 0.1)), 1.1));
        assert!(r.observe(Some((0.0, 0.1)), 1.25));
        assert_eq!(r.rescales, 2);
    }
}
```

**See also.** AGENT-README overview: the crate's core is "plain Rust, built and
tested on the host".

### Set up a sample's backend test projects with xUnit v3 and SilverAssertions

**Also seen in.** every WebPlatform sample's test projects.

**When you want this.** Unit tests for the backend's libraries, one test project
per library, in the family's test stack.

**The shape.** A plain SDK project per library under `tests/`, a project reference
to the library, and four test packages: Microsoft.NET.Test.Sdk,
xunit.runner.visualstudio, xunit.v3 and SilverAssertions. The application's own
project file is the source of truth for the versions.

**Code.**

```xml
<!-- Adapted from CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/tests/PlotterDemo.Station.Tests/PlotterDemo.Station.Tests.csproj -->
<Project Sdk="Microsoft.NET.Sdk">

  <PropertyGroup>
    <TargetFramework>net10.0</TargetFramework>
    <Nullable>disable</Nullable>
    <ImplicitUsings>disable</ImplicitUsings>
    <IsPackable>false</IsPackable>
  </PropertyGroup>

  <ItemGroup>
    <ProjectReference Include="..\..\backend\PlotterDemo.Station\PlotterDemo.Station.csproj" />
  </ItemGroup>

  <!-- The test packages at the versions of the repository's own test projects. -->
  <ItemGroup>
    <PackageReference Include="Microsoft.NET.Test.Sdk" Version="..." />
    <PackageReference Include="xunit.runner.visualstudio" Version="...">
      <PrivateAssets>all</PrivateAssets>
      <IncludeAssets>runtime; build; native; contentfiles; analyzers; buildtransitive</IncludeAssets>
    </PackageReference>
    <PackageReference Include="xunit.v3" Version="..." />
    <PackageReference Include="SilverAssertions" Version="..." />
  </ItemGroup>

</Project>
```

**Watch for.**
- `[assembly: InternalsVisibleTo("<Library>.Tests")]` in the library's
  InternalsVisibleTo.cs opens its internal helpers to its tests.
- Run them with `dotnet test --solution PlotterDemo.slnx` from the sample's folder
  (MAINTAINER-README BUILDING AND RUNNING).

### Test a deterministic data source: same input, same reading

**When you want this.** Your backend generates or derives data the frontend
plots. Pin its contract: determinism, timestamps, plausible ranges, continuity
between a batch and what follows, argument checks, and the formulas.

**The shape.** Two instances must give equal readings for the same number; reading
n's time is the start plus n intervals in UTC; a history followed by `Readings(240,
3)` continues without a gap; out-of-range arguments throw
`ArgumentOutOfRangeException`; internal helpers (`DewPoint`, `Noise`) are tested
through InternalsVisibleTo.

**Code.**

```csharp
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/tests/PlotterDemo.Station.Tests/WeatherStationTests.cs
/// <summary>The simulated weather station: its readings are a fixed function of their number, in plausible ranges.</summary>
public class WeatherStationTests
{
    private static readonly WeatherStation Station = new WeatherStation();

    [Fact]
    public void Reading_is_the_same_for_the_same_number_every_time()
    {
        //Arrange
        WeatherStation other = new WeatherStation();

        //Act
        SensorReading first = Station.Reading(1234);
        SensorReading second = other.Reading(1234);

        //Assert
        second.Sequence.Should().Be(first.Sequence);
        second.TakenAt.Should().Be(first.TakenAt);
        second.TemperatureCelsius.Should().Be(first.TemperatureCelsius);
        second.HumidityPercent.Should().Be(first.HumidityPercent);
        second.DewPointCelsius.Should().Be(first.DewPointCelsius);
    }
```

```csharp
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/tests/PlotterDemo.Station.Tests/WeatherStationTests.cs
    [Fact]
    public void Readings_follow_on_without_a_gap_and_History_starts_at_reading_zero()
    {
        //Arrange
        ReadingBatch batch = Station.History(240);

        //Act
        IReadOnlyList<SensorReading> next = Station.Readings(240, 3);

        //Assert
        batch.StationName.Should().Be(WeatherStation.Name);
        batch.IntervalMilliseconds.Should().Be(250);
        batch.Readings.Count.Should().Be(240);
        batch.Readings.Select(r => r.Sequence).Should().Equal(Enumerable.Range(0, 240).Select(i => (long)i));
        next.Select(r => r.Sequence).Should().Equal(240L, 241L, 242L);
        (next[0].TakenAt - batch.Readings[239].TakenAt).Should().Be(TimeSpan.FromMilliseconds(250));
    }

    [Fact]
    public void Readings_refuses_a_negative_start_or_an_oversized_count()
    {
        //Arrange
        Action negative = () => Station.Readings(-1, 1);

        //Act
        Action oversized = () => Station.Readings(0, WeatherStation.MaximumBatchSize + 1);

        //Assert
        negative.Should().Throw<ArgumentOutOfRangeException>();
        oversized.Should().Throw<ArgumentOutOfRangeException>();
    }
```

```csharp
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/tests/PlotterDemo.Station.Tests/WeatherStationTests.cs
    [Fact]
    public void DewPoint_follows_the_Magnus_formula()
    {
        //Arrange
        const double saturated = 100;

        //Act
        double atSaturation = WeatherStation.DewPoint(20, saturated);
        double atHalf = WeatherStation.DewPoint(20, 50);

        //Assert
        atSaturation.Should().BeApproximately(20, 1e-9);
        atHalf.Should().BeApproximately(9.26, 0.01);
    }

    [Fact]
    public void Noise_is_spread_over_minus_one_to_one()
    {
        //Arrange
        IEnumerable<double> values = Enumerable.Range(0, 10000).Select(i => WeatherStation.Noise(i, 1));

        //Act
        List<double> list = values.ToList();

        //Assert
        list.All(v => v >= -1 && v < 1).Should().BeTrue();
        list.Average().Should().BeApproximately(0, 0.05);
        list.Min().Should().BeLessThan(-0.95);
        list.Max().Should().BeGreaterThan(0.95);
    }
```

The station library opens its internal helpers to the test project:

```csharp
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/backend/PlotterDemo.Station/InternalsVisibleTo.cs
using System.Runtime.CompilerServices;

[assembly: InternalsVisibleTo("PlotterDemo.Station.Tests")]
```

**Watch for.**
- Each test follows Arrange / Act / Assert with SilverAssertions' `Should()`.
- `BeApproximately(value, tolerance)` for floating-point results; `Equal(..)` for
  exact sequences.
- Continuity tested on the backend is what lets the frontend's stream continue its
  history exactly.

### Test an embedded asset library without a web host

**When you want this.** The backend serves embedded files. Test the library that
finds and reads them directly: names, case-insensitive lookup, refusal of names
that are not fonts, read-once caching, entity tags, and that the licence files sit
beside the fonts on disk.

**The shape.** Arrange / Act / Assert tests with SilverAssertions' fluent
`Should()`: `Equal` for the ordered name list, `BeSameAs` for the cached file, the
TrueType signature checked from the bytes. A walk up from `AppContext.BaseDirectory`
to the folder holding the solution file finds the sample's files on disk.

**Code.**

```csharp
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/tests/PlotterDemo.Assets.Tests/FontLibraryTests.cs
/// <summary>The embedded fonts, found by their file names, how they are handed out, and their licence files.</summary>
public class FontLibraryTests
{
    private static readonly FontLibrary Library = new FontLibrary();

    [Fact]
    public void FontNames_lists_every_embedded_font_file_by_its_lower_case_file_name()
    {
        //Arrange
        FontLibrary library = new FontLibrary();

        //Act
        IReadOnlyList<string> names = library.FontNames;

        //Assert
        names.Should().Equal("opensans-regular.ttf", "roboto-bold.ttf", "roboto-regular.ttf");
    }

    [Fact]
    public void GetFont_hands_out_the_embedded_truetype_files_by_name_in_any_case()
    {
        //Arrange
        FontFile regular = Library.GetFont("roboto-regular.ttf");

        //Act
        FontFile bold = Library.GetFont("Roboto-Bold.ttf");
        FontFile openSans = Library.GetFont("OpenSans-Regular.ttf");

        //Assert
        regular.Name.Should().Be("roboto-regular.ttf");
        regular.Length.Should().Be(159108);
        regular.ContentType.Should().Be(FontLibrary.TrueTypeContentType);
        bold.Name.Should().Be("roboto-bold.ttf");
        bold.Length.Should().Be(159900);
        openSans.Length.Should().Be(130832);
        // A TrueType file starts with the sfnt version 0x00010000.
        BitConverter.ToString(regular.Bytes, 0, 4).Should().Be("00-01-00-00");
        BitConverter.ToString(bold.Bytes, 0, 4).Should().Be("00-01-00-00");
        BitConverter.ToString(openSans.Bytes, 0, 4).Should().Be("00-01-00-00");
    }

    [Fact]
    public void GetFont_answers_null_for_a_name_that_is_not_an_embedded_font()
    {
        //Arrange
        string[] names = { "no-such-font.ttf", "OFL.txt", "roboto-regular", "../roboto/Roboto-Regular.ttf", null };

        //Act
        bool any = false;
        foreach (string name in names) any |= Library.GetFont(name) != null;

        //Assert
        any.Should().BeFalse();
    }

    [Fact]
    public void GetFont_reads_a_font_once_and_hands_out_the_same_file_again()
    {
        //Arrange
        FontFile first = Library.GetFont("roboto-regular.ttf");

        //Act
        FontFile second = Library.GetFont("ROBOTO-REGULAR.TTF");

        //Assert
        second.Should().BeSameAs(first);
        first.ETag.Should().StartWith("\"").And.EndWith("\"");
        first.ETag.Length.Should().Be(66);
    }
```

```csharp
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/tests/PlotterDemo.Assets.Tests/FontLibraryTests.cs
    [Fact]
    public void ContentTypeOf_knows_truetype_and_opentype_files_only()
    {
        //Arrange
        string[] paths = { "a.ttf", "b.OTF", "OFL.txt" };

        //Act
        string[] types = Array.ConvertAll(paths, FontLibrary.ContentTypeOf);

        //Assert
        types.Should().Equal(FontLibrary.TrueTypeContentType, FontLibrary.OpenTypeContentType, null);
    }

    /// <summary>The sample's folder (the one with PlotterDemo.slnx), above the test's output folder.</summary>
    private static string SampleFolder()
    {
        for (DirectoryInfo directory = new DirectoryInfo(AppContext.BaseDirectory); directory != null; directory = directory.Parent)
        {
            if (File.Exists(Path.Combine(directory.FullName, "PlotterDemo.slnx"))) return directory.FullName;
        }

        throw new InvalidOperationException("The sample's folder (the one with PlotterDemo.slnx) was not found above " + AppContext.BaseDirectory + ".");
    }
}
```

**Watch for.**
- Path-traversal and non-font names (`"../roboto/Roboto-Regular.ttf"`,
  `"OFL.txt"`) must answer null: the library is keyed by bare file name.
- The fixed lengths in the second test pin the exact files; replacing a font
  means updating them.

### Find the sample's own folder from a test by walking up to its solution file

**Also seen in.** BrixInvaders.Assets.Tests/AssetManifest.cs (`SampleFolder`),
GameEngineDemo.Assets.Tests/SampleFolder.cs, WorkSite.BuildFrontend
(`WorkSiteLayout.Find(AppContext.BaseDirectory)`)

**When you want this.** A test must read a file of the source tree that is not
copied to the output folder: the original licence files, a Rust manifest the
frontend owns, the frontend's sources.

**The shape.** Start at AppContext.BaseDirectory (the test's bin folder) and
walk up until a folder holds the sample's .slnx; fail with a sentence naming the
file looked for.

**Code.**

```csharp
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/tests/PlotterDemo.Assets.Tests/FontLibraryTests.cs
    [Fact]
    public void Every_font_family_folder_carries_its_original_licence_file()
    {
        //Arrange
        string fonts = Path.Combine(SampleFolder(), "backend", "PlotterDemo.Assets", "Fonts");

        //Act
        string[] families = Directory.GetDirectories(fonts);

        //Assert
        families.Length.Should().Be(2);
        foreach (string family in families)
        {
            string licence = Path.Combine(family, "OFL.txt");
            File.Exists(licence).Should().BeTrue(licence);
            File.ReadAllText(licence).Should().Contain("SIL Open Font License, Version 1.1");
        }
    }

    [Fact]
    public void ContentTypeOf_knows_truetype_and_opentype_files_only()
    {
        //Arrange
        string[] paths = { "a.ttf", "b.OTF", "OFL.txt" };

        //Act
        string[] types = Array.ConvertAll(paths, FontLibrary.ContentTypeOf);

        //Assert
        types.Should().Equal(FontLibrary.TrueTypeContentType, FontLibrary.OpenTypeContentType, null);
    }

    /// <summary>The sample's folder (the one with PlotterDemo.slnx), above the test's output folder.</summary>
    private static string SampleFolder()
    {
        for (DirectoryInfo directory = new DirectoryInfo(AppContext.BaseDirectory); directory != null; directory = directory.Parent)
        {
            if (File.Exists(Path.Combine(directory.FullName, "PlotterDemo.slnx"))) return directory.FullName;
        }

        throw new InvalidOperationException("The sample's folder (the one with PlotterDemo.slnx) was not found above " + AppContext.BaseDirectory + ".");
    }
```

**Watch for.** A test that reads the source tree only works from a clone of the
repository, not from a published test assembly; the samples accept that for
checks that hold two sides of the application to each other (manifest and file
source, frontend names and served files, licence beside each font family).

### Compare numbers within a tolerance and dates within a window

**Also seen in.** GraphicsDemo ModelLibraryTests and MorphShapeModelTests
(`BeApproximately` on floats), WorkSite (`BeCloseTo` on DateTime and
TimeSpan, `BeInRange` on seeded data, `BeAfter`, `BeOnOrAfter`)

**When you want this.** A floating-point result (a formula, a material colour),
a statistic over generated data, or a time measured against the clock.

**The shape.** `BeApproximately(expected, precision)` for float, double and
decimal; `BeInRange(low, high)` and `BeGreaterThan` / `BeLessThan` for
plausibility; `BeCloseTo(expected, TimeSpan)` for DateTime and TimeSpan values
that depend on "now"; `BeAfter` / `BeOnOrAfter` / `BeOnOrBefore` for ordering
in time.

**Code.**

```csharp
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/tests/PlotterDemo.Station.Tests/WeatherStationTests.cs
    [Fact]
    public void DewPoint_follows_the_Magnus_formula()
    {
        //Arrange
        const double saturated = 100;

        //Act
        double atSaturation = WeatherStation.DewPoint(20, saturated);
        double atHalf = WeatherStation.DewPoint(20, 50);

        //Assert
        atSaturation.Should().BeApproximately(20, 1e-9);
        atHalf.Should().BeApproximately(9.26, 0.01);
    }

    [Fact]
    public void Noise_is_spread_over_minus_one_to_one()
    {
        //Arrange
        IEnumerable<double> values = Enumerable.Range(0, 10000).Select(i => WeatherStation.Noise(i, 1));

        //Act
        List<double> list = values.ToList();

        //Assert
        list.All(v => v >= -1 && v < 1).Should().BeTrue();
        list.Average().Should().BeApproximately(0, 0.05);
        list.Min().Should().BeLessThan(-0.95);
        list.Max().Should().BeGreaterThan(0.95);
    }
```

```csharp
// From CodeBrix.WebPlatform/samples/WorkSite/backend/tests/WorkSite.DataAccess.Tests/Seeding/DemoDataSeederTests.cs
        //Assert
        result.Created.Should().BeTrue();
        result.ClientCount.Should().BeInRange(4, 8);
        result.ProjectCount.Should().BeGreaterThanOrEqualTo(result.ClientCount * 2 - 2);
        result.EntryCount.Should().BeInRange(200, 500);
        result.TotalHours.Should().BeInRange(450m, 900m);

        var user = await new UserRepository(_database.DataSource).FindByUsernameAsync(username, TestContext.Current.CancellationToken);
        user.IsDemo.Should().BeTrue();
        user.PasswordHash.Should().Be("demo-hash");

        var entries = await AllEntriesAsync(user.Id);
        entries.Should().HaveCount(result.EntryCount);
        entries.Should().OnlyContain(e => e.WorkDate <= Today && e.WorkDate > Today.AddDays(-DemoDataSeeder.HistoryDays));
        entries.Should().OnlyContain(e => e.Hours > 0m && e.Hours <= 24m && decimal.Round(e.Hours, 2) == e.Hours);
        var weekdayShare = entries.Count(e => e.WorkDate.DayOfWeek is not (DayOfWeek.Saturday or DayOfWeek.Sunday))
                           / (double)entries.Count;
        weekdayShare.Should().BeGreaterThan(0.9);
        entries.GroupBy(e => e.WorkDate).Should().OnlyContain(day => day.Sum(e => e.Hours) <= 12m);
        entries.Select(e => e.Description).Distinct().Count().Should().BeGreaterThan(20);
        var billableShare = entries.Count(e => e.IsBillable) / (double)entries.Count;
        billableShare.Should().BeInRange(0.6, 0.95);
        entries.Select(e => e.WorkDate).Max().Should().BeOnOrAfter(Today.AddDays(-3));
        entries.Select(e => e.WorkDate).Min().Should().BeOnOrBefore(Today.AddDays(-DemoDataSeeder.HistoryDays + 7));
```

```csharp
// From CodeBrix.WebPlatform/samples/WorkSite/backend/tests/WorkSite.DataAccess.Tests/Repositories/SessionRepositoryTests.cs
    public async Task RotateRefreshTokenAsync_replaces_the_token_and_keeps_the_previous_hash()
    {
        //Arrange
        var token = TestContext.Current.CancellationToken;
        var user = await TestData.UserAsync(_database.DataSource);
        var first = NewHash();
        var second = NewHash();
        var session = await _sessions.CreateAsync(user.Id, first, DateTime.UtcNow.AddDays(1), token);
        var newExpiry = DateTime.UtcNow.AddDays(14);

        //Act
        var result = await _sessions.RotateRefreshTokenAsync(first, second, newExpiry, token);

        //Assert
        result.Outcome.Should().Be(RefreshOutcome.Rotated);
        result.Session.Id.Should().Be(session.Id);
        result.Session.RefreshTokenHash.Should().Equal(second);
        result.Session.PreviousRefreshTokenHash.Should().Equal(first);
        result.Session.LastRefreshedAt.Should().NotBeNull();
        result.Session.ExpiresAt.Should().BeCloseTo(newExpiry, TimeSpan.FromSeconds(1));
    }
```

**Watch for.**
- `BeCloseTo` on numbers is for integral types only and takes an unsigned
  delta; for float, double and decimal use `BeApproximately` (AGENT-README,
  COMMON PITFALLS 5). DateTime, TimeSpan and DateTimeOffset have their own
  `BeCloseTo` taking a TimeSpan, which is what WorkSite uses.
- Money and hours in WorkSite are decimals compared with `Be`, never
  approximately: the contract rounds them, and the test proves the rounding
  (`GetSummaryAsync_rounds_amounts_to_cents`).
- The cookie-lifetime test allows a minute either way
  (`BeCloseTo(TimeSpan.FromMinutes(15), TimeSpan.FromMinutes(1))`) because
  the expiry is computed from the server's clock while the test runs.
