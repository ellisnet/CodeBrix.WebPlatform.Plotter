# CodeBrix.WebPlatform.Plotter Blueprints: Financial and polar plots

These recipes cover two specialised kinds of plot. The financial series draw
open, high, low and close per period as high/low bars or candlesticks, put a
volume pane under the price pane on one shared date axis, and choose how buy
and sell volume are shown. The polar recipes draw directional and periodic
data: a full polar plot with angle and magnitude axes, a half circle, angles in
radians labelled in fractions of pi, and a polar plot that fills the whole plot
area with its centre moved. The last recipe uses the Cartesian plot type to
keep equal scales on x and y, so a circle stays round.

Reach for this file for trading-style charts, for wind roses, radar sweeps and
other data measured by angle, or whenever the plot's geometry must not be
stretched.

This file is one of the CodeBrix.WebPlatform.Plotter blueprints. The [index](BLUEPRINTS-Index.md)
lists every recipe across all of the blueprint files and explains the
conventions the code blocks follow.

## Recipes in this file

- [Draw high/low bars and candlesticks](#draw-highlow-bars-and-candlesticks)
- [Put a volume pane under a candlestick chart on a date axis](#put-a-volume-pane-under-a-candlestick-chart-on-a-date-axis)
- [Choose a volume style](#choose-a-volume-style)
- [Draw a polar plot](#draw-a-polar-plot)
- [Draw a half-circle polar plot](#draw-a-half-circle-polar-plot)
- [Measure polar angles in radians with fractions of pi](#measure-polar-angles-in-radians-with-fractions-of-pi)
- [Fill the whole plot area with a polar plot, or shift its centre](#fill-the-whole-plot-area-with-a-polar-plot-or-shift-its-centre)
- [Keep equal scales on x and y with PlotType::Cartesian](#keep-equal-scales-on-x-and-y-with-plottypecartesian)

## Related blueprints

- [BLUEPRINTS-Plotter-Axes.md](BLUEPRINTS-Plotter-Axes.md) - date axes and stacked panes, which the volume chart combines
- [BLUEPRINTS-Plotter-LineAreaAndScatterSeries.md](BLUEPRINTS-Plotter-LineAreaAndScatterSeries.md) - the line and scatter series a polar plot draws unchanged
- [BLUEPRINTS-Plotter-ColourAxesAndGridSeries.md](BLUEPRINTS-Plotter-ColourAxesAndGridSeries.md) - colour axes, heat maps and vector fields
- [BLUEPRINTS-Plotter-LiveData.md](BLUEPRINTS-Plotter-LiveData.md) - appending bars to a financial series as data arrives
- [BLUEPRINTS-Plotter-BackendDataEndToEnd.md](BLUEPRINTS-Plotter-BackendDataEndToEnd.md) - date-stamped readings brought from the backend into a plot
- [BLUEPRINTS-NotYetCovered.md](BLUEPRINTS-NotYetCovered.md) - the topics no sample shows yet, across every plot kind

---

## Financial series

### Draw high/low bars and candlesticks

**Also seen in.** AGENT-README "FINANCIAL"

**When you want this.** Open, high, low and close per period: OHLC bars or
candlesticks.

**The shape.** Both series take `HighLowItem::new(x, high, low, open, close)`.
`HighLowSeries`: `color`, `tick_length`. `CandleStickSeries`:
`increasing_color`, `decreasing_color`, `candle_width` (data units; 0 = 0.8 of
the smallest x step).

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/series_financial.rs
/// One bar of the walk.
struct Bar {
    open: f64,
    high: f64,
    low: f64,
    close: f64,
    buy: f64,
    sell: f64,
}

/// The catalogue's walk: 60 bars, the draws in the catalogue's order.
fn walk() -> Vec<Bar> {
    let mut rng = Lcg(51);
    let mut close = 100.0;
    (0..60)
        .map(|_| {
            let open = close;
            close = open + 2.0 * rng.n();
            let high = open.max(close) + rng.n().abs();
            let low = open.min(close) - rng.n().abs();
            let buy = 1000.0 + 500.0 * rng.u();
            let sell = 1000.0 + 500.0 * rng.u();
            Bar { open, high, low, close, buy, sell }
        })
        .collect()
}

fn high_low_items(x: impl Fn(usize) -> f64) -> Vec<HighLowItem> {
    walk().iter().enumerate().map(|(i, b)| HighLowItem::new(x(i), b.high, b.low, b.open, b.close)).collect()
}

fn volume_items(x: impl Fn(usize) -> f64) -> Vec<OhlcvItem> {
    walk().iter().enumerate().map(|(i, b)| OhlcvItem::new(x(i), b.open, b.high, b.low, b.close, b.buy, b.sell)).collect()
}

fn xy(title: &str) -> PlotModel {
    let mut m = PlotModel { title: title.into(), ..Default::default() };
    m.axes.push(LinearAxis::new(AxisPosition::Bottom));
    m.axes.push(LinearAxis::new(AxisPosition::Left));
    m
}
```

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/series_financial.rs
fn highlow() -> PlotModel {
    let mut m = xy("High / low");
    let mut s = HighLowSeries::from_items(high_low_items(|i| i as f64));
    s.color = PlotterColors::BLACK;
    s.tick_length = 4.0;
    m.series.push(s);
    as_in_the_catalogue(m)
}
```

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/series_financial.rs
fn candlestick() -> PlotModel {
    let mut m = xy("Candlesticks");
    let mut s = CandleStickSeries::from_items(high_low_items(|i| i as f64));
    s.increasing_color = PlotterColors::DARK_GREEN;
    s.decreasing_color = PlotterColors::RED;
    s.candle_width = 0.6;
    m.series.push(s);
    as_in_the_catalogue(m)
}
```

**Watch for.** Items sorted by x are culled to the visible window.

### Put a volume pane under a candlestick chart on a date axis

**When you want this.** The classic trading chart: price above, volume below,
sharing a date axis.

**The shape.** One date axis at the bottom (key "t"); two left axes as panes
(start/end positions, keys "price" and "volume"); a `CandleStickSeries` on the
price pane and a `VolumeSeries` (`OhlcvItem::new(x, open, high, low, close,
buy_volume, sell_volume)`) on the volume pane. The x values are day numbers from
`DateTimeAxis::to_double`.

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/series_financial.rs
/// A left axis with a key, a title and a start / end position (a pane).
fn pane(key: &str, start: f64, end: f64, title: &str) -> LinearAxis {
    let mut a = LinearAxis::new(AxisPosition::Left);
    a.key = key.into();
    a.start_position = start;
    a.end_position = end;
    a.title = title.into();
    a
}
```

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/series_financial.rs
fn candlestick_volume() -> PlotModel {
    let mut m = PlotModel { title: "OHLC with volume".into(), ..Default::default() };
    let mut t = DateTimeAxis::new(AxisPosition::Bottom);
    t.string_format = "MM-dd".into();
    t.key = "t".into();
    m.axes.push(t);
    m.axes.push(pane("price", 0.30, 1.0, "Price"));
    m.axes.push(pane("volume", 0.0, 0.25, "Volume"));
    // t(i) = ToDouble(date(2026,1,5) + i days).
    let start = PrimitiveDateTime::new(Date::from_calendar_date(2026, Month::January, 5).unwrap_or(Date::MIN), Time::MIDNIGHT);
    let t = move |i: usize| DateTimeAxis::to_double(start + Duration::days(i as i64));
    let mut c = CandleStickSeries::from_items(high_low_items(t));
    c.x_axis_key = "t".into();
    c.y_axis_key = "price".into();
    c.increasing_color = PlotterColors::DARK_GREEN;
    c.decreasing_color = PlotterColors::RED;
    m.series.push(c);
    let mut v = VolumeSeries::from_items(volume_items(t));
    v.x_axis_key = "t".into();
    v.y_axis_key = "volume".into();
    v.volume_style = VolumeStyle::PositiveNegative;
    m.series.push(v);
    as_in_the_catalogue(m)
}
```

**Watch for.** `VolumeSeries::append(item)` adds a bar when streaming; it
returns an error for an item out of x order.

**See also.** "Plot against dates and times" and "Stack sub-plots on one side
with start and end positions" in BLUEPRINTS-Plotter-Axes.md.

### Choose a volume style

**When you want this.** Buy and sell volume shown combined, stacked, or above
and below a centre line.

**The shape.** `volume_style`: `VolumeStyle::Combined`, `Stacked`,
`PositiveNegative` (or `None`); `positive_color`, `negative_color` and the
hollow flags style it.

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/series_financial.rs
fn volume_styles() -> PlotModel {
    let mut m = PlotModel { title: "Volume styles".into(), ..Default::default() };
    let mut x = LinearAxis::new(AxisPosition::Bottom);
    x.key = "x".into();
    m.axes.push(x);
    m.axes.push(pane("a", 0.68, 1.0, "Combined"));
    m.axes.push(pane("b", 0.34, 0.66, "Stacked"));
    m.axes.push(pane("c", 0.0, 0.32, "Pos/Neg"));
    for (key, style) in [("a", VolumeStyle::Combined), ("b", VolumeStyle::Stacked), ("c", VolumeStyle::PositiveNegative)] {
        let mut v = VolumeSeries::from_items(volume_items(|i| i as f64));
        v.x_axis_key = "x".into();
        v.y_axis_key = key.into();
        v.volume_style = style;
        m.series.push(v);
    }
    as_in_the_catalogue(m)
}
```

## Polar plots and plot types

### Draw a polar plot

**Also seen in.** AGENT-README "POLAR PLOTS"

**When you want this.** Directional or periodic data: a radar of angles, a
rose curve, a spiral, wind direction against speed.

**The shape.** `plot_type: PlotType::Polar`, an `AngleAxis` (range, start and
end angle, major step) and a `MagnitudeAxis`. A polar point is
`DataPoint(x = MAGNITUDE, y = ANGLE)` in the angle axis' units; line, area and
scatter series draw in a polar plot unchanged.

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/polar_plot_types.rs
//! Catalogue group `polar-and-plot-types`: polar plots (angle and magnitude axes, their full-plot-area variants) and
//! the plot types XY and Cartesian. A polar point is `DataPoint(x = magnitude, y = angle)`; the magnitude axis is
//! the series' x axis.
```

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/polar_plot_types.rs
/// A polar model with a title and a plot-area border thickness.
fn polar(title: &str, border: f64) -> PlotModel {
    PlotModel { title: title.into(), plot_type: PlotType::Polar, plot_area_border_thickness: PlotterThickness::uniform(border), ..Default::default() }
}

/// `r = amplitude * |cos(k * theta)|` for theta = 0..=360 degrees.
fn rose(amplitude: f64, k: f64) -> LineSeries {
    let mut s = LineSeries::from_points((0..=360).map(|i| DataPoint::new(amplitude * (k * i as f64 * PI / 180.0).cos().abs(), i as f64)));
    s.title = "rose".into();
    s
}

fn polar_basic() -> PlotModel {
    let mut m = polar("Polar", 0.0);
    let mut a = AngleAxis::with_range(0.0, 360.0, 0.0, 360.0, 30.0);
    a.minor_step = 10.0;
    a.major_gridline_style = LineStyle::Solid;
    a.minor_gridline_style = LineStyle::Dot;
    m.axes.push(a);
    let mut r = MagnitudeAxis::with_range(0.0, f64::NAN);
    r.major_gridline_style = LineStyle::Solid;
    r.minor_gridline_style = LineStyle::Dot;
    m.axes.push(r);
    let mut spiral = LineSeries::from_points((0..=360).map(|i| DataPoint::new(i as f64 / 90.0, i as f64)));
    spiral.title = "spiral".into();
    m.series.push(spiral);
    m.series.push(rose(3.0, 2.0));
    as_in_the_catalogue(m)
}
```

**Watch for.**
- `MagnitudeAxis::with_range(0.0, f64::NAN)`: NaN maximum = from the data.
- Pan and zoom are off on the polar axes by default; the full-plot-area
  magnitude axis pans.
- With no axes pushed, `update` creates a `MagnitudeAxis` and an `AngleAxis`
  for a polar model.

### Draw a half-circle polar plot

**When you want this.** Angles only over 0..180 (a gauge, a semicircular
sensor sweep).

**The shape.** `AngleAxis::with_range(min, max, start_angle, end_angle,
major_step)` with both the range and the drawn angles 0..180.

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/polar_plot_types.rs
fn polar_half() -> PlotModel {
    let mut m = polar("Half polar", 0.0);
    let mut a = AngleAxis::with_range(0.0, 180.0, 0.0, 180.0, 30.0);
    a.minor_step = 10.0;
    a.major_gridline_style = LineStyle::Solid;
    m.axes.push(a);
    let mut r = MagnitudeAxis::with_range(0.0, 10.0);
    r.major_gridline_style = LineStyle::Solid;
    m.axes.push(r);
    let mut rng = Lcg(81);
    let mut s = ScatterSeries::from_points((0..40).map(|_| {
        let r = 10.0 * rng.u();
        let theta = 180.0 * rng.u();
        ScatterPoint::new(r, theta)
    }));
    s.marker_type = MarkerType::Circle;
    s.marker_size = 4.0;
    m.series.push(s);
    as_in_the_catalogue(m)
}
```

### Measure polar angles in radians with fractions of pi

**When you want this.** The angle data is in radians and the labels should
read π/4, π/2 ...

**The shape.** `AngleAxis::with_range(0.0, 2π, 0.0, 360.0, π/4)`: the value
range in radians mapped onto 0..360 drawn degrees, with `format_as_fractions`,
`fraction_unit = PI`, `fraction_unit_symbol = "π"`. A parametric
`FunctionSeries` gives r = t, angle = t (an Archimedean spiral).

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/polar_plot_types.rs
fn polar_radians() -> PlotModel {
    let mut m = polar("Polar, radians", 0.0);
    let mut a = AngleAxis::with_range(0.0, 2.0 * PI, 0.0, 360.0, PI / 4.0);
    a.minor_step = PI / 16.0;
    a.major_gridline_style = LineStyle::Solid;
    a.minor_gridline_style = LineStyle::Dot;
    a.format_as_fractions = true;
    a.fraction_unit = PI;
    a.fraction_unit_symbol = "π".into();
    m.axes.push(a);
    let mut r = MagnitudeAxis::new();
    r.major_gridline_style = LineStyle::Solid;
    r.minor_gridline_style = LineStyle::Dot;
    m.axes.push(r);
    // FunctionSeries(fx = t -> t, fy = t -> t, t0 = 0, t1 = 6*pi, dt = 0.01): r = t, angle = t (no title).
    m.series.push(FunctionSeries::parametric(|t| t, |t| t, 0.0, 6.0 * PI, 0.01, ""));
    as_in_the_catalogue(m)
}
```

### Fill the whole plot area with a polar plot, or shift its centre

**When you want this.** A polar view zoomed into one part, with the centre
moved off the middle (or off the plot), filling the rectangle instead of a
circle inscribed in it.

**The shape.** `AngleAxisFullPlotArea` and `MagnitudeAxisFullPlotArea`
(`with_range` as the ordinary ones); `midshift_h` / `midshift_v` move the
centre (fractions).

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/polar_plot_types.rs
fn full(title: &str, shifted: bool) -> PlotModel {
    let mut m = polar(title, 1.0);
    let mut a = AngleAxisFullPlotArea::with_range(0.0, 360.0, 0.0, 360.0, 45.0);
    a.minor_step = 15.0;
    a.major_gridline_style = LineStyle::Solid;
    a.minor_gridline_style = LineStyle::Dot;
    m.axes.push(a);
    let mut r = MagnitudeAxisFullPlotArea::with_range(0.0, 5.0);
    r.major_gridline_style = LineStyle::Solid;
    if shifted {
        r.midshift_h = -0.6;
        r.midshift_v = 0.6;
    }
    m.axes.push(r);
    m.series.push(rose(5.0, 3.0));
    as_in_the_catalogue(m)
}

fn polar_fullplotarea() -> PlotModel {
    full("Polar, full plot area", false)
}

fn polar_fullplotarea_shifted() -> PlotModel {
    full("Polar, full plot area, shifted centre", true)
}
```

### Keep equal scales on x and y with PlotType::Cartesian

**When you want this.** Geometry must not stretch: a circle stays round, a map
keeps its proportions.

**The shape.** `plot_type: PlotType::Cartesian` gives the default axes the same
scale; the default `PlotType::XY` scales each axis independently.

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/polar_plot_types.rs
/// A circle and a square over two linear axes with dotted gridlines, in a plot of the given type.
fn shapes(title: &str, plot_type: PlotType) -> PlotModel {
    let mut m = PlotModel { title: title.into(), plot_type, ..Default::default() };
    for position in [AxisPosition::Bottom, AxisPosition::Left] {
        let mut a = LinearAxis::new(position);
        a.major_gridline_style = LineStyle::Dot;
        m.axes.push(a);
    }
    let mut circle = LineSeries::from_points((0..=100).map(|i| {
        let a = 2.0 * PI * i as f64 / 100.0;
        DataPoint::new(a.cos(), a.sin())
    }));
    circle.title = "circle".into();
    m.series.push(circle);
    let mut square = LineSeries::from_points(super::pts([(-0.5, -0.5), (0.5, -0.5), (0.5, 0.5), (-0.5, 0.5), (-0.5, -0.5)]));
    square.title = "square".into();
    m.series.push(square);
    as_in_the_catalogue(m)
}

fn plottype_cartesian() -> PlotModel {
    shapes("Cartesian (equal scales)", PlotType::Cartesian)
}

fn plottype_xy() -> PlotModel {
    shapes("XY (independent scales)", PlotType::XY)
}
```
