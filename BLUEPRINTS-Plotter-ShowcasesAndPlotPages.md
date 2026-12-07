# CodeBrix.WebPlatform.Plotter Blueprints: Showcase plots and pages of plots

These recipes cover a long page of plots, one under another, where each card
keeps its own model across re-renders and leaves the plain wheel to the page
so the visitor can scroll past. The fonts every card draws its text in are
fetched once and shared, as BLUEPRINTS-Plotter-GettingStarted.md shows.

The showcases are finished plots that combine several features: a min/max band
with a mean line and a reference line over a year on a month axis, two panes
stacked on one shared logarithmic axis (a Bode plot), and labelled columns with
a target line and an arrow on keyed axes. Reach for this file when you lay out
a page of plots, or want a worked example of several series, axes and
annotations in one model.

This file is one of the CodeBrix.WebPlatform.Plotter blueprints. The [index](BLUEPRINTS-Index.md)
lists every recipe across all of the blueprint files and explains the
conventions the code blocks follow.

## Recipes in this file

- [Show a list of plots, each with its own model, on a long scrolling page](#show-a-list-of-plots-each-with-its-own-model-on-a-long-scrolling-page)
- [Draw a min/max band with a mean line over a year on a month axis](#draw-a-minmax-band-with-a-mean-line-over-a-year-on-a-month-axis)
- [Stack two panes on one shared logarithmic x axis (a Bode plot)](#stack-two-panes-on-one-shared-logarithmic-x-axis-a-bode-plot)
- [Combine labelled columns, a target line and an arrow on keyed axes](#combine-labelled-columns-a-target-line-and-an-arrow-on-keyed-axes)

## Related blueprints

- [BLUEPRINTS-Plotter-GettingStarted.md](BLUEPRINTS-Plotter-GettingStarted.md) - the crates, registering fonts and PlotCanvas
- [BLUEPRINTS-Plotter-Axes.md](BLUEPRINTS-Plotter-Axes.md) - the date, logarithmic and category axes the showcases combine
- [BLUEPRINTS-Plotter-LineAreaAndScatterSeries.md](BLUEPRINTS-Plotter-LineAreaAndScatterSeries.md) - the area and line series of the band
- [BLUEPRINTS-Plotter-BarPieAndStatisticalSeries.md](BLUEPRINTS-Plotter-BarPieAndStatisticalSeries.md) - the bar series of the labelled columns
- [BLUEPRINTS-Plotter-AnimationAndInteraction.md](BLUEPRINTS-Plotter-AnimationAndInteraction.md) - leaving the wheel to a scrolling page, and the rest of a plot's input
- [BLUEPRINTS-ApplicationAndBuild.md](BLUEPRINTS-ApplicationAndBuild.md) - the backend that serves the font files, and the start-up that fetches them
- [BLUEPRINTS-NotYetCovered.md](BLUEPRINTS-NotYetCovered.md) - several plots on one canvas and layers around a plot, which no sample shows yet

---

## Pages of plots

### Show a list of plots, each with its own model, on a long scrolling page

**When you want this.** A page shows many plots one under another. Each must keep
its own model across re-renders, still be interactive, and leave the plain wheel
to the page so the visitor can scroll past it.

**The shape.** `Gallery` renders a `PlotCard` per registry entry, keyed by the
entry's id. Each card builds its model ONCE with `use_hook(||
SharedPlotModel::new((entry.build)()))` and shows a `PlotCanvas` with
`leave_wheel_to_page: true` (Ctrl + wheel zooms, drag pans, double-click resets),
a stable `id`, an accessible `label`, a size in `class`, and an
`unavailable_class` for the "WebGPU is not available" message.

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/shell.rs
/// A gallery page: the reference-picture chooser, then every plot of the registered page, each in a canvas of its own
/// at the catalogue's size (800 x 500), with its id and description.
#[component]
pub fn Gallery(slug: GallerySlug) -> Element {
    let slug = slug.0;
    let Some(found) = page(&slug) else {
        return rsx! { p { id: "page-missing", "There is no gallery page \"{slug}\"." } };
    };
    let Some(fonts) = use_fonts() else { return rsx! { FontsPending {} } };
    rsx! {
        h1 { id: "page-title", class: "text-2xl font-semibold", "{found.title}" }
        p { class: "mt-1 text-slate-600", "{found.description}" }
        ReferenceChooser {}
        div { class: "mt-4 flex flex-col gap-6",
            for entry in found.plots.iter() {
                PlotCard { key: "{entry.id}", id: entry.id, fonts: fonts.clone() }
            }
        }
    }
}

/// One plot of a gallery page: its catalogue id and description above it, the live plot (800 x 500 CSS pixels, the
/// size of the reference pictures) and, when the reference pictures were chosen, the picture of the same id beside it.
/// The plots take the web bindings, but leave the plain wheel to the page (a gallery page is long and scrolls): zoom
/// with Ctrl + wheel, drag to pan, double-click to reset.
#[component]
fn PlotCard(id: &'static str, fonts: codebrix_webgpu_animation::text::FontRegistry) -> Element {
    let Some(entry): Option<&'static PlotEntry> = crate::pages::entry(id) else {
        return rsx! { p { "There is no plot \"{id}\"." } };
    };
    let model = use_hook(|| SharedPlotModel::new((entry.build)()));
    let picture = reference::picture(id);
    rsx! {
        figure { id: "card-{id}", class: "rounded border border-slate-200 p-3",
            figcaption { class: "mb-2",
                span { class: "font-mono text-sm font-semibold text-slate-800", "{id}" }
                span { class: "ml-2 text-sm text-slate-600", "{entry.description}" }
            }
            div { class: "flex flex-wrap gap-4",
                div { class: "flex flex-col gap-1",
                    if picture.is_some() {
                        span { class: "text-xs text-slate-500", "Live (this library, WebGPU)" }
                    }
                    PlotCanvas { model, fonts, id: "plot-{id}", label: "Catalogue plot {id}", leave_wheel_to_page: true, class: "h-[500px] w-[800px]", unavailable_class: "w-[800px] rounded border border-amber-400 bg-amber-50 p-4 text-amber-900" }
                }
                if let Some(src) = picture {
                    div { class: "flex flex-col gap-1",
                        span { class: "text-xs text-slate-500", "Reference ({id}.png)" }
                        img { id: "reference-{id}", src, width: "800", height: "500", alt: "The reference picture of {id}", class: "h-[500px] w-[800px] border border-slate-200" }
                    }
                }
            }
        }
    }
}
```

**Watch for.**
- Building the model in the component body instead of `use_hook` makes a new model
  at every render and the canvas replaces the shown one (AGENT-README COMMON
  PITFALLS).
- A plot that claims the wheel inside a long page "steals" the scroll;
  `leave_wheel_to_page` is the fix.
- `label` is the canvas's accessible name: say what the plot shows.

**See also.** "Leave the wheel to a scrolling page" in
BLUEPRINTS-Plotter-AnimationAndInteraction.md.

## Showcases

### Draw a min/max band with a mean line over a year on a month axis

**When you want this.** Daily values with a range - temperatures, prices, error
bands - shown as a shaded band with a line through it and a reference line.

**The shape.** A `DateTimeAxis` with `DateTimeIntervalType::Months` and format
"MMM"; one `AreaSeries` whose `points` are the upper values and `points2` the
lower values (same x), with a translucent `fill`; a `LineSeries` for the mean;
x values from `DateTimeAxis::to_double(PrimitiveDateTime)`; a dashed horizontal
`LineAnnotation` with a text; a legend inside. The page is one entry of the
gallery registry (`GalleryPage` / `PlotEntry`).

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/showcases.rs
/// The page.
pub const PAGE: GalleryPage = GalleryPage {
    slug: "showcases",
    title: "Showcases",
    description: "Three complete plots: daily temperatures over a year, a Bode plot in two panes, and monthly sales.",
    plots: &[
        PlotEntry { id: "showcase-temperature", description: "A year of daily temperatures: min/max band (area), mean line, freezing line annotation, month axis.", build: showcase_temperature },
        PlotEntry { id: "showcase-bode", description: "A Bode plot of a first-order low-pass (fc = 1 kHz): log frequency, magnitude and phase panes, annotations.", build: showcase_bode },
        PlotEntry { id: "showcase-sales", description: "Monthly sales columns with labels, a target line on the category axis, an arrow and a legend below.", build: showcase_sales },
    ],
};
```

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/showcases.rs
fn showcase_temperature() -> PlotModel {
    let mut m = PlotModel { title: "Daily temperature 2025".into(), subtitle: "synthetic data".into(), ..Default::default() };
    let mut x = DateTimeAxis::with_interval(AxisPosition::Bottom, DateTimeIntervalType::Months, "MMM");
    x.major_gridline_style = LineStyle::Dot;
    m.axes.push(x);
    let mut y = LinearAxis::new(AxisPosition::Left);
    y.title = "Temperature".into();
    y.unit = "°C".into();
    y.major_gridline_style = LineStyle::Dot;
    m.axes.push(y);
    let first = PrimitiveDateTime::new(Date::from_calendar_date(2025, Month::January, 1).unwrap_or(Date::MIN), Time::MIDNIGHT);
    let mut rng = Lcg(91);
    let mut band = AreaSeries { series: SeriesCommon { title: "min / max".into(), ..Default::default() }, ..Default::default() };
    band.color = PlotterColors::DARK_ORANGE;
    band.color2 = PlotterColors::DARK_ORANGE;
    band.stroke_thickness = 0.5;
    band.fill = PlotterColor::from_argb(60, 255, 140, 0);
    let mut mean = LineSeries { series: SeriesCommon { title: "mean".into(), ..Default::default() }, ..Default::default() };
    mean.color = PlotterColors::DARK_RED;
    mean.stroke_thickness = 2.0;
    for d in 0..365 {
        let t = DateTimeAxis::to_double(first + Duration::days(d));
        let mu = 10.0 - 8.0 * (2.0 * PI * (d as f64 - 15.0) / 365.0).cos();
        // lo is drawn before hi.
        let lo = mu - 4.0 - 1.5 * rng.u();
        let hi = mu + 4.0 + 1.5 * rng.u();
        band.points.push(DataPoint::new(t, hi));
        band.points2.push(DataPoint::new(t, lo));
        mean.points.push(DataPoint::new(t, mu));
    }
    m.series.push(band);
    m.series.push(mean);
    let mut freezing = LineAnnotation::horizontal(0.0);
    freezing.color = PlotterColors::BLUE;
    freezing.line_style = LineStyle::Dash;
    freezing.text = "freezing".into();
    m.annotations.push(freezing);
    m.legends.push(Legend::new(LegendPosition::TopLeft, LegendPlacement::Inside));
    as_in_the_catalogue(m)
}
```

**Watch for.** Translucent fills blend in linear light, the WebGpu family's
canvas convention, so a see-through fill over white looks paler than the same
colour blended in sRGB values (AGENT-README COMMON PITFALLS).

### Stack two panes on one shared logarithmic x axis (a Bode plot)

**When you want this.** Two quantities over the same x range that need separate
y axes stacked vertically - magnitude and phase, price and volume.

**The shape.** One `LogarithmicAxis` at the bottom keyed "f"; two left
`LinearAxis` keyed "mag" and "phase" with `start_position` / `end_position`
splitting the height (0.52..1.0 and 0.0..0.48); each series and each annotation
names its x and y keys, so a vertical line at the corner frequency is drawn in
both panes by two annotations.

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/showcases.rs
fn showcase_bode() -> PlotModel {
    let mut m = PlotModel { title: "Bode plot".into(), subtitle: "first-order low-pass, fc = 1 kHz".into(), ..Default::default() };
    let mut f = LogarithmicAxis::new(AxisPosition::Bottom);
    f.key = "f".into();
    f.title = "Frequency".into();
    f.unit = "Hz".into();
    f.major_gridline_style = LineStyle::Solid;
    f.minor_gridline_style = LineStyle::Dot;
    m.axes.push(f);
    let mut mag = LinearAxis::new(AxisPosition::Left);
    mag.key = "mag".into();
    mag.start_position = 0.52;
    mag.end_position = 1.0;
    mag.title = "Magnitude".into();
    mag.unit = "dB".into();
    mag.major_gridline_style = LineStyle::Solid;
    m.axes.push(mag);
    let mut phase = LinearAxis::new(AxisPosition::Left);
    phase.key = "phase".into();
    phase.start_position = 0.0;
    phase.end_position = 0.48;
    phase.title = "Phase".into();
    phase.unit = "°".into();
    phase.major_gridline_style = LineStyle::Solid;
    phase.minimum = -90.0;
    phase.maximum = 0.0;
    phase.major_step = 30.0;
    m.axes.push(phase);
    let series = |title: &str, y: &str, color: PlotterColor| {
        let mut s = LineSeries { series: SeriesCommon { title: title.into(), x_axis_key: "f".into(), y_axis_key: y.into(), ..Default::default() }, ..Default::default() };
        s.color = color;
        s.stroke_thickness = 2.0;
        s
    };
    let mut magnitude = series("magnitude", "mag", PlotterColors::STEEL_BLUE);
    let mut angle = series("phase", "phase", PlotterColors::INDIAN_RED);
    for i in 0..=200 {
        let f = 10f64.powf(5.0 * i as f64 / 200.0);
        let r = f / 1000.0;
        magnitude.points.push(DataPoint::new(f, -10.0 * (1.0 + r * r).log10()));
        angle.points.push(DataPoint::new(f, -r.atan() * 180.0 / PI));
    }
    m.series.push(magnitude);
    m.series.push(angle);
    let keyed = |mut a: LineAnnotation, y: &str, text: &str| {
        a.x_axis_key = "f".into();
        a.y_axis_key = y.into();
        a.color = PlotterColors::GRAY;
        a.line_style = LineStyle::Dash;
        a.text = text.into();
        a
    };
    m.annotations.push(keyed(LineAnnotation::horizontal(-3.0), "mag", "-3 dB"));
    m.annotations.push(keyed(LineAnnotation::vertical(1000.0), "mag", "fc"));
    m.annotations.push(keyed(LineAnnotation::vertical(1000.0), "phase", ""));
    as_in_the_catalogue(m)
}
```

### Combine labelled columns, a target line and an arrow on keyed axes

**When you want this.** A business chart: monthly columns with their values
inside, a target line over them, and an arrow calling out one month.

**The shape.** A `CategoryAxis::with_labels(AxisPosition::Bottom, [...])` keyed "m"
and a value axis keyed "v" with fixed limits. The `BarSeries` names the VALUE
axis as its x key and the CATEGORY axis as its y key (columns are bars with the
category axis at the bottom), with `label_format_string` and
`LabelPlacement::Inside`. The `LineSeries` uses category indices 0..11 as x on
the same keys. An `ArrowAnnotation` with a text position and alignment, and a
horizontal legend below.

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/showcases.rs
fn showcase_sales() -> PlotModel {
    let mut m = PlotModel { title: "Sales 2025".into(), ..Default::default() };
    let mut months = CategoryAxis::with_labels(AxisPosition::Bottom, ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"]);
    months.key = "m".into();
    m.axes.push(months);
    let mut v = LinearAxis::new(AxisPosition::Left);
    v.key = "v".into();
    v.minimum = 0.0;
    v.maximum = 100.0;
    v.major_gridline_style = LineStyle::Dot;
    v.title = "Units".into();
    v.unit = "k".into();
    m.axes.push(v);
    m.series.push(BarSeries {
        series: SeriesCommon { title: "sales".into(), x_axis_key: "v".into(), y_axis_key: "m".into(), ..BarSeries::default().series },
        fill_color: PlotterColors::STEEL_BLUE,
        label_format_string: "{0}".into(),
        label_placement: LabelPlacement::Inside,
        label_color: PlotterColors::WHITE,
        ..BarSeries::from_values([42.0, 38.0, 51.0, 47.0, 55.0, 61.0, 58.0, 64.0, 59.0, 66.0, 72.0, 80.0])
    });
    let mut target = LineSeries::from_points((0..12).map(|i| DataPoint::new(i as f64, 45.0 + 3.0 * i as f64)));
    target.title = "target".into();
    target.x_axis_key = "m".into();
    target.y_axis_key = "v".into();
    target.color = PlotterColors::DARK_ORANGE;
    target.stroke_thickness = 2.0;
    target.line_style = LineStyle::Dash;
    target.marker_type = MarkerType::Diamond;
    target.marker_size = 4.0;
    target.marker_fill = PlotterColors::DARK_ORANGE;
    m.series.push(target);
    let mut arrow = ArrowAnnotation::new(DataPoint::new(8.2, 93.0), DataPoint::new(10.7, 82.0));
    arrow.x_axis_key = "m".into();
    arrow.y_axis_key = "v".into();
    arrow.color = PlotterColors::BLACK;
    arrow.text = "best month".into();
    arrow.text_position = DataPoint::new(8.2, 93.0);
    arrow.text_horizontal_alignment = HorizontalAlignment::Right;
    m.annotations.push(arrow);
    let mut legend = Legend::new(LegendPosition::BottomCenter, LegendPlacement::Outside);
    legend.legend_orientation = LegendOrientation::Horizontal;
    m.legends.push(legend);
    as_in_the_catalogue(m)
}
```

**Watch for.** A `BarSeries` whose `x_axis_key` names the category axis is an
update error (AGENT-README COMMON PITFALLS).
