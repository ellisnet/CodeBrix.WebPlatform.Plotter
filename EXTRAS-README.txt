================================================================================
EXTRAS-README: CodeBrix.WebPlatform.Plotter
Samples, tools and other content in this repository that is not part of a NuGet
package
================================================================================

Exactly one project is packable - src/CodeBrix.WebPlatform.Plotter - and
everything else listed below exists to build, check, test, show or document it.
None of it is included in the CodeBrix.WebPlatform.Plotter.ApacheLicenseForever
package.

For runnable, compilable usage of the library, read the sample (THE SAMPLE,
below) and the crate's own unit tests beside each module of
src/CodeBrix.WebPlatform.Plotter/Rust/codebrix-plotter/src/: the "WORKING
EXAMPLES ON GITHUB" section of AGENT-README.txt maps each feature area to the
file that shows it.


TEST PROJECTS
=============
    tests/CodeBrix.WebPlatform.Plotter.Tests/
    tests/CodeBrix.WebPlatform.Plotter.LibraryChecker.Tests/

xUnit v3; run them as described in MAINTAINER-README.txt (TESTING). Beside
them, a test-side project that is never packed:

    tests/CodeBrix.WebPlatform.Plotter.Tests.SampleBackend/
        A small backend the materialize tests read (never run). It is the one
        project outside samples/ that uses ASP.NET, as a backend does.

The test font tests/CodeBrix.WebPlatform.Plotter.Tests/Fonts/Roboto/ (with its
licence file) is test material only; THIRD-PARTY-NOTICES.txt records it.


THE MAINTAINER TOOL
===================
    libs/CodeBrix.WebPlatform.Plotter.LibraryChecker/

The licence and vendoring gate of this repository (assembly name
LibraryChecker). It checks the vendored crates against their masters (the
master-copy rule), against the platform's crates (the strict rule, the browser
binding crates, the Core pin, the family pins and the one-Core rule), the
first-party crate, the dependency rules, the no-ASP.NET rule, the licences
against the allowlist in tools/licensing/license-allowlist.json, the notices
(which it generates) and the documents, and it re-vendors the crate set. It is
no package. See MAINTAINER-README.txt (THE MAINTAINER TOOL).


THE RUST MATERIAL OF THE LIBRARY
================================
    src/CodeBrix.WebPlatform.Plotter/Rust/

It holds the crate set (its Cargo.toml and Cargo.lock), the vendored crates
(vendor/), the first-party crate (codebrix-plotter/), the notes on upgrading
the vendored crates (vendoring/) and the notices (notices/). Only the archive
made from vendor/ and the first-party crate, and the generated notices, travel
in the package; the rest is repository material. See MAINTAINER-README.txt
(VENDORED SNAPSHOTS).


THE SAMPLE
==========
    samples/PlotterDemo/

A CodeBrix.WebPlatform application that uses the Plotter package the way any
application does: a backend (ASP.NET, the platform's Backend package) that
serves the frontend, its fonts and the data of a simulated weather station and
knows nothing about plots; the station's own wire types (PlotterDemo.Station);
an assets project with the fonts (Roboto Regular and Bold, Open Sans, each
family with its OFL.txt); a build program that registers the package's crate
bundle (which registers the WebGpu and Animation bundles first), takes the
package BY EXACT VERSION (never a project reference into src/) and serves the
crates' notices with the site; one frontend application (Rust and Dioxus); and
the backend libraries' tests. Its pages:

  - the gallery: one page per feature group, every series, axis and annotation
    type, each plot named by its reference-catalogue id and shown (on request)
    beside the .NET library's picture of the same model, which a maintainer
    keeps outside the repository;
  - the interaction page: pan, zoom, the tracker and reset with the web
    bindings, the desktop preset one click away, the wheel left to the page;
  - the station page: data from the backend in the application's own types, a
    request for the history and a SignalR stream of live readings, plotted in a
    rolling time window;
  - the custom-elements page: a series, an axis and an annotation written in
    the application against the plotter's public traits only;
  - the export page: PNG and SVG downloads, and the SVG read back beside the
    live plot;
  - the animation page: eased pan / zoom / reset, data transitions and
    entrances, switched on and off, with a plot on the page's own clock;
  - the live page: simulated signals streamed into a rolling window, the
    decimator on or off, pause by the canvas clock, a read-out of what a frame
    costs, and a benchmark of frame time against point count;
  - the text-rendering page (/text): the library's two ways of drawing text
    (glyph outlines and the default coverage text) side by side, with the
    browser's own text in the same font beneath them;
  - the self-test (/self-test), which drives all of it in a browser and writes
    "DONE n passed, m failed" into the page's title.

Without WebGPU the plots show "WebGPU is not available". The sample has its own
solution (PlotterDemo.slnx, not in the root solution), its own
MAINTAINER-README.txt (building, running, the self-test) and its own
THIRD-PARTY-NOTICES.txt (the fonts). It is never packed.
