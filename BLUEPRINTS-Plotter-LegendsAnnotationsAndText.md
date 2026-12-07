# CodeBrix.WebPlatform.Plotter Blueprints: Legends, annotations and text

These recipes cover everything a plot says in words and marks beyond its
series. The legend recipes place a legend inside or outside the plot, style it,
group its entries under headings, split the series between two legends by key,
and wrap a horizontal legend into rows. The annotation recipes write text at a
data point and style it, draw reference lines (horizontal, vertical, sloped,
limited to a span, with framed text), arrows, functions, polylines and
polygons, shaded bands, boxes and ellipses, marked points and pictures, and
show how to choose the layer an annotation is drawn on and how to let it reach
outside the axes.

The last group is about text itself: sub- and superscripts written as math
text, the choice between coverage text and glyph outlines for a plot, and the
hand-drawn style. Reach for this file when a plot needs a key, a note, a
threshold or a highlighted region, or when its text must look a particular
way.

This file is one of the CodeBrix.WebPlatform.Plotter blueprints. The [index](BLUEPRINTS-Index.md)
lists every recipe across all of the blueprint files and explains the
conventions the code blocks follow.

## Recipes in this file

- [Place a legend inside or outside the plot](#place-a-legend-inside-or-outside-the-plot)
- [Style a legend: background, border, symbol side, order, alignment](#style-a-legend-background-border-symbol-side-order-alignment)
- [Group legend entries under headings](#group-legend-entries-under-headings)
- [Split the series between two legends by key](#split-the-series-between-two-legends-by-key)
- [Wrap a horizontal legend into rows with a maximum width](#wrap-a-horizontal-legend-into-rows-with-a-maximum-width)
- [Write text at a data point with TextAnnotation](#write-text-at-a-data-point-with-textannotation)
- [Style text annotations: rotation, box, padding, offset, font](#style-text-annotations-rotation-box-padding-offset-font)
- [Draw horizontal, vertical and sloped reference lines](#draw-horizontal-vertical-and-sloped-reference-lines)
- [Limit a reference line to a span and frame its text](#limit-a-reference-line-to-a-span-and-frame-its-text)
- [Point at something with arrow annotations](#point-at-something-with-arrow-annotations)
- [Draw a function as an annotation](#draw-a-function-as-an-annotation)
- [Draw polylines and polygons as annotations](#draw-polylines-and-polygons-as-annotations)
- [Shade a band or box, or draw an ellipse](#shade-a-band-or-box-or-draw-an-ellipse)
- [Mark single points with point annotations](#mark-single-points-with-point-annotations)
- [Place a picture in the plot with ImageAnnotation](#place-a-picture-in-the-plot-with-imageannotation)
- [Choose the layer an annotation is drawn on](#choose-the-layer-an-annotation-is-drawn-on)
- [Let an annotation reach outside the axes](#let-an-annotation-reach-outside-the-axes)
- [Write sub- and superscripts with math text](#write-sub--and-superscripts-with-math-text)
- [Choose coverage text or outline text for a plot](#choose-coverage-text-or-outline-text-for-a-plot)
- [Draw a plot in the hand-drawn style](#draw-a-plot-in-the-hand-drawn-style)

## Related blueprints

- [BLUEPRINTS-Plotter-GettingStarted.md](BLUEPRINTS-Plotter-GettingStarted.md) - the fonts every legend and annotation is drawn in
- [BLUEPRINTS-Plotter-Axes.md](BLUEPRINTS-Plotter-Axes.md) - extra gridlines, the lighter alternative to a reference line
- [BLUEPRINTS-Plotter-LineAreaAndScatterSeries.md](BLUEPRINTS-Plotter-LineAreaAndScatterSeries.md) - series titles written at the ends of the lines instead of a legend
- [BLUEPRINTS-Plotter-Export.md](BLUEPRINTS-Plotter-Export.md) - how text reaches a PNG or SVG file
- [BLUEPRINTS-Plotter-CustomElements.md](BLUEPRINTS-Plotter-CustomElements.md) - an annotation type of your own
- [BLUEPRINTS-Plotter-TestingPlots.md](BLUEPRINTS-Plotter-TestingPlots.md) - checking in the page that text is drawn as expected
- [BLUEPRINTS-NotYetCovered.md](BLUEPRINTS-NotYetCovered.md) - a legend of your own and element tool tips, which no sample shows yet

---

## Legends

### Place a legend inside or outside the plot

**Also seen in.** `samples/PlotterDemo/frontend/src/pages/series_line.rs` (`outside_right`), `samples/PlotterDemo/frontend/src/pages/series_bar.rs`, AGENT-README "LEGENDS"

**When you want this.** Name the series: a legend in a corner of the plot
area, or beside or below it taking space from the plot.

**The shape.** `Legend::new(position, placement)` pushed onto `model.legends`.
`LegendPosition` has twelve values (TopLeft ... RightBottom);
`LegendPlacement::Inside` overlays the plot area, `Outside` takes space from
it. Every series with a title (and `render_in_legend`, the default) and an
empty `legend_key` gets an entry.

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/legends.rs
const TITLES: [&str; 4] = ["Alpha", "Beta", "Gamma", "Delta"];

fn line(title: &str, k: usize) -> LineSeries {
    let mut s = LineSeries::from_points((0..=10).map(|i| DataPoint::new(i as f64, (k as f64 + 1.0) * (i as f64).sqrt() + (i as f64).sin())));
    s.title = title.into();
    s.marker_type = MarkerType::Circle;
    s.marker_size = 3.0;
    s
}

/// The group's model: two linear axes and the four series Alpha..Delta; `finish` adds the legend (and any change).
fn four(title: &str, finish: impl FnOnce(&mut PlotModel)) -> PlotModel {
    let mut m = PlotModel { title: title.into(), ..Default::default() };
    m.axes.push(LinearAxis::new(AxisPosition::Bottom));
    m.axes.push(LinearAxis::new(AxisPosition::Left));
    for (k, t) in TITLES.iter().enumerate() {
        m.series.push(line(t, k));
    }
    finish(&mut m);
    as_in_the_catalogue(m)
}

fn at(position: LegendPosition, placement: LegendPlacement) -> Legend {
    Legend::new(position, placement)
}

fn legend_inside_topright() -> PlotModel {
    four("Legend inside, TopRight", |m| { m.legends.push(at(LegendPosition::TopRight, LegendPlacement::Inside)); })
}

fn legend_outside_right_title() -> PlotModel {
    four("Legend outside, RightTop, with title", |m| {
        let mut l = at(LegendPosition::RightTop, LegendPlacement::Outside);
        l.legend_orientation = LegendOrientation::Vertical;
        l.legend_title = "Series".into();
        m.legends.push(l);
    })
}

fn legend_bottom_horizontal() -> PlotModel {
    four("Legend outside, BottomCenter, horizontal", |m| {
        let mut l = at(LegendPosition::BottomCenter, LegendPlacement::Outside);
        l.legend_orientation = LegendOrientation::Horizontal;
        m.legends.push(l);
    })
}

fn legend_left_middle() -> PlotModel {
    four("Legend outside, LeftMiddle", |m| { m.legends.push(at(LegendPosition::LeftMiddle, LegendPlacement::Outside)); })
}

fn legend_topcenter_inside_horizontal() -> PlotModel {
    four("Legend inside, TopCenter, horizontal", |m| {
        let mut l = at(LegendPosition::TopCenter, LegendPlacement::Inside);
        l.legend_orientation = LegendOrientation::Horizontal;
        m.legends.push(l);
    })
}
```

**Watch for.**
- A model shows no legend until one is pushed (and while
  `model.is_legend_visible`).
- A position on the left or right side lays the legend out vertically
  whatever `legend_orientation` says (the field keeps what was set); use
  Horizontal with Top or Bottom positions.

### Style a legend: background, border, symbol side, order, alignment

**When you want this.** The legend must stand out over data (a translucent
background and a border), list series in reverse (to match a stack), or put
the symbol after the text.

**The shape.** `legend_background`, `legend_border`,
`legend_border_thickness`, `legend_symbol_placement`, `legend_item_order`,
`legend_item_alignment`, `legend_title`, `legend_font_size`,
`legend_symbol_length` (and more: padding, margins, spacing, max sizes).

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/legends.rs
fn legend_styled() -> PlotModel {
    four("Styled legend", |m| {
        let mut l = at(LegendPosition::BottomRight, LegendPlacement::Inside);
        l.legend_background = PlotterColor::from_argb(220, 255, 255, 240);
        l.legend_border = PlotterColors::BLACK;
        l.legend_border_thickness = 1.0;
        l.legend_symbol_placement = LegendSymbolPlacement::Right;
        l.legend_item_order = LegendItemOrder::Reverse;
        l.legend_item_alignment = HorizontalAlignment::Right;
        l.legend_title = "Reversed".into();
        l.legend_font_size = 14.0;
        l.legend_symbol_length = 24.0;
        m.legends.push(l);
    })
}
```

**Watch for.** Legend text uses the legend's font, size and colour, not the
series' own font.

### Group legend entries under headings

**When you want this.** Many series that fall into families: list them under a
group name in the legend.

**The shape.** `series_group_name` on each series; typed access to an existing
series with `m.series.get_as_mut::<LineSeries>(i)`.

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/legends.rs
fn legend_groups() -> PlotModel {
    four("Legend groups", |m| {
        for i in 0..4 {
            if let Some(s) = m.series.get_as_mut::<LineSeries>(i) {
                s.series_group_name = if i < 2 { "Group one".into() } else { "Group two".into() };
            }
        }
        m.legends.push(at(LegendPosition::RightTop, LegendPlacement::Outside));
    })
}
```

### Split the series between two legends by key

**When you want this.** Two legends, each for its own set of series (measured
vs model, left vs right axis).

**The shape.** A legend's `key` (in `LegendBaseCommon`, the struct a `Legend`
holds as `legend`) and each series' `legend_key`: a series belongs to every
legend whose key EQUALS its legend key (empty matches only empty).

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/legends.rs
fn legend_two_keyed() -> PlotModel {
    four("Two legends", |m| {
        for i in 0..4 {
            if let Some(s) = m.series.get_as_mut::<LineSeries>(i) {
                s.legend_key = if i < 2 { "a".into() } else { "b".into() };
            }
        }
        m.legends.push(Legend { legend: LegendBaseCommon { key: "a".into(), legend_position: LegendPosition::TopLeft, legend_placement: LegendPlacement::Inside, legend_title: "Legend a".into(), ..Default::default() }, ..Default::default() });
        m.legends.push(Legend { legend: LegendBaseCommon { key: "b".into(), legend_position: LegendPosition::BottomRight, legend_placement: LegendPlacement::Inside, legend_title: "Legend b".into(), ..Default::default() }, ..Default::default() });
    })
}
```

**Watch for.** The literal nests one level: `Legend { legend: LegendBaseCommon
{ key, .. }, ..Default::default() }`; after construction `l.legend_title = ..`
works through `Deref` (and `legend.legend.legend_background = ..` names the
field directly, as text_rendering/mod.rs does).

### Wrap a horizontal legend into rows with a maximum width

**When you want this.** Many series in a legend above or below the plot; it
should wrap rather than run off the side.

**The shape.** A horizontal legend with `legend_max_width` (screen units); it
grows as high as its rows.

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/legends.rs
fn legend_wrapped_columns() -> PlotModel {
    four("Legend max width", |m| {
        for k in 4..8 {
            m.series.push(line(&format!("Series {}", k + 1), k));
        }
        let mut l = at(LegendPosition::TopCenter, LegendPlacement::Outside);
        l.legend_orientation = LegendOrientation::Horizontal;
        l.legend_max_width = 320.0;
        m.legends.push(l);
    })
}
```

## Text and line annotations

### Write text at a data point with TextAnnotation

**Also seen in.** `samples/PlotterDemo/frontend/src/pages/rendering_extras.rs` (math text), `samples/PlotterDemo/frontend/src/pages/text_rendering/mod.rs`

**When you want this.** A note on the plot at a data position ("peak",
"event"), moving with pan and zoom.

**The shape.** `TextAnnotation::new(text, DataPoint)` pushed onto
`model.annotations`. `text_horizontal_alignment` / `text_vertical_alignment`
say which side of the text the point anchors; `background` fills its box.

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/annotations_text.rs
/// Two linear axes from 0 to `max` with the given major gridline style.
pub fn boxed(title: &str, max: f64, grid: LineStyle) -> PlotModel {
    let mut m = PlotModel { title: title.into(), ..Default::default() };
    for position in [AxisPosition::Bottom, AxisPosition::Left] {
        m.axes.push(LinearAxis { axis: AxisCommon { position, minimum: 0.0, maximum: max, major_gridline_style: grid, ..Default::default() }, ..Default::default() });
    }
    m
}

fn text_alignments() -> PlotModel {
    let mut m = boxed("Text annotation alignments", 4.0, LineStyle::Dot);
    let mut anchors = ScatterSeries::from_points((0..3).flat_map(|v| (0..3).map(move |h| ScatterPoint::new(1.0 + h as f64, 3.0 - v as f64))));
    anchors.marker_type = MarkerType::Cross;
    anchors.marker_size = 6.0;
    anchors.marker_stroke = PlotterColors::RED;
    anchors.marker_stroke_thickness = 1.0;
    m.series.push(anchors);
    for (v, va) in [VerticalAlignment::Top, VerticalAlignment::Middle, VerticalAlignment::Bottom].into_iter().enumerate() {
        for (h, ha) in [HorizontalAlignment::Left, HorizontalAlignment::Center, HorizontalAlignment::Right].into_iter().enumerate() {
            let mut a = TextAnnotation::new(format!("{ha:?}/{va:?}"), DataPoint::new(1.0 + h as f64, 3.0 - v as f64));
            a.text_horizontal_alignment = ha;
            a.text_vertical_alignment = va;
            a.background = PlotterColor::from_argb(60, 255, 215, 0);
            m.annotations.push(a);
        }
    }
    as_in_the_catalogue(m)
}
```

**Watch for.**
- A text annotation draws a black 1-pixel box by default; set
  `stroke_thickness = 0.0` for none.
- Its text is math text (`x^{2}` is a superscript).

### Style text annotations: rotation, box, padding, offset, font

**When you want this.** Labels turned along a feature, boxed callouts, bold
coloured notes, text nudged off its anchor by a fixed screen distance,
multi-line notes.

**The shape.** `text_rotation` (degrees), `font_size`, `font_weight`,
`text_color` (from the element common members), `stroke`, `stroke_thickness`,
`background`, `padding` (`PlotterThickness`), `offset` (`ScreenVector`, screen
units); `\n` in the text starts a new line.

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/annotations_text.rs
fn text_styled() -> PlotModel {
    let mut m = boxed("Styled text annotations", 10.0, LineStyle::None);
    let mut a = TextAnnotation::new("Rotated 30", DataPoint::new(2.0, 8.0));
    a.text_rotation = 30.0;
    m.annotations.push(a);
    let mut a = TextAnnotation::new("Rotated -90", DataPoint::new(9.0, 5.0));
    a.text_rotation = -90.0;
    a.font_size = 16.0;
    m.annotations.push(a);
    let mut a = TextAnnotation::new("Boxed with padding", DataPoint::new(5.0, 5.0));
    a.stroke = PlotterColors::BLACK;
    a.stroke_thickness = 1.0;
    a.background = PlotterColors::LIGHT_YELLOW;
    a.padding = PlotterThickness::new(8.0, 4.0, 8.0, 4.0);
    m.annotations.push(a);
    let mut a = TextAnnotation::new("Bold red 18", DataPoint::new(3.0, 2.0));
    a.text_color = PlotterColors::RED;
    a.font_size = 18.0;
    a.font_weight = 700.0;
    m.annotations.push(a);
    let mut a = TextAnnotation::new("Offset (20,-20)", DataPoint::new(6.0, 2.0));
    a.offset = ScreenVector::new(20.0, -20.0);
    a.text_horizontal_alignment = HorizontalAlignment::Left;
    a.text_vertical_alignment = VerticalAlignment::Bottom;
    m.annotations.push(a);
    let mut a = TextAnnotation::new("Two\nlines", DataPoint::new(8.0, 8.0));
    a.background = PlotterColors::LAVENDER;
    m.annotations.push(a);
    as_in_the_catalogue(m)
}
```

### Draw horizontal, vertical and sloped reference lines

**When you want this.** A threshold, a target, an event time, or a trend line
y = ax + b, with a label, that pans and zooms with the data.

**The shape.** `LineAnnotation::horizontal(y)`, `vertical(x)`,
`linear(slope, intercept)`; `color` (blue by default), `line_style` (Dash by
default), `stroke_thickness`, `text`; `text_orientation`
(`AnnotationTextOrientation::AlongLine | Horizontal | Vertical`) and
`text_line_position` (1: the far end; 0 the start).

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/annotations_line.rs
fn lineannot_horizontal_vertical() -> PlotModel {
    let mut m = PlotModel { title: "Horizontal and vertical line annotations".into(), ..Default::default() };
    m.axes.push(LinearAxis::new(AxisPosition::Bottom));
    m.axes.push(LinearAxis::new(AxisPosition::Left));
    m.series.push(LineSeries::from_points((0..=100).map(|i| {
        let x = 0.1 * i as f64;
        DataPoint::new(x, x.sin())
    })));
    let mut a = LineAnnotation::horizontal(0.5);
    a.color = PlotterColors::RED;
    a.line_style = LineStyle::Dash;
    a.text = "y = 0.5".into();
    m.annotations.push(a);
    let mut a = LineAnnotation::vertical(4.0);
    a.color = PlotterColors::BLUE;
    a.stroke_thickness = 2.0;
    a.text = "x = 4".into();
    m.annotations.push(a);
    as_in_the_catalogue(m)
}
```

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/annotations_line.rs
fn lineannot_sloped() -> PlotModel {
    let mut m = boxed("Sloped line annotations", 10.0, LineStyle::None);
    let mut a = LineAnnotation::linear(0.5, 1.0);
    a.color = PlotterColors::DARK_GREEN;
    a.text = "y = 0.5x + 1 (along line)".into();
    a.text_orientation = AnnotationTextOrientation::AlongLine;
    m.annotations.push(a);
    let mut a = LineAnnotation::linear(-1.0, 9.0);
    a.color = PlotterColors::PURPLE;
    a.line_style = LineStyle::DashDot;
    a.text = "y = -x + 9".into();
    a.text_orientation = AnnotationTextOrientation::Horizontal;
    a.text_line_position = 0.3;
    m.annotations.push(a);
    as_in_the_catalogue(m)
}
```

**Watch for.** Path and shape annotations draw their text plain (only text
annotations draw math text).

### Limit a reference line to a span and frame its text

**When you want this.** A line that covers only part of the plot (a target
valid between two dates), text written vertically, or text in a bordered box
so it reads over data.

**The shape.** `minimum_x` / `maximum_x` / `minimum_y` / `maximum_y` limit the
line; `text_horizontal_alignment`; `border_background`, `border_stroke`,
`border_stroke_thickness`, `border_padding` frame the text.

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/annotations_text.rs
/// Two linear axes from 0 to `max` with the given major gridline style.
pub fn boxed(title: &str, max: f64, grid: LineStyle) -> PlotModel {
    let mut m = PlotModel { title: title.into(), ..Default::default() };
    for position in [AxisPosition::Bottom, AxisPosition::Left] {
        m.axes.push(LinearAxis { axis: AxisCommon { position, minimum: 0.0, maximum: max, major_gridline_style: grid, ..Default::default() }, ..Default::default() });
    }
    m
}
```

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/annotations_line.rs
fn lineannot_limits_text() -> PlotModel {
    let mut m = boxed("Limited line annotations", 10.0, LineStyle::None);
    let mut a = LineAnnotation::horizontal(7.0);
    a.minimum_x = 2.0;
    a.maximum_x = 8.0;
    a.color = PlotterColors::BLACK;
    a.stroke_thickness = 3.0;
    a.text = "limited 2..8".into();
    a.text_horizontal_alignment = HorizontalAlignment::Center;
    m.annotations.push(a);
    let mut a = LineAnnotation::vertical(5.0);
    a.minimum_y = 1.0;
    a.maximum_y = 6.0;
    a.color = PlotterColors::TEAL;
    a.text = "vertical text".into();
    a.text_orientation = AnnotationTextOrientation::Vertical;
    m.annotations.push(a);
    let mut a = LineAnnotation::horizontal(2.0);
    a.color = PlotterColors::ORANGE_RED;
    a.text = "bordered".into();
    a.text_horizontal_alignment = HorizontalAlignment::Left;
    a.border_background = PlotterColors::WHITE;
    a.border_stroke = PlotterColors::ORANGE_RED;
    a.border_stroke_thickness = 1.0;
    a.border_padding = PlotterThickness::new(4.0, 2.0, 4.0, 2.0);
    m.annotations.push(a);
    as_in_the_catalogue(m)
}
```

**Watch for.** A sloped line annotation is limited to `minimum_y` /
`maximum_y` and to the y axis' range, so its text stays on screen.

### Point at something with arrow annotations

**When you want this.** An arrow from a note to a feature of the data.

**The shape.** `ArrowAnnotation::new(start, end)` in data units, or
`ArrowAnnotation::by_direction(end, ScreenVector)` (the arrow's length and
direction in screen units, so it keeps its size when zooming). `head_length`,
`head_width`, `veeness`, `stroke_thickness`, `color`, `line_style`; `text`
with `text_position`.

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/annotations_shapes.rs
fn dp(x: f64, y: f64) -> DataPoint {
    DataPoint::new(x, y)
}

/// The catalogue's box: both axes 0..10 with dotted major gridlines.
fn boxed(title: &str) -> PlotModel {
    let mut m = PlotModel { title: title.into(), ..Default::default() };
    for position in [AxisPosition::Bottom, AxisPosition::Left] {
        let mut a = LinearAxis::new(position);
        a.minimum = 0.0;
        a.maximum = 10.0;
        a.major_gridline_style = LineStyle::Dot;
        m.axes.push(a);
    }
    m
}

fn annot_arrow() -> PlotModel {
    let mut m = boxed("Arrow annotations");
    let mut a = ArrowAnnotation::new(dp(1.0, 1.0), dp(4.0, 4.0));
    a.text = "default arrow".into();
    m.annotations.push(a);
    let mut a = ArrowAnnotation::new(dp(9.0, 2.0), dp(6.0, 5.0));
    a.color = PlotterColors::RED;
    a.stroke_thickness = 2.0;
    a.head_length = 12.0;
    a.head_width = 6.0;
    a.veeness = 4.0;
    a.text = "red, wide head".into();
    a.text_position = dp(9.0, 2.0);
    m.annotations.push(a);
    let mut a = ArrowAnnotation::by_direction(dp(5.0, 8.0), ScreenVector::new(-60.0, 40.0));
    a.color = PlotterColors::BLUE;
    a.line_style = LineStyle::Dash;
    a.text = "by direction".into();
    m.annotations.push(a);
    as_in_the_catalogue(m)
}
```

## Shape and picture annotations

### Draw a function as an annotation

**When you want this.** A guide curve (a theoretical law, a limit curve) that
is not data: an annotation takes no legend entry and is drawn on its layer.

**The shape.** `FunctionAnnotation::new(FunctionAnnotationType::EquationX, f)`
draws y = f(x) across the x axis; `EquationY` draws x = f(y) across the y axis.
`resolution` (400) is the number of samples.

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/annotations_shapes.rs
fn annot_function() -> PlotModel {
    let mut m = boxed("Function annotations");
    let mut a = FunctionAnnotation::new(FunctionAnnotationType::EquationY, |v| 5.0 + 3.0 * v.sin());
    a.color = PlotterColors::GREEN;
    a.stroke_thickness = 2.0;
    a.text = "x = 5 + 3 sin y".into();
    m.annotations.push(a);
    let mut a = FunctionAnnotation::new(FunctionAnnotationType::EquationX, |v| 2.0 + 0.08 * v * v);
    a.color = PlotterColors::PURPLE;
    a.line_style = LineStyle::Dash;
    a.text = "y = 2 + 0.08 x^2".into();
    m.annotations.push(a);
    as_in_the_catalogue(m)
}
```

### Draw polylines and polygons as annotations

**When you want this.** Outline a region (a polygon with a translucent fill) or
draw a hand-placed path (smoothed or not) in data coordinates.

**The shape.** `PolylineAnnotation::from_points(..)` with
`interpolation_algorithm`, `color`, `stroke_thickness`;
`PolygonAnnotation::from_points(..)` with `fill`, `stroke`,
`stroke_thickness`; both take `text`.

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/annotations_shapes.rs
fn annot_polyline_polygon() -> PlotModel {
    let mut m = boxed("Polyline and polygon annotations");
    let mut a = PolylineAnnotation::from_points([dp(1.0, 2.0), dp(2.0, 5.0), dp(3.0, 3.0), dp(4.0, 6.0), dp(5.0, 4.0)]);
    a.interpolation_algorithm = Some(InterpolationAlgorithms::canonical_spline());
    a.color = PlotterColors::DARK_ORANGE;
    a.stroke_thickness = 2.0;
    a.text = "smoothed polyline".into();
    m.annotations.push(a);
    let mut a = PolygonAnnotation::from_points([dp(6.0, 1.0), dp(9.0, 2.0), dp(8.5, 5.0), dp(7.0, 6.0), dp(5.5, 3.5)]);
    a.fill = PlotterColor::from_argb(80, 70, 130, 180);
    a.stroke = PlotterColors::STEEL_BLUE;
    a.stroke_thickness = 2.0;
    a.text = "polygon".into();
    m.annotations.push(a);
    as_in_the_catalogue(m)
}
```

### Shade a band or box, or draw an ellipse

**When you want this.** Highlight an x range (a time window, a night, a
recession), a rectangular region, or an elliptical one.

**The shape.** `RectangleAnnotation::new(min_x, max_x, min_y, max_y)`: an
infinite bound means the axis' end, so `NEG_INFINITY..INFINITY` in y is a full
vertical band. `EllipseAnnotation::new(x, y, width, height)` (centre and size in
data units). Shape annotations have `fill` (light blue by default), `stroke`,
`stroke_thickness` (0) and `text`.

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/annotations_shapes.rs
fn annot_rectangle_ellipse() -> PlotModel {
    let mut m = boxed("Rectangle and ellipse annotations");
    // MinimumX / MaximumX only: the y bounds stay infinite (the axis' ends).
    let mut a = RectangleAnnotation::new(1.0, 2.5, f64::NEG_INFINITY, f64::INFINITY);
    a.fill = PlotterColor::from_argb(60, 255, 165, 0);
    a.text = "band (x only)".into();
    a.text_rotation = -90.0;
    m.annotations.push(a);
    let mut a = RectangleAnnotation::new(4.0, 8.0, 6.0, 9.0);
    a.fill = PlotterColors::LIGHT_GREEN;
    a.stroke = PlotterColors::DARK_GREEN;
    a.stroke_thickness = 1.0;
    a.text = "box".into();
    m.annotations.push(a);
    let mut a = EllipseAnnotation::new(6.0, 3.0, 4.0, 2.5);
    a.fill = PlotterColor::from_argb(90, 147, 112, 219);
    a.stroke = PlotterColors::PURPLE;
    a.stroke_thickness = 1.0;
    a.text = "ellipse".into();
    m.annotations.push(a);
    as_in_the_catalogue(m)
}
```

**Watch for.** Put a band behind the data with `layer =
AnnotationLayer::BelowSeries` (the default is AboveSeries).

### Mark single points with point annotations

**When you want this.** A few marked points with names, separate from any
series.

**The shape.** `PointAnnotation::new(x, y)` with `marker_type`, `size`, `fill`,
`stroke`, `stroke_thickness`, `text`.

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/annotations_shapes.rs
fn annot_point() -> PlotModel {
    let mut m = boxed("Point annotations");
    let shapes = [("Circle", MarkerType::Circle), ("Square", MarkerType::Square), ("Diamond", MarkerType::Diamond), ("Triangle", MarkerType::Triangle), ("Cross", MarkerType::Cross), ("Plus", MarkerType::Plus), ("Star", MarkerType::Star)];
    for (k, (name, shape)) in shapes.into_iter().enumerate() {
        let mut a = PointAnnotation::new(1.0 + 1.3 * k as f64, 5.0 + 2.0 * (k as f64).sin());
        a.marker_type = shape;
        a.size = 6.0;
        a.fill = PlotterColors::STEEL_BLUE;
        a.stroke = PlotterColors::BLACK;
        a.stroke_thickness = 1.0;
        a.text = name.into();
        m.annotations.push(a);
    }
    as_in_the_catalogue(m)
}
```

**Watch for.** Every marker shape is drawn, Cross, Plus and Star included;
they are stroke-only shapes, so they show in the `stroke` colour.

### Place a picture in the plot with ImageAnnotation

**When you want this.** A logo, a watermark, or a picture pinned to data
coordinates (a map tile, a photo of the specimen).

**The shape.** A `PlotterImage` is decoded RGBA pixels, straight alpha
(`PlotterImage::from_rgba(w, h, pixels)` returns a `Result`).
`ImageAnnotation::new(image, x: PlotLength, y: PlotLength)` with `width` /
`height`, alignments, `opacity`, `interpolate`. `PlotLength::new(value,
PlotLengthUnit::Data | ScreenUnits | RelativeToViewport | RelativeToPlotArea)`.

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/annotations_shapes.rs
/// The catalogue's 32 x 32 picture: pixel (x, y) = rgb(8x, 8y, 128), a black border. The pixels go into the
/// annotation directly, with no image file encoded or decoded.
fn picture() -> Option<PlotterImage> {
    let (w, h) = (32u32, 32u32);
    let mut pixels = Vec::with_capacity((w * h * 4) as usize);
    for y in 0..h {
        for x in 0..w {
            let border = x == 0 || y == 0 || x == w - 1 || y == h - 1;
            pixels.extend_from_slice(&if border { [0, 0, 0, 255] } else { [(8 * x) as u8, (8 * y) as u8, 128, 255] });
        }
    }
    PlotterImage::from_rgba(w, h, pixels).ok()
}

fn annot_image() -> PlotModel {
    let mut m = boxed("Image annotations");
    if let Some(image) = picture() {
        let mut a = ImageAnnotation::new(image.clone(), PlotLength::new(2.0, PlotLengthUnit::Data), PlotLength::new(5.0, PlotLengthUnit::Data));
        a.width = PlotLength::new(3.0, PlotLengthUnit::Data);
        a.height = PlotLength::new(3.0, PlotLengthUnit::Data);
        a.horizontal_alignment = HorizontalAlignment::Left;
        a.vertical_alignment = VerticalAlignment::Middle;
        a.interpolate = false;
        m.annotations.push(a);
        let mut a = ImageAnnotation::new(image, PlotLength::new(0.95, PlotLengthUnit::RelativeToPlotArea), PlotLength::new(0.05, PlotLengthUnit::RelativeToPlotArea));
        a.width = PlotLength::new(80.0, PlotLengthUnit::ScreenUnits);
        a.height = PlotLength::new(80.0, PlotLengthUnit::ScreenUnits);
        a.horizontal_alignment = HorizontalAlignment::Right;
        a.vertical_alignment = VerticalAlignment::Top;
        a.opacity = 0.6;
        m.annotations.push(a);
    }
    as_in_the_catalogue(m)
}
```

**Watch for.**
- The library has no image codecs: decode a PNG or JPEG file with
  codebrix-webgpu's `decode_png` / `decode_jpeg`, then `from_rgba`.
- An image in screen or relative units is not clipped; clones of a
  `PlotterImage` share the pixels.

### Choose the layer an annotation is drawn on

**When you want this.** A shaded region behind everything (even the
gridlines), between gridlines and data, or over the data.

**The shape.** `layer = AnnotationLayer::BelowAxes | BelowSeries |
AboveSeries` (the default). The model draws: plot-area background, BelowAxes
annotations, axes (gridlines), BelowSeries annotations, series, AboveSeries
annotations, then titles, border, axes above the series and legends.

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/annotations_shapes.rs
fn annot_layers() -> PlotModel {
    let mut m = PlotModel { title: "Annotation layers".into(), ..Default::default() };
    for position in [AxisPosition::Bottom, AxisPosition::Left] {
        let mut a = LinearAxis::new(position);
        a.minimum = 0.0;
        a.maximum = 10.0;
        a.major_gridline_style = LineStyle::Solid;
        a.major_gridline_thickness = 2.0;
        m.axes.push(a);
    }
    let mut s = LineSeries::from_points([dp(0.0, 5.0), dp(10.0, 5.0)]);
    s.color = PlotterColors::BLACK;
    s.stroke_thickness = 6.0;
    m.series.push(s);
    for (layer, x0, x1, fill, text) in [
        (AnnotationLayer::BelowAxes, 0.5, 3.0, PlotterColors::GOLD, "BelowAxes"),
        (AnnotationLayer::BelowSeries, 3.75, 6.25, PlotterColors::LIGHT_SKY_BLUE, "BelowSeries"),
        (AnnotationLayer::AboveSeries, 7.0, 9.5, PlotterColors::LIGHT_PINK, "AboveSeries"),
    ] {
        let mut a = RectangleAnnotation::new(x0, x1, 3.0, 7.0);
        a.layer = layer;
        a.fill = fill;
        a.text = text.into();
        m.annotations.push(a);
    }
    as_in_the_catalogue(m)
}
```

**See also.** "Draw axes and gridlines above the series" in
BLUEPRINTS-Plotter-Axes.md, for the axes' own layer.

### Let an annotation reach outside the axes

**When you want this.** A callout or a line that should continue into the
margins rather than stop at the plot area's edge.

**The shape.** `clip_by_x_axis` / `clip_by_y_axis` (true by default) on any
annotation; false lets it reach past that axis' range, still clipped to the
model's area.

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/annotations_shapes.rs
fn annot_clipping() -> PlotModel {
    let mut m = PlotModel { title: "Annotation clipping".into(), plot_margins: PlotterThickness::new(60.0, 40.0, 60.0, 60.0), ..Default::default() };
    for position in [AxisPosition::Bottom, AxisPosition::Left] {
        let mut a = LinearAxis::new(position);
        a.minimum = 0.0;
        a.maximum = 10.0;
        m.axes.push(a);
    }
    let mut a = RectangleAnnotation::new(-2.0, 3.0, 6.0, 12.0);
    a.fill = PlotterColor::from_argb(120, 70, 130, 180);
    a.text = "clipped".into();
    m.annotations.push(a);
    let mut a = RectangleAnnotation::new(7.0, 12.0, -2.0, 3.0);
    a.fill = PlotterColor::from_argb(120, 255, 99, 71);
    a.clip_by_x_axis = false;
    a.clip_by_y_axis = false;
    a.text = "not clipped".into();
    m.annotations.push(a);
    let mut a = LineAnnotation::linear(1.0, 0.0);
    a.clip_by_x_axis = false;
    a.clip_by_y_axis = false;
    a.color = PlotterColors::GREEN;
    a.text = "unclipped line".into();
    m.annotations.push(a);
    as_in_the_catalogue(m)
}
```

**Watch for.** An unclipped annotation reaches past the axes as far as the edge
of the model's area, so give the plot margins room for it (here fixed
`plot_margins`).

## Text in plots

### Write sub- and superscripts with math text

**When you want this.** Units and formulas in titles, axis titles, legend
entries and notes: m^{2}, H_{2}O, E_{kin}.

**The shape.** Write `^{..}` for a superscript and `_{..}` for a subscript; the
braces are required (`x^2` stays literal) and do not nest. The model's title
and subtitle, axis titles and labels, legend entries and text annotations are
drawn as math text; path and shape annotations, series labels and the tracker
are plain.

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/rendering_extras.rs
fn titled_axis(position: AxisPosition, title: &str) -> LinearAxis {
    let mut a = LinearAxis::new(position);
    a.title = title.into();
    a
}

fn line(title: &str, points: impl IntoIterator<Item = DataPoint>) -> LineSeries {
    let mut s = LineSeries::from_points(points);
    s.title = title.into();
    s
}
```

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/rendering_extras.rs
fn math_text() -> PlotModel {
    let mut m = PlotModel { title: "Math text: H_{2}O and x^{2}".into(), ..Default::default() };
    m.axes.push(titled_axis(AxisPosition::Bottom, "x^{2}"));
    m.axes.push(titled_axis(AxisPosition::Left, "E_{kin} [kg m^{2} s^{-2}]"));
    m.series.push(line(
        "y = x^{2}",
        (0..=20).map(|i| {
            let x = i as f64 / 2.0;
            DataPoint::new(x, x * x)
        }),
    ));
    let mut t = TextAnnotation::new("E = mc^{2}", DataPoint::new(3.0, 60.0));
    t.font_size = 18.0;
    m.annotations.push(t);
    m.legends.push(Legend::new(LegendPosition::TopLeft, LegendPlacement::Inside));
    as_in_the_catalogue(m)
}
```

**Watch for.** Titles and text boxes are measured as the plain markup string,
so a box around "x^{2}" is a little wider than its text.

### Choose coverage text or outline text for a plot

**Also seen in.** `samples/PlotterDemo/frontend/src/selftest/checks_text.rs` (reads the layers' render stats from `shown_plots()`)

**When you want this.** Every plot draws its text as COVERAGE TEXT by default:
crisp small text rasterised once per glyph into an atlas on whole device
pixels. You switch a plot to filled glyph OUTLINES when you want the vector
renderer's text (for example to compare, or for text that is large or turned).

**The shape.** `PlotCanvas`'s `text_rendering` property takes
`TextRendering::Outlines` or `TextRendering::COVERAGE` (the default). Layout is
the same either way; only how glyphs reach the pixels changes. `on_layer` hands
back the canvas's `PlotLayer` once (for its stats, export, the tracker). The
page builds one model per canvas.

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/text_rendering/mod.rs
/// A line's function of x.
type LineFunction = fn(f64) -> f64;

/// The plot of every cell, at a default font size (the y range leaves room for the annotation above the peak).
pub fn comparison_model(size: f64) -> PlotModel {
    let mut m = PlotModel { title: TITLE.into(), subtitle: SUBTITLE.into(), default_font_size: size, title_font_size: size * 1.5, subtitle_font_size: size * 14.0 / 12.0, ..Default::default() };
    m.axes.push(LinearAxis { axis: AxisCommon { position: AxisPosition::Bottom, title: X_TITLE.into(), major_gridline_style: LineStyle::Solid, ..Default::default() }, ..Default::default() });
    m.axes.push(LinearAxis { axis: AxisCommon { position: AxisPosition::Left, title: Y_TITLE.into(), minimum: -1.25, maximum: 1.5, major_gridline_style: LineStyle::Solid, ..Default::default() }, ..Default::default() });
    let lines: [(&str, LineFunction); 3] = [("sin(x)", f64::sin), ("cos(x)", f64::cos), ("e^{-x/4} sin(2x)", |x| (-x / 4.0).exp() * (2.0 * x).sin())];
    for (title, f) in lines {
        let mut s = LineSeries::from_points((0..=200).map(|i| {
            let x = i as f64 * 0.05;
            DataPoint::new(x, f(x))
        }));
        s.title = title.into();
        m.series.push(s);
    }
    let mut legend = Legend::new(LegendPosition::TopRight, LegendPlacement::Inside);
    legend.legend_background = PlotterColor::from_argb(230, 255, 255, 255);
    legend.legend_border = PlotterColors::LIGHT_GRAY;
    m.legends.push(legend);
    m.annotations.push(TextAnnotation::new(ANNOTATION, DataPoint::new(std::f64::consts::FRAC_PI_2, 1.0)));
    as_in_the_catalogue(m)
}

/// Which column a plot is in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Column {
    /// `TextRendering::Outlines`.
    Outline,
    /// The library's default, coverage text.
    Coverage,
}

impl Column {
    /// The column's text setting.
    pub fn text_rendering(self) -> TextRendering {
        match self {
            Column::Outline => TextRendering::Outlines,
            Column::Coverage => TextRendering::COVERAGE,
        }
    }
}
```

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/text_rendering/mod.rs
/// One plot of the grid.
#[component]
fn PlotCell(model: SharedPlotModel, fonts: FontRegistry, column: Column, size: f64) -> Element {
    let which = match column {
        Column::Outline => "outline",
        Column::Coverage => "coverage",
    };
    let on_layer = move |layer: PlotLayer| SHOWN.with(|s| s.borrow_mut().push(ShownPlot { column, size, layer }));
    rsx! {
        PlotCanvas {
            model,
            fonts,
            text_rendering: column.text_rendering(),
            leave_wheel_to_page: true,
            on_layer,
            id: "text-{which}-{size}",
            label: "The comparison plot, {which} text, {size} px",
            class: "h-[340px] w-[520px] border border-slate-200",
            unavailable_class: "rounded border border-amber-400 bg-amber-50 p-4 text-amber-900",
        }
    }
}
```

**Watch for.**
- Each canvas needs its own `SharedPlotModel` (each keeps its own layout
  state), so the page builds a model per canvas rather than sharing one.
- Coverage text falls back to outlines by itself for text turned by an angle
  that is not a quarter turn and for glyphs above 64 device pixels; nothing
  breaks (those texts look as with Outlines).
- An opaque model `background` gives coverage text a known colour to correct
  its edges for; with no background the canvas is transparent and the page's
  colour is used through the browser's own blend.
- `default_font_size`, `title_font_size` and `subtitle_font_size` on the model
  scale all text at once.

**See also.** AGENT-README "TEXT RENDERING: COVERAGE TEXT BY DEFAULT, OUTLINES
ON REQUEST".

### Draw a plot in the hand-drawn style

**When you want this.** An informal, sketched look for a presentation or a
playful page.

**The shape.** `model.use_hand_drawn_style(XkcdRenderingOptions::default())`
wraps the render context: lines, polygons, rectangles and ellipses are drawn
wobbly. `XkcdRenderingOptions` has `distortion_factor`,
`interpolation_distance`, `font_family` (None: fonts left as they are),
`thickness_scale`, `seed`, `passes`.

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/rendering_extras.rs
fn xkcd_decorator() -> PlotModel {
    let mut m = PlotModel { title: "Hand-drawn style".into(), ..Default::default() };
    m.use_hand_drawn_style(XkcdRenderingOptions::default());
    m.axes.push(titled_axis(AxisPosition::Bottom, "time"));
    m.axes.push(titled_axis(AxisPosition::Left, "interest"));
    let mut plan = line("plan", (0..=20).map(|i| DataPoint::new(i as f64, 10.0 - 0.3 * i as f64)));
    plan.stroke_thickness = 2.0;
    m.series.push(plan);
    let mut reality = line("reality", (0..=20).map(|i| DataPoint::new(i as f64, 10.0 * (-(i as f64) / 4.0).exp())));
    reality.stroke_thickness = 2.0;
    m.series.push(reality);
    let mut arrow = ArrowAnnotation::new(DataPoint::new(12.0, 8.0), DataPoint::new(8.0, 3.0));
    arrow.text = "the drop".into();
    m.annotations.push(arrow);
    m.legends.push(Legend::new(LegendPosition::TopRight, LegendPlacement::Inside));
    as_in_the_catalogue(m)
}
```

**Watch for.**
- The wobble is seeded per shape from its geometry, so a still plot never
  shimmers.
- To get hand-written text, register a hand-written font and name it in
  `font_family`; with None the plot keeps its own fonts.
