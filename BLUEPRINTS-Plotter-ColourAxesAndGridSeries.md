# CodeBrix.WebPlatform.Plotter Blueprints: Colour axes, palettes and grid series

These recipes cover colour as a third quantity. A colour axis maps values to
colours and draws its colour bar where it is placed: linear with a fixed range
and distinct colours for values outside it, logarithmic for data spanning
decades, a category colour axis for named classes, a range colour axis for
traffic-light bands, and a colour bar drawn once as a cached picture. A palette
recipe lists the palettes the library makes and shows one as a strip of cells.

The grid and field series use those axes: a heat map from a grid of values,
smooth or cell by cell, as one picture or as labelled rectangles; contour lines
alone or over a heat map; rectangles placed one by one and coloured by value;
and a vector field coloured by magnitude. Reach for this file when every point
of a surface has a value, or when a scatter or a map needs a colour scale the
reader can read back.

This file is one of the CodeBrix.WebPlatform.Plotter blueprints. The [index](BLUEPRINTS-Index.md)
lists every recipe across all of the blueprint files and explains the
conventions the code blocks follow.

## Recipes in this file

- [Map values to colours with a linear colour axis, its range and out-of-range colours](#map-values-to-colours-with-a-linear-colour-axis-its-range-and-out-of-range-colours)
- [Use a logarithmic colour axis for data spanning decades](#use-a-logarithmic-colour-axis-for-data-spanning-decades)
- [Colour discrete classes with a category colour axis](#colour-discrete-classes-with-a-category-colour-axis)
- [Colour points by explicit value ranges](#colour-points-by-explicit-value-ranges)
- [Draw the colour bar as one cached picture](#draw-the-colour-bar-as-one-cached-picture)
- [Pick a palette, and show a palette as a strip](#pick-a-palette-and-show-a-palette-as-a-strip)
- [Draw a heat map from a grid of values](#draw-a-heat-map-from-a-grid-of-values)
- [Draw contour lines, alone or over a heat map](#draw-contour-lines-alone-or-over-a-heat-map)
- [Colour rectangles by value with RectangleSeries](#colour-rectangles-by-value-with-rectangleseries)
- [Draw a vector field](#draw-a-vector-field)

## Related blueprints

- [BLUEPRINTS-Plotter-LineAreaAndScatterSeries.md](BLUEPRINTS-Plotter-LineAreaAndScatterSeries.md) - scatter points coloured through these colour axes
- [BLUEPRINTS-Plotter-Axes.md](BLUEPRINTS-Plotter-Axes.md) - the x and y axes under a heat map, and axes drawn above it
- [BLUEPRINTS-Plotter-GettingStarted.md](BLUEPRINTS-Plotter-GettingStarted.md) - the struct-update form the heat-map recipes use to keep the constructor's data
- [BLUEPRINTS-Plotter-FinancialAndPolarPlots.md](BLUEPRINTS-Plotter-FinancialAndPolarPlots.md) - the other specialised plot kinds
- [BLUEPRINTS-Plotter-Export.md](BLUEPRINTS-Plotter-Export.md) - saving a heat map as PNG or SVG
- [BLUEPRINTS-NotYetCovered.md](BLUEPRINTS-NotYetCovered.md) - colour helpers and the invalid-value colour of a colour axis, which no sample shows yet

---

## Colour axes and palettes

### Map values to colours with a linear colour axis, its range and out-of-range colours

**Also seen in.** `samples/PlotterDemo/frontend/src/pages/series_grid.rs`, `samples/PlotterDemo/frontend/src/pages/series_scatter.rs` (scatter_coloraxis)

**When you want this.** A heat map or coloured scatter whose colour scale has a
fixed range, with values outside the range shown in distinct colours, and the
colour bar placed where you want it.

**The shape.** `LinearColorAxis::new(position, palette)` with `minimum` /
`maximum` (NaN: from the data), `high_color` / `low_color` for values above or
below the range. The position (Top, Right ...) is where its colour bar is drawn.
The series takes the model's first colour axis when it names none.

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/colour_axes.rs
/// `Data[x,y] (60 x 40) = 1.2*sin(x/8)*cos(y/6)` as an interpolated heat map on 0..59 x 0..39.
fn wave_heat_map() -> HeatMapSeries {
    let data = ValueGrid::from_fn(60, 40, |x, y| 1.2 * (x as f64 / 8.0).sin() * (y as f64 / 6.0).cos());
    HeatMapSeries { interpolate: true, ..HeatMapSeries::new(0.0, 59.0, 0.0, 39.0, data) }
}

fn coloraxis_linear_top() -> PlotModel {
    let mut m = xy("Linear colour axis on top, high and low colours");
    let mut c = LinearColorAxis::new(AxisPosition::Top, PlotterPalettes::viridis(256));
    c.minimum = -1.0;
    c.maximum = 1.0;
    c.high_color = PlotterColors::MAGENTA;
    c.low_color = PlotterColors::BLACK;
    m.axes.push(c);
    m.series.push(wave_heat_map());
    as_in_the_catalogue(m)
}
```

**Watch for.** `xy` here is the grid page's public helper (`use
super::series_grid::xy;`): page files share builders through `pub fn`.

### Use a logarithmic colour axis for data spanning decades

**When you want this.** A field whose values span orders of magnitude (1 to
10 000): a linear colour scale would show only the largest values.

**The shape.** `LogarithmicColorAxis::new(position, palette)` (it holds `log:
LogarithmicAxis` and dereferences to it).

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/colour_axes.rs
fn coloraxis_logarithmic() -> PlotModel {
    let mut m = xy("Logarithmic colour axis");
    m.axes.push(LogarithmicColorAxis::new(AxisPosition::Right, PlotterPalettes::inferno(256)));
    let data = ValueGrid::from_fn(50, 40, |i, j| 10f64.powf(4.0 * i as f64 / 49.0) * (1.0 + j as f64 / 39.0));
    m.series.push(HeatMapSeries { interpolate: true, ..HeatMapSeries::new(0.0, 49.0, 0.0, 39.0, data) });
    as_in_the_catalogue(m)
}
```

### Colour discrete classes with a category colour axis

**When you want this.** A grid of class indices (land use, segmentation) where
each class has a name and a fixed colour.

**The shape.** `CategoryColorAxis::new(position, labels, palette)` with a
`PlotterPalette::new([..])` of one colour per category; the grid holds the
category index (0, 1, 2 ..); a heat map drawn as rectangles with no
interpolation.

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/colour_axes.rs
fn coloraxis_category() -> PlotModel {
    let mut m = xy("Category colour axis");
    m.axes.push(CategoryColorAxis::new(AxisPosition::Right, ["Water", "Sand", "Grass", "Rock"], PlotterPalette::new([PlotterColors::STEEL_BLUE, PlotterColors::KHAKI, PlotterColors::FOREST_GREEN, PlotterColors::GRAY])));
    let data = ValueGrid::from_fn(40, 30, |i, j| (4.0 * ((i as f64 / 5.0).sin() * (j as f64 / 4.0).cos() + 1.0) / 2.0).floor().min(3.0));
    m.series.push(HeatMapSeries { interpolate: false, render_method: HeatMapRenderMethod::Rectangles, ..HeatMapSeries::new(0.0, 39.0, 0.0, 29.0, data) });
    as_in_the_catalogue(m)
}
```

### Colour points by explicit value ranges

**When you want this.** Traffic-light colouring: below 0 blue, 0..5 green,
5..10 red, with distinct colours outside all ranges.

**The shape.** `RangeColorAxis::new(position)`, `add_range(lower, upper,
colour)` per band, `low_color` / `high_color`; the series names it by
`color_axis_key` and each point carries a value.

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/colour_axes.rs
fn coloraxis_range() -> PlotModel {
    let mut m = xy("Range colour axis");
    let mut r = RangeColorAxis::new(AxisPosition::Right);
    r.key = "r".into();
    r.low_color = PlotterColors::BLACK;
    r.high_color = PlotterColors::MAGENTA;
    r.add_range(-5.0, 0.0, PlotterColors::BLUE);
    r.add_range(0.0, 5.0, PlotterColors::GREEN);
    r.add_range(5.0, 10.0, PlotterColors::RED);
    m.axes.push(r);
    let mut rng = Lcg(71);
    let mut s = ScatterSeries { marker_type: MarkerType::Circle, marker_size: 5.0, color_axis_key: "r".into(), ..Default::default() };
    for _ in 0..150 {
        let x = 10.0 * rng.u();
        let y = 10.0 * rng.u();
        // ScatterPoint(x, y, size = NaN, value = x + y - 7): NaN size = the series' marker size.
        s.points.push(ScatterPoint::new(x, y).with_value(x + y - 7.0));
    }
    m.series.push(s);
    as_in_the_catalogue(m)
}
```

### Draw the colour bar as one cached picture

**When you want this.** A colour bar with many colours, drawn once instead of
as a rectangle per colour.

**The shape.** `render_as_image = true` on the colour axis (one cached
picture).

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/colour_axes.rs
fn coloraxis_renderasimage() -> PlotModel {
    let mut m = xy("Colour axis rendered as an image");
    let mut c = LinearColorAxis::new(AxisPosition::Right, PlotterPalettes::jet(12));
    c.render_as_image = true;
    m.axes.push(c);
    m.series.push(wave_heat_map());
    as_in_the_catalogue(m)
}
```

### Pick a palette, and show a palette as a strip

**Also seen in.** AGENT-README "VALUE TYPES, COLOURS, PALETTES AND STYLES"

**When you want this.** Choosing the colour map of a heat map or colour axis,
or showing a legend of a palette's colours.

**The shape.** `PlotterPalettes` makers take a number of colours:
`black_white_red`, `blue_white_red`, `cool`, `gray`, `hot`, `hue`,
`hue_distinct`, `jet`, `rainbow`, and the perceptual maps `cividis`,
`inferno`, `magma`, `plasma`, `viridis`; the fixed ones are
`blue_white_red31()`, `hot64()`, `hue64()`. A palette's `colors` is a plain
Vec. The strip is a one-row heat map of the palette indices drawn as rectangles
with edge coordinates, the colour axis spanning -0.5 .. n - 0.5 so every cell
gets its own colour.

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/palettes.rs
        PlotEntry { id: "palette-blackwhitered-16", description: "PlotterPalettes.BlackWhiteRed(16) as a strip of 16 cells, with its colour axis on the right.", build: || strip("BlackWhiteRed(16)", PlotterPalettes::black_white_red(16)) },
        PlotEntry { id: "palette-bluewhitered-16", description: "PlotterPalettes.BlueWhiteRed(16) as a strip of 16 cells, with its colour axis on the right.", build: || strip("BlueWhiteRed(16)", PlotterPalettes::blue_white_red(16)) },
```

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/palettes.rs
/// The palette strip of the catalogue: x 0..n (the palette index), y 0..1 hidden, the colour axis from -0.5 to
/// n - 0.5, and a heat map of n x 1 cells whose values are the indices (edge coordinates, rectangles).
fn strip(title: &str, palette: PlotterPalette) -> PlotModel {
    let n = palette.colors.len();
    let mut m = PlotModel { title: title.into(), ..Default::default() };
    m.axes.push(LinearAxis { axis: AxisCommon { position: AxisPosition::Bottom, minimum: 0.0, maximum: n as f64, title: "palette index".into(), ..Default::default() }, ..Default::default() });
    m.axes.push(LinearAxis { axis: AxisCommon { position: AxisPosition::Left, minimum: 0.0, maximum: 1.0, is_axis_visible: false, ..Default::default() }, ..Default::default() });
    let mut c = LinearColorAxis::new(AxisPosition::Right, palette);
    c.minimum = -0.5;
    c.maximum = n as f64 - 0.5;
    m.axes.push(c);
    m.series.push(HeatMapSeries {
        coordinate_definition: HeatMapCoordinateDefinition::Edge,
        interpolate: false,
        render_method: HeatMapRenderMethod::Rectangles,
        ..HeatMapSeries::new(0.0, n as f64, 0.0, 1.0, ValueGrid::from_fn(n, 1, |i, _| i as f64))
    });
    as_in_the_catalogue(m)
}
```

**Watch for.**
- A `PlotEntry`'s `build` may be a non-capturing closure (`|| strip(..)`): it
  coerces to the `fn() -> PlotModel` pointer, so one helper serves many
  registry entries.
- `PlotterPalette::new(colors)`, `PlotterPalette::interpolate(size, &stops)`
  and `palette.reverse()` make palettes of your own.
- The perceptual maps (viridis, inferno, magma, plasma, cividis) come from the
  colorous crate, which arrives with the package: do not name it yourself.

## Grid and field series

### Draw a heat map from a grid of values

**Also seen in.** AGENT-README "GRID AND FIELD"

**When you want this.** A value over a 2D grid (temperature over a surface, a
correlation matrix), coloured through a palette, smooth or cell by cell.

**The shape.** A `ValueGrid` (indexed `[(i, j)]` with i ALONG X;
`ValueGrid::from_fn(w, h, |i, j| ..)`), a `LinearColorAxis` with a palette
(it draws the colour bar; `high_color` / `low_color` for values outside its
range), and `HeatMapSeries::new(x0, x1, y0, y1, data)` with `interpolate`,
`coordinate_definition` (Center: x0..x1 are the first and last cell centres;
Edge: the outer edges) and `render_method` (Bitmap: one picture; Rectangles:
one rectangle per cell, with optional labels).

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/series_grid.rs
//! Catalogue group `series-grid`: grid and field series - heat maps (picture and rectangles), contours, rectangle
//! and vector series. Grids are `ValueGrid`s indexed `[i, j]` with i along x.
```

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/series_grid.rs
/// A model with a title, a Bottom and a Left linear axis.
pub fn xy(title: &str) -> PlotModel {
    let mut m = PlotModel { title: title.into(), ..Default::default() };
    m.axes.push(LinearAxis::new(AxisPosition::Bottom));
    m.axes.push(LinearAxis::new(AxisPosition::Left));
    m
}
```

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/series_grid.rs
fn heatmap_bitmap() -> PlotModel {
    let mut m = xy("Heat map (bitmap, interpolated)");
    let mut c = LinearColorAxis::new(AxisPosition::Right, PlotterPalettes::jet(200));
    c.high_color = PlotterColors::GRAY;
    c.low_color = PlotterColors::BLACK;
    c.key = "colors".into();
    m.axes.push(c);
    let data = ValueGrid::from_fn(100, 80, |x, y| (x as f64 / 10.0).sin() * (y as f64 / 8.0).cos());
    m.series.push(HeatMapSeries { interpolate: true, coordinate_definition: HeatMapCoordinateDefinition::Center, render_method: HeatMapRenderMethod::Bitmap, color_axis_key: "colors".into(), ..HeatMapSeries::new(0.0, 99.0, 0.0, 79.0, data) });
    as_in_the_catalogue(m)
}
```

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/series_grid.rs
fn heatmap_rectangles() -> PlotModel {
    let mut m = xy("Heat map (rectangles, labels)");
    m.axes.push(LinearColorAxis::new(AxisPosition::Right, PlotterPalettes::viridis(256)));
    let data = ValueGrid::from_fn(5, 4, |i, j| (i as f64 - 2.0).powi(2) + (j as f64 - 1.5).powi(2));
    m.series.push(HeatMapSeries {
        interpolate: false,
        coordinate_definition: HeatMapCoordinateDefinition::Center,
        render_method: HeatMapRenderMethod::Rectangles,
        label_format_string: "0.0".into(),
        label_font_size: 0.3,
        ..HeatMapSeries::new(0.0, 4.0, 0.0, 3.0, data)
    });
    as_in_the_catalogue(m)
}
```

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/series_grid.rs
fn heatmap_edge() -> PlotModel {
    let mut m = xy("Heat map (edge coordinates, not interpolated)");
    m.axes.push(LinearColorAxis::new(AxisPosition::Right, PlotterPalettes::hot(64)));
    let data = ValueGrid::from_fn(10, 6, |i, j| (i as f64 / 2.0).sin() * (j as f64 / 2.0).cos());
    m.series.push(HeatMapSeries { interpolate: false, coordinate_definition: HeatMapCoordinateDefinition::Edge, render_method: HeatMapRenderMethod::Bitmap, ..HeatMapSeries::new(0.0, 10.0, 0.0, 6.0, data) });
    as_in_the_catalogue(m)
}
```

**Watch for.**
- The Bitmap picture is rebuilt only when the data changes (`update(true)` or
  `invalidate()`), the colour mapping changes or the picture's orientation
  flips, never on a pan or zoom.
- `label_font_size` is a fraction of the cell height (0: no labels).
- The `..HeatMapSeries::new(..)` struct-update form sets the options while
  keeping the constructor's data and corners.

### Draw contour lines, alone or over a heat map

**When you want this.** Iso-lines of a surface (elevation, potential), with
default or explicit levels and colours, labelled.

**The shape.** `ContourSeries::new(data, column_coordinates, row_coordinates)`;
`contour_levels` (explicit) or `contour_level_step` (NaN: automatic),
`contour_colors`, `stroke_thickness`, `label_format_string`,
`label_background`. Over a heat map of the same grid, with an explicit colour
axis range.

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/series_grid.rs
fn peaks(x: f64, y: f64) -> f64 {
    3.0 * (1.0 - x).powi(2) * (-x * x - (y + 1.0).powi(2)).exp() - 10.0 * (x / 5.0 - x.powi(3) - y.powi(5)) * (-x * x - y * y).exp() - (-(x + 1.0).powi(2) - y * y).exp() / 3.0
}

/// The peaks surface on -3..3 in steps of 0.1 (61 x 61) and its coordinates (the same for rows and columns).
fn peaks_grid() -> (ValueGrid, Vec<f64>) {
    let xs: Vec<f64> = (0..61).map(|i| -3.0 + 0.1 * i as f64).collect();
    (ValueGrid::from_fn(61, 61, |i, j| peaks(xs[i], xs[j])), xs)
}
```

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/series_grid.rs
fn contour_peaks() -> PlotModel {
    let mut m = xy("Contour (default levels)");
    let (data, xs) = peaks_grid();
    m.series.push(ContourSeries::new(data, xs.clone(), xs));
    as_in_the_catalogue(m)
}
```

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/series_grid.rs
fn contour_over_heatmap() -> PlotModel {
    let mut m = xy("Contour levels over a heat map");
    let mut c = LinearColorAxis::new(AxisPosition::Right, PlotterPalettes::blue_white_red(64));
    c.minimum = -8.0;
    c.maximum = 8.0;
    m.axes.push(c);
    let (data, xs) = peaks_grid();
    m.series.push(HeatMapSeries { interpolate: true, ..HeatMapSeries::new(-3.0, 3.0, -3.0, 3.0, data.clone()) });
    m.series.push(ContourSeries {
        contour_levels: vec![-6.0, -4.0, -2.0, 0.0, 2.0, 4.0, 6.0, 8.0],
        contour_colors: vec![PlotterColors::NAVY, PlotterColors::BLUE, PlotterColors::STEEL_BLUE, PlotterColors::BLACK, PlotterColors::DARK_ORANGE, PlotterColors::ORANGE_RED, PlotterColors::RED, PlotterColors::DARK_RED],
        stroke_thickness: 1.5,
        label_format_string: "0".into(),
        label_background: PlotterColor::from_argb(200, 255, 255, 255),
        ..ContourSeries::new(data, xs.clone(), xs)
    });
    as_in_the_catalogue(m)
}
```

**Watch for.** `calculate_contours()` / `contours()` give the traced lines if
you need them yourself; `utilities::calculate_contour_lines` works on any grid.

### Colour rectangles by value with RectangleSeries

**When you want this.** A heat map whose cells are irregular or have gaps:
each rectangle placed explicitly and coloured by its value.

**The shape.** `RectangleSeries::from_items(..)` with `RectangleItem::new(x1, x2,
y1, y2, value)` and a colour axis in the model.

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/series_grid.rs
fn rectangle_series() -> PlotModel {
    let mut m = xy("Rectangle series");
    m.axes.push(LinearColorAxis::new(AxisPosition::Right, PlotterPalettes::plasma(256)));
    let mut items = Vec::new();
    for i in 0..6 {
        for j in 0..5 {
            let (x, y) = (i as f64, j as f64);
            items.push(RectangleItem::new(x, x + 0.9, y, y + 0.9, (x / 2.0).sin() + (y / 2.0).cos()));
        }
    }
    m.series.push(RectangleSeries::from_items(items));
    as_in_the_catalogue(m)
}
```

### Draw a vector field

**When you want this.** Arrows over a grid: wind, flow, gradients, coloured by
magnitude.

**The shape.** `VectorSeries::from_items(..)` with `VectorItem::new(origin:
DataPoint, direction: DataVector, value)` and a colour axis (the value picks
the colour). The arrow head is shaped by `arrow_head_length`,
`arrow_head_width`, `arrow_veeness` and the position members.

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/series_grid.rs
fn vector_series() -> PlotModel {
    let mut m = PlotModel { title: "Vector series".into(), ..Default::default() };
    for position in [AxisPosition::Bottom, AxisPosition::Left] {
        m.axes.push(LinearAxis { axis: AxisCommon { position, minimum_padding: 0.05, maximum_padding: 0.05, ..Default::default() }, ..Default::default() });
    }
    let mut c = LinearColorAxis::new(AxisPosition::Right, PlotterPalettes::viridis(256));
    c.title = "|v|".into();
    m.axes.push(c);
    let mut items = Vec::new();
    for i in 0..9 {
        for j in 0..9 {
            let (x, y) = (i as f64 - 4.0, j as f64 - 4.0);
            items.push(VectorItem::new(DataPoint::new(x, y), DataVector::new(-0.15 * y, 0.15 * x), (x * x + y * y).sqrt()));
        }
    }
    m.series.push(VectorSeries::from_items(items));
    as_in_the_catalogue(m)
}
```
