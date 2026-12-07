# CodeBrix.WebPlatform.Plotter Blueprints

These blueprints are a set of how-tos for drawing charts, graphs and plots in
a CodeBrix.WebPlatform application with the Plotter add-in, drawn from the
PlotterDemo sample in this repository. PlotterDemo is a gallery of plots, one
page per feature group, with a page of backend data, a page of elements
written in the application itself, export, interaction, live-signal,
animation and text-rendering pages, and an in-page self-test. Each blueprint
says when you want it, gives the code, and names the files it came from, so
you can open the real thing and read the rest of it. Nothing here is invented:
every code block comes from a file in the CodeBrix.WebPlatform repositories.
The blueprints are grouped into files by topic, and this index is where to
start: pick the file that covers what you are building, or go to the full
recipe list below and jump straight to the one you need.

The blueprints are written in the shape a CodeBrix.WebPlatform application
takes: a C# ASP.NET Core backend that serves the application and its own API,
one or more Rust frontends compiled to WebAssembly with as little JavaScript
as possible, and a .NET build program that generates the frontend's client
code, materializes the platform's crates and builds the frontend into the
backend - with no Node.js anywhere. The Plotter add-in is a frontend-only
library: the build program registers its crate bundle, the frontend builds a
plot model of axes, series, annotations and legends and shows it with the
`PlotCanvas` component, drawn through WebGPU in fonts the application supplies
as bytes, and the backend sends its data as the application's own types,
knowing nothing about plots.

A code block introduced by a `// From` comment (or the same marker in the
file's own comment form) is verbatim from the file it names. A block
introduced by `// Adapted from` was trimmed or recast, and the file it names
is the original. Packages are referred to by library or add-in name rather
than by package identifier or version; the application's own project file is
the source of truth for the exact packages it references. The subjects every
CodeBrix.WebPlatform application shares - the backend contract and generated
client, live updates, routing, state, styling, security, deployment and
testing in general - are covered in depth by the blueprints of the
CodeBrix.WebPlatform repository; the files here show them only where the
PlotterDemo sample uses them around its plots.

## The blueprint files

**Getting started**

- [BLUEPRINTS-Plotter-GettingStarted.md](BLUEPRINTS-Plotter-GettingStarted.md) - The set-up every plot shares - the crates the frontend names, the plot fonts fetched once and shared, `PlotCanvas` sizing and input defaults - then a registry for many charts, a common look for every model, repeatable demo data, and the plot model itself: the basic plot, literal forms that keep each type's defaults, titles, padding, frame and margins
- [BLUEPRINTS-ApplicationAndBuild.md](BLUEPRINTS-ApplicationAndBuild.md) - The application around the plots: the sample's solution, the build program that registers the Plotter crate bundle, the backend that serves the frontend, fonts and its own API while knowing nothing about plots, the frontend's root component and Content-Security-Policy, the gallery route and navigation, wire types, a controller and a SignalR stream, font assets and their notices, small browser helpers and the built site's notices

**Axes, series and plot kinds**

- [BLUEPRINTS-Plotter-Axes.md](BLUEPRINTS-Plotter-Axes.md) - Every axis setting: positions, reversal, fixed ranges and steps, tick density, axes through the origin, stacked sub-plots and tiers, gridlines, titles and units, logarithmic, category, date and time-span axes, and the label formats - format strings, closures, powers of ten, fractions of pi and filters
- [BLUEPRINTS-Plotter-LineAreaAndScatterSeries.md](BLUEPRINTS-Plotter-LineAreaAndScatterSeries.md) - Lines with styles, dashes, markers, gaps, splines, labels and the decimator, functions and parametric curves, two-colour and extrapolated lines, stair steps and stems, areas, bands and stacked areas, and scatter plots with sizes, colour values and error bars
- [BLUEPRINTS-Plotter-BarPieAndStatisticalSeries.md](BLUEPRINTS-Plotter-BarPieAndStatisticalSeries.md) - Columns and bars - grouped, stacked, labelled, negative, from a base value - linear, error, interval, tornado and rectangle bars, pie and donut charts with exploded slices and formatted labels, box plots and histograms binned from samples
- [BLUEPRINTS-Plotter-ColourAxesAndGridSeries.md](BLUEPRINTS-Plotter-ColourAxesAndGridSeries.md) - Mapping values to colours with linear, logarithmic, category and range colour axes, palettes and colour bars, and the grid and field series that use them: heat maps, contours, coloured rectangles and vector fields
- [BLUEPRINTS-Plotter-FinancialAndPolarPlots.md](BLUEPRINTS-Plotter-FinancialAndPolarPlots.md) - High/low bars and candlesticks with a volume pane on a date axis, and polar plots: full and half circles, angles in radians, a plot that fills its area, and equal scales on x and y
- [BLUEPRINTS-Plotter-LegendsAnnotationsAndText.md](BLUEPRINTS-Plotter-LegendsAnnotationsAndText.md) - Legends placed, styled, grouped, split by key and wrapped; text, line, arrow, function, shape, point and picture annotations on their layers and outside the axes; math text, coverage or outline text, and the hand-drawn style
- [BLUEPRINTS-Plotter-ShowcasesAndPlotPages.md](BLUEPRINTS-Plotter-ShowcasesAndPlotPages.md) - A long scrolling page of plots that leaves the wheel to the page, and finished showcase plots that combine several features: a min/max band over a year, a Bode plot on a shared logarithmic axis, and labelled columns with a target line on keyed axes

**Data, motion and input**

- [BLUEPRINTS-Plotter-BackendDataEndToEnd.md](BLUEPRINTS-Plotter-BackendDataEndToEnd.md) - The frontend half of plotting the backend's data: a model on a date axis with two value axes, RFC 3339 times turned into axis values, the history fetched once, then a SignalR stream appended to a rolling time window and stopped by dropping it
- [BLUEPRINTS-Plotter-LiveData.md](BLUEPRINTS-Plotter-LiveData.md) - Plots that follow data at high rates: rolling windows appended in place, explicit axis limits, a y axis rescaled with hysteresis, a plot layer on a canvas of the page's own paused by its clock, settings applied at the next frame, and frame costs and benchmarks measured on the GPU
- [BLUEPRINTS-Plotter-AnimationAndInteraction.md](BLUEPRINTS-Plotter-AnimationAndInteraction.md) - The opt-in plot animations - eased pan, zoom and reset, data transitions, entrances, a plot on the page's own clock - and input: desktop and web bindings, the wheel on a scrolling page, a reset button, a key bound to a command, the tracker in the page or drawn your own way, hit tests and selection

**Your own elements and output**

- [BLUEPRINTS-Plotter-CustomElements.md](BLUEPRINTS-Plotter-CustomElements.md) - A series, an axis and an annotation written in the application against the plotter's public traits - extent, automatic colour, drawing, legend symbol, tracker, hit testing - and mixed with the library's own elements in one model
- [BLUEPRINTS-Plotter-Export.md](BLUEPRINTS-Plotter-Export.md) - PNG files drawn on the GPU and SVG documents with text as text or as outlines, offered as downloads from a page whose GPU part sits inside the WebGPU boundary, exported once the plot has drawn, and read back with the Animation crate's SVG reader

**Testing**

- [BLUEPRINTS-Plotter-TestingPlots.md](BLUEPRINTS-Plotter-TestingPlots.md) - An in-page self-test that reports PASS and FAIL lines and a summary in the title, and every check it runs on rendering, input, idling, exports, text, animation and live data, plus native Rust tests of the streaming logic and the backend libraries' xUnit tests

**Not yet covered**

- [BLUEPRINTS-NotYetCovered.md](BLUEPRINTS-NotYetCovered.md) - Lists the plotting topics that no application in this repository demonstrates yet, with the AGENT-README section to read for each, so a reader looking for one of them knows the gap is known rather than hidden in another file

## Every recipe

### Plotter-GettingStarted

- [Name the plotter crates and their companions in a frontend's Cargo.toml](BLUEPRINTS-Plotter-GettingStarted.md#name-the-plotter-crates-and-their-companions-in-a-frontends-cargotoml)
- [Register the plot fonts once and share them with every plot](BLUEPRINTS-Plotter-GettingStarted.md#register-the-plot-fonts-once-and-share-them-with-every-plot)
- [Show a plot model in a page with PlotCanvas](BLUEPRINTS-Plotter-GettingStarted.md#show-a-plot-model-in-a-page-with-plotcanvas)
- [Keep many charts in a registry: one file per page, one line per page](BLUEPRINTS-Plotter-GettingStarted.md#keep-many-charts-in-a-registry-one-file-per-page-one-line-per-page)
- [Give every model the same background and default font](BLUEPRINTS-Plotter-GettingStarted.md#give-every-model-the-same-background-and-default-font)
- [Make repeatable pseudo-random data for demo and test plots](BLUEPRINTS-Plotter-GettingStarted.md#make-repeatable-pseudo-random-data-for-demo-and-test-plots)
- [Draw the basic plot: two titled linear axes and one line](BLUEPRINTS-Plotter-GettingStarted.md#draw-the-basic-plot-two-titled-linear-axes-and-one-line)
- [Write series and axis literals that keep each type's own defaults](BLUEPRINTS-Plotter-GettingStarted.md#write-series-and-axis-literals-that-keep-each-types-own-defaults)
- [Style the plot title and subtitle](BLUEPRINTS-Plotter-GettingStarted.md#style-the-plot-title-and-subtitle)
- [Set padding, the plot-area frame and background, and fixed margins](BLUEPRINTS-Plotter-GettingStarted.md#set-padding-the-plot-area-frame-and-background-and-fixed-margins)

### ApplicationAndBuild

- [Lay out a sample with its own solution: build program, backend projects and tests](BLUEPRINTS-ApplicationAndBuild.md#lay-out-a-sample-with-its-own-solution-build-program-backend-projects-and-tests)
- [Keep Dioxus.toml, index.html and tailwind.css minimal](BLUEPRINTS-ApplicationAndBuild.md#keep-dioxustoml-indexhtml-and-tailwindcss-minimal)
- [Know which frontend files the build writes and git ignores](BLUEPRINTS-ApplicationAndBuild.md#know-which-frontend-files-the-build-writes-and-git-ignores)
- [Register the Plotter crate bundle in the build program before anything is materialized](BLUEPRINTS-ApplicationAndBuild.md#register-the-plotter-crate-bundle-in-the-build-program-before-anything-is-materialized)
- [Reference the Plotter package from the build program at an exact version](BLUEPRINTS-ApplicationAndBuild.md#reference-the-plotter-package-from-the-build-program-at-an-exact-version)
- [Host a plotting frontend from a backend that knows nothing about plots](BLUEPRINTS-ApplicationAndBuild.md#host-a-plotting-frontend-from-a-backend-that-knows-nothing-about-plots)
- [Start the frontend: set-up call, fonts as a shared resource, stylesheet, icon and router](BLUEPRINTS-ApplicationAndBuild.md#start-the-frontend-set-up-call-fonts-as-a-shared-resource-stylesheet-icon-and-router)
- [Write a Content-Security-Policy that lets a WebGPU frontend run](BLUEPRINTS-ApplicationAndBuild.md#write-a-content-security-policy-that-lets-a-webgpu-frontend-run)
- [Serve every gallery page from one route with a validated slug](BLUEPRINTS-ApplicationAndBuild.md#serve-every-gallery-page-from-one-route-with-a-validated-slug)
- [Build the navigation from the page registry](BLUEPRINTS-ApplicationAndBuild.md#build-the-navigation-from-the-page-registry)
- [Send plot data from the backend as the application's own wire types](BLUEPRINTS-ApplicationAndBuild.md#send-plot-data-from-the-backend-as-the-applications-own-wire-types)
- [Make a simulated data source deterministic per reading number](BLUEPRINTS-ApplicationAndBuild.md#make-a-simulated-data-source-deterministic-per-reading-number)
- [Serve the plot's history through a controller with a validation problem](BLUEPRINTS-ApplicationAndBuild.md#serve-the-plots-history-through-a-controller-with-a-validation-problem)
- [Stream live values from a SignalR hub as an IAsyncEnumerable](BLUEPRINTS-ApplicationAndBuild.md#stream-live-values-from-a-signalr-hub-as-an-iasyncenumerable)
- [Read a generated SignalR stream directly and stop it by dropping it](BLUEPRINTS-ApplicationAndBuild.md#read-a-generated-signalr-stream-directly-and-stop-it-by-dropping-it)
- [Serve font files from an embedded asset library with entity tags and caching](BLUEPRINTS-ApplicationAndBuild.md#serve-font-files-from-an-embedded-asset-library-with-entity-tags-and-caching)
- [Read a file action's bytes in the page and let the browser keep them](BLUEPRINTS-ApplicationAndBuild.md#read-a-file-actions-bytes-in-the-page-and-let-the-browser-keep-them)
- [Keep a notices file for the fonts the backend carries](BLUEPRINTS-ApplicationAndBuild.md#keep-a-notices-file-for-the-fonts-the-backend-carries)
- [Fetch large data from the backend instead of compiling it in](BLUEPRINTS-ApplicationAndBuild.md#fetch-large-data-from-the-backend-instead-of-compiling-it-in)
- [Poll an engine into a read-out signal a few times a second](BLUEPRINTS-ApplicationAndBuild.md#poll-an-engine-into-a-read-out-signal-a-few-times-a-second)
- [Drive buttons and status text from a phase enum](BLUEPRINTS-ApplicationAndBuild.md#drive-buttons-and-status-text-from-a-phase-enum)
- [Offer only rate and window choices that fit a point budget](BLUEPRINTS-ApplicationAndBuild.md#offer-only-rate-and-window-choices-that-fit-a-point-budget)
- [Keep small browser helpers in one module of the application](BLUEPRINTS-ApplicationAndBuild.md#keep-small-browser-helpers-in-one-module-of-the-application)
- [Use the plot's font files as web fonts of the page too](BLUEPRINTS-ApplicationAndBuild.md#use-the-plots-font-files-as-web-fonts-of-the-page-too)
- [Let a person pick a local folder of reference pictures to compare beside the plots](BLUEPRINTS-ApplicationAndBuild.md#let-a-person-pick-a-local-folder-of-reference-pictures-to-compare-beside-the-plots)
- [Write the built site's notices for the platform, WebGpu, Animation and Plotter crates](BLUEPRINTS-ApplicationAndBuild.md#write-the-built-sites-notices-for-the-platform-webgpu-animation-and-plotter-crates)

### Plotter-Axes

- [Put the axes on the top and the right](BLUEPRINTS-Plotter-Axes.md#put-the-axes-on-the-top-and-the-right)
- [Reverse an axis](BLUEPRINTS-Plotter-Axes.md#reverse-an-axis)
- [Fix an axis' range and its major and minor steps](BLUEPRINTS-Plotter-Axes.md#fix-an-axis-range-and-its-major-and-minor-steps)
- [Control how dense the ticks are](BLUEPRINTS-Plotter-Axes.md#control-how-dense-the-ticks-are)
- [Draw the axes through the origin](BLUEPRINTS-Plotter-Axes.md#draw-the-axes-through-the-origin)
- [Stack sub-plots on one side with start and end positions](BLUEPRINTS-Plotter-Axes.md#stack-sub-plots-on-one-side-with-start-and-end-positions)
- [Show two scales on one side with axis tiers](BLUEPRINTS-Plotter-Axes.md#show-two-scales-on-one-side-with-axis-tiers)
- [Style major and minor gridlines](BLUEPRINTS-Plotter-Axes.md#style-major-and-minor-gridlines)
- [Draw extra gridlines at chosen values](BLUEPRINTS-Plotter-Axes.md#draw-extra-gridlines-at-chosen-values)
- [Draw axes and gridlines above the series](BLUEPRINTS-Plotter-Axes.md#draw-axes-and-gridlines-above-the-series)
- [Place and style axis titles and axis lines](BLUEPRINTS-Plotter-Axes.md#place-and-style-axis-titles-and-axis-lines)
- [Put units in the axis titles](BLUEPRINTS-Plotter-Axes.md#put-units-in-the-axis-titles)
- [Plot on logarithmic axes](BLUEPRINTS-Plotter-Axes.md#plot-on-logarithmic-axes)
- [Label a category axis and draw columns on it](BLUEPRINTS-Plotter-Axes.md#label-a-category-axis-and-draw-columns-on-it)
- [Plot against dates and times](BLUEPRINTS-Plotter-Axes.md#plot-against-dates-and-times)
- [Plot against elapsed time with a time-span axis](BLUEPRINTS-Plotter-Axes.md#plot-against-elapsed-time-with-a-time-span-axis)
- [Turn axis labels](BLUEPRINTS-Plotter-Axes.md#turn-axis-labels)
- [Format axis labels with .NET format strings](BLUEPRINTS-Plotter-Axes.md#format-axis-labels-with-net-format-strings)
- [Format axis labels with a closure](BLUEPRINTS-Plotter-Axes.md#format-axis-labels-with-a-closure)
- [Write large values as powers of ten](BLUEPRINTS-Plotter-Axes.md#write-large-values-as-powers-of-ten)
- [Label an axis in fractions of pi](BLUEPRINTS-Plotter-Axes.md#label-an-axis-in-fractions-of-pi)
- [Hide some axis labels with filters](BLUEPRINTS-Plotter-Axes.md#hide-some-axis-labels-with-filters)

### Plotter-LineAreaAndScatterSeries

- [Draw a line series from data points](BLUEPRINTS-Plotter-LineAreaAndScatterSeries.md#draw-a-line-series-from-data-points)
- [Let the colour cycle colour many series](BLUEPRINTS-Plotter-LineAreaAndScatterSeries.md#let-the-colour-cycle-colour-many-series)
- [Choose a line style or a custom dash pattern](BLUEPRINTS-Plotter-LineAreaAndScatterSeries.md#choose-a-line-style-or-a-custom-dash-pattern)
- [Set the stroke thickness and the line join](BLUEPRINTS-Plotter-LineAreaAndScatterSeries.md#set-the-stroke-thickness-and-the-line-join)
- [Mark the points of a line with markers, including a custom outline](BLUEPRINTS-Plotter-LineAreaAndScatterSeries.md#mark-the-points-of-a-line-with-markers-including-a-custom-outline)
- [Style markers, or draw markers with no line](BLUEPRINTS-Plotter-LineAreaAndScatterSeries.md#style-markers-or-draw-markers-with-no-line)
- [Break a line at missing values, or bridge the gaps](BLUEPRINTS-Plotter-LineAreaAndScatterSeries.md#break-a-line-at-missing-values-or-bridge-the-gaps)
- [Smooth a line with a spline](BLUEPRINTS-Plotter-LineAreaAndScatterSeries.md#smooth-a-line-with-a-spline)
- [Label every point of a line](BLUEPRINTS-Plotter-LineAreaAndScatterSeries.md#label-every-point-of-a-line)
- [Write series titles at the ends of the lines instead of a legend](BLUEPRINTS-Plotter-LineAreaAndScatterSeries.md#write-series-titles-at-the-ends-of-the-lines-instead-of-a-legend)
- [Draw a line of a hundred thousand points with the decimator](BLUEPRINTS-Plotter-LineAreaAndScatterSeries.md#draw-a-line-of-a-hundred-thousand-points-with-the-decimator)
- [Plot a function or a parametric curve](BLUEPRINTS-Plotter-LineAreaAndScatterSeries.md#plot-a-function-or-a-parametric-curve)
- [Colour a line above and below a limit](BLUEPRINTS-Plotter-LineAreaAndScatterSeries.md#colour-a-line-above-and-below-a-limit)
- [Mark parts of a line as extrapolated](BLUEPRINTS-Plotter-LineAreaAndScatterSeries.md#mark-parts-of-a-line-as-extrapolated)
- [Draw a stair-step line](BLUEPRINTS-Plotter-LineAreaAndScatterSeries.md#draw-a-stair-step-line)
- [Draw a stem plot](BLUEPRINTS-Plotter-LineAreaAndScatterSeries.md#draw-a-stem-plot)
- [Fill the area under a line](BLUEPRINTS-Plotter-LineAreaAndScatterSeries.md#fill-the-area-under-a-line)
- [Fill the band between two lines](BLUEPRINTS-Plotter-LineAreaAndScatterSeries.md#fill-the-band-between-two-lines)
- [Stack areas](BLUEPRINTS-Plotter-LineAreaAndScatterSeries.md#stack-areas)
- [Fill an area in two colours above and below a limit](BLUEPRINTS-Plotter-LineAreaAndScatterSeries.md#fill-an-area-in-two-colours-above-and-below-a-limit)
- [Draw a scatter plot with marker types and sizes](BLUEPRINTS-Plotter-LineAreaAndScatterSeries.md#draw-a-scatter-plot-with-marker-types-and-sizes)
- [Make a bubble chart with per-point sizes](BLUEPRINTS-Plotter-LineAreaAndScatterSeries.md#make-a-bubble-chart-with-per-point-sizes)
- [Colour scatter points by a value through a colour axis](BLUEPRINTS-Plotter-LineAreaAndScatterSeries.md#colour-scatter-points-by-a-value-through-a-colour-axis)
- [Draw scatter points with x and y error bars](BLUEPRINTS-Plotter-LineAreaAndScatterSeries.md#draw-scatter-points-with-x-and-y-error-bars)

### Plotter-BarPieAndStatisticalSeries

- [Draw columns and horizontal bars](BLUEPRINTS-Plotter-BarPieAndStatisticalSeries.md#draw-columns-and-horizontal-bars)
- [Group bar series side by side](BLUEPRINTS-Plotter-BarPieAndStatisticalSeries.md#group-bar-series-side-by-side)
- [Stack bar series, in one or several stack groups](BLUEPRINTS-Plotter-BarPieAndStatisticalSeries.md#stack-bar-series-in-one-or-several-stack-groups)
- [Colour negative bars differently](BLUEPRINTS-Plotter-BarPieAndStatisticalSeries.md#colour-negative-bars-differently)
- [Label bars inside, outside, in the middle or at the base](BLUEPRINTS-Plotter-BarPieAndStatisticalSeries.md#label-bars-inside-outside-in-the-middle-or-at-the-base)
- [Draw bars up and down from a base value](BLUEPRINTS-Plotter-BarPieAndStatisticalSeries.md#draw-bars-up-and-down-from-a-base-value)
- [Draw bars on a numeric x axis with LinearBarSeries](BLUEPRINTS-Plotter-BarPieAndStatisticalSeries.md#draw-bars-on-a-numeric-x-axis-with-linearbarseries)
- [Draw columns with error whiskers](BLUEPRINTS-Plotter-BarPieAndStatisticalSeries.md#draw-columns-with-error-whiskers)
- [Draw a Gantt-like chart with interval bars](BLUEPRINTS-Plotter-BarPieAndStatisticalSeries.md#draw-a-gantt-like-chart-with-interval-bars)
- [Draw a tornado (sensitivity) chart](BLUEPRINTS-Plotter-BarPieAndStatisticalSeries.md#draw-a-tornado-sensitivity-chart)
- [Draw free rectangles on two value axes](BLUEPRINTS-Plotter-BarPieAndStatisticalSeries.md#draw-free-rectangles-on-two-value-axes)
- [Draw a pie chart](BLUEPRINTS-Plotter-BarPieAndStatisticalSeries.md#draw-a-pie-chart)
- [Explode slices of a pie](BLUEPRINTS-Plotter-BarPieAndStatisticalSeries.md#explode-slices-of-a-pie)
- [Format the labels inside and outside a pie](BLUEPRINTS-Plotter-BarPieAndStatisticalSeries.md#format-the-labels-inside-and-outside-a-pie)
- [Draw a donut or a half pie (gauge)](BLUEPRINTS-Plotter-BarPieAndStatisticalSeries.md#draw-a-donut-or-a-half-pie-gauge)
- [Draw box plots](BLUEPRINTS-Plotter-BarPieAndStatisticalSeries.md#draw-box-plots)
- [Bin samples into a histogram](BLUEPRINTS-Plotter-BarPieAndStatisticalSeries.md#bin-samples-into-a-histogram)
- [Colour histogram bins by a rule and label them](BLUEPRINTS-Plotter-BarPieAndStatisticalSeries.md#colour-histogram-bins-by-a-rule-and-label-them)

### Plotter-ColourAxesAndGridSeries

- [Map values to colours with a linear colour axis, its range and out-of-range colours](BLUEPRINTS-Plotter-ColourAxesAndGridSeries.md#map-values-to-colours-with-a-linear-colour-axis-its-range-and-out-of-range-colours)
- [Use a logarithmic colour axis for data spanning decades](BLUEPRINTS-Plotter-ColourAxesAndGridSeries.md#use-a-logarithmic-colour-axis-for-data-spanning-decades)
- [Colour discrete classes with a category colour axis](BLUEPRINTS-Plotter-ColourAxesAndGridSeries.md#colour-discrete-classes-with-a-category-colour-axis)
- [Colour points by explicit value ranges](BLUEPRINTS-Plotter-ColourAxesAndGridSeries.md#colour-points-by-explicit-value-ranges)
- [Draw the colour bar as one cached picture](BLUEPRINTS-Plotter-ColourAxesAndGridSeries.md#draw-the-colour-bar-as-one-cached-picture)
- [Pick a palette, and show a palette as a strip](BLUEPRINTS-Plotter-ColourAxesAndGridSeries.md#pick-a-palette-and-show-a-palette-as-a-strip)
- [Draw a heat map from a grid of values](BLUEPRINTS-Plotter-ColourAxesAndGridSeries.md#draw-a-heat-map-from-a-grid-of-values)
- [Draw contour lines, alone or over a heat map](BLUEPRINTS-Plotter-ColourAxesAndGridSeries.md#draw-contour-lines-alone-or-over-a-heat-map)
- [Colour rectangles by value with RectangleSeries](BLUEPRINTS-Plotter-ColourAxesAndGridSeries.md#colour-rectangles-by-value-with-rectangleseries)
- [Draw a vector field](BLUEPRINTS-Plotter-ColourAxesAndGridSeries.md#draw-a-vector-field)

### Plotter-FinancialAndPolarPlots

- [Draw high/low bars and candlesticks](BLUEPRINTS-Plotter-FinancialAndPolarPlots.md#draw-highlow-bars-and-candlesticks)
- [Put a volume pane under a candlestick chart on a date axis](BLUEPRINTS-Plotter-FinancialAndPolarPlots.md#put-a-volume-pane-under-a-candlestick-chart-on-a-date-axis)
- [Choose a volume style](BLUEPRINTS-Plotter-FinancialAndPolarPlots.md#choose-a-volume-style)
- [Draw a polar plot](BLUEPRINTS-Plotter-FinancialAndPolarPlots.md#draw-a-polar-plot)
- [Draw a half-circle polar plot](BLUEPRINTS-Plotter-FinancialAndPolarPlots.md#draw-a-half-circle-polar-plot)
- [Measure polar angles in radians with fractions of pi](BLUEPRINTS-Plotter-FinancialAndPolarPlots.md#measure-polar-angles-in-radians-with-fractions-of-pi)
- [Fill the whole plot area with a polar plot, or shift its centre](BLUEPRINTS-Plotter-FinancialAndPolarPlots.md#fill-the-whole-plot-area-with-a-polar-plot-or-shift-its-centre)
- [Keep equal scales on x and y with PlotType::Cartesian](BLUEPRINTS-Plotter-FinancialAndPolarPlots.md#keep-equal-scales-on-x-and-y-with-plottypecartesian)

### Plotter-LegendsAnnotationsAndText

- [Place a legend inside or outside the plot](BLUEPRINTS-Plotter-LegendsAnnotationsAndText.md#place-a-legend-inside-or-outside-the-plot)
- [Style a legend: background, border, symbol side, order, alignment](BLUEPRINTS-Plotter-LegendsAnnotationsAndText.md#style-a-legend-background-border-symbol-side-order-alignment)
- [Group legend entries under headings](BLUEPRINTS-Plotter-LegendsAnnotationsAndText.md#group-legend-entries-under-headings)
- [Split the series between two legends by key](BLUEPRINTS-Plotter-LegendsAnnotationsAndText.md#split-the-series-between-two-legends-by-key)
- [Wrap a horizontal legend into rows with a maximum width](BLUEPRINTS-Plotter-LegendsAnnotationsAndText.md#wrap-a-horizontal-legend-into-rows-with-a-maximum-width)
- [Write text at a data point with TextAnnotation](BLUEPRINTS-Plotter-LegendsAnnotationsAndText.md#write-text-at-a-data-point-with-textannotation)
- [Style text annotations: rotation, box, padding, offset, font](BLUEPRINTS-Plotter-LegendsAnnotationsAndText.md#style-text-annotations-rotation-box-padding-offset-font)
- [Draw horizontal, vertical and sloped reference lines](BLUEPRINTS-Plotter-LegendsAnnotationsAndText.md#draw-horizontal-vertical-and-sloped-reference-lines)
- [Limit a reference line to a span and frame its text](BLUEPRINTS-Plotter-LegendsAnnotationsAndText.md#limit-a-reference-line-to-a-span-and-frame-its-text)
- [Point at something with arrow annotations](BLUEPRINTS-Plotter-LegendsAnnotationsAndText.md#point-at-something-with-arrow-annotations)
- [Draw a function as an annotation](BLUEPRINTS-Plotter-LegendsAnnotationsAndText.md#draw-a-function-as-an-annotation)
- [Draw polylines and polygons as annotations](BLUEPRINTS-Plotter-LegendsAnnotationsAndText.md#draw-polylines-and-polygons-as-annotations)
- [Shade a band or box, or draw an ellipse](BLUEPRINTS-Plotter-LegendsAnnotationsAndText.md#shade-a-band-or-box-or-draw-an-ellipse)
- [Mark single points with point annotations](BLUEPRINTS-Plotter-LegendsAnnotationsAndText.md#mark-single-points-with-point-annotations)
- [Place a picture in the plot with ImageAnnotation](BLUEPRINTS-Plotter-LegendsAnnotationsAndText.md#place-a-picture-in-the-plot-with-imageannotation)
- [Choose the layer an annotation is drawn on](BLUEPRINTS-Plotter-LegendsAnnotationsAndText.md#choose-the-layer-an-annotation-is-drawn-on)
- [Let an annotation reach outside the axes](BLUEPRINTS-Plotter-LegendsAnnotationsAndText.md#let-an-annotation-reach-outside-the-axes)
- [Write sub- and superscripts with math text](BLUEPRINTS-Plotter-LegendsAnnotationsAndText.md#write-sub--and-superscripts-with-math-text)
- [Choose coverage text or outline text for a plot](BLUEPRINTS-Plotter-LegendsAnnotationsAndText.md#choose-coverage-text-or-outline-text-for-a-plot)
- [Draw a plot in the hand-drawn style](BLUEPRINTS-Plotter-LegendsAnnotationsAndText.md#draw-a-plot-in-the-hand-drawn-style)

### Plotter-ShowcasesAndPlotPages

- [Show a list of plots, each with its own model, on a long scrolling page](BLUEPRINTS-Plotter-ShowcasesAndPlotPages.md#show-a-list-of-plots-each-with-its-own-model-on-a-long-scrolling-page)
- [Draw a min/max band with a mean line over a year on a month axis](BLUEPRINTS-Plotter-ShowcasesAndPlotPages.md#draw-a-minmax-band-with-a-mean-line-over-a-year-on-a-month-axis)
- [Stack two panes on one shared logarithmic x axis (a Bode plot)](BLUEPRINTS-Plotter-ShowcasesAndPlotPages.md#stack-two-panes-on-one-shared-logarithmic-x-axis-a-bode-plot)
- [Combine labelled columns, a target line and an arrow on keyed axes](BLUEPRINTS-Plotter-ShowcasesAndPlotPages.md#combine-labelled-columns-a-target-line-and-an-arrow-on-keyed-axes)

### Plotter-BackendDataEndToEnd

- [Build a plot model for backend data on a date/time axis with two value axes](BLUEPRINTS-Plotter-BackendDataEndToEnd.md#build-a-plot-model-for-backend-data-on-a-datetime-axis-with-two-value-axes)
- [Turn RFC 3339 times from the wire into date-axis values](BLUEPRINTS-Plotter-BackendDataEndToEnd.md#turn-rfc-3339-times-from-the-wire-into-date-axis-values)
- [Fetch a plot's history once when the page opens](BLUEPRINTS-Plotter-BackendDataEndToEnd.md#fetch-a-plots-history-once-when-the-page-opens)
- [Append each reading to a rolling time window on a date axis](BLUEPRINTS-Plotter-BackendDataEndToEnd.md#append-each-reading-to-a-rolling-time-window-on-a-date-axis)
- [Start and stop a SignalR stream into a plot](BLUEPRINTS-Plotter-BackendDataEndToEnd.md#start-and-stop-a-signalr-stream-into-a-plot)

### Plotter-LiveData

- [Build a streaming plot model with explicit limits and one line per channel](BLUEPRINTS-Plotter-LiveData.md#build-a-streaming-plot-model-with-explicit-limits-and-one-line-per-channel)
- [Make simulated samples a function of the sample index](BLUEPRINTS-Plotter-LiveData.md#make-simulated-samples-a-function-of-the-sample-index)
- [Append streamed samples to a rolling window in place](BLUEPRINTS-Plotter-LiveData.md#append-streamed-samples-to-a-rolling-window-in-place)
- [Set explicit axis limits for a rolling window](BLUEPRINTS-Plotter-LiveData.md#set-explicit-axis-limits-for-a-rolling-window)
- [Rescale the y axis with hysteresis from per-block summaries](BLUEPRINTS-Plotter-LiveData.md#rescale-the-y-axis-with-hysteresis-from-per-block-summaries)
- [Change looks without touching the data: visibility and the decimator](BLUEPRINTS-Plotter-LiveData.md#change-looks-without-touching-the-data-visibility-and-the-decimator)
- [Put a PlotLayer on a canvas of your own between timing layers](BLUEPRINTS-Plotter-LiveData.md#put-a-plotlayer-on-a-canvas-of-your-own-between-timing-layers)
- [Drive a live plot from a canvas layer that appends at the frame's time](BLUEPRINTS-Plotter-LiveData.md#drive-a-live-plot-from-a-canvas-layer-that-appends-at-the-frames-time)
- [Pause and resume a streaming plot with the canvas clock](BLUEPRINTS-Plotter-LiveData.md#pause-and-resume-a-streaming-plot-with-the-canvas-clock)
- [Apply settings at the next frame instead of in the event handler](BLUEPRINTS-Plotter-LiveData.md#apply-settings-at-the-next-frame-instead-of-in-the-event-handler)
- [Measure a live plot's frame costs and points drawn](BLUEPRINTS-Plotter-LiveData.md#measure-a-live-plots-frame-costs-and-points-drawn)
- [Benchmark a plot off-screen against point count](BLUEPRINTS-Plotter-LiveData.md#benchmark-a-plot-off-screen-against-point-count)
- [Wait for the GPU to finish the work submitted so far](BLUEPRINTS-Plotter-LiveData.md#wait-for-the-gpu-to-finish-the-work-submitted-so-far)
- [Run a benchmark matrix, skip what is already unusable, report as you go](BLUEPRINTS-Plotter-LiveData.md#run-a-benchmark-matrix-skip-what-is-already-unusable-report-as-you-go)

### Plotter-AnimationAndInteraction

- [Turn on the plot animations per kind and choose their curves](BLUEPRINTS-Plotter-AnimationAndInteraction.md#turn-on-the-plot-animations-per-kind-and-choose-their-curves)
- [Push changed animation options into every model](BLUEPRINTS-Plotter-AnimationAndInteraction.md#push-changed-animation-options-into-every-model)
- [Give each plot type a model that shows its entrance](BLUEPRINTS-Plotter-AnimationAndInteraction.md#give-each-plot-type-a-model-that-shows-its-entrance)
- [Feed new data so the data transitions show it](BLUEPRINTS-Plotter-AnimationAndInteraction.md#feed-new-data-so-the-data-transitions-show-it)
- [Ease a programmatic zoom or reset, and replay the entrance](BLUEPRINTS-Plotter-AnimationAndInteraction.md#ease-a-programmatic-zoom-or-reset-and-replay-the-entrance)
- [Drive a plot's animation from the page's own clock: pause, step, seek, slow motion](BLUEPRINTS-Plotter-AnimationAndInteraction.md#drive-a-plots-animation-from-the-pages-own-clock-pause-step-seek-slow-motion)
- [Keep each plot's layer and read its animation state](BLUEPRINTS-Plotter-AnimationAndInteraction.md#keep-each-plots-layer-and-read-its-animation-state)
- [Switch a plot between the web bindings and the desktop preset at run time](BLUEPRINTS-Plotter-AnimationAndInteraction.md#switch-a-plot-between-the-web-bindings-and-the-desktop-preset-at-run-time)
- [Leave the wheel to a scrolling page](BLUEPRINTS-Plotter-AnimationAndInteraction.md#leave-the-wheel-to-a-scrolling-page)
- [Reset a plot's axes from a button](BLUEPRINTS-Plotter-AnimationAndInteraction.md#reset-a-plots-axes-from-a-button)
- [Bind a key to a command that writes the clipboard, and expect a refusal on an insecure page](BLUEPRINTS-Plotter-AnimationAndInteraction.md#bind-a-key-to-a-command-that-writes-the-clipboard-and-expect-a-refusal-on-an-insecure-page)
- [Show the tracker's text in the page](BLUEPRINTS-Plotter-AnimationAndInteraction.md#show-the-trackers-text-in-the-page)
- [Draw your own tracker look that may call its own layer](BLUEPRINTS-Plotter-AnimationAndInteraction.md#draw-your-own-tracker-look-that-may-call-its-own-layer)
- [Find what is under the pointer with the model's hit test](BLUEPRINTS-Plotter-AnimationAndInteraction.md#find-what-is-under-the-pointer-with-the-models-hit-test)
- [Select the element or item under a click, but not after a drag](BLUEPRINTS-Plotter-AnimationAndInteraction.md#select-the-element-or-item-under-a-click-but-not-after-a-drag)

### Plotter-CustomElements

- [Declare a series type of your own](BLUEPRINTS-Plotter-CustomElements.md#declare-a-series-type-of-your-own)
- [Report a custom series' extent and widen only the axes that accept its values](BLUEPRINTS-Plotter-CustomElements.md#report-a-custom-series-extent-and-widen-only-the-axes-that-accept-its-values)
- [Take a custom series' automatic colour from the model's cycle](BLUEPRINTS-Plotter-CustomElements.md#take-a-custom-series-automatic-colour-from-the-models-cycle)
- [Draw a custom series with kept buffers and selected items on top](BLUEPRINTS-Plotter-CustomElements.md#draw-a-custom-series-with-kept-buffers-and-selected-items-on-top)
- [Draw a custom series' legend symbol](BLUEPRINTS-Plotter-CustomElements.md#draw-a-custom-series-legend-symbol)
- [Give a custom series a tracker with placeholders of its own](BLUEPRINTS-Plotter-CustomElements.md#give-a-custom-series-a-tracker-with-placeholders-of-its-own)
- [Hit-test a custom series by its drawn shapes](BLUEPRINTS-Plotter-CustomElements.md#hit-test-a-custom-series-by-its-drawn-shapes)
- [Write an axis of your own on the default axis behaviour](BLUEPRINTS-Plotter-CustomElements.md#write-an-axis-of-your-own-on-the-default-axis-behaviour)
- [Write an annotation of your own that pans, zooms and answers hit tests](BLUEPRINTS-Plotter-CustomElements.md#write-an-annotation-of-your-own-that-pans-zooms-and-answers-hit-tests)
- [Mix custom elements with the library's own in one model](BLUEPRINTS-Plotter-CustomElements.md#mix-custom-elements-with-the-librarys-own-in-one-model)

### Plotter-Export

- [Put the GPU part of a page inside the boundary and pass the model by identity](BLUEPRINTS-Plotter-Export.md#put-the-gpu-part-of-a-page-inside-the-boundary-and-pass-the-model-by-identity)
- [Download a plot as a PNG drawn on the GPU at twice its CSS size](BLUEPRINTS-Plotter-Export.md#download-a-plot-as-a-png-drawn-on-the-gpu-at-twice-its-css-size)
- [Download a plot as an SVG document with its text as text elements or as glyph outlines](BLUEPRINTS-Plotter-Export.md#download-a-plot-as-an-svg-document-with-its-text-as-text-elements-or-as-glyph-outlines)
- [Build a model that exercises an export](BLUEPRINTS-Plotter-Export.md#build-a-model-that-exercises-an-export)
- [Export from on_layer once the plot has drawn its first frame](BLUEPRINTS-Plotter-Export.md#export-from-on_layer-once-the-plot-has-drawn-its-first-frame)
- [Read an SVG export back with the Animation crate's SVG reader](BLUEPRINTS-Plotter-Export.md#read-an-svg-export-back-with-the-animation-crates-svg-reader)
- [Show a drawing session on a canvas that never runs its clock](BLUEPRINTS-Plotter-Export.md#show-a-drawing-session-on-a-canvas-that-never-runs-its-clock)

### Plotter-TestingPlots

- [Give the application a self-test page that reports PASS and FAIL lines and a summary in the title](BLUEPRINTS-Plotter-TestingPlots.md#give-the-application-a-self-test-page-that-reports-pass-and-fail-lines-and-a-summary-in-the-title)
- [Pick the self-test groups to run from the address, before the router drops the query](BLUEPRINTS-Plotter-TestingPlots.md#pick-the-self-test-groups-to-run-from-the-address-before-the-router-drops-the-query)
- [Wait for a condition in WebAssembly with a timer, at most a given time](BLUEPRINTS-Plotter-TestingPlots.md#wait-for-a-condition-in-webassembly-with-a-timer-at-most-a-given-time)
- [Show one plot at a time on a test stage and wait for its first frame](BLUEPRINTS-Plotter-TestingPlots.md#show-one-plot-at-a-time-on-a-test-stage-and-wait-for-its-first-frame)
- [Mount a whole page of the application inside the self-test while one group runs](BLUEPRINTS-Plotter-TestingPlots.md#mount-a-whole-page-of-the-application-inside-the-self-test-while-one-group-runs)
- [Hand a page's live objects to an in-page self-test](BLUEPRINTS-Plotter-TestingPlots.md#hand-a-pages-live-objects-to-an-in-page-self-test)
- [Drive a page from the self-test through element ids and data attributes](BLUEPRINTS-Plotter-TestingPlots.md#drive-a-page-from-the-self-test-through-element-ids-and-data-attributes)
- [Ask the test driver for a real input the page cannot synthesize](BLUEPRINTS-Plotter-TestingPlots.md#ask-the-test-driver-for-a-real-input-the-page-cannot-synthesize)
- [Let the test tool read the composited page and type its verdict back](BLUEPRINTS-Plotter-TestingPlots.md#let-the-test-tool-read-the-composited-page-and-type-its-verdict-back)
- [Run a WebGPU self-test headless and read its result](BLUEPRINTS-Plotter-TestingPlots.md#run-a-webgpu-self-test-headless-and-read-its-result)
- [Check that every registered plot renders, from the layer's frame and scene statistics](BLUEPRINTS-Plotter-TestingPlots.md#check-that-every-registered-plot-renders-from-the-layers-frame-and-scene-statistics)
- [Drive a plot's controller from code with the canvas host's own input values](BLUEPRINTS-Plotter-TestingPlots.md#drive-a-plots-controller-from-code-with-the-canvas-hosts-own-input-values)
- [Check the zoom rectangle, the canvas cursor and the hover tracker](BLUEPRINTS-Plotter-TestingPlots.md#check-the-zoom-rectangle-the-canvas-cursor-and-the-hover-tracker)
- [Prove that an idle plot canvas draws no frames and wakes on an invalidation](BLUEPRINTS-Plotter-TestingPlots.md#prove-that-an-idle-plot-canvas-draws-no-frames-and-wakes-on-an-invalidation)
- [Probe what the plot canvas keeps from the page with synthetic DOM events](BLUEPRINTS-Plotter-TestingPlots.md#probe-what-the-plot-canvas-keeps-from-the-page-with-synthetic-dom-events)
- [Check that the wheel and the zoom keys are claimed only where they act](BLUEPRINTS-Plotter-TestingPlots.md#check-that-the-wheel-and-the-zoom-keys-are-claimed-only-where-they-act)
- [Check that a cancelled drag does nothing and the tracker follows the plot](BLUEPRINTS-Plotter-TestingPlots.md#check-that-a-cancelled-drag-does-nothing-and-the-tracker-follows-the-plot)
- [Draw a plot on part of its canvas and check its render targets follow](BLUEPRINTS-Plotter-TestingPlots.md#draw-a-plot-on-part-of-its-canvas-and-check-its-render-targets-follow)
- [Keep a model's redraw request when its canvas is made again](BLUEPRINTS-Plotter-TestingPlots.md#keep-a-models-redraw-request-when-its-canvas-is-made-again)
- [Check your own series, axis and annotation in a recording context, then on a canvas](BLUEPRINTS-Plotter-TestingPlots.md#check-your-own-series-axis-and-annotation-in-a-recording-context-then-on-a-canvas)
- [Check that an SVG export is well-formed and reads back](BLUEPRINTS-Plotter-TestingPlots.md#check-that-an-svg-export-is-well-formed-and-reads-back)
- [Check a PNG export's size and exact pixels](BLUEPRINTS-Plotter-TestingPlots.md#check-a-png-exports-size-and-exact-pixels)
- [Check that a text setting reaches the exported pixels, and only where the text is](BLUEPRINTS-Plotter-TestingPlots.md#check-that-a-text-setting-reaches-the-exported-pixels-and-only-where-the-text-is)
- [Check that coverage text edges blend like the browser's own text](BLUEPRINTS-Plotter-TestingPlots.md#check-that-coverage-text-edges-blend-like-the-browsers-own-text)
- [Read the renderer's statistics to tell coverage text from outlines](BLUEPRINTS-Plotter-TestingPlots.md#read-the-renderers-statistics-to-tell-coverage-text-from-outlines)
- [Check that an eased zoom ends exactly where the same zoom without animation ends](BLUEPRINTS-Plotter-TestingPlots.md#check-that-an-eased-zoom-ends-exactly-where-the-same-zoom-without-animation-ends)
- [Check that a plot on the page's own clock pauses, seeks and plays exactly](BLUEPRINTS-Plotter-TestingPlots.md#check-that-a-plot-on-the-pages-own-clock-pauses-seeks-and-plays-exactly)
- [Show one model in two canvases on two clocks and check both follow an eased zoom](BLUEPRINTS-Plotter-TestingPlots.md#show-one-model-in-two-canvases-on-two-clocks-and-check-both-follow-an-eased-zoom)
- [Check that data transitions and entrances end at exactly the still drawing](BLUEPRINTS-Plotter-TestingPlots.md#check-that-data-transitions-and-entrances-end-at-exactly-the-still-drawing)
- [Export a plot in the middle of an animation and get its final state](BLUEPRINTS-Plotter-TestingPlots.md#export-a-plot-in-the-middle-of-an-animation-and-get-its-final-state)
- [Check a live-streaming page: it streams, rolls in place, pauses and resumes](BLUEPRINTS-Plotter-TestingPlots.md#check-a-live-streaming-page-it-streams-rolls-in-place-pauses-and-resumes)
- [Check the decimator and the y-axis hysteresis of a dense live plot](BLUEPRINTS-Plotter-TestingPlots.md#check-the-decimator-and-the-y-axis-hysteresis-of-a-dense-live-plot)
- [Run a performance benchmark from the self-test and log it as table lines](BLUEPRINTS-Plotter-TestingPlots.md#run-a-performance-benchmark-from-the-self-test-and-log-it-as-table-lines)
- [Check that a streaming plot's time window moves and its point count stays bounded](BLUEPRINTS-Plotter-TestingPlots.md#check-that-a-streaming-plots-time-window-moves-and-its-point-count-stays-bounded)
- [Check a generated REST call and its error from the page](BLUEPRINTS-Plotter-TestingPlots.md#check-a-generated-rest-call-and-its-error-from-the-page)
- [Test the rolling window and the rescaler natively](BLUEPRINTS-Plotter-TestingPlots.md#test-the-rolling-window-and-the-rescaler-natively)
- [Set up a sample's backend test projects with xUnit v3 and SilverAssertions](BLUEPRINTS-Plotter-TestingPlots.md#set-up-a-samples-backend-test-projects-with-xunit-v3-and-silverassertions)
- [Test a deterministic data source: same input, same reading](BLUEPRINTS-Plotter-TestingPlots.md#test-a-deterministic-data-source-same-input-same-reading)
- [Test an embedded asset library without a web host](BLUEPRINTS-Plotter-TestingPlots.md#test-an-embedded-asset-library-without-a-web-host)
- [Find the sample's own folder from a test by walking up to its solution file](BLUEPRINTS-Plotter-TestingPlots.md#find-the-samples-own-folder-from-a-test-by-walking-up-to-its-solution-file)
- [Compare numbers within a tolerance and dates within a window](BLUEPRINTS-Plotter-TestingPlots.md#compare-numbers-within-a-tolerance-and-dates-within-a-window)
