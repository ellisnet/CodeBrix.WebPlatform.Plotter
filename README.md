# CodeBrix.WebPlatform.Plotter

Charts, graphs and plots for the Rust-to-WebAssembly browser frontend of a CodeBrix.WebPlatform application, drawn through WebGPU: a plot model of axes, series, annotations and legends, its rendering, and interaction - pan, zoom, a tracker and selection - built in. The package brings its Rust crate to an application's frontend as a crate bundle that the application's build program registers, so that the frontend still builds offline, with nothing to download. CodeBrix.WebPlatform.Plotter is provided as a .NET 10 library and associated `CodeBrix.WebPlatform.Plotter.ApacheLicenseForever` NuGet package.

CodeBrix.WebPlatform.Plotter supports applications and assemblies that target Microsoft .NET version 10.0 and later.
Microsoft .NET version 10.0 is a Long-Term Supported (LTS) version of .NET, and was released on Nov 11, 2025; and will be actively supported by Microsoft until Nov 14, 2028.
Please update your C#/.NET code and projects to the latest LTS version of Microsoft .NET.

## Installation

```
dotnet add package CodeBrix.WebPlatform.Plotter.ApacheLicenseForever
```

(Add it to the application's BUILD PROGRAM - the program that references `CodeBrix.WebPlatform.FrontendBuilder` and materializes the frontend.)

Note that the NuGet package ID and the namespace are different - there is no package named plain `CodeBrix.WebPlatform.Plotter`:

* NuGet package ID: `CodeBrix.WebPlatform.Plotter.ApacheLicenseForever`
* Assembly and primary namespace: `CodeBrix.WebPlatform.Plotter` - i.e. `using CodeBrix.WebPlatform.Plotter;`

XML documentation (IntelliSense) ships alongside the assembly.

The package depends on `CodeBrix.WebPlatform.Core` and `CodeBrix.WebPlatform.WebGpu.Animation` (and, through it, `CodeBrix.WebPlatform.WebGpu`), each pinned to the exact version the package was built against. It uses no ASP.NET. It is a frontend-only library: an application's backend sends its data as any data, in its own types, and the frontend puts that data into a plot model.

## CodeBrix.WebPlatform.Plotter supports:

* A Rust crate, `codebrix-plotter`, for the WebAssembly frontend: a plot model holding axes, series, annotations and legends, updated with its data and laid out and drawn into any rectangle, with every error captured and readable instead of thrown
* Axes: linear, logarithmic, category, date and time, time span, the angle and magnitude axes of polar plots, and colour axes (linear, logarithmic, category and value ranges); gridlines, ticks, label formats, limits, several axes on a side, and stacked sub-plots
* Series: lines (with markers, dashes, gaps, smoothing, labels and a decimator for many points), areas, two- and three-colour lines and areas, extrapolation lines, stair steps, stems, linear bars, functions, scatter plots (sized and coloured points, error bars), bars and columns (stacked, labelled), error, interval, tornado and rectangle bars, box plots, histograms with binning, heat maps, contours, rectangles, vector fields, high/low, candlestick and volume charts, and pie and doughnut charts
* Annotations (text, arrows, lines, functions, polylines, polygons, rectangles, ellipses, points and pictures, below or above the axes and series) and legends (inside or outside the plot, twelve positions, columns, groups)
* Colours, the usual palettes (including the perceptual Viridis, Inferno, Magma, Plasma and Cividis maps), pens and line styles
* Drawing through WebGPU with crisp gridlines on any screen, text in fonts the application supplies as bytes (never a system font), sub- and superscripts in titles and labels, and an optional hand-drawn style - all through one drawing interface an application can implement or wrap
* Interaction: a controller with default bindings a web user expects (hover to see values, drag to pan, the wheel to zoom over the plot only, Shift + drag to zoom to a box, double-click to reset, touch to pan, pinch and track, keys while the plot has the focus), a desktop preset, commands of the application's own, a tracker drawn in the canvas and handed to the application, hit-testing and selection
* A Dioxus component that shows a plot on a canvas of its own in a few lines, and a canvas layer for several plots on one canvas or a plot beside other drawing - both idle while nothing changes
* PNG and SVG output, and handing a file to the browser to save
* Opt-in animation, off by default: eased pan, zoom and reset, data transitions and entrance effects
* Live data: rolling windows of streamed values, with culling and decimation for long traces
* Series, axes and annotations of an application's own, through the same public interfaces the library's own use
* One registration call in the build program, which hands the crate - and those of the packages it builds on - to the platform's frontend build, so that the frontend builds offline; the generated third-party notices of those crates, to serve with the site

## Sample Code

### Register the Plotter's crates in the build program

```csharp
using CodeBrix.WebPlatform.Plotter;
using CodeBrix.WebPlatform.FrontendBuilder;

PlotterCrates.Register();                   // before the frontend is materialized
var frontend = new PlatformFrontend(options);
var result = await frontend.MaterializeAsync();
```

### Name the crate in the frontend

```toml
[dependencies]
codebrix-plotter = "..."            # the version the package's archive carries
codebrix-webgpu-animation = "..."   # the font registry the plots' text is drawn with
```

### Show a plot

```rust
use codebrix_plotter::axes::{AxisPosition, LinearAxis};
use codebrix_plotter::browser::PlotCanvas;
use codebrix_plotter::series::LineSeries;
use codebrix_plotter::{DataPoint, PlotModel, SharedPlotModel};
use codebrix_webgpu_animation::text::FontRegistry;
use dioxus::prelude::*;

#[component]
pub fn SinePlot(fonts: FontRegistry) -> Element {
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
    rsx! { PlotCanvas { model: model.clone(), fonts, class: "h-96 w-full" } }
}
```

### Serve the crates' notices with the site

```csharp
string notices = PlotterCrates.ReadNotices();
```

## Documentation

The NuGet package includes `AGENT-README.txt`, a complete API reference and usage guide written for AI coding agents - point your agent at that file when it is writing code against this library.

A complete sample application, `PlotterDemo` - a gallery page for every series, axis and annotation type, an interaction page, a page whose data comes from the backend in the application's own types (a request and a live stream), a page with a series, an axis and an annotation written by the application, PNG and SVG downloads, an animation page, a live-data page with a benchmark, and a self-test - is in the repository:
https://github.com/ellisnet/CodeBrix.WebPlatform.Plotter/tree/main/samples/PlotterDemo

Additional sample code and usage examples are available in the `CodeBrix.WebPlatform.Plotter.Tests` project:
https://github.com/ellisnet/CodeBrix.WebPlatform.Plotter/tree/main/tests/CodeBrix.WebPlatform.Plotter.Tests

Blueprints - how-to recipes drawn from the PlotterDemo sample application, one file per topic, each with the code and the file it came from - start at `BLUEPRINTS-Index.md` in the repository:
https://github.com/ellisnet/CodeBrix.WebPlatform.Plotter/blob/main/BLUEPRINTS-Index.md

## License

CodeBrix.WebPlatform.Plotter is licensed under the Apache License 2.0 - see the
[LICENSE](https://github.com/ellisnet/CodeBrix.WebPlatform.Plotter/blob/main/LICENSE) file.

For licensing and provenance information about the open source code included in
this package, see [THIRD-PARTY-NOTICES.txt](https://github.com/ellisnet/CodeBrix.WebPlatform.Plotter/blob/main/THIRD-PARTY-NOTICES.txt).
