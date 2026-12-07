================================================================================
PlotterDemo - MAINTAINER README
================================================================================

The sample of the CodeBrix.WebPlatform.Plotter package: a backend (ASP.NET, the
platform's Backend package; it serves the frontend, the fonts and a simulated
weather station's data, and knows nothing about plots), the weather station
itself (PlotterDemo.Station: the application's own wire types and their
readings), a build program (the platform's FrontendBuilder with the Plotter
package's crate bundle registered), one frontend application (Rust and Dioxus,
served at the site root) and the backend libraries' tests. It has its own
solution, PlotterDemo.slnx, outside the repository's root solution.

THE PACKAGES
============
The sample takes this repository's package as a PACKAGE, by exact version
(build/PlotterDemo.BuildFrontend, PlotterPackageVersion), never as a project
reference into src/. The versions are published ones, from nuget.org only:
there is no local package feed (no nuget.config, no folder of local .nupkg
files and no RestoreAdditionalProjectSources). Set a version only once
nuget.org serves it; a new build of the package not yet on nuget.org is
restored as the repository's MAINTAINER-README.txt (THE PACKAGES) describes.
The platform's version (WebPlatformPackageVersion) is named in three project
files: the build program's, the backend's (PlotterDemo.Api) and the station's
(PlotterDemo.Station); keep them equal. When the frontend is generated with a
new package of the Plotter under the same crate version (codebrix-plotter
0.1.0), the build program says that cargo compiles the crate again; if a
frontend target folder still shows the old crate, delete the codebrix-plotter
entries below frontend/target (or the whole folder).

BUILDING AND RUNNING
====================
From samples/PlotterDemo:

    dotnet build PlotterDemo.slnx                    (backend, station, assets, build program, tests)
    dotnet test --solution PlotterDemo.slnx
    dotnet run --project build/PlotterDemo.BuildFrontend -- check
    dotnet run --project build/PlotterDemo.BuildFrontend -- generate
    dotnet run --project build/PlotterDemo.BuildFrontend -- build
    dotnet run --project build/PlotterDemo.BuildFrontend -- run      (http://localhost:5290/)

`generate` writes the generated client code (REST and SignalR), the shared
crate, the cargo configuration and the crates (the platform's and the WebGpu,
Animation and Plotter bundles) into frontend/; plain `cargo check --target
wasm32-unknown-unknown` works there afterwards, offline. `build` builds the
frontend into backend/PlotterDemo.Api/frontend-built/ (build output; it
ignores itself in git). The backend alone, on the last build: `dotnet
backend/PlotterDemo.Api/bin/Release/net10.0/PlotterDemo.Api.dll --urls
http://localhost:5290` with backend/PlotterDemo.Api/bin/Release/net10.0 as the
current folder (build the backend in Release after building the frontend).

THE BACKEND
===========
  PlotterDemo.Api        the web application: FontsController (api/fonts),
                         StationController (api/station/history?count=N: a
                         ReadingBatch), StationHub (/api/hubs/station: the
                         stream Live(fromSequence) of SensorReadings, four a
                         second, until the frontend drops it)
  PlotterDemo.Station    the simulated weather station: SensorReading and
                         ReadingBatch (wire types: [WireRequired], the
                         platform's Core package only) and WeatherStation
                         (reading n is a fixed function of n, taken at
                         2026-11-01 00:00 UTC + n x 250 ms; so every run and
                         every test sees the same readings)
  PlotterDemo.Assets     the fonts (Roboto Regular and Bold, Open Sans, each
                         family with its OFL.txt)

Nothing on the backend knows about plots (the frontend decides what to draw).

THE FRONTEND
============
  src/main.rs          the application: the platform's set-up call, the fonts
                       (fetched once), the reference-picture holder, the router
  src/fonts.rs         WHERE THE FONTS ARE REGISTERED: "Roboto", "Roboto Bold"
                       and "Open Sans", fetched from the backend (api/fonts) with
                       the generated font_file_bytes call, into one FontRegistry
  src/routes.rs        the pages: /, /gallery/<slug>, /station, /custom,
                       /export, /interaction, /live, /animation, /text,
                       /self-test
  src/layout.rs        the navigation (the gallery's pages from the registry)
  src/shell.rs         the start page and the gallery page (each plot 800 x 500
                       CSS pixels with its catalogue id and description; the
                       plain wheel is left to the page, Ctrl + wheel zooms)
  src/reference.rs     the reference pictures beside the live plots (below)
  src/pages/mod.rs     THE GALLERY REGISTRY: adding a page is one file
                       (pages/<group>.rs with a GalleryPage of PlotEntry { id,
                       description, build }) and one line in PAGES (with its
                       `mod` line). Each plot is named by its reference-catalogue
                       id and built exactly as the catalogue defines it (the
                       catalogue's pseudo-random source is `Lcg` there).
  src/pages/<group>.rs one file per catalogue group, every group of the
                       catalogue: the axes, the series (line, area, scatter,
                       bar and pie; the line and bar families, statistical,
                       grid and field, financial), legends, colour axes,
                       palettes, polar plots and plot types, the annotations,
                       the axis extras, the showcases, and the hand-drawn
                       style with math text (rendering_extras.rs)
  src/pages/station.rs THE BACKEND-DATA PAGE ("your own wire types -> a
                       PlotModel"): the history by the generated REST call, then
                       Start / Stop of the generated SignalR stream; each reading
                       is appended to three line series and the date/time axis'
                       explicit minimum and maximum move (a rolling one-minute
                       window), then invalidate_plot(true)
  src/custom/          THE CUSTOM-ELEMENTS PAGE (/custom): a series
                       (lollipop_series.rs), an axis (sqrt_axis.rs, a square-root
                       scale built on axes::defaults: its own transform, inverse
                       and placement only - pan, zoom and reset are the trait's
                       defaults) and an annotation
                       (bracket_annotation.rs) written in this application
                       against the plotter's public traits only, in one plot
                       with the library's own line series and legend; pan,
                       zoom, tracker and reset work on them, a click selects
                       what the model's hit test finds under the pointer, and
                       the page shows the tracker's text and the hit. Keep it
                       on the public API: it is the proof that an application
                       can extend the plotter.
  src/pages/interaction.rs  pan, zoom, tracker and reset (web bindings; the
                       desktop preset one click away; leave the wheel to the
                       page)
  src/pages/export.rs  PNG and SVG output: Download PNG / Download SVG (the
                       package's export_png / export_svg over the plot's layer,
                       offered with offer_download), the outlines switch, and
                       the exported SVG read back by the Animation crate's SVG
                       reader beside the live plot
  src/pages/live/      THE LIVE PAGE (/live): simulated signals streamed into a
                       rolling window (signals.rs: the data, the window, the
                       y-axis rescaling with hysteresis; engine.rs: the frame
                       loop and its timings; bench.rs: the benchmark of frame
                       time against point count, drawn off-screen)
  src/pages/animation.rs  THE ANIMATION PAGE (/animation): eased pan / zoom /
                       reset, data transitions and entrances switched on and
                       off, the curve chosen, and a plot on the page's own clock
                       (pause, step, seek)
  src/pages/text_rendering/  THE TEXT-RENDERING PAGE (/text): the maintainer's
                       comparison of the LIBRARY'S two text settings, by eye.
                       One plot in two columns at default font sizes 10, 12
                       and 14: left TextRendering::Outlines (glyph outlines
                       filled by the vector renderer), right the library's
                       default, coverage text (glyph masks from the Animation
                       crate's atlas on whole device pixels, edges corrected
                       for the background the renderer finds). The columns
                       differ only in PlotCanvas's text_rendering property.
                       Under each row the same strings as HTML text in the
                       demo's Roboto files, registered as web fonts through the
                       FontFace API (web_fonts.rs), as the browser's own
                       yardstick. Every other page draws coverage text, the
                       library's default
  src/selftest/        the self-test (one checks_<group>.rs per group)

THE REFERENCE PICTURES
======================
The gallery's models are the reference catalogue's, drawn by the .NET library
CodeBrix.Plotter (the published package) into one 800 x 500 PNG per model by a
scratch program kept OUTSIDE this repository. Neither the pictures nor the
catalogue are part of the repository, and nothing in the sample needs them. A
maintainer keeps them in a folder of the development machine (CATALOGUE.md: the
models' definitions by id; pictures/<group>/<id>.png: the pictures). On any
gallery page, "Choose their folder" takes that pictures/ folder (the browser
reads the files; nothing is sent anywhere) and shows each plot's picture beside
it for the visit.

THE SELF-TEST
=============
/self-test runs by itself once the fonts are in: one PASS or FAIL line per
check in the page and the console, and "DONE n passed, m failed" in the page's
title (?only=render,interaction runs only the groups whose names start with
one of those; the groups, in the order they run, are render, interaction,
custom, station, export, robustness, robustness-clipboard, animation, live,
text and reference; the check that the fonts are registered runs every time).
  render       draws every plot of every registered gallery page (a frame
               drawn, no plot error, text and lines in its scene, every text
               handed over as coverage text), one line per catalogue id; then
               one check that the first gallery plot's renderer drew coverage
               glyphs from its atlas (its stats)
  interaction  drives the plot at the controller/event seam
               (PlotLayer::handle_input with the canvas host's own input
               values) and probes the canvas's real listeners with synthetic
               DOM events (the wheel, the keys and the context menu kept from
               the page or not). One check asks its driver for a REAL press of
               the Back mouse button over the canvas (console line "ACTION
               back-button X Y"): a synthetic event never navigates.
  custom       the custom-elements page's series, axis and annotation: drawn
               into a recording context (what they draw, the automatic colour,
               the square-root transform, the legend symbol), then on a canvas
               with the controller: the tracker on a lollipop, the hit test of
               each element and selection through it, a pan, a wheel zoom and
               a reset of the custom axis (the Axis trait's default pan and
               zoom through its own transform)
  station      the history through the generated REST client (and its 400 for
               a count of 0 - the one failed request the browser logs), the
               live readings through the generated hub client, and the station
               page itself: the history in the plot, Start streams readings and
               the time window moves, Stop ends the stream
  export       the export page: the SVG in both text modes well-formed and
               read back by the SVG reader, a GPU context, the PNG of the
               layer at scale 2 with coverage text (its size; the background,
               a flat colour and a see-through pixel exact, away from text);
               coverage text and outlines differ in a PNG where the text is
               and only there; over an opaque export background every partly
               covered text pixel lies on the browser's blend line of text and
               background (within 3 steps), over a see-through one each is the
               text's own colour at its alpha (plain coverage, within 4)
  robustness   the view's robustness in the browser: a cancelled Shift +
               drag zooms nothing, a canvas made again for the same model still
               wakes, a tracker look that calls its own layer, the wheel left to
               the page over the padding, the zoom keys ('+', '=', keypad), the
               clipboard taken or refused with a reason (an insecure origin
               shows the refusal), the hover tracker after a key pan, a plot
               on part of its canvas with content-sized targets
               (robustness-clipboard runs the clipboard check alone; it needs
               no GPU)
  animation    animation off draws one frame; an eased zoom ends exactly at the
               animation-off range and the canvas then idles; a notch during an
               ease; a paused clock holds, a seek shows its time and a seek back
               shows exactly what playing showed; data transitions and entrances
               end at the still drawing; two canvases of one model both ease
               (each drives the model's clock when it is acted on); an SVG export
               in the middle of a transition equals the still plot's
  live         the live page: it mounts, streams, rolls its window in place,
               rescales the y axis with hysteresis, shows the newest 1 %, its
               read-out agrees, Pause holds the frames at 0 and Resume goes on
               from the paused time; the benchmark runs
  text         the text-rendering page, from the renderer's stats
               (PlotLayer::last_render_stats): six plots, no plot error; the
               coverage column draws coverage glyphs with no fallback (its
               -90 degree axis titles included), the outline column none (no
               atlas); a still plot's scene built again rasterises and uploads
               no glyph; the browser-text strips shown; ON THE PAGE (below) a
               legend entry of the 12 px coverage plot (the legend inside the
               plot area, its series lines and gridlines crossing behind it):
               its partly covered pixels, read from the legend's right part,
               on the browser's blend line of black over white; then a plot whose
               labels are turned by 45 degrees: they fall back to outlines
               (counted fallbacks), the rest stays coverage text; and ON THE
               PAGE (below): two plots of text only - one with no model
               background over the page's own colour (232, 238, 246), one with
               an opaque model background (36, 40, 56) - their partly covered
               text pixels, read from the composited page, on the browser's
               blend line of text and background (within 3 steps)
  reference    the encoding of the reference pictures' data addresses

Headless Chrome with the machine's GPU (Linux):

    google-chrome --headless=new --enable-features=Vulkan --use-angle=vulkan
                  --enable-gpu --remote-debugging-port=<port>
                  --user-data-dir=<a scratch folder>

Drive it over its debugging protocol with a small client kept OUTSIDE the
repository (the repository holds no scripts): open /, then /self-test (so that
Back has somewhere to go), answer the ACTION lines, wait for the title "DONE
...", and read the console. The two ACTION lines:
  ACTION back-button X Y      press the Back mouse button there
                              (Input.dispatchMouseEvent, button "back")
  ACTION page-text ID B C ... THE PAGE-LEVEL CHECK: for each canvas element ID
                              (or ID@X,Y,W,H: that part of it, CSS pixels),
                              read its region of the COMPOSITED page (a
                              protocol screenshot with a clip, read back as
                              bytes - a probe, never compared with any other
                              image), take the pixels whose every channel lies
                              between the background B and the text colour C
                              (r,g,b each) with a blend share of 0.06 to 0.94,
                              measure each one's distance from the browser's
                              blend line C a + B (1 - a), and type the verdict
                              into the focused input (Input.insertText): "PASS
                              ..." when each region has at least 100 such pixels
                              (40 for a part of an element), all within 3
                              steps, and over half its pixels are B, else
                              "FAIL ..." (with the numbers). Without an
                              answer within 20 s the check fails (it says so).

Stop the Chrome and the backend you started by their own process ids. A
browser without WebGPU (Firefox on Linux, for example) shows the "WebGPU is not
available" message where each plot would be.
