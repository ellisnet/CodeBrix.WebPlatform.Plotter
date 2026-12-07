# CodeBrix.WebPlatform.Plotter Blueprints: Line, area and scatter series

These recipes cover the series that join or scatter data points. The line
series comes first: filling it from your data, the colour cycle, line styles
and dash patterns, stroke thickness and joins, markers (including a shape of
your own), gaps at missing values, spline smoothing, point labels, titles
written at the ends of the lines, and the decimator that draws a hundred
thousand points as one line per pixel column. The line family follows:
functions and parametric curves, lines coloured above and below a limit,
extrapolated stretches, stair steps and stems.

The area recipes fill under a line, between two lines, in stacks and in two
colours around a limit; the scatter recipes cover marker types and sizes,
bubbles sized per point, points coloured by a value through a colour axis, and
error bars in x and y. Reach for this file when the data is a sequence of
(x, y) values - measurements, a recording, a formula - and you are choosing how
it should look.

This file is one of the CodeBrix.WebPlatform.Plotter blueprints. The [index](BLUEPRINTS-Index.md)
lists every recipe across all of the blueprint files and explains the
conventions the code blocks follow.

## Recipes in this file

- [Draw a line series from data points](#draw-a-line-series-from-data-points)
- [Let the colour cycle colour many series](#let-the-colour-cycle-colour-many-series)
- [Choose a line style or a custom dash pattern](#choose-a-line-style-or-a-custom-dash-pattern)
- [Set the stroke thickness and the line join](#set-the-stroke-thickness-and-the-line-join)
- [Mark the points of a line with markers, including a custom outline](#mark-the-points-of-a-line-with-markers-including-a-custom-outline)
- [Style markers, or draw markers with no line](#style-markers-or-draw-markers-with-no-line)
- [Break a line at missing values, or bridge the gaps](#break-a-line-at-missing-values-or-bridge-the-gaps)
- [Smooth a line with a spline](#smooth-a-line-with-a-spline)
- [Label every point of a line](#label-every-point-of-a-line)
- [Write series titles at the ends of the lines instead of a legend](#write-series-titles-at-the-ends-of-the-lines-instead-of-a-legend)
- [Draw a line of a hundred thousand points with the decimator](#draw-a-line-of-a-hundred-thousand-points-with-the-decimator)
- [Plot a function or a parametric curve](#plot-a-function-or-a-parametric-curve)
- [Colour a line above and below a limit](#colour-a-line-above-and-below-a-limit)
- [Mark parts of a line as extrapolated](#mark-parts-of-a-line-as-extrapolated)
- [Draw a stair-step line](#draw-a-stair-step-line)
- [Draw a stem plot](#draw-a-stem-plot)
- [Fill the area under a line](#fill-the-area-under-a-line)
- [Fill the band between two lines](#fill-the-band-between-two-lines)
- [Stack areas](#stack-areas)
- [Fill an area in two colours above and below a limit](#fill-an-area-in-two-colours-above-and-below-a-limit)
- [Draw a scatter plot with marker types and sizes](#draw-a-scatter-plot-with-marker-types-and-sizes)
- [Make a bubble chart with per-point sizes](#make-a-bubble-chart-with-per-point-sizes)
- [Colour scatter points by a value through a colour axis](#colour-scatter-points-by-a-value-through-a-colour-axis)
- [Draw scatter points with x and y error bars](#draw-scatter-points-with-x-and-y-error-bars)

## Related blueprints

- [BLUEPRINTS-Plotter-GettingStarted.md](BLUEPRINTS-Plotter-GettingStarted.md) - the model, the canvas and the literal forms these series use
- [BLUEPRINTS-Plotter-Axes.md](BLUEPRINTS-Plotter-Axes.md) - the axes the series are drawn against
- [BLUEPRINTS-Plotter-BarPieAndStatisticalSeries.md](BLUEPRINTS-Plotter-BarPieAndStatisticalSeries.md) - bars, pies, box plots and histograms
- [BLUEPRINTS-Plotter-ColourAxesAndGridSeries.md](BLUEPRINTS-Plotter-ColourAxesAndGridSeries.md) - the colour axes and palettes a coloured scatter uses
- [BLUEPRINTS-Plotter-LegendsAnnotationsAndText.md](BLUEPRINTS-Plotter-LegendsAnnotationsAndText.md) - the legend that names the series
- [BLUEPRINTS-Plotter-LiveData.md](BLUEPRINTS-Plotter-LiveData.md) - line series fed by streaming data
- [BLUEPRINTS-NotYetCovered.md](BLUEPRINTS-NotYetCovered.md) - a colour cycle of your own and a category colour axis on a scatter series, which no sample shows yet

---

## Line series

### Draw a line series from data points

**Also seen in.** AGENT-README "THE LINE FAMILY"

**When you want this.** The everyday chart: values joined by a line, with a
title for the legend and the tracker.

**The shape.** `LineSeries { series: SeriesCommon { title, .. }, points, ..
}`: `points` is a `Vec<DataPoint>` you fill directly (there is no items-source
binding). The helper `pts` turns (x, y) pairs into points; the colour is left
automatic and comes from the model's colour cycle.

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/series_line.rs
const PLAIN_Y: [f64; 10] = [4.0, 7.0, 3.0, 8.0, 6.0, 9.0, 5.0, 7.0, 2.0, 6.0];
const SPLINE_Y: [f64; 8] = [0.0, 3.0, 1.0, 4.0, 2.0, 5.0, 1.0, 3.0];
const MARKER_TYPES: [MarkerType; 8] = [MarkerType::Circle, MarkerType::Square, MarkerType::Diamond, MarkerType::Triangle, MarkerType::Cross, MarkerType::Plus, MarkerType::Star, MarkerType::Custom];

fn xy(title: &str) -> PlotModel {
    let mut m = PlotModel { title: title.into(), ..Default::default() };
    m.axes.push(LinearAxis::new(AxisPosition::Bottom));
    m.axes.push(LinearAxis::new(AxisPosition::Left));
    m
}

fn padded(position: AxisPosition, minimum_padding: f64, maximum_padding: f64) -> LinearAxis {
    LinearAxis { axis: AxisCommon { position, minimum_padding, maximum_padding, ..Default::default() }, ..Default::default() }
}

fn titled(title: &str) -> SeriesCommon {
    SeriesCommon { title: title.into(), ..Default::default() }
}

fn outside_right() -> Legend {
    Legend::new(LegendPosition::RightTop, LegendPlacement::Outside)
}

fn line_plain() -> PlotModel {
    let mut m = xy("Line series");
    m.series.push(LineSeries { series: titled("Data"), points: pts((0..10).map(|i| (i as f64, PLAIN_Y[i]))), ..Default::default() });
    as_in_the_catalogue(m)
}
```

**Watch for.**
- Fill the series from your own data with a map:
  `data.iter().map(|d| DataPoint::new(d.t, d.v)).collect()`.
- `title` goes in `SeriesCommon`; on an existing series `s.title = ..` works
  through `Deref`.
- A line whose x values are sorted is culled to the visible x-window by binary
  search, so sort the points when you can.

### Let the colour cycle colour many series

**When you want this.** Many series without picking colours: each takes the
next colour of the model's `default_colors` cycle.

**The shape.** Leave `color` at its default (`PlotterColors::AUTOMATIC`). After
the colours run out the cycle goes round again, and a series whose line style
is left automatic takes the next style of `LineStyle::DEFAULT_CYCLE` each time
it does (dashed on the second round, dotted on the third, and so on). Read the
chosen colour with `actual_color()` after an update.

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/series_line.rs
fn line_colour_cycle() -> PlotModel {
    let mut m = xy("Default colour cycle");
    for k in 0..14 {
        m.series.push(LineSeries { series: titled(&format!("S{}", k + 1)), stroke_thickness: 3.0, points: pts((0..=20).map(|i| (i as f64, k as f64 + 0.4 * (i as f64 / 3.0 + k as f64).sin()))), ..Default::default() });
    }
    m.legends.push(outside_right());
    as_in_the_catalogue(m)
}
```

**Watch for.** Replace `model.default_colors` to give the whole model a palette
of your own.

### Choose a line style or a custom dash pattern

**When you want this.** Distinguish series without colour (print, colour-blind
readers), or match a house style of dashes.

**The shape.** `line_style` (Solid, Dash, Dot, DashDot, DashDashDot,
DashDotDot, DashDashDotDot, LongDash, LongDashDot, LongDashDotDot, None) or
`dashes: Some(vec![..])` in multiples of the stroke thickness.

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/series_line.rs
fn line_styles() -> PlotModel {
    let mut m = PlotModel { title: "Line styles".into(), ..Default::default() };
    m.axes.push(LinearAxis { axis: AxisCommon { position: AxisPosition::Bottom, minimum: 0.0, maximum: 10.0, ..Default::default() }, ..Default::default() });
    m.axes.push(LinearAxis { axis: AxisCommon { position: AxisPosition::Left, minimum: -1.0, maximum: 11.0, is_axis_visible: false, ..Default::default() }, ..Default::default() });
    let styles = [LineStyle::Solid, LineStyle::Dash, LineStyle::Dot, LineStyle::DashDot, LineStyle::DashDashDot, LineStyle::DashDotDot, LineStyle::DashDashDotDot, LineStyle::LongDash, LineStyle::LongDashDot, LineStyle::LongDashDotDot];
    for (k, style) in styles.iter().enumerate() {
        let y = 10.0 - k as f64;
        m.series.push(LineSeries { series: titled(&format!("{style:?}")), line_style: *style, stroke_thickness: 2.0, color: PlotterColors::BLACK, points: pts([(0.0, y), (10.0, y)]), ..Default::default() });
    }
    m.series.push(LineSeries { series: titled("Dashes [8,3,2,3]"), dashes: Some(vec![8.0, 3.0, 2.0, 3.0]), stroke_thickness: 2.0, color: PlotterColors::CRIMSON, points: pts([(0.0, -0.5), (10.0, -0.5)]), ..Default::default() });
    m.legends.push(outside_right());
    as_in_the_catalogue(m)
}
```

**Watch for.** `is_axis_visible: false` hides an axis that only sets the range
(here the y axis that spaces the sample lines).

### Set the stroke thickness and the line join

**When you want this.** Thick lines with sharp turns: mitred, rounded or
bevelled corners.

**The shape.** `stroke_thickness` (2 by default) and `line_join`
(`LineJoin::Miter | Round | Bevel`; Bevel by default).

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/series_line.rs
fn line_thickness_join() -> PlotModel {
    let mut m = PlotModel { title: "Stroke thickness and line join".into(), ..Default::default() };
    m.axes.push(padded(AxisPosition::Bottom, 0.05, 0.05));
    m.axes.push(padded(AxisPosition::Left, 0.1, 0.1));
    for (k, (join, width, title)) in [(LineJoin::Miter, 2.0, "Miter 2"), (LineJoin::Round, 6.0, "Round 6"), (LineJoin::Bevel, 10.0, "Bevel 10")].into_iter().enumerate() {
        m.series.push(LineSeries { series: titled(title), line_join: join, stroke_thickness: width, points: pts((0..=6).map(|i| (i as f64, 4.0 * k as f64 + if i % 2 == 0 { 0.0 } else { 2.0 }))), ..Default::default() });
    }
    m.legends.push(outside_right());
    as_in_the_catalogue(m)
}
```

### Mark the points of a line with markers, including a custom outline

**When you want this.** The data points themselves should be visible: circles,
squares, diamonds, triangles, crosses, or a shape of your own.

**The shape.** `marker_type` and `marker_size` on the series. `MarkerType::Custom`
draws `marker_outline`: points around (0, 0) in multiples of the marker size.
Cross, Plus and Star are stroke-only markers; give them a `marker_stroke` (or
leave it automatic: they are then drawn in the series colour).

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/series_line.rs
const MARKER_TYPES: [MarkerType; 8] = [MarkerType::Circle, MarkerType::Square, MarkerType::Diamond, MarkerType::Triangle, MarkerType::Cross, MarkerType::Plus, MarkerType::Star, MarkerType::Custom];
```

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/series_line.rs
fn marker_model(title: &str, stroked: bool) -> PlotModel {
    let mut m = xy(title);
    for (k, t) in MARKER_TYPES.iter().enumerate() {
        let mut s = LineSeries { series: titled(&format!("{t:?}")), marker_type: *t, marker_size: 6.0, points: pts((0..=10).map(|i| (i as f64, k as f64 + 0.3 * (i as f64).sin()))), ..Default::default() };
        if stroked {
            s.marker_stroke = PlotterColors::BLACK;
            s.marker_stroke_thickness = 1.5;
        }
        if *t == MarkerType::Custom {
            s.marker_outline = [(-1.0, 1.0), (1.0, 1.0), (1.0, -0.2), (0.0, -1.0), (-1.0, -0.2)].iter().map(|&(x, y)| ScreenPoint::new(x, y)).collect();
        }
        m.series.push(s);
    }
    m.legends.push(outside_right());
    as_in_the_catalogue(m)
}

fn line_markers() -> PlotModel {
    marker_model("Marker types", false)
}

fn line_markers_stroked() -> PlotModel {
    marker_model("Marker types, stroked", true)
}
```

**Watch for.** With the automatic `marker_stroke`, Cross, Plus and Star are
drawn in the series colour; the stroked variant sets a black stroke on every
marker. Set `marker_stroke` explicitly when the stroke should differ from the
line.

### Style markers, or draw markers with no line

**When you want this.** Hollow markers (white fill, coloured stroke), a darker
stroke around a filled marker, or a series of markers only.

**The shape.** `marker_fill`, `marker_stroke`, `marker_stroke_thickness`,
`marker_size`; `line_style: LineStyle::None` removes the line and keeps the
markers.

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/series_line.rs
fn line_marker_styling() -> PlotModel {
    let mut m = xy("Marker styling");
    let p = |f: fn(f64) -> f64| pts((0..=8).map(move |i| (i as f64, f(i as f64))));
    m.series.push(LineSeries {
        series: titled("Circle"),
        color: PlotterColors::STEEL_BLUE,
        marker_type: MarkerType::Circle,
        marker_size: 8.0,
        marker_fill: PlotterColors::WHITE,
        marker_stroke: PlotterColors::STEEL_BLUE,
        marker_stroke_thickness: 2.0,
        points: p(|i| 1.0 + (i / 2.0).sin()),
        ..Default::default()
    });
    m.series.push(LineSeries {
        series: titled("Square"),
        color: PlotterColors::DARK_ORANGE,
        marker_type: MarkerType::Square,
        marker_size: 5.0,
        marker_fill: PlotterColors::DARK_ORANGE,
        marker_stroke: PlotterColors::BLACK,
        marker_stroke_thickness: 1.0,
        points: p(|i| 3.0 + (i / 2.0).cos()),
        ..Default::default()
    });
    m.series.push(LineSeries { series: titled("Diamond, no line"), line_style: LineStyle::None, marker_type: MarkerType::Diamond, marker_size: 7.0, marker_fill: PlotterColors::SEA_GREEN, points: p(|i| 5.0 + 0.5 * i.sin()), ..Default::default() });
    m.legends.push(Legend::new(LegendPosition::TopLeft, LegendPlacement::Inside));
    as_in_the_catalogue(m)
}
```

**See also.** A `ScatterSeries` for many unconnected points (per-point sizes
and colour values): "Draw a scatter plot with marker types and sizes".

### Break a line at missing values, or bridge the gaps

**When you want this.** The data has holes (a sensor dropped out) and the line
must not pretend otherwise, or should show the gap as a faint dotted bridge.

**The shape.** A `DataPoint::UNDEFINED` (NaN) point breaks the line.
`broken_line_color` / `broken_line_style` / `broken_line_thickness` draw a
bridge across the gap (Undefined colour, the default, leaves a real gap).

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/series_line.rs
fn line_broken() -> PlotModel {
    let mut m = xy("Broken lines");
    let gap = |i: i32, f: fn(f64) -> f64| if [8, 9, 20].contains(&i) { DataPoint::UNDEFINED } else { DataPoint::new(i as f64, f(i as f64)) };
    m.series.push(LineSeries { series: titled("gaps"), marker_type: MarkerType::Circle, marker_size: 3.0, points: (0..=30).map(|i| gap(i, |x| (x / 4.0).sin() + 2.0)).collect(), ..Default::default() });
    m.series.push(LineSeries {
        series: titled("gaps bridged"),
        marker_type: MarkerType::Circle,
        marker_size: 3.0,
        broken_line_color: PlotterColors::GRAY,
        broken_line_style: LineStyle::Dot,
        broken_line_thickness: 1.0,
        points: (0..=30).map(|i| gap(i, |x| (x / 4.0).cos())).collect(),
        ..Default::default()
    });
    m.legends.push(Legend::new(LegendPosition::TopRight, LegendPlacement::Inside));
    as_in_the_catalogue(m)
}
```

### Smooth a line with a spline

**When you want this.** Coarse samples of a smooth quantity should be drawn as
a curve rather than a polyline.

**The shape.** `interpolation_algorithm: Option<InterpolationAlgorithmRef>`:
`InterpolationAlgorithms::canonical_spline()`, `catmull_rom_spline()`,
`uniform_catmull_rom_spline()`, `chordal_catmull_rom_spline()`, or
`Rc::new(CanonicalSpline::new(tension))`.

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/series_line.rs
fn line_smoothing() -> PlotModel {
    let mut m = xy("Smoothing");
    let algorithms: [(&str, Option<InterpolationAlgorithmRef>); 6] = [
        ("Raw", None),
        ("CanonicalSpline", Some(InterpolationAlgorithms::canonical_spline())),
        ("CatmullRomSpline", Some(InterpolationAlgorithms::catmull_rom_spline())),
        ("UniformCatmullRomSpline", Some(InterpolationAlgorithms::uniform_catmull_rom_spline())),
        ("ChordalCatmullRomSpline", Some(InterpolationAlgorithms::chordal_catmull_rom_spline())),
        ("CanonicalSpline(0.2)", Some(Rc::new(CanonicalSpline::new(0.2)))),
    ];
    for (k, (title, algorithm)) in algorithms.into_iter().enumerate() {
        m.series.push(LineSeries {
            series: titled(title),
            interpolation_algorithm: algorithm,
            marker_type: MarkerType::Circle,
            marker_size: 3.0,
            points: pts((0..8).map(|i| (i as f64, SPLINE_Y[i] + 6.0 * k as f64))),
            ..Default::default()
        });
    }
    m.legends.push(outside_right());
    as_in_the_catalogue(m)
}
```

### Label every point of a line

**When you want this.** A short series whose values should be readable without
the tracker.

**The shape.** `label_format_string` on the series, a composite format string:
`{0}` is x, `{1}` is y (also `{X}`, `{Y}`). Give the axes enough padding for the
labels above the top point.

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/series_line.rs
fn line_labels() -> PlotModel {
    let mut m = PlotModel { title: "Point labels".into(), ..Default::default() };
    m.axes.push(padded(AxisPosition::Bottom, 0.05, 0.05));
    m.axes.push(padded(AxisPosition::Left, 0.05, 0.1));
    m.series.push(LineSeries { label_format_string: "{1:0.0}".into(), marker_type: MarkerType::Circle, marker_size: 4.0, points: pts((0..10).map(|i| (i as f64, PLAIN_Y[i] / 2.0))), ..Default::default() });
    as_in_the_catalogue(m)
}
```

### Write series titles at the ends of the lines instead of a legend

**When you want this.** A few lines whose names should sit beside them (direct
labelling), with no legend box.

**The shape.** `line_legend_position: LineLegendPosition::End` (or `Start`) on
each series; give the x axis `maximum_padding` so the titles have room.

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/series_line.rs
fn line_legend_end() -> PlotModel {
    let mut m = PlotModel { title: "Line legend at the end".into(), ..Default::default() };
    m.axes.push(LinearAxis { axis: AxisCommon { position: AxisPosition::Bottom, maximum_padding: 0.15, ..Default::default() }, ..Default::default() });
    m.axes.push(LinearAxis::new(AxisPosition::Left));
    for (k, title) in ["first", "second", "third"].into_iter().enumerate() {
        m.series.push(LineSeries { series: titled(title), line_legend_position: LineLegendPosition::End, points: pts((0..=20).map(|i| (i as f64, (k as f64 + 1.0) * (i as f64).sqrt()))), ..Default::default() });
    }
    as_in_the_catalogue(m)
}
```

### Draw a line of a hundred thousand points with the decimator

**Also seen in.** `samples/PlotterDemo/frontend/src/pages/live/mod.rs`, `samples/PlotterDemo/frontend/src/pages/live/signals.rs`, `samples/PlotterDemo/frontend/src/pages/live/bench.rs` (the live page's streaming series)

**When you want this.** A long recording (100 000 samples and more) drawn as one
line without drawing every segment.

**The shape.** `decimator: Some(Rc::new(Decimator::decimate))`: one segment
per pixel column. A thin stroke and no markers suit it.

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/series_line.rs
fn line_decimator() -> PlotModel {
    let mut m = xy("Decimator");
    m.subtitle = "100 000 points".into();
    let mut rng = Lcg(7);
    let points = (0..100_000)
        .map(|i| {
            let x = 0.001 * i as f64;
            DataPoint::new(x, x.sin() + 0.3 * (37.0 * x).sin() + 0.1 * rng.n())
        })
        .collect();
    m.series.push(LineSeries { decimator: Some(Rc::new(Decimator::decimate)), stroke_thickness: 1.0, points, ..Default::default() });
    as_in_the_catalogue(m)
}
```

**Watch for.** Keep the x values sorted: the visible window is then found by
binary search as well.

## The line family

### Plot a function or a parametric curve

**When you want this.** A curve given by a formula rather than by data:
y = f(x), or (x(t), y(t)).

**The shape.** `FunctionSeries::new(f, x0, x1, dx, title)` samples a function;
`with_count(f, x0, x1, n, title)` samples by count; `parametric(fx, fy, t0, t1,
dt, title)` and `parametric_with_count(..)` sample a parametric curve.

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/series_line_family.rs
fn function_series() -> PlotModel {
    let mut m = xy("Function series", &[]);
    m.series.push(FunctionSeries::new(f64::sin, -10.0, 10.0, 0.05, "sin(x)"));
    let mut cos = FunctionSeries::new(f64::cos, -10.0, 10.0, 0.05, "cos(x)");
    cos.color = PlotterColors::INDIAN_RED;
    cos.line_style = LineStyle::Dash;
    m.series.push(cos);
    m.series.push(FunctionSeries::parametric_with_count(|t| 3.0 * t.cos(), |t| 3.0 * t.sin(), 0.0, 2.0 * std::f64::consts::PI, 200, "circle r=3"));
    m.legends.push(Legend::new(LegendPosition::RightTop, LegendPlacement::Outside));
    as_in_the_catalogue(m)
}
```

**Watch for.** The function runs while the model is drawn: it must not borrow
its own model through the `SharedPlotModel` (use `try_read` there).

### Colour a line above and below a limit

**When you want this.** Show at a glance where a signal is above or below a
threshold (two colours), or inside a band (three colours).

**The shape.** `TwoColorLineSeries` (holds `line: LineSeries`): `limit`, `color`
above, `color2` below, `line_style2`. `ThreeColorLineSeries`: `limit_lo`,
`limit_hi`, `color_lo`, `color_hi`, `color` between, `line_style_lo` /
`line_style_hi`. Both reach the line's members through `Deref`, so the short
constructor plus field assignments is the easy route.

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/series_line_family.rs
/// A model with a title, a Bottom and a Left linear axis; the Left one with extra gridlines.
fn xy(title: &str, extra_y: &[f64]) -> PlotModel {
    let mut m = PlotModel { title: title.into(), ..Default::default() };
    m.axes.push(LinearAxis::new(AxisPosition::Bottom));
    let mut y = LinearAxis::new(AxisPosition::Left);
    y.extra_gridlines = extra_y.to_vec();
    m.axes.push(y);
    m
}

/// `for i in 0..=n: x = step*i; y = f(x)`.
fn sampled(n: usize, step: f64, f: impl Fn(f64) -> f64) -> Vec<DataPoint> {
    (0..=n)
        .map(|i| {
            let x = step * i as f64;
            DataPoint::new(x, f(x))
        })
        .collect()
}
```

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/series_line_family.rs
fn twocolor_line() -> PlotModel {
    let mut m = xy("Two-colour line", &[0.0]);
    let mut s = TwoColorLineSeries::from_points(sampled(100, 0.1, |x| x.sin() + 0.3 * (3.0 * x).sin()));
    s.limit = 0.0;
    s.color = PlotterColors::RED;
    s.color2 = PlotterColors::BLUE;
    s.line_style2 = LineStyle::Dash;
    s.stroke_thickness = 2.0;
    m.series.push(s);
    as_in_the_catalogue(m)
}
```

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/series_line_family.rs
fn threecolor_line() -> PlotModel {
    let mut m = xy("Three-colour line", &[-0.5, 0.5]);
    let mut s = ThreeColorLineSeries::from_points(sampled(100, 0.1, f64::sin));
    s.limit_lo = -0.5;
    s.limit_hi = 0.5;
    s.color_lo = PlotterColors::BLUE;
    s.color_hi = PlotterColors::RED;
    s.color = PlotterColors::BLACK;
    s.line_style_lo = LineStyle::Dot;
    s.stroke_thickness = 2.0;
    m.series.push(s);
    as_in_the_catalogue(m)
}
```

**Watch for.** A struct literal of a composed series nests one level more
(`TwoColorLineSeries { line: LineSeries { points, .. }, limit, .. }`); the
`from_points` constructor avoids it.

### Mark parts of a line as extrapolated

**When you want this.** A fitted curve drawn beyond the measured range, with
the extrapolated stretches dashed and grey.

**The shape.** `ExtrapolationLineSeries`: `intervals: Vec<DataRange>` (where
the line is extrapolated), `extrapolation_color`, `extrapolation_line_style`
(also `extrapolation_dashes` and `ignore_extraplotation_for_scaling` - mind the
spelling of that field).

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/series_line_family.rs
fn extrapolation_line() -> PlotModel {
    let mut m = xy("Extrapolation intervals", &[]);
    let mut s = ExtrapolationLineSeries::from_points(sampled(100, 0.1, |x| 0.1 * x * x - x + 3.0));
    s.color = PlotterColors::BLACK;
    s.extrapolation_color = PlotterColors::GRAY;
    s.extrapolation_line_style = LineStyle::Dash;
    s.stroke_thickness = 2.0;
    s.intervals = vec![DataRange::new(0.0, 2.0), DataRange::new(8.0, 10.0)];
    m.series.push(s);
    as_in_the_catalogue(m)
}
```

### Draw a stair-step line

**When you want this.** Values that hold until the next change (prices, states,
a sampled-and-held signal).

**The shape.** `StairStepSeries::from_points(..)`; `vertical_stroke_thickness`
and `vertical_line_style` style the risers separately.

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/series_line_family.rs
/// The stair-step models' points.
fn steps() -> Vec<DataPoint> {
    super::pts([(0.0, 1.0), (1.0, 3.0), (2.0, 2.0), (3.0, 5.0), (4.0, 4.0), (5.0, 6.0), (6.0, 3.0), (7.0, 4.0)])
}
```

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/series_line_family.rs
fn stairstep() -> PlotModel {
    let mut m = xy("Stair step", &[]);
    let mut s = StairStepSeries::from_points(steps());
    s.marker_type = MarkerType::Circle;
    s.marker_size = 3.0;
    m.series.push(s);
    as_in_the_catalogue(m)
}
```

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/series_line_family.rs
fn stairstep_styled() -> PlotModel {
    let mut m = xy("Stair step, styled verticals", &[]);
    let mut s = StairStepSeries::from_points(steps());
    s.color = PlotterColors::STEEL_BLUE;
    s.stroke_thickness = 3.0;
    s.vertical_stroke_thickness = 1.0;
    s.vertical_line_style = LineStyle::Dot;
    m.series.push(s);
    as_in_the_catalogue(m)
}
```

### Draw a stem plot

**When you want this.** Discrete samples (a sampled signal, an impulse
response) as stems from a base line.

**The shape.** `StemSeries::from_points(..)` with `base` (0 by default) and
markers at the tips.

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/series_line_family.rs
fn stem() -> PlotModel {
    let mut m = xy("Stem", &[0.0]);
    let mut s = StemSeries::from_points((0..=30).map(|i| {
        let i = i as f64;
        DataPoint::new(i, (-i / 10.0).exp() * (i / 2.0).cos())
    }));
    s.base = 0.0;
    s.marker_type = MarkerType::Circle;
    s.marker_size = 4.0;
    s.color = PlotterColors::TEAL;
    m.series.push(s);
    as_in_the_catalogue(m)
}
```

## Area series

### Fill the area under a line

**When you want this.** Emphasise a quantity's size (volume, load) by filling
down to a baseline, with or without markers.

**The shape.** `AreaSeries` has the line's members plus `constant_y2` (the
baseline, 0 by default), `fill` (automatic: the line colour at alpha 100) and
`color2`.

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/series_area.rs
const A: [f64; 8] = [2.0, 3.0, 4.0, 3.0, 5.0, 6.0, 5.0, 7.0];
const B: [f64; 8] = [1.0, 2.0, 2.0, 3.0, 2.0, 3.0, 4.0, 3.0];
const C: [f64; 8] = [3.0, 2.0, 3.0, 4.0, 4.0, 3.0, 2.0, 3.0];

fn xy(title: &str) -> PlotModel {
    let mut m = PlotModel { title: title.into(), ..Default::default() };
    m.axes.push(LinearAxis::new(AxisPosition::Bottom));
    m.axes.push(LinearAxis::new(AxisPosition::Left));
    m
}

fn titled(title: &str) -> SeriesCommon {
    SeriesCommon { title: title.into(), ..Default::default() }
}

fn column(f: impl Fn(usize) -> f64) -> Vec<codebrix_plotter::DataPoint> {
    pts((0..8).map(|i| (i as f64, f(i))))
}

fn area_plain() -> PlotModel {
    let mut m = xy("Area series");
    m.series.push(AreaSeries { series: titled("area"), points: column(|i| A[i]), ..Default::default() });
    as_in_the_catalogue(m)
}
```

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/series_area.rs
fn area_markers() -> PlotModel {
    let mut m = xy("Area with markers");
    m.series.push(AreaSeries {
        marker_type: MarkerType::Circle,
        marker_size: 4.0,
        stroke_thickness: 2.0,
        color: PlotterColors::STEEL_BLUE,
        fill: PlotterColor::from_argb(64, 70, 130, 180),
        points: column(|i| C[i]),
        ..Default::default()
    });
    as_in_the_catalogue(m)
}
```

**Watch for.** A translucent fill blends in linear light on the canvas (and in
the PNG output), so it looks paler than the same colour blended in sRGB values;
give it more alpha, or use an opaque lighter colour, where it matters.

### Fill the band between two lines

**When you want this.** A range or confidence band: minimum and maximum, or an
upper and lower bound.

**The shape.** `points` is the upper line and `points2` the lower; `color`
and `color2` stroke them, `fill` fills between.

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/series_area.rs
fn area_between() -> PlotModel {
    let mut m = xy("Area between two lines");
    let x = |i: i32| 0.25 * i as f64;
    m.series.push(AreaSeries {
        series: titled("band"),
        color: PlotterColors::STEEL_BLUE,
        color2: PlotterColors::DARK_ORANGE,
        fill: PlotterColor::from_argb(80, 70, 130, 180),
        points: pts((0..=40).map(|i| (x(i), x(i).sin() + 1.5))),
        points2: pts((0..=40).map(|i| (x(i), x(i).sin() - 0.5 + 0.1 * x(i)))),
        ..Default::default()
    });
    as_in_the_catalogue(m)
}
```

### Stack areas

**When you want this.** Parts of a total over time, each band on top of the
previous one.

**The shape.** There is no stacking flag on `AreaSeries`: each series fills
between the running total so far (`points2`) and the running total including
itself (`points`). Start the value axis at the data (`minimum_padding: 0.0`).

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/series_area.rs
const A: [f64; 8] = [2.0, 3.0, 4.0, 3.0, 5.0, 6.0, 5.0, 7.0];
const B: [f64; 8] = [1.0, 2.0, 2.0, 3.0, 2.0, 3.0, 4.0, 3.0];
const C: [f64; 8] = [3.0, 2.0, 3.0, 4.0, 4.0, 3.0, 2.0, 3.0];
```

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/series_area.rs
fn area_stacked() -> PlotModel {
    let mut m = PlotModel { title: "Stacked areas".into(), ..Default::default() };
    m.axes.push(LinearAxis::new(AxisPosition::Bottom));
    m.axes.push(LinearAxis { axis: AxisCommon { position: AxisPosition::Left, minimum_padding: 0.0, ..Default::default() }, ..Default::default() });
    m.series.push(AreaSeries { series: titled("A"), points: column(|i| A[i]), points2: column(|_| 0.0), ..Default::default() });
    m.series.push(AreaSeries { series: titled("A+B"), points: column(|i| A[i] + B[i]), points2: column(|i| A[i]), ..Default::default() });
    m.series.push(AreaSeries { series: titled("A+B+C"), points: column(|i| A[i] + B[i] + C[i]), points2: column(|i| A[i] + B[i]), ..Default::default() });
    m.legends.push(Legend::new(LegendPosition::TopLeft, LegendPlacement::Inside));
    as_in_the_catalogue(m)
}
```

### Fill an area in two colours above and below a limit

**When you want this.** Surplus and deficit as filled areas around a limit.

**The shape.** `TwoColorAreaSeries` (holds `area: AreaSeries`): `limit`,
`color` / `fill` above, `color2` / `fill2` below.

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/series_line_family.rs
fn twocolor_area() -> PlotModel {
    let mut m = xy("Two-colour area", &[]);
    let mut s = TwoColorAreaSeries::from_points(sampled(100, 0.1, |x| x.sin() * (-x / 10.0).exp()));
    s.limit = 0.0;
    s.color = PlotterColors::TOMATO;
    s.color2 = PlotterColors::LIGHT_BLUE;
    s.fill = PlotterColor::from_argb(120, 255, 99, 71);
    s.fill2 = PlotterColor::from_argb(120, 173, 216, 230);
    m.series.push(s);
    as_in_the_catalogue(m)
}
```

## Scatter series

### Draw a scatter plot with marker types and sizes

**When you want this.** Unconnected points: measurements, samples, clusters.

**The shape.** `ScatterSeries { points: Vec<ScatterPoint>, marker_type,
marker_size, marker_stroke, .. }`. `ScatterPoint::new(x, y)` (with
`.with_size`, `.with_value`, `.with_tag`).

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/series_scatter.rs
fn xy(title: &str, padding: Option<f64>) -> PlotModel {
    let mut m = PlotModel { title: title.into(), ..Default::default() };
    for position in [AxisPosition::Bottom, AxisPosition::Left] {
        let mut a = LinearAxis { axis: AxisCommon { position, ..Default::default() }, ..Default::default() };
        if let Some(p) = padding {
            a.minimum_padding = p;
            a.maximum_padding = p;
        }
        m.axes.push(a);
    }
    m
}
```

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/series_scatter.rs
fn scatter_markers() -> PlotModel {
    let mut m = xy("Scatter marker types and sizes", None);
    let mut rng = Lcg(11);
    let types = [MarkerType::Circle, MarkerType::Square, MarkerType::Diamond, MarkerType::Triangle, MarkerType::Cross, MarkerType::Plus, MarkerType::Star];
    for (k, t) in types.iter().enumerate() {
        let points = (0..12)
            .map(|_| {
                let x = 10.0 * rng.u();
                let y = k as f64 + rng.u();
                ScatterPoint::new(x, y)
            })
            .collect();
        m.series.push(ScatterSeries {
            series: SeriesCommon { title: format!("{t:?}"), ..Default::default() },
            marker_type: *t,
            marker_size: 3.0 + k as f64,
            marker_stroke: PlotterColors::BLACK,
            marker_stroke_thickness: 1.0,
            points,
            ..Default::default()
        });
    }
    m.legends.push(Legend::new(LegendPosition::RightTop, LegendPlacement::Outside));
    as_in_the_catalogue(m)
}
```

**Watch for.** The scatter default marker is `Square` at size 5.
`bin_size > 0` draws one marker per screen cell for very many points.

### Make a bubble chart with per-point sizes

**When you want this.** Point size encodes a quantity (population, volume).

**The shape.** `ScatterPoint::new(x, y).with_size(s)` (NaN size = the series'
`marker_size`), a translucent `marker_fill` so overlaps show, a stroke, and
axis padding so the large bubbles are not cut.

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/series_scatter.rs
fn scatter_sized() -> PlotModel {
    let mut m = xy("Per-point marker size", Some(0.1));
    let mut rng = Lcg(31);
    let points = (0..30)
        .map(|_| {
            let x = 10.0 * rng.u();
            let y = 10.0 * rng.u();
            let size = 3.0 + 17.0 * rng.u();
            ScatterPoint::new(x, y).with_size(size)
        })
        .collect();
    m.series.push(ScatterSeries { marker_type: MarkerType::Circle, marker_fill: PlotterColor::from_argb(120, 70, 130, 180), marker_stroke: PlotterColors::STEEL_BLUE, marker_stroke_thickness: 1.0, points, ..Default::default() });
    as_in_the_catalogue(m)
}
```

### Colour scatter points by a value through a colour axis

**Also seen in.** `samples/PlotterDemo/frontend/src/pages/series_grid.rs` (heat maps, rectangles, vectors), `samples/PlotterDemo/frontend/src/pages/colour_axes.rs`

**When you want this.** A third quantity per point shown as colour, with a
colour bar for reading it.

**The shape.** A `LinearColorAxis::new(position, palette)` in the model's axes
(it draws its colour bar at its position). Each point carries a value
(`.with_value(v)`); the series names the colour axis by `color_axis_key` (or
takes the model's first colour axis).

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/series_scatter.rs
fn scatter_coloraxis() -> PlotModel {
    let mut m = xy("Scatter with a colour axis", None);
    let mut c = LinearColorAxis::new(AxisPosition::Right, PlotterPalettes::jet(64));
    c.key = "c".into();
    c.title = "value".into();
    m.axes.push(c);
    let mut rng = Lcg(21);
    let points = (0..200)
        .map(|_| {
            let x = 2.0 * rng.u() - 1.0;
            let y = 2.0 * rng.u() - 1.0;
            ScatterPoint::new(x, y).with_value(x * x + y * y)
        })
        .collect();
    m.series.push(ScatterSeries { marker_type: MarkerType::Circle, marker_size: 5.0, color_axis_key: "c".into(), points, ..Default::default() });
    as_in_the_catalogue(m)
}
```

**Watch for.** A colour axis is never an XY axis: it does not become the
default x or y axis.

**See also.** "Map values to colours with a linear colour axis, its range and
out-of-range colours" and "Colour points by explicit value ranges" in
BLUEPRINTS-Plotter-ColourAxesAndGridSeries.md.

### Draw scatter points with x and y error bars

**When you want this.** Measurements with uncertainty in both directions.

**The shape.** `ScatterErrorSeries` with `ScatterErrorPoint::new(x, y, ex,
ey)` (each error is the bar's WHOLE length), `error_bar_color`,
`error_bar_stroke_thickness`, `error_bar_stop_width`.

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/series_statistical.rs
fn scatter_error() -> PlotModel {
    let mut m = PlotModel { title: "Scatter with error bars".into(), ..Default::default() };
    for position in [AxisPosition::Bottom, AxisPosition::Left] {
        let mut a = LinearAxis::new(position);
        a.minimum_padding = 0.05;
        a.maximum_padding = 0.05;
        m.axes.push(a);
    }
    let mut rng = Lcg(61);
    let points = (0..15)
        .map(|i| {
            let x = i as f64 + 0.5 * rng.u();
            let y = 2.0 + 0.5 * i as f64 + rng.n();
            let ex = 0.1 + 0.3 * rng.u();
            let ey = 0.3 + rng.u();
            ScatterErrorPoint::new(x, y, ex, ey)
        })
        .collect();
    m.series.push(ScatterErrorSeries { marker_type: MarkerType::Circle, marker_size: 4.0, error_bar_color: PlotterColors::GRAY, error_bar_stroke_thickness: 1.0, error_bar_stop_width: 4.0, points, ..Default::default() });
    as_in_the_catalogue(m)
}
```
