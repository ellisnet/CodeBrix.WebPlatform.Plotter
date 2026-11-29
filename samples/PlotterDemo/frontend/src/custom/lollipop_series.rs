//! A SERIES OF THE APPLICATION'S OWN: lollipops - a thin stick from a base value up (or down) to each value, with a
//! round head and a label of its own per item. Written as an application would, against the plotter's public
//! `Series` trait only: its own items, the axis-range contract, the automatic colour from the model's cycle,
//! drawing, the legend symbol, the tracker (with the item's own members in the tracker text) and the hit test.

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

    fn set_default_values(&mut self, cycle: &mut DefaultValueCycle<'_>) {
        self.actual_color = if self.color.is_automatic() { cycle.next_color() } else { self.color };
    }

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
