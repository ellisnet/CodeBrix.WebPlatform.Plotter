# CodeBrix.WebPlatform.Plotter Blueprints: Bar, pie and statistical series

These recipes cover the series that compare amounts rather than follow a curve.
The bar series is one transposable series - the position of its category axis
decides whether it draws columns or horizontal bars - and the recipes show it
plain, grouped, stacked in one or several stack groups, with negative values in
another colour, labelled, and growing up and down from a base value, plus bars
at numeric x positions. The rest of the bar family follows: error whiskers,
interval bars for a Gantt-like chart, a tornado chart and free rectangles on two
value axes.

Then come pies (exploded slices, inside and outside labels, a donut and a half
pie) and the statistical series: box plots, a histogram binned from raw samples
by the library's helpers, and histogram bins coloured by a rule. Reach for this
file when the data is a value per category, a share of a whole, or a
distribution.

This file is one of the CodeBrix.WebPlatform.Plotter blueprints. The [index](BLUEPRINTS-Index.md)
lists every recipe across all of the blueprint files and explains the
conventions the code blocks follow.

## Recipes in this file

- [Draw columns and horizontal bars](#draw-columns-and-horizontal-bars)
- [Group bar series side by side](#group-bar-series-side-by-side)
- [Stack bar series, in one or several stack groups](#stack-bar-series-in-one-or-several-stack-groups)
- [Colour negative bars differently](#colour-negative-bars-differently)
- [Label bars inside, outside, in the middle or at the base](#label-bars-inside-outside-in-the-middle-or-at-the-base)
- [Draw bars up and down from a base value](#draw-bars-up-and-down-from-a-base-value)
- [Draw bars on a numeric x axis with LinearBarSeries](#draw-bars-on-a-numeric-x-axis-with-linearbarseries)
- [Draw columns with error whiskers](#draw-columns-with-error-whiskers)
- [Draw a Gantt-like chart with interval bars](#draw-a-gantt-like-chart-with-interval-bars)
- [Draw a tornado (sensitivity) chart](#draw-a-tornado-sensitivity-chart)
- [Draw free rectangles on two value axes](#draw-free-rectangles-on-two-value-axes)
- [Draw a pie chart](#draw-a-pie-chart)
- [Explode slices of a pie](#explode-slices-of-a-pie)
- [Format the labels inside and outside a pie](#format-the-labels-inside-and-outside-a-pie)
- [Draw a donut or a half pie (gauge)](#draw-a-donut-or-a-half-pie-gauge)
- [Draw box plots](#draw-box-plots)
- [Bin samples into a histogram](#bin-samples-into-a-histogram)
- [Colour histogram bins by a rule and label them](#colour-histogram-bins-by-a-rule-and-label-them)

## Related blueprints

- [BLUEPRINTS-Plotter-GettingStarted.md](BLUEPRINTS-Plotter-GettingStarted.md) - the literal forms that keep a bar series' own tracker format
- [BLUEPRINTS-Plotter-Axes.md](BLUEPRINTS-Plotter-Axes.md) - the category axis the bars stand on
- [BLUEPRINTS-Plotter-LineAreaAndScatterSeries.md](BLUEPRINTS-Plotter-LineAreaAndScatterSeries.md) - line, area and scatter series, including scatter error bars
- [BLUEPRINTS-Plotter-LegendsAnnotationsAndText.md](BLUEPRINTS-Plotter-LegendsAnnotationsAndText.md) - legends for grouped and stacked bars
- [BLUEPRINTS-Plotter-CustomElements.md](BLUEPRINTS-Plotter-CustomElements.md) - a series type of your own when none of these fits
- [BLUEPRINTS-NotYetCovered.md](BLUEPRINTS-NotYetCovered.md) - a bar series of your own in the shared bar layout, which no sample shows yet

---

## Bars and columns

### Draw columns and horizontal bars

**Also seen in.** `samples/PlotterDemo/frontend/src/pages/axes_category.rs` (the `columns` and `value_axis` helpers)

**When you want this.** Compare values across categories, as vertical columns
or as horizontal bars (better for long category names).

**The shape.** `BarSeries` is one transposable series: its x axis is the VALUE
axis and its y axis the CATEGORY axis. Category axis at the bottom: columns
(here through the keyed `columns` helper). Category axis on the left: bars, and
with only one axis per orientation no keys are needed.

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/series_bar.rs
//! Catalogue group `series-bar`: bar series (ONE transposable series: the category axis' position decides whether
//! bars or columns are drawn).
```

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/series_bar.rs
const QUARTERS: [&str; 4] = ["Q1", "Q2", "Q3", "Q4"];
const REGIONS: [&str; 4] = ["North", "South", "East", "West"];

fn titled(title: &str, values: impl IntoIterator<Item = f64>) -> BarSeries {
    BarSeries { series: SeriesCommon { title: title.into(), ..Default::default() }, ..BarSeries::from_values(values) }
}

fn three() -> Vec<BarSeries> {
    vec![titled("Alpha", [5.0, 7.0, 6.0, 8.0]), titled("Beta", [3.0, 4.0, 6.0, 5.0]), titled("Gamma", [6.0, 5.0, 4.0, 7.0])]
}

fn bar_columns() -> PlotModel {
    let mut v = value_axis();
    v.absolute_minimum = 0.0;
    let s = BarSeries { fill_color: PlotterColors::STEEL_BLUE, ..titled("2026", [150.0, 88.0, 165.0, 102.0]) };
    as_in_the_catalogue(columns("Columns", CategoryAxis::with_labels(AxisPosition::Bottom, REGIONS), v, vec![s]))
}

fn bar_horizontal() -> PlotModel {
    let mut m = PlotModel { title: "Horizontal bars".into(), ..Default::default() };
    m.axes.push(CategoryAxis::with_labels(AxisPosition::Left, REGIONS));
    m.axes.push(LinearAxis { axis: AxisCommon { position: AxisPosition::Bottom, minimum_padding: 0.0, maximum_padding: 0.06, extra_gridlines: vec![0.0], ..Default::default() }, ..Default::default() });
    m.series.push(titled("2025", [120.0, 95.0, 140.0, 70.0]));
    m.series.push(titled("2026", [150.0, 88.0, 165.0, 102.0]));
    m.legends.push(Legend::new(LegendPosition::BottomRight, LegendPlacement::Inside));
    as_in_the_catalogue(m)
}
```

**Watch for.**
- `BarSeries { series: SeriesCommon { .. }, ..BarSeries::from_values(values) }`
  keeps the constructor's items and the bar fields while setting the title, but
  `SeriesCommon { .., ..Default::default() }` takes the XY tracker format; write
  `..BarSeries::default().series` inside it to keep the bar tracker format (see
  "Stack bar series, in one or several stack groups").
- A bar series with no vertical axis gets a `CategoryAxis` on the left from
  `update`; a linear axis that `update` adds itself beside a category axis has
  no minimum padding (its range starts at the data minimum).
- `BarItem::new(v)` / `BarItem::with_category(v, index)` when you build items
  yourself.

### Group bar series side by side

**When you want this.** Several series per category (one per year, product,
region), clustered.

**The shape.** Several `BarSeries` on the same category axis share each
category's slot side by side; a horizontal legend above the plot names them.

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/series_bar.rs
fn three() -> Vec<BarSeries> {
    vec![titled("Alpha", [5.0, 7.0, 6.0, 8.0]), titled("Beta", [3.0, 4.0, 6.0, 5.0]), titled("Gamma", [6.0, 5.0, 4.0, 7.0])]
}
```

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/series_bar.rs
fn bar_grouped() -> PlotModel {
    let mut m = columns("Grouped columns", CategoryAxis::with_labels(AxisPosition::Bottom, QUARTERS), value_axis(), three());
    let mut l = Legend::new(LegendPosition::TopCenter, LegendPlacement::Outside);
    l.legend_orientation = LegendOrientation::Horizontal;
    m.legends.push(l);
    as_in_the_catalogue(m)
}
```

### Stack bar series, in one or several stack groups

**When you want this.** Parts of a total per category; or two stacked groups
side by side (planned vs actual, each broken into parts).

**The shape.** `is_stacked: true` and the same `stack_group` stack series on
top of each other; different `stack_group` values make separate stacks side by
side in each category.

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/series_bar.rs
fn bar_stacked() -> PlotModel {
    let stacked = three().into_iter().map(|s| BarSeries { is_stacked: true, stack_group: "s".into(), ..s }).collect();
    let mut m = columns("Stacked columns", CategoryAxis::with_labels(AxisPosition::Bottom, QUARTERS), value_axis(), stacked);
    m.legends.push(Legend::new(LegendPosition::RightTop, LegendPlacement::Outside));
    as_in_the_catalogue(m)
}
```

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/series_bar_family.rs
/// A keyed category axis at the bottom and a keyed value axis on the left from 0 (no padding below).
fn keyed_columns(m: &mut PlotModel, labels: &[&str], absolute_minimum: Option<f64>) {
    let mut c = CategoryAxis::with_labels(AxisPosition::Bottom, labels.iter().copied());
    c.key = "c".into();
    m.axes.push(c);
    let mut v = LinearAxis::new(AxisPosition::Left);
    v.key = "v".into();
    v.minimum_padding = 0.0;
    v.maximum_padding = 0.06;
    if let Some(a) = absolute_minimum {
        v.absolute_minimum = a;
    }
    m.axes.push(v);
}
```

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/series_bar_family.rs
fn bar_stackgroups() -> PlotModel {
    let mut m = titled("Two stack groups");
    keyed_columns(&mut m, &["2023", "2024", "2025"], None);
    for (title, group, values) in [("a1", "a", [3.0, 4.0, 5.0]), ("a2", "a", [2.0, 3.0, 2.0]), ("b1", "b", [4.0, 2.0, 6.0]), ("b2", "b", [1.0, 3.0, 1.0])] {
        m.series.push(BarSeries {
            series: SeriesCommon { title: title.into(), x_axis_key: "v".into(), y_axis_key: "c".into(), ..BarSeries::default().series },
            is_stacked: true,
            stack_group: group.into(),
            ..BarSeries::from_values(values)
        });
    }
    m.legends.push(Legend::new(LegendPosition::RightTop, LegendPlacement::Outside));
    as_in_the_catalogue(m)
}
```

**Watch for.** `..BarSeries::default().series` inside `SeriesCommon { .. }`
keeps the bar series' own default tracker format (`SeriesCommon::default()`
would replace it with the XY one).

### Colour negative bars differently

**When you want this.** Gains and losses, surplus and deficit: below-zero bars
in another colour, with a line at zero.

**The shape.** `negative_fill_color` on the series; an extra gridline at 0 on
the value axis.

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/series_bar.rs
fn bar_negative() -> PlotModel {
    // The value axis keeps its default padding here (the catalogue sets none).
    let v = LinearAxis { axis: AxisCommon { extra_gridlines: vec![0.0], major_gridline_style: LineStyle::Dot, ..Default::default() }, ..Default::default() };
    let s = BarSeries { fill_color: PlotterColors::SEA_GREEN, negative_fill_color: PlotterColors::INDIAN_RED, ..BarSeries::from_values([4.0, -2.0, 6.0, -5.0, 3.0, 1.0, -1.0, 5.0]) };
    as_in_the_catalogue(columns("Negative values", CategoryAxis::with_labels(AxisPosition::Bottom, ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug"]), v, vec![s]))
}
```

### Label bars inside, outside, in the middle or at the base

**When you want this.** The value written on or beside each bar.

**The shape.** `label_format_string` (`{0}` is the value) and
`label_placement` (`LabelPlacement::Outside | Inside | Middle | Base`); leave
room at the value axis' end (`maximum_padding`) for outside labels.

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/series_bar.rs
fn bar_labels() -> PlotModel {
    let mut m = PlotModel { title: "Bar labels".into(), ..Default::default() };
    m.axes.push(CategoryAxis::with_labels(AxisPosition::Left, ["A", "B", "C"]));
    m.axes.push(LinearAxis { axis: AxisCommon { position: AxisPosition::Bottom, minimum_padding: 0.0, maximum_padding: 0.12, ..Default::default() }, ..Default::default() });
    for (k, placement) in [LabelPlacement::Outside, LabelPlacement::Inside, LabelPlacement::Middle, LabelPlacement::Base].into_iter().enumerate() {
        let k = k as f64;
        m.series.push(BarSeries { label_placement: placement, label_format_string: "{0:0}".into(), ..titled(&format!("{placement:?}"), [20.0 + 10.0 * k, 35.0 + 5.0 * k, 50.0 - 5.0 * k]) });
    }
    m.legends.push(Legend::new(LegendPosition::RightTop, LegendPlacement::Outside));
    as_in_the_catalogue(m)
}
```

**Watch for.** Also `label_margin`, `label_angle` and `label_color` on the
series.

### Draw bars up and down from a base value

**When you want this.** Deviations from a target or an average (50 here):
bars start at the base value instead of zero.

**The shape.** `base_value` on the series, an extra gridline at the same value.

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/series_bar.rs
fn bar_basevalue() -> PlotModel {
    let v = LinearAxis { axis: AxisCommon { extra_gridlines: vec![50.0], ..Default::default() }, ..Default::default() };
    let s = BarSeries { base_value: 50.0, fill_color: PlotterColors::GOLDENROD, stroke_color: PlotterColors::BLACK, stroke_thickness: 1.0, ..BarSeries::from_values([62.0, 45.0, 71.0, 38.0, 55.0]) };
    as_in_the_catalogue(columns("BaseValue = 50", CategoryAxis::with_labels(AxisPosition::Bottom, ["A", "B", "C", "D", "E"]), v, vec![s]))
}
```

### Draw bars on a numeric x axis with LinearBarSeries

**When you want this.** Bars at numeric x positions (a time series of values,
a residual plot), without a category axis.

**The shape.** `LinearBarSeries { points, bar_width (screen units), fill_color,
stroke_color, negative_fill_color, negative_stroke_color, .. }`.

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/series_line_family.rs
fn linearbar() -> PlotModel {
    let mut m = xy("Linear bar series", &[]);
    m.series.push(LinearBarSeries {
        points: (0..40).map(|i| DataPoint::new(i as f64, (i as f64 / 4.0).sin() + 0.2)).collect(),
        bar_width: 8.0,
        fill_color: PlotterColor::from_argb(200, 70, 130, 180),
        stroke_color: PlotterColors::STEEL_BLUE,
        stroke_thickness: 1.0,
        negative_fill_color: PlotterColor::from_argb(200, 205, 92, 92),
        negative_stroke_color: PlotterColors::INDIAN_RED,
        ..Default::default()
    });
    as_in_the_catalogue(m)
}
```

## The bar family

### Draw columns with error whiskers

**When you want this.** Means with their uncertainty per category.

**The shape.** `ErrorBarSeries` has the bar series' members plus an error per
item (`ErrorBarItem::new(value, error)`), `error_width` (a fraction of the bar)
and `error_stroke_thickness`. Columns: keyed category axis at the bottom, value
axis on the left.

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/series_bar_family.rs
fn errorbar() -> PlotModel {
    let mut m = titled("Error bars");
    keyed_columns(&mut m, &["A", "B", "C", "D", "E"], Some(0.0));
    m.series.push(ErrorBarSeries {
        series: SeriesCommon { x_axis_key: "v".into(), y_axis_key: "c".into(), ..ErrorBarSeries::default().series },
        items: [(12.0, 2.0), (17.0, 3.0), (9.0, 1.5), (15.0, 4.0), (11.0, 1.0)].iter().map(|&(v, e)| ErrorBarItem::new(v, e)).collect(),
        fill_color: PlotterColors::LIGHT_STEEL_BLUE,
        stroke_color: PlotterColors::STEEL_BLUE,
        stroke_thickness: 1.0,
        error_width: 0.4,
        error_stroke_thickness: 1.5,
        ..Default::default()
    });
    as_in_the_catalogue(m)
}
```

### Draw a Gantt-like chart with interval bars

**When you want this.** Tasks or phases as spans of time per category (plan vs
actual).

**The shape.** `IntervalBarSeries` with `IntervalBarItem::new(start, end)` on a
category axis on the left; `label_format_string` `{0}` start, `{1}` end (the
default label `{2}` is the item's title).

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
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/series_bar_family.rs
fn intervalbar() -> PlotModel {
    let mut m = titled("Interval bars");
    let mut c = CategoryAxis::with_labels(AxisPosition::Left, ["Design", "Build", "Test", "Release"]);
    c.is_tick_centered = false;
    m.axes.push(c);
    let mut v = LinearAxis::new(AxisPosition::Bottom);
    v.minimum = 0.0;
    v.maximum = 20.0;
    v.major_gridline_style = LineStyle::Dot;
    v.title = "Week".into();
    m.axes.push(v);
    m.series.push(interval_series("Plan", PlotterColors::STEEL_BLUE, [(0.0, 4.0), (3.0, 12.0), (10.0, 16.0), (16.0, 18.0)]));
    m.series.push(interval_series("Actual", PlotterColors::DARK_ORANGE, [(0.0, 5.0), (5.0, 14.0), (12.0, 18.0), (18.0, 19.0)]));
    m.legends.push(Legend::new(LegendPosition::BottomRight, LegendPlacement::Inside));
    as_in_the_catalogue(m)
}
```

### Draw a tornado (sensitivity) chart

**When you want this.** How far each input moves a result down and up around a
base value.

**The shape.** `TornadoBarSeries` with `TornadoBarItem::with_base(min, max,
base)` items, `base_value`, `minimum_fill_color` / `maximum_fill_color` and two
label formats.

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/series_bar_family.rs
fn tornado() -> PlotModel {
    let mut m = titled("Tornado");
    m.axes.push(CategoryAxis::with_labels(AxisPosition::Left, ["Price", "Volume", "Cost", "Rate", "Tax"]));
    let mut v = LinearAxis::new(AxisPosition::Bottom);
    v.extra_gridlines = vec![7.5];
    m.axes.push(v);
    m.series.push(TornadoBarSeries {
        base_value: 7.5,
        minimum_fill_color: PlotterColors::INDIAN_RED,
        maximum_fill_color: PlotterColors::SEA_GREEN,
        minimum_label_format_string: "{0:0.0}".into(),
        maximum_label_format_string: "{0:0.0}".into(),
        items: [(3.0, 12.0), (4.5, 10.0), (5.5, 9.5), (6.0, 9.0), (7.0, 8.2)].iter().map(|&(a, b)| TornadoBarItem::with_base(a, b, 7.5)).collect(),
        ..Default::default()
    });
    as_in_the_catalogue(m)
}
```

### Draw free rectangles on two value axes

**When you want this.** Rectangles in data space (ranges in x and y at once:
a floor plan, regions of a parameter space), each with its own colour and label.

**The shape.** `RectangleBarSeries` with `RectangleBarItem::new(x0, y0, x1,
y1).with_title(t).with_color(c)`; not category based. `{4}` in the label format
is the item's title.

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/series_bar_family.rs
fn rectanglebar() -> PlotModel {
    let mut m = titled("Rectangle bars");
    m.axes.push(LinearAxis::new(AxisPosition::Bottom));
    m.axes.push(LinearAxis::new(AxisPosition::Left));
    m.series.push(RectangleBarSeries {
        stroke_color: PlotterColors::BLACK,
        stroke_thickness: 1.0,
        label_format_string: "{4}".into(),
        items: vec![
            RectangleBarItem::new(0.0, 0.0, 2.0, 3.0).with_title("one").with_color(PlotterColors::STEEL_BLUE),
            RectangleBarItem::new(2.5, 1.0, 4.0, 5.0).with_title("two").with_color(PlotterColors::DARK_ORANGE),
            RectangleBarItem::new(4.5, 0.0, 8.0, 2.0).with_title("three").with_color(PlotterColors::SEA_GREEN),
            // Color=Automatic: the item takes the series' colour.
            RectangleBarItem::new(1.0, 4.0, 3.0, 6.0).with_title("four"),
        ],
        ..Default::default()
    });
    as_in_the_catalogue(m)
}
```

## Pies

### Draw a pie chart

**Also seen in.** AGENT-README "PIE"

**When you want this.** Shares of a whole with few slices.

**The shape.** `PieSeries::from_slices([(label, value), ..])` in a model with
NO axes (a pie is not an XY series). The sample's helper builds the slices and
lets each plot change the series through a closure.

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/series_pie.rs
//! Catalogue group `series-pie`: pie series (a model with no axes).
```

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/series_pie.rs
fn pie(title: &str, set: impl FnOnce(&mut PieSeries)) -> PlotModel {
    let mut s = PieSeries::from_slices([("Africa", 1030.0), ("Americas", 929.0), ("Asia", 4157.0), ("Europe", 739.0), ("Oceania", 35.0)]);
    set(&mut s);
    let mut m = PlotModel { title: title.into(), ..Default::default() };
    m.series.push(s);
    as_in_the_catalogue(m)
}

fn pie_plain() -> PlotModel {
    pie("Pie", |_| {})
}
```

**Watch for.** A pie-only model draws no plot-area background or border.
Label arguments: `{0}` the value, `{1}` the label, `{2}` the percentage.

### Explode slices of a pie

**When you want this.** Pull one or two slices out to draw attention.

**The shape.** `slices[i].is_exploded = true`, `exploded_distance` (a fraction
of the radius), `start_angle`, and a white `stroke` between slices.

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/series_pie.rs
fn pie_exploded() -> PlotModel {
    pie("Exploded slices", |p| {
        p.start_angle = 0.0;
        p.exploded_distance = 0.15;
        p.stroke = PlotterColors::WHITE;
        p.stroke_thickness = 2.0;
        p.slices[2].is_exploded = true;
        p.slices[4].is_exploded = true;
    })
}
```

### Format the labels inside and outside a pie

**When you want this.** Names inside the slices and percentages outside, with
the tick lines to them shaped to fit.

**The shape.** `inside_label_format` / `outside_label_format` (`{0}` value,
`{1}` label, `{2}` percentage), `are_inside_labels_angled`,
`inside_label_position`, `inside_label_color`, `tick_horizontal_length`,
`tick_radial_length`, and a smaller `diameter` to leave room for the outside
labels.

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/series_pie.rs
fn pie_labels() -> PlotModel {
    pie("Pie labels", |p| {
        p.inside_label_format = "{1}".into();
        p.outside_label_format = "{2:0.0} %".into();
        p.are_inside_labels_angled = true;
        p.inside_label_position = 0.6;
        p.inside_label_color = PlotterColors::WHITE;
        p.tick_horizontal_length = 20.0;
        p.tick_radial_length = 10.0;
        p.diameter = 0.8;
    })
}
```

### Draw a donut or a half pie (gauge)

**When you want this.** A ring instead of a disc, explicit slice colours, or a
semicircular gauge.

**The shape.** `inner_diameter` above 0 makes a donut; each `PieSlice` has a
`fill`. `start_angle: 180.0` with `angle_span: 180.0` draws a half pie.

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/series_pie.rs
fn pie_donut() -> PlotModel {
    pie("Donut", |p| {
        p.inner_diameter = 0.5;
        p.stroke = PlotterColors::WHITE;
        p.stroke_thickness = 2.0;
        p.inside_label_position = 0.75;
        for (slice, fill) in p.slices.iter_mut().zip([PlotterColors::STEEL_BLUE, PlotterColors::DARK_ORANGE, PlotterColors::SEA_GREEN, PlotterColors::INDIAN_RED, PlotterColors::MEDIUM_PURPLE]) {
            slice.fill = fill;
        }
    })
}
```

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/series_pie.rs
fn pie_half() -> PlotModel {
    pie("Half pie", |p| {
        p.start_angle = 180.0;
        p.angle_span = 180.0;
        p.inner_diameter = 0.4;
    })
}
```

## Statistical series

### Draw box plots

**When you want this.** Distributions side by side: median, quartiles,
whiskers and outliers.

**The shape.** `BoxPlotSeries::from_items(..)` with `BoxPlotItem::new(x,
lower_whisker, box_bottom, median, box_top, upper_whisker)`,
`.with_outliers(..)` and `.with_mean(m)`. Styling: `fill`, `stroke`,
`box_width`, `whisker_width`, `show_median_as_dot`, `show_mean_as_dot`,
`outlier_type`, `outlier_size`.

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/series_statistical.rs
/// The five boxes of the box plot models.
fn boxes() -> Vec<BoxPlotItem> {
    vec![
        BoxPlotItem::new(0.0, 2.0, 4.0, 5.0, 6.5, 8.0).with_outliers([10.0, 0.5]),
        BoxPlotItem::new(1.0, 3.0, 4.5, 5.5, 7.0, 9.0),
        BoxPlotItem::new(2.0, 1.0, 3.0, 3.5, 5.0, 7.0).with_outliers([8.5]),
        BoxPlotItem::new(3.0, 4.0, 5.0, 6.0, 7.5, 9.5).with_outliers([2.0, 11.0]),
        BoxPlotItem::new(4.0, 2.5, 3.5, 4.0, 4.5, 6.0),
    ]
}
```

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/series_statistical.rs
fn box_model(title: &str) -> PlotModel {
    let mut m = PlotModel { title: title.into(), ..Default::default() };
    let mut x = LinearAxis::new(AxisPosition::Bottom);
    x.minimum = -0.5;
    x.maximum = 4.5;
    x.major_step = 1.0;
    m.axes.push(x);
    m.axes.push(LinearAxis::new(AxisPosition::Left));
    m
}
```

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/series_statistical.rs
fn boxplot() -> PlotModel {
    let mut m = box_model("Box plot");
    m.series.push(BoxPlotSeries::from_items(boxes()));
    as_in_the_catalogue(m)
}
```

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/series_statistical.rs
fn boxplot_styled() -> PlotModel {
    let mut m = box_model("Box plot, styled");
    let means = [5.1, 5.6, 3.9, 6.2, 4.1];
    m.series.push(BoxPlotSeries {
        fill: PlotterColors::LIGHT_STEEL_BLUE,
        stroke: PlotterColors::STEEL_BLUE,
        stroke_thickness: 1.5,
        box_width: 0.5,
        whisker_width: 0.3,
        show_median_as_dot: true,
        median_point_size: 4.0,
        show_mean_as_dot: true,
        mean_point_size: 3.0,
        outlier_type: MarkerType::Star,
        outlier_size: 5.0,
        items: boxes().into_iter().zip(means).map(|(b, mean)| b.with_mean(mean)).collect(),
        ..Default::default()
    });
    as_in_the_catalogue(m)
}
```

### Bin samples into a histogram

**When you want this.** The distribution of raw samples.

**The shape.** `HistogramHelpers::create_uniform_bins(start, end, count)` makes
the bin edges; `HistogramHelpers::collect(samples, bins, &BinningOptions)` counts
them into `HistogramItem`s; a `HistogramSeries` draws them. Both helpers return
a `Result`.

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/series_statistical.rs
fn histogram_collect() -> PlotModel {
    let mut m = PlotModel { title: "Histogram (HistogramHelpers)".into(), ..Default::default() };
    let mut x = LinearAxis::new(AxisPosition::Bottom);
    x.title = "Value".into();
    m.axes.push(x);
    let mut y = LinearAxis::new(AxisPosition::Left);
    y.title = "Density".into();
    y.minimum_padding = 0.0;
    y.absolute_minimum = 0.0;
    m.axes.push(y);
    let mut rng = Lcg(41);
    let samples: Vec<f64> = (0..1000).map(|_| 50.0 + 15.0 * rng.n()).collect();
    let options = BinningOptions::new(BinningOutlierMode::CountOutliers, BinningIntervalType::InclusiveLowerBound, BinningExtremeValueMode::IncludeExtremeValues);
    // The helpers return a Result: a failure leaves the histogram empty and its message in the plot's subtitle.
    let items = match HistogramHelpers::create_uniform_bins(0.0, 100.0, 20).and_then(|bins| HistogramHelpers::collect(samples, bins, &options)) {
        Ok(items) => items,
        Err(error) => {
            m.subtitle = format!("The histogram could not be made: {error}");
            Vec::new()
        }
    };
    m.series.push(HistogramSeries {
        series: SeriesCommon { title: "Distribution".into(), ..HistogramSeries::default().series },
        fill_color: PlotterColors::STEEL_BLUE,
        stroke_color: PlotterColors::BLACK,
        stroke_thickness: 1.0,
        items,
        ..Default::default()
    });
    as_in_the_catalogue(m)
}
```

**Watch for.** A helper error leaves the histogram empty; the sample writes the
error's message into the plot's subtitle (`PlotterError` implements `Display`),
so the reader sees why the plot is blank.

### Colour histogram bins by a rule and label them

**When you want this.** Bins of unequal width, highlighted by height, with
their values written on them.

**The shape.** `HistogramItem::new(start, end, area, count)` per bin;
`color_mapping: Some(Rc<dyn Fn(&HistogramItem) -> PlotterColor>)` picks each
bin's colour (`it.height()` is area divided by width);
`label_format_string` and `label_placement`.

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/series_statistical.rs
fn histogram_colormapping() -> PlotModel {
    let mut m = PlotModel { title: "Histogram, colour mapping and labels".into(), ..Default::default() };
    m.axes.push(LinearAxis::new(AxisPosition::Bottom));
    let mut y = LinearAxis::new(AxisPosition::Left);
    y.minimum_padding = 0.0;
    y.maximum_padding = 0.1;
    y.absolute_minimum = 0.0;
    m.axes.push(y);
    let mapping: HistogramColorMapping = Rc::new(|it: &HistogramItem| if it.height() > 3.0 { PlotterColors::INDIAN_RED } else { PlotterColors::STEEL_BLUE });
    m.series.push(HistogramSeries {
        stroke_color: PlotterColors::BLACK,
        stroke_thickness: 1.0,
        label_format_string: "{0:0.0}".into(),
        label_placement: LabelPlacement::Outside,
        color_mapping: Some(mapping),
        items: [(0.0, 1.0, 2.0, 2), (1.0, 3.0, 7.0, 7), (3.0, 4.0, 4.0, 4), (4.0, 7.0, 6.0, 6), (7.0, 8.0, 3.5, 3), (8.0, 10.0, 3.0, 3)].iter().map(|&(a, b, area, n)| HistogramItem::new(a, b, area, n)).collect(),
        ..Default::default()
    });
    as_in_the_catalogue(m)
}
```
