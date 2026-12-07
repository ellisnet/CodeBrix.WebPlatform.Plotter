# CodeBrix.WebPlatform.Plotter Blueprints: Series, axes and annotations of your own

These recipes cover extending the plotter from an application, against its
public traits only. A series of your own - here a lollipop series with a label
per item - declares its common part and its look fields, reports its data
extent and widens only the axes that accept its values, takes the next colour
of the model's cycle, draws from kept buffers with the selected items on top,
draws its own legend symbol, gives the tracker named placeholders of its own,
and answers hit tests from the shapes it drew.

An axis of your own (a square-root scale) overrides only its validity test, its
placement and its transform, and leaves ticks, labels, pan, zoom and reset to
the trait's defaults; an annotation of your own (a bracket over a span) draws in
data coordinates, measures its text and answers hit tests. The last recipe puts
all three in one model beside the library's own elements. Reach for this file
when no series, axis or annotation of the library draws what you need.

This file is one of the CodeBrix.WebPlatform.Plotter blueprints. The [index](BLUEPRINTS-Index.md)
lists every recipe across all of the blueprint files and explains the
conventions the code blocks follow.

## Recipes in this file

- [Declare a series type of your own](#declare-a-series-type-of-your-own)
- [Report a custom series' extent and widen only the axes that accept its values](#report-a-custom-series-extent-and-widen-only-the-axes-that-accept-its-values)
- [Take a custom series' automatic colour from the model's cycle](#take-a-custom-series-automatic-colour-from-the-models-cycle)
- [Draw a custom series with kept buffers and selected items on top](#draw-a-custom-series-with-kept-buffers-and-selected-items-on-top)
- [Draw a custom series' legend symbol](#draw-a-custom-series-legend-symbol)
- [Give a custom series a tracker with placeholders of its own](#give-a-custom-series-a-tracker-with-placeholders-of-its-own)
- [Hit-test a custom series by its drawn shapes](#hit-test-a-custom-series-by-its-drawn-shapes)
- [Write an axis of your own on the default axis behaviour](#write-an-axis-of-your-own-on-the-default-axis-behaviour)
- [Write an annotation of your own that pans, zooms and answers hit tests](#write-an-annotation-of-your-own-that-pans-zooms-and-answers-hit-tests)
- [Mix custom elements with the library's own in one model](#mix-custom-elements-with-the-librarys-own-in-one-model)

## Related blueprints

- [BLUEPRINTS-Plotter-AnimationAndInteraction.md](BLUEPRINTS-Plotter-AnimationAndInteraction.md) - hit testing and selecting the custom elements from the page
- [BLUEPRINTS-Plotter-TestingPlots.md](BLUEPRINTS-Plotter-TestingPlots.md) - checking custom elements in a recording context, then on a canvas
- [BLUEPRINTS-Plotter-Axes.md](BLUEPRINTS-Plotter-Axes.md) - the library's own axes, whose behaviour the custom axis inherits
- [BLUEPRINTS-Plotter-LineAreaAndScatterSeries.md](BLUEPRINTS-Plotter-LineAreaAndScatterSeries.md) - the library's own series, before you write one
- [BLUEPRINTS-Plotter-LegendsAnnotationsAndText.md](BLUEPRINTS-Plotter-LegendsAnnotationsAndText.md) - the library's own annotations and legends
- [BLUEPRINTS-NotYetCovered.md](BLUEPRINTS-NotYetCovered.md) - a legend, a rendering decorator or an animated series of your own, which no sample shows yet

---

## A series of your own

### Declare a series type of your own

**Also seen in.** AGENT-README "WRITING A CUSTOM SERIES, AXIS OR ANNOTATION"
(DotSeries)

**When you want this.** No library series draws what you need (here lollipops: a
stick from a base up to each value, a round head, a label per item), and you
want it to work with the model, the legend, the controller, the tracker, hit
testing, selection and every output like the library's own.

**The shape.** A struct that holds `series: SeriesCommon` (title, axis keys,
tracker format, selection), its own item type, public look fields with
`PlotterColors::AUTOMATIC` as the default colour, a private resolved colour, and
screen buffers kept between frames. The constructor sets a
`tracker_format_string` with a named placeholder of its own (`{Label}`) and
`SelectionMode::Single`. The trait's four one-line methods (`common`,
`common_mut`, `as_any`, `as_any_mut`) come first.

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/custom/lollipop_series.rs
use std::any::Any;

use codebrix_plotter::rendering::RenderContext;
use codebrix_plotter::series::tracking::{axis_title_or, format_item, hit_result, nearest_index};
use codebrix_plotter::series::{AxisRangeSink, DefaultValueCycle, Series, SeriesCommon};
use codebrix_plotter::utilities::FormatArgument;
use codebrix_plotter::{DataPoint, EdgeRenderingMode, ElementHit, HitTestArguments, LineJoin, PlotContext, PlotterColor, PlotterColors, PlotterError, PlotterRect, ScreenPoint, SelectionMode, TrackerHitResult};

/// One lollipop: where it stands, its value and a label of its own.
#[derive(Clone, Debug)]
pub struct Lollipop {
    /// The x value.
    pub x: f64,
    /// The value the stick reaches.
    pub value: f64,
    /// The item's own label (the tracker shows it as `{Label}`).
    pub label: String,
}

impl Lollipop {
    /// A lollipop.
    pub fn new(x: f64, value: f64, label: impl Into<String>) -> Lollipop {
        Lollipop { x, value, label: label.into() }
    }
}

/// The lollipop series.
#[derive(Clone, Debug)]
pub struct LollipopSeries {
    /// The members every series has (title, axis keys, tracker format, selection ...).
    pub series: SeriesCommon,
    /// The items.
    pub items: Vec<Lollipop>,
    /// Where every stick starts.
    pub base_value: f64,
    /// The colour of sticks and heads; Automatic takes the next colour of the model's cycle.
    pub color: PlotterColor,
    /// The stick's thickness.
    pub stick_thickness: f64,
    /// The head's radius, in screen units.
    pub head_radius: f64,
    /// The colour drawn (the automatic colour resolved).
    actual_color: PlotterColor,
    /// Screen buffers kept between frames (no allocation per point while drawing).
    sticks: Vec<ScreenPoint>,
    heads: Vec<PlotterRect>,
}

impl LollipopSeries {
    /// A series of items from base value 0, automatic colour; one lollipop at a time can be selected.
    pub fn new(title: &str, items: Vec<Lollipop>) -> LollipopSeries {
        let mut s = LollipopSeries {
            series: SeriesCommon { title: title.into(), tracker_format_string: "{0}\n{Label}\n{1}: {2:0.##}\n{3}: {4:0.##}".into(), ..Default::default() },
            items,
            base_value: 0.0,
            color: PlotterColors::AUTOMATIC,
            stick_thickness: 2.0,
            head_radius: 6.0,
            actual_color: PlotterColors::STEEL_BLUE,
            sticks: Vec::new(),
            heads: Vec::new(),
        };
        s.series.selection_mode = SelectionMode::Single;
        s
    }

    /// The colour drawn (after `update`).
    pub fn actual_color(&self) -> PlotterColor {
        self.actual_color
    }

    /// The screen point of an item's head and of its stick's foot.
    fn screen(&self, ctx: &PlotContext<'_>, item: &Lollipop) -> Option<(ScreenPoint, ScreenPoint)> {
        let c = &self.series;
        let (x, y) = (ctx.axis(c.x_axis_index())?, ctx.axis(c.y_axis_index())?);
        if !(x.is_valid_value(item.x) && y.is_valid_value(item.value)) {
            return None;
        }
        // A base the y axis cannot show (below a square-root axis' 0, say) starts the stick at the axis' end.
        let base = if y.is_valid_value(self.base_value) { self.base_value } else { y.common().clip_minimum() };
        Some((x.transform_xy(item.x, item.value, y), x.transform_xy(item.x, base, y)))
    }
}

impl Series for LollipopSeries {
    fn common(&self) -> &SeriesCommon {
        &self.series
    }
    fn common_mut(&mut self) -> &mut SeriesCommon {
        &mut self.series
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }

```

**Watch for.** There is no blanket `Any` implementation: the four methods are what
make `model.series.get_as::<LollipopSeries>(i)` work.

### Report a custom series' extent and widen only the axes that accept its values

**When you want this.** Your series must take part in automatic axis ranges
without breaking axes that refuse some values (a square-root axis refuses
negatives, a log axis refuses zero).

**The shape.** `update_max_min` sets the data extent with
`series.set_data_extent(..)` from finite values (the base value included, since
the sticks start there). `update_axis_max_min` is THE AXIS-RANGE CONTRACT: the
only place the series widens axes, through the `AxisRangeSink`, with
`include_values(axis_index, values)` so each axis takes only what it accepts.

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/custom/lollipop_series.rs
    /// The data extent: the items, and the base value (the sticks start there).
    fn update_max_min(&mut self) {
        let finite = |v: &f64| v.is_finite();
        let xs = self.items.iter().map(|i| i.x).filter(finite);
        let ys = self.items.iter().map(|i| i.value).chain(std::iter::once(self.base_value)).filter(finite);
        let (min_x, max_x) = xs.fold((f64::NAN, f64::NAN), |(a, b), v| (a.min(v), b.max(v)));
        let (min_y, max_y) = ys.fold((f64::NAN, f64::NAN), |(a, b), v| (a.min(v), b.max(v)));
        self.series.set_data_extent(min_x, max_x, min_y, max_y);
    }

    /// The axis-range contract: each axis gets only the values it accepts (a square-root axis refuses negatives,
    /// so the raw extent must not be included).
    fn update_axis_max_min(&self, sink: &mut AxisRangeSink<'_>) {
        let (xi, yi) = (self.series.x_axis_index(), self.series.y_axis_index());
        sink.include_values(xi, self.items.iter().map(|i| i.x));
        sink.include_values(yi, self.items.iter().map(|i| i.value).chain(std::iter::once(self.base_value)));
    }
```

### Take a custom series' automatic colour from the model's cycle

**When you want this.** Your series should get the next colour of the model's
colour cycle unless the application set one, like the library's series do.

**The shape.** `set_default_values` resolves `actual_color` from
`cycle.next_color()` when `color.is_automatic()`; drawing uses the resolved
colour through `selectable_color`, which swaps in the model's selection colour
when the series is selected.

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/custom/lollipop_series.rs
    fn set_default_values(&mut self, cycle: &mut DefaultValueCycle<'_>) {
        self.actual_color = if self.color.is_automatic() { cycle.next_color() } else { self.color };
    }
```

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/custom/lollipop_series.rs
    /// The colour drawn (after `update`).
    pub fn actual_color(&self) -> PlotterColor {
        self.actual_color
    }
```

### Draw a custom series with kept buffers and selected items on top

**When you want this.** The series' `render` must be cheap every frame and show
item selection.

**The shape.** A helper maps an item to screen points through the resolved axes
(`ctx.axis(index)`, `x.transform_xy(x, y, y_axis)`), skipping values
`is_valid_value` refuses, and starts a stick at the axis' clip minimum when the
base cannot be shown. `render` takes the kept buffers with `std::mem::take`,
fills them, draws all sticks with one `draw_line_segments` and all heads with one
`draw_ellipses`, then draws each selected item again in
`selectable_item_color`, and puts the buffers back.

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/custom/lollipop_series.rs
    /// The screen point of an item's head and of its stick's foot.
    fn screen(&self, ctx: &PlotContext<'_>, item: &Lollipop) -> Option<(ScreenPoint, ScreenPoint)> {
        let c = &self.series;
        let (x, y) = (ctx.axis(c.x_axis_index())?, ctx.axis(c.y_axis_index())?);
        if !(x.is_valid_value(item.x) && y.is_valid_value(item.value)) {
            return None;
        }
        // A base the y axis cannot show (below a square-root axis' 0, say) starts the stick at the axis' end.
        let base = if y.is_valid_value(self.base_value) { self.base_value } else { y.common().clip_minimum() };
        Some((x.transform_xy(item.x, item.value, y), x.transform_xy(item.x, base, y)))
    }
}
```

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/custom/lollipop_series.rs
    fn render(&mut self, rc: &mut dyn RenderContext, ctx: &PlotContext<'_>) -> Result<(), PlotterError> {
        let mut sticks = std::mem::take(&mut self.sticks);
        let mut heads = std::mem::take(&mut self.heads);
        sticks.clear();
        heads.clear();
        let mode = self.series.element.edge_rendering_mode;
        let r = self.head_radius;
        // Items drawn in the series' colour first, then each selected item in the selection colour over it.
        for item in &self.items {
            if let Some((head, foot)) = self.screen(ctx, item) {
                sticks.push(foot);
                sticks.push(head);
                heads.push(PlotterRect::new(head.x - r, head.y - r, 2.0 * r, 2.0 * r));
            }
        }
        let color = self.series.selectable_color(self.actual_color, &ctx.defaults);
        rc.draw_line_segments(&sticks, color, self.stick_thickness, mode, None, LineJoin::Miter);
        rc.draw_ellipses(&heads, color, PlotterColors::WHITE, 1.5, mode);
        for (i, item) in self.items.iter().enumerate() {
            if self.series.is_item_selected(i) {
                if let Some((head, foot)) = self.screen(ctx, item) {
                    let selected = self.series.selectable_item_color(color, i, &ctx.defaults);
                    rc.draw_line_segments(&[foot, head], selected, self.stick_thickness, mode, None, LineJoin::Miter);
                    rc.draw_ellipse(PlotterRect::new(head.x - r, head.y - r, 2.0 * r, 2.0 * r), selected, PlotterColors::WHITE, 1.5, mode);
                }
            }
        }
        self.sticks = sticks;
        self.heads = heads;
        Ok(())
    }
```

**Watch for.** A series drawn inside `model.render` is clipped by the model; code
of your own must never reach its own model through `SharedPlotModel::read` /
`update` from inside a render (it is borrowed then: use the `try_` twins).

### Draw a custom series' legend symbol

**When you want this.** The legend should show your series with a symbol of its
own instead of a line.

**The shape.** `render_legend(rc, legend_box, ctx)` draws in the box the legend
gives: a short stick from the box's bottom and a head sized to the box.

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/custom/lollipop_series.rs
    /// The legend symbol: a short stick with its head, in the legend's box.
    fn render_legend(&self, rc: &mut dyn RenderContext, legend_box: PlotterRect, ctx: &PlotContext<'_>) {
        let color = self.series.selectable_color(self.actual_color, &ctx.defaults);
        let c = legend_box.center();
        let r = (legend_box.height * 0.3).min(self.head_radius);
        let foot = ScreenPoint::new(c.x, legend_box.bottom());
        let head = ScreenPoint::new(c.x, legend_box.top + r + 1.0);
        rc.draw_line(&[foot, head], color, self.stick_thickness, EdgeRenderingMode::Automatic, None, LineJoin::Miter);
        rc.draw_ellipse(PlotterRect::new(head.x - r, head.y - r, 2.0 * r, 2.0 * r), color, PlotterColors::WHITE, 1.0, EdgeRenderingMode::Automatic);
    }
```

### Give a custom series a tracker with placeholders of its own

**When you want this.** Hovering your series should show the tracker at the
nearest item, with the item's own fields (a label) in the text.

**The shape.** `get_nearest_point(ctx, point, interpolate)` returns `None` when
asked to interpolate (the tracker then asks again with `false`), finds the
nearest head with `series::tracking::nearest_index`, formats the series'
`tracker_format_string` with `format_item` - the five usual positional
arguments (`{0}` title, `{1}` x axis title, `{2}` x value, `{3}` y axis title,
`{4}` y value) plus named ones (`{Label}`, `{X}`, `{Value}`) - and builds the
result with `hit_result`.

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/custom/lollipop_series.rs
    /// The tracker: the nearest head (lollipops are never interpolated). `{0}`..`{4}` are the XY series' usual
    /// arguments; `{Label}`, `{X}`, `{Value}` the item's own members.
    fn get_nearest_point(&self, ctx: &PlotContext<'_>, point: ScreenPoint, interpolate: bool) -> Option<TrackerHitResult> {
        if interpolate {
            return None;
        }
        let c = &self.series;
        let (xi, yi) = (c.x_axis_index(), c.y_axis_index());
        let (x, y) = (ctx.axis(xi)?, ctx.axis(yi)?);
        let (i, _) = nearest_index(self.items.iter().enumerate().filter_map(|(i, item)| self.screen(ctx, item).map(|(head, _)| (i, head))), point)?;
        let item = &self.items[i];
        let (xv, yv) = (x.get_value(item.x), y.get_value(item.value));
        let args: [&dyn FormatArgument; 5] = [&c.title.as_str(), &axis_title_or(x, "X"), &*xv, &axis_title_or(y, "Y"), &*yv];
        let named: [(&str, &dyn FormatArgument); 3] = [("Label", &item.label.as_str()), ("X", &item.x), ("Value", &item.value)];
        let text = format_item(&c.tracker_format_string, &args, &named).unwrap_or_else(|e| e.message().to_string());
        Some(hit_result(ctx, xi, yi, DataPoint::new(item.x, item.value), x.transform_xy(item.x, item.value, y), i as f64, Some(i), text))
    }
```

**Watch for.** A bad format string is not a panic: `format_item` returns an error
whose message becomes the tracker text.

### Hit-test a custom series by its drawn shapes

**When you want this.** A click should find your series and the item under the
pointer, by what is actually drawn (heads and sticks), within a tolerance.

**The shape.** `hit_test(ctx, args)` measures the distance from `args.point` to
each head (minus its radius) and to each stick (segment distance minus half
the thickness), keeps the nearest within `args.tolerance`, and returns an
`ElementHit` with the item's index.

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/custom/lollipop_series.rs
    /// A hit on a head (within its radius plus the tolerance) or on a stick (within half its thickness plus the
    /// tolerance); the item is the lollipop's index.
    fn hit_test(&self, ctx: &PlotContext<'_>, args: &HitTestArguments) -> Option<ElementHit> {
        let mut best: Option<(f64, usize, ScreenPoint)> = None;
        for (i, item) in self.items.iter().enumerate() {
            let Some((head, foot)) = self.screen(ctx, item) else { continue };
            let head_distance = (head.distance_to(args.point) - self.head_radius).max(0.0);
            let (stick_distance, on_stick) = distance_to_segment(args.point, foot, head);
            let stick_distance = (stick_distance - self.stick_thickness / 2.0).max(0.0);
            let (d, p) = if head_distance <= stick_distance { (head_distance, head) } else { (stick_distance, on_stick) };
            if d <= args.tolerance && best.is_none_or(|(b, _, _)| d < b) {
                best = Some((d, i, p));
            }
        }
        best.map(|(_, i, p)| ElementHit { nearest_hit_point: p, item: Some(i), index: i as f64 })
    }
}

/// The distance from `p` to the segment a..b, and the nearest point on it.
fn distance_to_segment(p: ScreenPoint, a: ScreenPoint, b: ScreenPoint) -> (f64, ScreenPoint) {
    let (dx, dy) = (b.x - a.x, b.y - a.y);
    let length2 = dx * dx + dy * dy;
    let t = if length2 > 0.0 { (((p.x - a.x) * dx + (p.y - a.y) * dy) / length2).clamp(0.0, 1.0) } else { 0.0 };
    let q = ScreenPoint::new(a.x + t * dx, a.y + t * dy);
    (q.distance_to(p), q)
}
```

**Watch for.** Hit tests answer from what was drawn last: a model that was never
rendered hits nothing.

## An axis and an annotation of your own

### Write an axis of your own on the default axis behaviour

**Also seen in.** AGENT-README "AN AXIS" (the same axis, without the guards)

**When you want this.** A non-linear scale the library does not have (here a
square-root scale), with ticks, labels, gridlines, pan, zoom and reset working
without code of your own.

**The shape.** A struct holding `axis: AxisCommon` (made with
`AxisCommon::at(position)`, `absolute_minimum = 0.0` so padding never goes below
0). It overrides only `is_valid_value`, `update_transform` (the default
placement from `axes::defaults::update_transform`, then its own scale and
offset through `set_scale_and_offset`, and the clip range), `transform` and
`inverse_transform`. Everything else is the trait's default, which calls this
axis' own transform - so the controller's drag and wheel move the range in
square-root space and stop where an end would become invalid.

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/custom/sqrt_axis.rs
//! AN AXIS OF THE APPLICATION'S OWN: a square-root axis (screen position proportional to the square root of the
//! value), written against the plotter's public `Axis` trait and the default behaviour it exposes in
//! `axes::defaults`. Its own code is the transform, its inverse and its placement (`update_transform`); the range,
//! the ticks, the labels, the measuring, the drawing AND pan, zoom and reset are the trait's defaults - they go
//! through THIS axis' transform (so pan and zoom move the range in square-root space) and stop at the edge of what
//! it can show (values below 0).

use std::any::Any;

use codebrix_plotter::axes::{defaults, Axis, AxisCommon, AxisPosition};
use codebrix_plotter::PlotterRect;

/// The square-root axis: `screen = (sqrt(value) - offset) * scale` (a signed root, so that the transform and its
/// inverse are monotonic everywhere). Negative values cannot be shown.
#[derive(Clone, Debug)]
pub struct SqrtAxis {
    /// The members every axis has (position, key, title, gridlines, limits ...).
    pub axis: AxisCommon,
}

impl SqrtAxis {
    /// An axis at a position; its absolute minimum is 0 (the padding never reaches below 0).
    pub fn new(position: AxisPosition) -> SqrtAxis {
        let mut axis = AxisCommon::at(position);
        axis.absolute_minimum = 0.0;
        SqrtAxis { axis }
    }

    /// The scale and offset of the square-root transform for the current actual range and screen ends.
    fn update_sqrt_transform(&mut self) {
        let c = &mut self.axis;
        let (lo, hi) = (c.actual_minimum().max(0.0).sqrt(), c.actual_maximum().max(0.0).sqrt());
        let (da, db) = c.data_screen_range();
        if hi > lo && db != da {
            let scale = (db - da) / (hi - lo);
            c.set_scale_and_offset(scale, lo - da / scale);
        }
        let (min, max) = (c.actual_minimum(), c.actual_maximum());
        c.set_clip_range(min, max);
    }
}

impl Axis for SqrtAxis {
    fn common(&self) -> &AxisCommon {
        &self.axis
    }
    fn common_mut(&mut self) -> &mut AxisCommon {
        &mut self.axis
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }

    fn is_valid_value(&self, value: f64) -> bool {
        value >= 0.0 && self.axis.is_valid_value_default(value)
    }

    fn update_transform(&mut self, plot_area: PlotterRect) {
        // The ends, margins and screen length as any axis, then this axis' own scale.
        defaults::update_transform(&mut self.axis, plot_area);
        self.update_sqrt_transform();
    }

    fn transform(&self, x: f64) -> f64 {
        (x.signum() * x.abs().sqrt() - self.axis.offset()) * self.axis.scale()
    }

    fn inverse_transform(&self, sx: f64) -> f64 {
        let u = if self.axis.scale() != 0.0 { sx / self.axis.scale() + self.axis.offset() } else { self.axis.offset() };
        u * u.abs()
    }
}
```

**Watch for.** The sample guards `hi > lo && db != da` before dividing and a zero
scale in `inverse_transform`; keep those guards.

### Write an annotation of your own that pans, zooms and answers hit tests

**When you want this.** A marker the library does not have (here a bracket over an
x span with a text), placed in data coordinates so it moves with pan and zoom.

**The shape.** A struct holding `annotation: AnnotationCommon` (layer, axis keys,
clipping, font, selection). `render` resolves the axes with
`ctx.axis(c.x_axis_index())`, transforms with `transform_xy`, draws through
`rc` in `selectable_color`, draws its text with the element's
`actual_font` / `actual_font_size` / `font_weight`, measures it with
`rc.measure_text` and keeps the text's box. `hit_test` answers on any of the
three lines within the tolerance or inside the kept text box.

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/custom/bracket_annotation.rs
//! AN ANNOTATION OF THE APPLICATION'S OWN: a bracket over a span of x values at a y value, with a text above it (a
//! "this range" marker). Written against the plotter's public `Annotation` trait only: it draws in data
//! coordinates through its resolved axes, so it pans and zooms with the plot, honours selection, and answers hit
//! tests (on its lines, or inside its text).

use std::any::Any;

use codebrix_plotter::annotations::{Annotation, AnnotationCommon};
use codebrix_plotter::rendering::RenderContext;
use codebrix_plotter::{ElementHit, HitTestArguments, HorizontalAlignment, LineJoin, PlotContext, PlotterColor, PlotterColors, PlotterError, PlotterRect, ScreenPoint, VerticalAlignment};

/// The bracket.
#[derive(Clone, Debug)]
pub struct BracketAnnotation {
    /// The members every annotation has (layer, axis keys, clipping, font, selection ...).
    pub annotation: AnnotationCommon,
    /// Where the span starts (x).
    pub x0: f64,
    /// Where the span ends (x).
    pub x1: f64,
    /// The height of the bracket's bar (y).
    pub y: f64,
    /// The text above the bar.
    pub text: String,
    /// The colour of the lines.
    pub color: PlotterColor,
    /// The thickness of the lines.
    pub stroke_thickness: f64,
    /// How far the two ends reach down from the bar, in screen units.
    pub tick_length: f64,
    /// The text's box at the last render (the hit test answers a point inside it).
    text_box: Option<PlotterRect>,
}

impl BracketAnnotation {
    /// A bracket over `x0..x1` at `y`.
    pub fn new(x0: f64, x1: f64, y: f64, text: impl Into<String>) -> BracketAnnotation {
        BracketAnnotation { annotation: AnnotationCommon::default(), x0, x1, y, text: text.into(), color: PlotterColors::DARK_SLATE_GRAY, stroke_thickness: 1.5, tick_length: 8.0, text_box: None }
    }

    /// The bracket's polyline on screen: left foot, left end of the bar, right end, right foot.
    fn polyline(&self, ctx: &PlotContext<'_>) -> Option<[ScreenPoint; 4]> {
        let c = &self.annotation;
        let (x, y) = (ctx.axis(c.x_axis_index())?, ctx.axis(c.y_axis_index())?);
        if !(x.is_valid_value(self.x0) && x.is_valid_value(self.x1) && y.is_valid_value(self.y)) {
            return None;
        }
        let (a, b) = (x.transform_xy(self.x0, self.y, y), x.transform_xy(self.x1, self.y, y));
        let t = self.tick_length;
        Some([ScreenPoint::new(a.x, a.y + t), a, b, ScreenPoint::new(b.x, b.y + t)])
    }
}

impl Annotation for BracketAnnotation {
    fn common(&self) -> &AnnotationCommon {
        &self.annotation
    }
    fn common_mut(&mut self) -> &mut AnnotationCommon {
        &mut self.annotation
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }

    fn render(&mut self, rc: &mut dyn RenderContext, ctx: &PlotContext<'_>) -> Result<(), PlotterError> {
        self.text_box = None;
        let Some(line) = self.polyline(ctx) else { return Ok(()) };
        let c = &self.annotation;
        let color = c.selectable_color(self.color, &ctx.defaults);
        rc.draw_line(&line, color, self.stroke_thickness, c.edge_rendering_mode, None, LineJoin::Miter);
        if !self.text.is_empty() {
            let (font, size, weight) = (c.actual_font(&ctx.defaults), c.actual_font_size(&ctx.defaults), c.font_weight);
            let anchor = ScreenPoint::new((line[1].x + line[2].x) / 2.0, line[1].y - 4.0);
            let text_color = c.selectable_color(c.actual_text_color(&ctx.defaults), &ctx.defaults);
            rc.draw_text(anchor, &self.text, text_color, font, size, weight, 0.0, HorizontalAlignment::Center, VerticalAlignment::Bottom, None);
            let measured = rc.measure_text(&self.text, font, size, weight);
            self.text_box = Some(PlotterRect::new(anchor.x - measured.width / 2.0, anchor.y - measured.height, measured.width, measured.height));
        }
        Ok(())
    }

    /// A hit on one of the bracket's three lines (within the tolerance) or inside its text; `item` None.
    fn hit_test(&self, ctx: &PlotContext<'_>, args: &HitTestArguments) -> Option<ElementHit> {
        let line = self.polyline(ctx)?;
        let p = args.point;
        let nearest = line.windows(2).map(|s| nearest_on_segment(p, s[0], s[1])).min_by(|a, b| a.distance_to(p).total_cmp(&b.distance_to(p)))?;
        if nearest.distance_to(p) <= args.tolerance + self.stroke_thickness / 2.0 {
            return Some(ElementHit { nearest_hit_point: nearest, item: None, index: 0.0 });
        }
        self.text_box.filter(|b| b.contains_point(p)).map(|_| ElementHit { nearest_hit_point: p, item: None, index: 0.0 })
    }
}

fn nearest_on_segment(p: ScreenPoint, a: ScreenPoint, b: ScreenPoint) -> ScreenPoint {
    let (dx, dy) = (b.x - a.x, b.y - a.y);
    let length2 = dx * dx + dy * dy;
    let t = if length2 > 0.0 { (((p.x - a.x) * dx + (p.y - a.y) * dy) / length2).clamp(0.0, 1.0) } else { 0.0 };
    ScreenPoint::new(a.x + t * dx, a.y + t * dy)
}
```

## Putting them together

### Mix custom elements with the library's own in one model

**When you want this.** Your series, axis and annotation are pushed into a model
like any element and combined with library series and legends.

**The shape.** `m.axes.push(SqrtAxis::new(..))`,
`m.series.push(LollipopSeries::new(..))`,
`m.annotations.push(BracketAnnotation::new(..))` beside a library
`LinearAxis`, `LineSeries` and `Legend`. Fields of the custom axis' common
struct are reached through its `axis` field.

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/custom/mod.rs
mod bracket_annotation;
mod lollipop_series;
mod sqrt_axis;

use std::cell::RefCell;
use std::rc::Rc;

use codebrix_plotter::axes::{AxisPosition, LinearAxis};
use codebrix_plotter::browser::PlotCanvas;
use codebrix_plotter::legends::{Legend, LegendPlacement, LegendPosition};
use codebrix_plotter::series::LineSeries;
use codebrix_plotter::{DataPoint, ElementRef, HitTestArguments, HitTestResult, LineStyle, PlotController, PlotModel, PlotterColors, ScreenPoint, SharedPlotModel, TrackerHitResult};
use dioxus::prelude::*;

pub use bracket_annotation::BracketAnnotation;
pub use lollipop_series::{Lollipop, LollipopSeries};
pub use sqrt_axis::SqrtAxis;
```

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/custom/mod.rs
/// The months the lollipops stand on, and their values (spanning 0..10 000, so the square-root scale shows).
pub const REQUESTS: [(&str, f64); 12] = [
    ("Jan", 150.0),
    ("Feb", 420.0),
    ("Mar", 980.0),
    ("Apr", 1650.0),
    ("May", 2300.0),
    ("Jun", 3900.0),
    ("Jul", 4700.0),
    ("Aug", 6100.0),
    ("Sep", 8300.0),
    ("Oct", 640.0),
    ("Nov", 60.0),
    ("Dec", 9800.0),
];

/// The bracket's span (x), height (y) and text.
pub const BRACKET: (f64, f64, f64, &str) = (4.0, 6.0, 7000.0, "Q2 campaign");

/// The plot of the page: the custom lollipop series and the library's line series on a linear x axis and the custom
/// square-root y axis, the custom bracket annotation, a legend.
pub fn custom_model() -> PlotModel {
    let mut m = PlotModel { title: "Custom elements".into(), subtitle: "a lollipop series, a square-root axis and a bracket annotation, written in this application".into(), ..Default::default() };
    let mut x = LinearAxis::new(AxisPosition::Bottom);
    x.title = "Month".into();
    x.minimum = 0.0;
    x.maximum = 13.0;
    x.major_step = 1.0;
    x.major_gridline_style = LineStyle::Dot;
    m.axes.push(x);
    let mut y = SqrtAxis::new(AxisPosition::Left);
    y.axis.title = "Requests (square-root scale)".into();
    y.axis.major_gridline_style = LineStyle::Dot;
    y.axis.maximum_padding = 0.05;
    m.axes.push(y);
    let items = REQUESTS.iter().enumerate().map(|(i, (label, v))| Lollipop::new(i as f64 + 1.0, *v, *label)).collect();
    m.series.push(LollipopSeries::new("requests", items));
    // y = 70 x^2 is a straight line on the square-root axis.
    let mut trend = LineSeries::from_points((0..=26).map(|i| {
        let x = i as f64 / 2.0;
        DataPoint::new(x, 70.0 * x * x)
    }));
    trend.title = "70 x², straight on this axis".into();
    trend.color = PlotterColors::DARK_ORANGE;
    trend.line_style = LineStyle::Dash;
    m.series.push(trend);
    let (x0, x1, y, text) = BRACKET;
    m.annotations.push(BracketAnnotation::new(x0, x1, y, text));
    m.legends.push(Legend::new(LegendPosition::TopLeft, LegendPlacement::Inside));
    as_in_the_catalogue(m)
}
```
