# CodeBrix.WebPlatform.Plotter Blueprints: Axes

These recipes cover the axes of an XY plot: where they sit (top, right,
reversed, through the origin), the range and steps they show and how dense the
ticks are, sub-plots stacked on one side with start and end positions, and
several scales on one side in tiers. Then the lines an axis draws - major,
minor and extra gridlines, the axis line and its title, units in the title, and
axes drawn above the series - and the axis kinds beyond the linear one:
logarithmic, category, date and time-span axes, each with the way its data
values are made.

The last group is about tick labels: turned labels, .NET format strings
translated by the library, a closure of your own, powers of ten written with a
superscript, fractions of pi, and filters that hide some labels. Reach for this
file when the automatic axes are not what the reader needs, when one plot must
show two quantities side by side, or when the x values are dates, durations or
categories rather than plain numbers.

This file is one of the CodeBrix.WebPlatform.Plotter blueprints. The [index](BLUEPRINTS-Index.md)
lists every recipe across all of the blueprint files and explains the
conventions the code blocks follow.

## Recipes in this file

- [Put the axes on the top and the right](#put-the-axes-on-the-top-and-the-right)
- [Reverse an axis](#reverse-an-axis)
- [Fix an axis' range and its major and minor steps](#fix-an-axis-range-and-its-major-and-minor-steps)
- [Control how dense the ticks are](#control-how-dense-the-ticks-are)
- [Draw the axes through the origin](#draw-the-axes-through-the-origin)
- [Stack sub-plots on one side with start and end positions](#stack-sub-plots-on-one-side-with-start-and-end-positions)
- [Show two scales on one side with axis tiers](#show-two-scales-on-one-side-with-axis-tiers)
- [Style major and minor gridlines](#style-major-and-minor-gridlines)
- [Draw extra gridlines at chosen values](#draw-extra-gridlines-at-chosen-values)
- [Draw axes and gridlines above the series](#draw-axes-and-gridlines-above-the-series)
- [Place and style axis titles and axis lines](#place-and-style-axis-titles-and-axis-lines)
- [Put units in the axis titles](#put-units-in-the-axis-titles)
- [Plot on logarithmic axes](#plot-on-logarithmic-axes)
- [Label a category axis and draw columns on it](#label-a-category-axis-and-draw-columns-on-it)
- [Plot against dates and times](#plot-against-dates-and-times)
- [Plot against elapsed time with a time-span axis](#plot-against-elapsed-time-with-a-time-span-axis)
- [Turn axis labels](#turn-axis-labels)
- [Format axis labels with .NET format strings](#format-axis-labels-with-net-format-strings)
- [Format axis labels with a closure](#format-axis-labels-with-a-closure)
- [Write large values as powers of ten](#write-large-values-as-powers-of-ten)
- [Label an axis in fractions of pi](#label-an-axis-in-fractions-of-pi)
- [Hide some axis labels with filters](#hide-some-axis-labels-with-filters)

## Related blueprints

- [BLUEPRINTS-Plotter-GettingStarted.md](BLUEPRINTS-Plotter-GettingStarted.md) - the basic plot these axes belong to, and the literal forms the axis code uses
- [BLUEPRINTS-Plotter-LineAreaAndScatterSeries.md](BLUEPRINTS-Plotter-LineAreaAndScatterSeries.md) - the series drawn against these axes
- [BLUEPRINTS-Plotter-BarPieAndStatisticalSeries.md](BLUEPRINTS-Plotter-BarPieAndStatisticalSeries.md) - bar series on the category axis
- [BLUEPRINTS-Plotter-ColourAxesAndGridSeries.md](BLUEPRINTS-Plotter-ColourAxesAndGridSeries.md) - colour axes, which map values to colours instead of positions
- [BLUEPRINTS-Plotter-FinancialAndPolarPlots.md](BLUEPRINTS-Plotter-FinancialAndPolarPlots.md) - date axes under price panes, and the angle and magnitude axes of a polar plot
- [BLUEPRINTS-Plotter-AnimationAndInteraction.md](BLUEPRINTS-Plotter-AnimationAndInteraction.md) - how pan and zoom change an axis' view range
- [BLUEPRINTS-NotYetCovered.md](BLUEPRINTS-NotYetCovered.md) - zoom limits, per-axis pan and zoom switches and view ranges set from code, which no sample shows yet

---

## Placing axes and setting their range

### Put the axes on the top and the right

**When you want this.** The value scale belongs on the right (beside a table),
or the x axis on top (a timeline read downwards).

**The shape.** The position is the axis' `position`; the series still finds the
horizontal and vertical axis by orientation.

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/axes_linear.rs
fn linear_positions() -> PlotModel {
    let mut m = PlotModel { title: "Axes on top and right".into(), ..Default::default() };
    m.axes.push(titled(AxisPosition::Top, "Top axis"));
    m.axes.push(titled(AxisPosition::Right, "Right axis"));
    m.series.push(LineSeries::from_points(points(0..=100, |i| {
        let x = -5.0 + 0.1 * i as f64;
        (x, x.cos())
    })));
    as_in_the_catalogue(m)
}
```

### Reverse an axis

**When you want this.** Values should grow right-to-left (or downwards): depth,
a countdown, a reversed scale.

**The shape.** A reversed axis is `start_position: 1.0, end_position: 0.0`.
`is_reversed()` is a read-only getter, not a setting.

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/axes_linear.rs
fn linear_reversed() -> PlotModel {
    let mut m = PlotModel { title: "Reversed x axis".into(), subtitle: "StartPosition=1, EndPosition=0".into(), ..Default::default() };
    m.axes.push(axis(AxisPosition::Bottom, AxisCommon { start_position: 1.0, end_position: 0.0, title: "x (reversed)".into(), major_gridline_style: LineStyle::Solid, ..Default::default() }));
    m.axes.push(axis(AxisPosition::Left, AxisCommon { major_gridline_style: LineStyle::Solid, ..Default::default() }));
    let mut s = LineSeries::from_points(points(0..=20, |i| {
        let x = 0.5 * i as f64;
        (x, (-0.3 * x).exp())
    }));
    s.marker_type = MarkerType::Circle;
    m.series.push(s);
    as_in_the_catalogue(m)
}
```

### Fix an axis' range and its major and minor steps

**When you want this.** The automatic range and ticks are not what the reader
needs: a fixed 0..10 with a tick every 2, or a y range that does not jump as
data changes.

**The shape.** `minimum`, `maximum`, `major_step`, `minor_step` on the axis
(NaN, the default, means automatic). Tick sizes are `major_tick_size` and
`minor_tick_size`.

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/axes_linear.rs
fn linear_explicit_steps() -> PlotModel {
    let mut m = PlotModel { title: "Explicit range and steps".into(), ..Default::default() };
    m.axes.push(axis(
        AxisPosition::Bottom,
        AxisCommon { minimum: 0.0, maximum: 10.0, major_step: 2.0, minor_step: 0.5, major_gridline_style: LineStyle::Solid, minor_gridline_style: LineStyle::Dot, ..Default::default() },
    ));
    m.axes.push(axis(AxisPosition::Left, AxisCommon { minimum: -1.5, maximum: 1.5, major_step: 0.5, minor_step: 0.1, major_gridline_style: LineStyle::Solid, ..Default::default() }));
    m.series.push(LineSeries::from_points(points(0..=200, |i| {
        let x = 0.05 * i as f64;
        (x, x.sin())
    })));
    as_in_the_catalogue(m)
}
```

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/axis_extras.rs
fn axis_minor_steps() -> PlotModel {
    let mut m = titled("Minor steps");
    let mut x = LinearAxis::new(AxisPosition::Bottom);
    x.minimum = 0.0;
    x.maximum = 5.0;
    x.major_step = 1.0;
    x.minor_step = 0.25;
    x.minor_tick_size = 6.0;
    x.major_tick_size = 10.0;
    x.major_gridline_style = LineStyle::Solid;
    x.minor_gridline_style = LineStyle::Dot;
    m.axes.push(x);
    let mut y = LinearAxis::new(AxisPosition::Left);
    y.minimum = 0.0;
    y.maximum = 1.0;
    y.major_step = 0.2;
    y.minor_step = 0.05;
    y.minor_gridline_style = LineStyle::Dot;
    m.axes.push(y);
    m.series.push(line(50, 0.1, |x| x / 5.0));
    as_in_the_catalogue(m)
}
```

**Watch for.** A pan or zoom sets the axis' view range, which wins over
`minimum` / `maximum` until `reset()` (a double-click resets).

### Control how dense the ticks are

**When you want this.** The automatic tick spacing is too sparse or too dense
for the plot's size, but you still want automatic steps.

**The shape.** `interval_length` (screen units per major step, roughly; 60 by
default) and `maximum_major_interval_count` (a cap on the number of steps).

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/axis_extras.rs
fn axis_interval_length() -> PlotModel {
    let mut m = titled("Interval length and interval count");
    let mut x = LinearAxis::new(AxisPosition::Bottom);
    x.interval_length = 30.0;
    x.major_gridline_style = LineStyle::Dot;
    m.axes.push(x);
    let mut y = LinearAxis::new(AxisPosition::Left);
    y.maximum_major_interval_count = 3.0;
    y.major_gridline_style = LineStyle::Dot;
    m.axes.push(y);
    m.series.push(line(100, 0.1, |x| 10.0 * x.sin()));
    as_in_the_catalogue(m)
}
```

### Draw the axes through the origin

**When you want this.** A mathematical look: the axes cross at (0, 0) inside
the plot instead of sitting at its edges.

**The shape.** `position_at_zero_crossing = true` on both axes, a visible
`axisline_style`, `TickStyle::Crossing`, and no plot-area border.

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/axis_extras.rs
fn axis_zero_crossing() -> PlotModel {
    let mut m = titled("Axes at the zero crossing");
    m.plot_area_border_thickness = PlotterThickness::uniform(0.0);
    for position in [AxisPosition::Bottom, AxisPosition::Left] {
        let mut a = LinearAxis::new(position);
        a.position_at_zero_crossing = true;
        a.axisline_style = LineStyle::Solid;
        a.tick_style = TickStyle::Crossing;
        m.axes.push(a);
    }
    m.series.push(LineSeries::from_points((0..=100).map(|i| {
        let x = -2.0 + 0.04 * i as f64;
        DataPoint::new(x, x * x * x - 2.0 * x)
    })));
    as_in_the_catalogue(m)
}
```

### Stack sub-plots on one side with start and end positions

**Also seen in.** AGENT-README "STACKED SUB-PLOTS AND TIERS"

**When you want this.** Two related signals over the same x axis, each with its
own y scale, one above the other in one plot (and panning together in x).

**The shape.** Two left axes, each with a `key` and a fraction of the plot area
(`start_position` / `end_position`); each series names its axes by key
(`x_axis_key`, `y_axis_key`).

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/axes_linear.rs
fn linear_stacked_startend() -> PlotModel {
    let mut m = PlotModel { title: "Stacked sub-plots".into(), subtitle: "StartPosition / EndPosition".into(), ..Default::default() };
    m.axes.push(axis(AxisPosition::Bottom, AxisCommon { key: "x".into(), title: "x".into(), ..Default::default() }));
    m.axes.push(axis(AxisPosition::Left, AxisCommon { key: "upper".into(), start_position: 0.55, end_position: 1.0, title: "Upper".into(), major_gridline_style: LineStyle::Solid, ..Default::default() }));
    m.axes.push(axis(AxisPosition::Left, AxisCommon { key: "lower".into(), start_position: 0.0, end_position: 0.45, title: "Lower".into(), major_gridline_style: LineStyle::Solid, ..Default::default() }));
    for (title, key, f) in [("sin", "upper", f64::sin as fn(f64) -> f64), ("cos", "lower", f64::cos)] {
        let mut s = LineSeries::from_points(points(0..=100, |i| (0.1 * i as f64, f(0.1 * i as f64))));
        s.title = title.into();
        s.x_axis_key = "x".into();
        s.y_axis_key = key.into();
        m.series.push(s);
    }
    as_in_the_catalogue(m)
}
```

With `crop_gridlines` each pane's gridlines stay inside its own span:

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/axis_extras.rs
fn titled(title: &str) -> PlotModel {
    PlotModel { title: title.into(), ..Default::default() }
}

fn keyed(position: AxisPosition, key: &str) -> LinearAxis {
    LinearAxis { axis: AxisCommon { position, key: key.into(), ..Default::default() }, ..Default::default() }
}

/// `for i in 0..=n: x = step*i; y = f(x)` as a line series.
fn line(n: usize, step: f64, f: impl Fn(f64) -> f64) -> LineSeries {
    LineSeries::from_points((0..=n).map(|i| {
        let x = step * i as f64;
        DataPoint::new(x, f(x))
    }))
}

fn on_axes(mut s: LineSeries, x: &str, y: &str) -> LineSeries {
    s.x_axis_key = x.into();
    s.y_axis_key = y.into();
    s
}
```

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/axis_extras.rs
fn axis_crop_gridlines() -> PlotModel {
    let mut m = titled("Cropped gridlines");
    let mut x = keyed(AxisPosition::Bottom, "x");
    x.major_gridline_style = LineStyle::Solid;
    x.crop_gridlines = true;
    m.axes.push(x);
    for (key, start, end) in [("u", 0.55, 1.0), ("l", 0.0, 0.45)] {
        let mut a = keyed(AxisPosition::Left, key);
        a.start_position = start;
        a.end_position = end;
        a.major_gridline_style = LineStyle::Solid;
        a.crop_gridlines = true;
        m.axes.push(a);
    }
    m.series.push(on_axes(line(100, 0.1, f64::sin), "x", "u"));
    m.series.push(on_axes(line(100, 0.1, f64::cos), "x", "l"));
    as_in_the_catalogue(m)
}
```

**Watch for.** An empty key on a series means the default axis of that
orientation (the first one); with several vertical axes, key every series.

### Show two scales on one side with axis tiers

**When you want this.** The same quantity in two units (metres and feet), or
several axes on one side stacked outwards rather than sharing it.

**The shape.** Axes on the same `position` with different `position_tier`
(0 nearest the plot), spaced by the model's `axis_tier_distance`. Give both
explicit ranges that correspond, and point the series at one of them.

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/axes_linear.rs
fn linear_tiers() -> PlotModel {
    let mut m = PlotModel { title: "Axis tiers".into(), ..Default::default() };
    m.axes.push(axis(AxisPosition::Bottom, AxisCommon { key: "m".into(), position_tier: 0, minimum: 0.0, maximum: 10.0, title: "Distance".into(), unit: "m".into(), ..Default::default() }));
    m.axes.push(axis(AxisPosition::Bottom, AxisCommon { key: "ft".into(), position_tier: 1, minimum: 0.0, maximum: 32.808398950131235, title: "Distance".into(), unit: "ft".into(), ..Default::default() }));
    m.axes.push(axis(AxisPosition::Left, AxisCommon { key: "h".into(), title: "Height".into(), unit: "m".into(), ..Default::default() }));
    let mut s = LineSeries::from_points(points(0..=50, |i| {
        let x = 0.2 * i as f64;
        (x, x * (10.0 - x) / 2.0)
    }));
    s.x_axis_key = "m".into();
    s.y_axis_key = "h".into();
    m.series.push(s);
    as_in_the_catalogue(m)
}
```

The four tick styles, each on its own tier:

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/axis_extras.rs
fn axis_tick_styles() -> PlotModel {
    let mut m = titled("Tick styles");
    for (k, (style, name)) in [(TickStyle::Crossing, "Crossing"), (TickStyle::Inside, "Inside"), (TickStyle::Outside, "Outside"), (TickStyle::None, "None")].into_iter().enumerate() {
        let mut a = keyed(AxisPosition::Bottom, &format!("b{k}"));
        a.position_tier = k as i32;
        a.minimum = 0.0;
        a.maximum = 10.0;
        a.tick_style = style;
        a.major_tick_size = 8.0;
        a.minor_tick_size = 4.0;
        a.title = format!("TickStyle.{name}");
        m.axes.push(a);
    }
    m.axes.push(keyed(AxisPosition::Left, "y"));
    m.series.push(on_axes(line(10, 1.0, |x| x), "b0", "y"));
    as_in_the_catalogue(m)
}
```

**Watch for.** Tiered axes are independent: nothing converts between them, so
keep their ranges in step yourself (here 10 m and 32.8 ft).

## Gridlines and axis lines

### Style major and minor gridlines

**When you want this.** Gridlines help read values; you want them on, dashed or
coloured, with fainter minor lines.

**The shape.** Gridlines are off by default (`LineStyle::None`). Set
`major_gridline_style` / `minor_gridline_style` on the axis, and optionally
their colour and thickness.

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/axes_linear.rs
fn linear_gridlines() -> PlotModel {
    let mut m = PlotModel { title: "Gridlines".into(), ..Default::default() };
    m.axes.push(axis(AxisPosition::Bottom, AxisCommon { major_gridline_style: LineStyle::Solid, minor_gridline_style: LineStyle::Dot, ..Default::default() }));
    m.axes.push(axis(
        AxisPosition::Left,
        AxisCommon {
            major_gridline_style: LineStyle::Dash,
            major_gridline_color: PlotterColors::STEEL_BLUE,
            major_gridline_thickness: 1.5,
            minor_gridline_style: LineStyle::Solid,
            minor_gridline_color: PlotterColor::from_argb(40, 0, 0, 0),
            ..Default::default()
        },
    ));
    m.series.push(LineSeries::from_points(points(0..=40, |i| {
        let x = 0.25 * i as f64;
        (x, x * x / 10.0)
    })));
    as_in_the_catalogue(m)
}
```

**Watch for.** The default gridline colours are translucent black (major
`#40000000`, minor `#20000000`); a translucent colour you choose blends in
linear light on the canvas, so it looks paler than the same colour blended in
sRGB values (AGENT-README "TRANSLUCENT COLOURS BLEND IN LINEAR LIGHT").

### Draw extra gridlines at chosen values

**When you want this.** A reference line at a threshold or at zero, styled
differently from the regular gridlines, without an annotation.

**The shape.** `extra_gridlines: Vec<f64>` on the axis, with
`extra_gridline_color`, `extra_gridline_style` (Solid by default) and
`extra_gridline_thickness`.

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/axis_extras.rs
fn axis_extra_gridlines() -> PlotModel {
    let mut m = titled("Extra gridlines");
    let mut x = LinearAxis::new(AxisPosition::Bottom);
    x.extra_gridlines = vec![2.5, 7.5];
    x.extra_gridline_color = PlotterColors::RED;
    x.extra_gridline_style = LineStyle::Dash;
    x.extra_gridline_thickness = 2.0;
    m.axes.push(x);
    let mut y = LinearAxis::new(AxisPosition::Left);
    y.extra_gridlines = vec![0.0];
    y.extra_gridline_color = PlotterColors::BLUE;
    m.axes.push(y);
    m.series.push(line(100, 0.1, f64::sin));
    as_in_the_catalogue(m)
}
```

**See also.** A `LineAnnotation` when the line needs a text label: see
"Draw horizontal, vertical and sloped reference lines" in
BLUEPRINTS-Plotter-LegendsAnnotationsAndText.md.

### Draw axes and gridlines above the series

**When you want this.** An opaque area or heat map would hide the gridlines;
draw them over it instead.

**The shape.** `layer = AxisLayer::AboveSeries` on the axes (the default is
`BelowSeries`), with a light translucent gridline colour.

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/axis_extras.rs
fn axis_layer_above() -> PlotModel {
    let mut m = titled("Axes above the series");
    for position in [AxisPosition::Bottom, AxisPosition::Left] {
        let mut a = LinearAxis::new(position);
        a.layer = AxisLayer::AboveSeries;
        a.major_gridline_style = LineStyle::Solid;
        a.major_gridline_color = PlotterColor::from_argb(120, 255, 255, 255);
        m.axes.push(a);
    }
    let mut area = AreaSeries::from_points((0..=100).map(|i| {
        let x = 0.1 * i as f64;
        DataPoint::new(x, 2.0 + x.sin())
    }));
    area.color = PlotterColors::STEEL_BLUE;
    area.fill = PlotterColors::STEEL_BLUE;
    m.series.push(area);
    as_in_the_catalogue(m)
}
```

### Place and style axis titles and axis lines

**When you want this.** The axis title belongs at one end rather than the
middle, larger and bold; the axis line itself should be drawn and coloured;
labels need more room.

**The shape.** `title_position` (0 start, 0.5 middle, 1 end),
`axis_title_distance`, `title_font_size`, `title_font_weight`, `title_color`;
`axisline_style` / `axisline_thickness` / `axisline_color`; `axis_distance`
(the gap from the plot area); `axis_tick_to_label_distance`.

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/axis_extras.rs
fn axis_title_axisline() -> PlotModel {
    let mut m = titled("Axis titles and axis lines");
    let mut x = LinearAxis::new(AxisPosition::Bottom);
    x.title = "title at start".into();
    x.title_position = 0.0;
    x.axis_title_distance = 10.0;
    x.title_font_size = 16.0;
    x.title_font_weight = 700.0;
    x.title_color = PlotterColors::DARK_RED;
    x.axisline_style = LineStyle::Solid;
    x.axisline_thickness = 2.0;
    x.axisline_color = PlotterColors::NAVY;
    x.axis_distance = 10.0;
    m.axes.push(x);
    let mut y = LinearAxis::new(AxisPosition::Left);
    y.title = "title at end".into();
    y.title_position = 1.0;
    y.axis_title_distance = 20.0;
    y.axisline_style = LineStyle::Solid;
    y.axisline_thickness = 2.0;
    y.axisline_color = PlotterColors::NAVY;
    y.axis_tick_to_label_distance = 10.0;
    m.axes.push(y);
    m.series.push(line(10, 1.0, f64::sqrt));
    as_in_the_catalogue(m)
}
```

### Put units in the axis titles

**When you want this.** Axis titles like "Speed [m/s]" without formatting the
string yourself.

**The shape.** `title` and `unit` on the axis; `title_format_string` (default
`"{0} [{1}]"`) joins them.

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/axes_linear.rs
fn linear_units() -> PlotModel {
    let mut m = PlotModel { title: "Axis units".into(), ..Default::default() };
    m.axes.push(axis(AxisPosition::Bottom, AxisCommon { title: "Time".into(), unit: "s".into(), ..Default::default() }));
    m.axes.push(axis(AxisPosition::Left, AxisCommon { title: "Speed".into(), unit: "m/s".into(), ..Default::default() }));
    m.series.push(LineSeries::from_points(points(0..=60, |i| (i as f64, 30.0 * (1.0 - (-(i as f64) / 15.0).exp())))));
    as_in_the_catalogue(m)
}
```

**Watch for.** Titles, units and labels are drawn as math text, so `x^{2}` or
`H_{2}O` in a title draws a superscript or subscript.

## Axis kinds

### Plot on logarithmic axes

**Also seen in.** AGENT-README "AXES" (LogarithmicAxis)

**When you want this.** Data spanning orders of magnitude: exponential growth,
power laws (log-log), frequencies; or a base-2 scale.

**The shape.** `LogarithmicAxis::new(position)` (base 10) or
`LogarithmicAxis::with_base(position, 2.0)`; same gridline and title members as
any axis. Minor gridlines mark the values between the powers.

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/axes_log.rs
fn log_axis(position: AxisPosition, title: &str, minor: LineStyle) -> LogarithmicAxis {
    let mut a = LogarithmicAxis::new(position);
    a.title = title.into();
    a.major_gridline_style = LineStyle::Solid;
    a.minor_gridline_style = minor;
    a
}

fn log_y() -> PlotModel {
    let mut m = PlotModel { title: "Logarithmic y axis".into(), ..Default::default() };
    m.axes.push(LinearAxis { axis: AxisCommon { position: AxisPosition::Bottom, title: "x".into(), ..Default::default() }, ..Default::default() });
    m.axes.push(log_axis(AxisPosition::Left, "10^x", LineStyle::Dot));
    m.series.push(LineSeries::from_points((0..=50).map(|i| {
        let x = 0.1 * i as f64;
        DataPoint::new(x, 10f64.powf(x))
    })));
    as_in_the_catalogue(m)
}

fn log_log() -> PlotModel {
    let mut m = PlotModel { title: "Log-log".into(), ..Default::default() };
    m.axes.push(log_axis(AxisPosition::Bottom, "x", LineStyle::Dot));
    m.axes.push(log_axis(AxisPosition::Left, "y", LineStyle::Dot));
    let xs: Vec<f64> = (0..=40).map(|i| 10f64.powf(-1.0 + 0.1 * i as f64)).collect();
    let mut a = LineSeries::from_points(xs.iter().map(|&x| DataPoint::new(x, 5.0 * x.powf(-0.5))));
    a.title = "5 x^-0.5".into();
    let mut b = LineSeries::from_points(xs.iter().map(|&x| DataPoint::new(x, 0.01 * x * x)));
    b.title = "0.01 x^2".into();
    m.series.push(a);
    m.series.push(b);
    as_in_the_catalogue(m)
}

fn log_base2() -> PlotModel {
    let mut m = PlotModel { title: "Base 2".into(), ..Default::default() };
    m.axes.push(LinearAxis::new(AxisPosition::Bottom));
    let mut y = LogarithmicAxis::with_base(AxisPosition::Left, 2.0);
    y.major_gridline_style = LineStyle::Solid;
    m.axes.push(y);
    let mut s = LineSeries::from_points((0..=10).map(|i| DataPoint::new(i as f64, 2f64.powi(i))));
    s.marker_type = MarkerType::Circle;
    m.series.push(s);
    as_in_the_catalogue(m)
}
```

**Watch for.** Values of zero or below are not valid on a logarithmic axis
(`is_valid_value`); keep the data positive.

### Label a category axis and draw columns on it

**Also seen in.** `samples/PlotterDemo/frontend/src/pages/series_bar.rs` and `samples/PlotterDemo/frontend/src/pages/series_bar_family.rs` (reuse `columns` and `value_axis`)

**When you want this.** Discrete categories (months, regions) along an axis,
usually with bars or columns. Long labels may need to be turned, and the gap
between columns or the tick placement adjusted.

**The shape.** `CategoryAxis::with_labels(position, labels)`. A `BarSeries`'s x
axis is its VALUE axis and its y axis the CATEGORY axis: with the category axis
at the bottom the bars are drawn as columns. The helper keys both axes and
points every series at them.

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/axes_category.rs
//! Catalogue group `axes-category`: category axes (each with one column series: a bar series whose category axis is
//! horizontal is drawn as columns).
```

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/axes_category.rs
/// A model with a category axis "c" at the bottom and a value axis "v" on the left (minimum padding 0, maximum
/// padding 0.06), and the bar series on them - the shape the catalogue's column models share.
pub fn columns(title: &str, category: CategoryAxis, value: LinearAxis, series: Vec<BarSeries>) -> PlotModel {
    let mut m = PlotModel { title: title.into(), ..Default::default() };
    let mut category = category;
    category.key = "c".into();
    category.position = AxisPosition::Bottom;
    let mut value = value;
    value.key = "v".into();
    value.position = AxisPosition::Left;
    m.axes.push(category);
    m.axes.push(value);
    for mut s in series {
        s.x_axis_key = "v".into();
        s.y_axis_key = "c".into();
        m.series.push(s);
    }
    m
}

/// The catalogue's value axis of a column model: minimum padding 0, maximum padding 0.06.
pub fn value_axis() -> LinearAxis {
    LinearAxis { axis: AxisCommon { minimum_padding: 0.0, maximum_padding: 0.06, ..Default::default() }, ..Default::default() }
}

fn category_columns() -> PlotModel {
    let mut v = value_axis();
    v.absolute_minimum = 0.0;
    let c = CategoryAxis::with_labels(AxisPosition::Bottom, ["Jan", "Feb", "Mar", "Apr", "May", "Jun"]);
    as_in_the_catalogue(columns("Category axis", c, v, vec![BarSeries::from_values([12.0, 19.0, 7.0, 15.0, 22.0, 9.0])]))
}

fn category_angled_labels() -> PlotModel {
    let mut c = CategoryAxis::with_labels(AxisPosition::Bottom, ["Category alpha", "Category beta", "Category gamma", "Category delta", "Category epsilon"]);
    c.angle = -45.0;
    let s = BarSeries { fill_color: PlotterColors::STEEL_BLUE, ..BarSeries::from_values([5.0, 8.0, 3.0, 6.0, 9.0]) };
    as_in_the_catalogue(columns("Angled category labels", c, value_axis(), vec![s]))
}

fn category_gap_tick() -> PlotModel {
    let mut c = CategoryAxis::with_labels(AxisPosition::Bottom, ["A", "B", "C", "D"]);
    c.gap_width = 0.2;
    c.is_tick_centered = true;
    c.major_gridline_style = LineStyle::Solid;
    as_in_the_catalogue(columns("GapWidth 0.2, ticks centred", c, value_axis(), vec![BarSeries::from_values([4.0, 7.0, 5.0, 6.0])]))
}
```

**Watch for.**
- `absolute_minimum = 0.0` on the value axis stops a pan or zoom from showing
  below zero.
- `angle` turns the labels (degrees). A label turned by an angle that is not a
  quarter turn is drawn as outlines rather than coverage text (the renderer
  falls back by itself).
- `gap_width` is the gap between the bars of neighbouring categories, as a
  fraction of the bars' width (1 by default); `is_tick_centered` puts the major
  ticks and gridlines on the categories instead of between them.

### Plot against dates and times

**Also seen in.** `samples/PlotterDemo/frontend/src/pages/station.rs` (a rolling date/time window over readings from the backend), `samples/PlotterDemo/frontend/src/pages/series_financial.rs` (`DateTimeAxis::to_double`)

**When you want this.** Time-series data with calendar labels: daily, weekly,
monthly, yearly, or hours, minutes and seconds within a day.

**The shape.** `DateTimeAxis::with_interval(position, interval_type, format)`.
The axis plots DAY NUMBERS (days since 1899-12-30, fractions for the time of
day); `DateTimeAxis::create_data_point(date, y)` turns a `time` crate
`PrimitiveDateTime` into a `DataPoint`. An empty format takes the interval
type's default format; `DateTimeIntervalType::Auto` chooses everything.

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/axes_datetime.rs
//! Catalogue group `axes-datetime`: date/time axes. A date's data value is `DateTimeAxis::to_double(date)` (days since
//! 1899-12-30, the OLE Automation date); the dates are `time` crate values.

use std::f64::consts::PI;

use codebrix_plotter::axes::{AxisPosition, DateTimeAxis, DateTimeIntervalType, LinearAxis};
use codebrix_plotter::series::LineSeries;
use codebrix_plotter::{DataPoint, LineStyle, MarkerType, PlotModel};
use time::{Date, Duration, Month, PrimitiveDateTime, Time};
```

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/axes_datetime.rs
fn at(y: i32, m: u8, d: u8, h: u8, mi: u8, s: u8) -> PrimitiveDateTime {
    let month = Month::try_from(m).unwrap_or(Month::January);
    let date = Date::from_calendar_date(y, month, d).unwrap_or(Date::MIN);
    PrimitiveDateTime::new(date, Time::from_hms(h, mi, s).unwrap_or(Time::MIDNIGHT))
}

fn day(y: i32, m: u8, d: u8) -> PrimitiveDateTime {
    at(y, m, d, 0, 0, 0)
}

/// `t + k months`: calendar months, the same day of the month.
fn add_months(t: PrimitiveDateTime, k: i32) -> PrimitiveDateTime {
    let m0 = t.year() * 12 + t.month() as i32 - 1 + k;
    day(m0.div_euclid(12), (m0.rem_euclid(12) + 1) as u8, t.day())
}

/// The shape every model of the group shares: a date/time axis at the bottom (interval type, string format, angle,
/// solid major gridlines or none), a linear axis on the left, one line series (optionally with markers).
fn date_model(title: &str, interval: DateTimeIntervalType, format: &str, angle: f64, grid: bool, marker: Option<(MarkerType, f64)>, points: Vec<DataPoint>) -> PlotModel {
    let mut m = PlotModel { title: title.into(), ..Default::default() };
    let mut x = DateTimeAxis::with_interval(AxisPosition::Bottom, interval, format);
    if grid {
        x.major_gridline_style = LineStyle::Solid;
    }
    x.angle = angle;
    m.axes.push(x);
    m.axes.push(LinearAxis::new(AxisPosition::Left));
    let mut s = LineSeries::from_points(points);
    if let Some((marker_type, size)) = marker {
        s.marker_type = marker_type;
        s.marker_size = size;
    }
    m.series.push(s);
    as_in_the_catalogue(m)
}

fn point(t: PrimitiveDateTime, y: f64) -> DataPoint {
    DateTimeAxis::create_data_point(t, y)
}

fn datetime_days() -> PlotModel {
    let points = (0..30).map(|i| point(day(2026, 1, 1) + Duration::days(i), 10.0 + 3.0 * (i as f64 / 4.0).sin())).collect();
    date_model("Days", DateTimeIntervalType::Days, "MM-dd", 0.0, true, Some((MarkerType::Circle, 2.0)), points)
}

fn datetime_weeks() -> PlotModel {
    let points = (0..84).map(|i| point(day(2026, 2, 2) + Duration::days(i), i as f64 + 8.0 * (i as f64 / 3.0).sin())).collect();
    date_model("Weeks", DateTimeIntervalType::Weeks, "yyyy-MM-dd", 0.0, true, None, points)
}

fn datetime_months() -> PlotModel {
    let points = (0..24).map(|i| point(add_months(day(2025, 1, 1), i), 50.0 + 20.0 * (2.0 * PI * i as f64 / 12.0).sin())).collect();
    date_model("Months", DateTimeIntervalType::Months, "yyyy-MM", -45.0, true, Some((MarkerType::Square, 3.0)), points)
}
```

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/axes_datetime.rs
fn datetime_auto() -> PlotModel {
    let points = (0..=72).map(|i| point(day(2026, 6, 10) + Duration::hours(i), 20.0 + 5.0 * (2.0 * PI * i as f64 / 24.0).sin() + 0.05 * i as f64)).collect();
    date_model("Automatic interval and format", DateTimeIntervalType::Auto, "", 0.0, false, None, points)
}
```

**Watch for.**
- Format strings are the .NET date format strings ("yyyy-MM-dd", "MM-dd"),
  translated under the invariant culture; one it cannot translate is reported
  through `get_last_plot_error()`, not guessed.
- `time_zone` (a fixed `UtcOffset`) moves the labels, not the ticks.
- The `time` crate must be the platform's exact version in Cargo.toml.

### Plot against elapsed time with a time-span axis

**When you want this.** The x axis is a duration (elapsed minutes of a run,
seconds of a recording), not a calendar time.

**The shape.** `TimeSpanAxis::new(position)`; values are SECONDS, converted with
`TimeSpanAxis::to_double(Duration)`. `string_format` takes a .NET time-span
format.

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/axes_timespan.rs
//! Catalogue group `axes-timespan`: time span axes. A span's data value is `TimeSpanAxis::to_double(span)` (total
//! seconds).

use codebrix_plotter::axes::{AxisPosition, LinearAxis, TimeSpanAxis};
use codebrix_plotter::series::LineSeries;
use codebrix_plotter::{DataPoint, LineStyle, PlotModel};
use time::Duration;

use super::{as_in_the_catalogue, GalleryPage, PlotEntry};

/// The page.
pub const PAGE: GalleryPage = GalleryPage {
    slug: "axes-timespan",
    title: "Time span axes",
    description: "Time span axes: an explicit string format and the default one.",
    plots: &[
        PlotEntry { id: "timespan-format", description: "Two hours of elapsed time in seconds; string format \"h:mm\".", build: timespan_format },
        PlotEntry { id: "timespan-default", description: "90 seconds of data with the time span axis' default string format.", build: timespan_default },
    ],
};

fn timespan_format() -> PlotModel {
    let mut m = PlotModel { title: "Time span axis".into(), subtitle: "StringFormat h:mm".into(), ..Default::default() };
    let mut x = TimeSpanAxis::new(AxisPosition::Bottom);
    x.title = "Elapsed".into();
    x.string_format = "h:mm".into();
    x.major_gridline_style = LineStyle::Solid;
    m.axes.push(x);
    m.axes.push(LinearAxis::new(AxisPosition::Left));
    m.series.push(LineSeries::from_points((0..=120).map(|i| DataPoint::new(TimeSpanAxis::to_double(Duration::minutes(i)), (i as f64 / 10.0).sin()))));
    as_in_the_catalogue(m)
}

fn timespan_default() -> PlotModel {
    let mut m = PlotModel { title: "Time span axis (default format)".into(), ..Default::default() };
    m.axes.push(TimeSpanAxis::new(AxisPosition::Bottom));
    m.axes.push(LinearAxis::new(AxisPosition::Left));
    m.series.push(LineSeries::from_points((0..=90).map(|i| DataPoint::new(TimeSpanAxis::to_double(Duration::seconds(i)), (-(i as f64) / 40.0).exp() * (i as f64 / 4.0).cos()))));
    as_in_the_catalogue(m)
}
```

**Watch for.** In a time-span format string, `:` and `.` must be escaped; the
time-span axis escapes them itself, so "h:mm" works on the axis; in
`utilities::format_time_span` itself they must be escaped (`"hh\\:mm\\:ss"`
in Rust source).

## Tick labels

### Turn axis labels

**When you want this.** Long labels collide; turning them (90, 45, -30 degrees)
fits more.

**The shape.** `angle` on the axis (degrees).

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/axis_extras.rs
fn axis_label_angles() -> PlotModel {
    let mut m = titled("Label angles");
    let mut b = LinearAxis::new(AxisPosition::Bottom);
    b.angle = 90.0;
    b.title = "Angle 90".into();
    m.axes.push(b);
    let mut t = keyed(AxisPosition::Top, "top");
    t.angle = 45.0;
    t.title = "Angle 45".into();
    m.axes.push(t);
    let mut l = LinearAxis::new(AxisPosition::Left);
    l.angle = -30.0;
    l.title = "Angle -30".into();
    m.axes.push(l);
    m.series.push(LineSeries::from_points((0..=20).map(|i| DataPoint::new(1000.0 * i as f64, 50.0 * (i * i) as f64))));
    as_in_the_catalogue(m)
}
```

**Watch for.** Text turned by a non-quarter-turn angle falls back from coverage
text to outlines (by itself; the stats count it as a fallback).

### Format axis labels with .NET format strings

**Also seen in.** AGENT-README "FORMAT STRINGS"

**When you want this.** Thousands separators, fixed decimals, percentages or
scientific notation on the tick labels.

**The shape.** `string_format` on the axis ("N0", "0.00", "P0", "0.0E+0"),
translated by the library under the invariant culture.

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/axis_extras.rs
fn axis_string_formats() -> PlotModel {
    let mut m = titled("String formats");
    let mut x = keyed(AxisPosition::Bottom, "x");
    x.minimum = 0.0;
    x.maximum = 1_000_000.0;
    x.string_format = "N0".into();
    x.title = "N0".into();
    m.axes.push(x);
    for (k, (key, maximum, format)) in [("a", 1.0, "0.00"), ("b", 1.0, "P0"), ("c", 100_000.0, "0.0E+0")].into_iter().enumerate() {
        let mut a = keyed(AxisPosition::Left, key);
        a.position_tier = k as i32;
        a.minimum = 0.0;
        a.maximum = maximum;
        a.string_format = format.into();
        a.title = format.into();
        m.axes.push(a);
    }
    m.series.push(on_axes(LineSeries::from_points((0..=20).map(|i| DataPoint::new(50_000.0 * i as f64, (i as f64 / 20.0).powi(2)))), "x", "a"));
    as_in_the_catalogue(m)
}
```

**Watch for.** "C" (currency), "D", "X" and "B" are refused (an error through
`get_last_plot_error()`, the plot still drawn); there is no culture setting.

### Format axis labels with a closure

**When you want this.** Labels need a unit suffix or a conversion ("12 km",
"40%") that a format string cannot express.

**The shape.** `label_formatter: Option<Rc<dyn Fn(f64) -> String>>` on the
axis; it wins over `string_format`. `utilities::format_number` gives the same
number formatting as `string_format` inside the closure.

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/axis_extras.rs
fn axis_label_formatter() -> PlotModel {
    let mut m = titled("Label formatter");
    let mut x = LinearAxis::new(AxisPosition::Bottom);
    x.label_formatter = Some(Rc::new(|v: f64| format!("{} km", format_number(v, "0").unwrap_or_default())));
    m.axes.push(x);
    let mut y = LinearAxis::new(AxisPosition::Left);
    y.label_formatter = Some(Rc::new(|v: f64| format!("{}%", format_number(100.0 * v, "0").unwrap_or_default())));
    m.axes.push(y);
    m.series.push(line(40, 5.0, |x| 1.0 - (-x / 60.0).exp()));
    as_in_the_catalogue(m)
}
```

**Watch for.** The closure runs while the model is being drawn (mutably
borrowed). It must not reach its own model through the `SharedPlotModel` with
`read` / `update` (they panic); use `try_read` or capture what it needs by
value (AGENT-README "THE RULE FOR CLOSURES THAT TOUCH THEIR OWN MODEL").

### Write large values as powers of ten

**When you want this.** A y axis up to 5e7 reads better as 1·10^7 with a
superscript than as 50000000.

**The shape.** `use_super_exponential_format = true` (the exponent is drawn as
math text).

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/axis_extras.rs
fn axis_super_exponential() -> PlotModel {
    let mut m = titled("Super-exponential format");
    m.axes.push(LinearAxis::new(AxisPosition::Bottom));
    let mut y = LinearAxis::new(AxisPosition::Left);
    y.use_super_exponential_format = true;
    m.axes.push(y);
    m.series.push(LineSeries::from_points((0..=50).map(|i| DataPoint::new(i as f64, 20_000.0 * (i * i) as f64))));
    as_in_the_catalogue(m)
}
```

### Label an axis in fractions of pi

**When you want this.** Angles or phases: ticks at π/2, π, 3π/2 rather than
1.5708.

**The shape.** `format_as_fractions = true`, `fraction_unit = PI`,
`fraction_unit_symbol = "π"`, and a major step that is a simple fraction of the
unit.

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/axis_extras.rs
fn axis_fractions() -> PlotModel {
    let mut m = titled("Fractions of pi");
    let mut x = LinearAxis::new(AxisPosition::Bottom);
    x.minimum = 0.0;
    x.maximum = 2.0 * PI;
    x.major_step = PI / 2.0;
    x.minor_step = PI / 8.0;
    x.format_as_fractions = true;
    x.fraction_unit = PI;
    x.fraction_unit_symbol = "π".into();
    x.major_gridline_style = LineStyle::Dot;
    m.axes.push(x);
    m.axes.push(LinearAxis::new(AxisPosition::Left));
    m.series.push(LineSeries::from_points((0..=100).map(|i| {
        let x = 2.0 * PI * i as f64 / 100.0;
        DataPoint::new(x, x.sin())
    })));
    as_in_the_catalogue(m)
}
```

### Hide some axis labels with filters

**When you want this.** Labels outside a range should not show, or one value
(zero at the crossing) should have no label.

**The shape.** `filter_min_value` / `filter_max_value`, or `filter_function:
Option<Rc<dyn Fn(f64) -> bool>>` (true keeps the label).

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/axis_extras.rs
fn axis_filters() -> PlotModel {
    let mut m = titled("Axis filters");
    let mut x = LinearAxis::new(AxisPosition::Bottom);
    x.filter_min_value = 2.0;
    x.filter_max_value = 8.0;
    x.major_gridline_style = LineStyle::Dot;
    m.axes.push(x);
    let mut y = LinearAxis::new(AxisPosition::Left);
    y.filter_function = Some(Rc::new(|v: f64| v != 0.0));
    y.major_gridline_style = LineStyle::Dot;
    m.axes.push(y);
    m.series.push(line(100, 0.1, f64::sin));
    as_in_the_catalogue(m)
}
```
