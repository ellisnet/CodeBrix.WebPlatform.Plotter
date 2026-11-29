//! `LinearBarSeries`: bars at data points on a numeric x axis (C# `LinearBarSeries`), observed
//! in the .NET library (`out_linearbar.txt`, `out_extra.txt`,
//! `out_tracker.txt`, `out_legendsym.txt`).

use std::any::Any;
use std::cell::Cell;
use std::fmt;
use std::ops::{Deref, DerefMut};

use super::super::line_series_render::tracker_text;
use super::super::tracking::hit_result;
use crate::axes::Axis;
use crate::model::{ElementHit, HitTestArguments, PlotContext, TrackerHitResult};
use crate::rendering::RenderContext;
use crate::series::{AxisRangeSink, DefaultValueCycle, Series, SeriesCommon};
use crate::{DataPoint, EdgeRenderingMode, PlotterColor, PlotterColors, PlotterError, PlotterRect, ScreenPoint};

/// Bars from `base_value` to each point, centred on the point's x, on any numeric x axis (no
/// category axis) (C# `LinearBarSeries`, a `DataPointSeries` there).
///
/// ```
/// use codebrix_plotter::series::LinearBarSeries;
/// use codebrix_plotter::{DataPoint, PlotterColor, PlotterColors};
/// let bars = LinearBarSeries {
///     points: (0..40).map(|i| DataPoint::new(i as f64, (i as f64 / 4.0).sin() + 0.2)).collect(),
///     bar_width: 8.0,
///     fill_color: PlotterColor::from_argb(200, 70, 130, 180),
///     stroke_color: PlotterColors::STEEL_BLUE,
///     stroke_thickness: 1.0,
///     negative_fill_color: PlotterColor::from_argb(200, 205, 92, 92),
///     negative_stroke_color: PlotterColors::INDIAN_RED,
///     ..Default::default()
/// };
/// # let _ = bars;
/// ```
///
/// DRAWING (observed): one `draw_rectangle` per valid point, in order, with the edge mode's
/// sharp default: from `base_value` (the y axis' clip minimum when the axis cannot show it, e.g.
/// 0 on a logarithmic axis) to the value, `bar_width` screen units wide along the x axis - or
/// narrower when the points are closer than that. A value below `base_value` takes
/// `negative_fill_color` / `negative_stroke_color` when they are set. The y axis' range
/// includes [`actual_base_line`](Self::actual_base_line) (not `base_value`). Every bar is drawn
/// (no culling). The tracker answers only inside a bar: the bar's data point, at the cursor.
///
/// DIFFERENCE FROM .NET (deliberate): the narrowing uses the smallest DISTANCE between
/// neighbouring points that differ in x (.NET takes the smallest signed step in data order:
/// unsorted points get bars wider than `bar_width`, and two points at the same x make every
/// bar zero wide).
#[derive(Clone)]
pub struct LinearBarSeries {
    /// The members every series has (the series dereferences to them).
    pub series: SeriesCommon,
    /// The bars' points (C# `Points`).
    pub points: Vec<DataPoint>,
    /// The bars' width in screen units (C# `BarWidth`, 5).
    pub bar_width: f64,
    /// The value the bars start from (C# `BaseValue`, 0).
    pub base_value: f64,
    /// The value included in the y axis' range; NaN for 0 (on a logarithmic axis: `base_value`
    /// when it is positive, else a tenth of the smallest value - observed) (C# `BaseLine`, NaN).
    pub base_line: f64,
    /// The bars' fill; Automatic for the next colour of the model's cycle (C# `FillColor`).
    pub fill_color: PlotterColor,
    /// The bars' outline colour (C# `StrokeColor`, Black).
    pub stroke_color: PlotterColor,
    /// The fill of bars below `base_value`; Undefined for `fill_color` (C# `NegativeFillColor`).
    pub negative_fill_color: PlotterColor,
    /// The outline of bars below `base_value`; Undefined for `stroke_color` (C#
    /// `NegativeStrokeColor`).
    pub negative_stroke_color: PlotterColor,
    /// The outline thickness (C# `StrokeThickness`, 0).
    pub stroke_thickness: f64,
    /// Kept for parity (C# `CanTrackerInterpolatePoints`, false): the tracker of a bar series
    /// never interpolates.
    pub can_tracker_interpolate_points: bool,
    /// What the series computed (read it through the getters).
    pub computed: LinearBarSeriesComputed,
}

/// What a linear bar series computes: its actual colour and base line.
#[derive(Clone, Debug)]
pub struct LinearBarSeriesComputed {
    pub(crate) actual_color: PlotterColor,
    pub(crate) actual_base_line: Cell<f64>,
}

impl Default for LinearBarSeriesComputed {
    fn default() -> LinearBarSeriesComputed {
        LinearBarSeriesComputed { actual_color: PlotterColors::UNDEFINED, actual_base_line: Cell::new(f64::NAN) }
    }
}

impl Default for LinearBarSeries {
    fn default() -> LinearBarSeries {
        LinearBarSeries {
            series: SeriesCommon::default(),
            points: Vec::new(),
            bar_width: 5.0,
            base_value: 0.0,
            base_line: f64::NAN,
            fill_color: PlotterColors::AUTOMATIC,
            stroke_color: PlotterColors::BLACK,
            negative_fill_color: PlotterColors::UNDEFINED,
            negative_stroke_color: PlotterColors::UNDEFINED,
            stroke_thickness: 0.0,
            can_tracker_interpolate_points: false,
            computed: LinearBarSeriesComputed::default(),
        }
    }
}

impl fmt::Debug for LinearBarSeries {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("LinearBarSeries")
            .field("series", &self.series)
            .field("points", &self.points.len())
            .field("bar_width", &self.bar_width)
            .field("base_value", &self.base_value)
            .field("base_line", &self.base_line)
            .field("fill_color", &self.fill_color)
            .finish_non_exhaustive()
    }
}

impl Deref for LinearBarSeries {
    type Target = SeriesCommon;
    fn deref(&self) -> &SeriesCommon {
        &self.series
    }
}

impl DerefMut for LinearBarSeries {
    fn deref_mut(&mut self) -> &mut SeriesCommon {
        &mut self.series
    }
}

impl LinearBarSeries {
    /// A linear bar series through points, everything else default.
    pub fn from_points(points: impl IntoIterator<Item = DataPoint>) -> LinearBarSeries {
        LinearBarSeries { points: points.into_iter().collect(), ..Default::default() }
    }

    /// The fill drawn, after `update` (C# `ActualColor`).
    pub fn actual_color(&self) -> PlotterColor {
        self.computed.actual_color
    }

    /// The value included in the y axis' range, after `update` (C# `ActualBaseLine`).
    pub fn actual_base_line(&self) -> f64 {
        self.computed.actual_base_line.get()
    }

    /// The bar width drawn, in screen units: `bar_width`, or the smallest screen distance
    /// between neighbouring points that differ in x when that is smaller.
    fn actual_bar_width(&self, x: &dyn Axis, y: &dyn Axis) -> f64 {
        let mut gap = f64::INFINITY;
        let mut previous: Option<f64> = None;
        for p in &self.points {
            if !(x.is_valid_value(p.x) && y.is_valid_value(p.y)) {
                continue;
            }
            if let Some(q) = previous {
                let d = (p.x - q).abs();
                if d > 0.0 && d < gap {
                    gap = d;
                }
            }
            previous = Some(p.x);
        }
        // On a logarithmic axis the gap is measured on the screen (a gap in data units times
        // the axis' scale means nothing there); linear axes as observed.
        let gap = if x.is_logarithmic() { self.smallest_screen_gap(x, y) } else { gap * x.common().scale().abs() };
        if gap < self.bar_width {
            gap
        } else {
            self.bar_width
        }
    }

    /// The smallest screen distance along the x axis between neighbouring valid points that
    /// differ in x (infinite for none).
    fn smallest_screen_gap(&self, x: &dyn Axis, y: &dyn Axis) -> f64 {
        let mut gap = f64::INFINITY;
        let mut previous: Option<f64> = None;
        for p in self.points.iter().filter(|p| x.is_valid_value(p.x) && y.is_valid_value(p.y)) {
            let s = x.transform(p.x);
            if let Some(q) = previous {
                let d = (s - q).abs();
                if d > 0.0 && d < gap {
                    gap = d;
                }
            }
            previous = Some(s);
        }
        gap
    }

    /// The rectangle of the bar at a point.
    fn bar_rect(&self, x: &dyn Axis, y: &dyn Axis, p: DataPoint, width: f64) -> PlotterRect {
        let base = if y.is_valid_value(self.base_value) { self.base_value } else { y.common().clip_minimum() };
        let top = x.transform_xy(p.x, p.y, y);
        let bottom = x.transform_xy(p.x, base, y);
        let h = width / 2.0;
        if x.common().is_vertical() {
            PlotterRect::create(top.x, top.y - h, bottom.x, top.y + h)
        } else {
            PlotterRect::create(top.x - h, top.y, top.x + h, bottom.y)
        }
    }

    fn nearest(&self, ctx: &PlotContext<'_>, point: ScreenPoint) -> Option<TrackerHitResult> {
        let c = &self.series;
        let (xi, yi) = (c.x_axis_index(), c.y_axis_index());
        let (x, y) = (ctx.axis(xi)?, ctx.axis(yi)?);
        let width = self.actual_bar_width(x, y);
        let (i, p) = self.points.iter().enumerate().filter(|(_, p)| x.is_valid_value(p.x) && y.is_valid_value(p.y)).find(|(_, p)| self.bar_rect(x, y, **p, width).contains_point(point))?;
        Some(hit_result(ctx, xi, yi, *p, point, i as f64, Some(i), tracker_text(c, x, y, *p, &[])))
    }
}

impl Series for LinearBarSeries {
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

    /// The animation hook (`crate::animation`): the points (x, y).
    fn animated_values(&self) -> Option<crate::animation::AnimatedValues> {
        Some(crate::animation::AnimatedValues::of_list(crate::animation::AnimatedList::points(&self.points)))
    }

    fn animated_values_into(&self, out: &mut crate::animation::AnimatedValues) -> bool {
        crate::animation::series_hooks::points_into(&self.points, out);
        true
    }

    fn set_animated_values(&mut self, values: &crate::animation::AnimatedValues) {
        if let Some(l) = values.lists.first() {
            l.write_points(&mut self.points);
        }
    }

    /// The entrance: every bar grows from `base_value`.
    fn entrance_values(&self, values: &crate::animation::AnimatedValues) -> Option<crate::animation::AnimatedValues> {
        Some(crate::animation::series_hooks::rise_from(values, 1, self.base_value))
    }

    fn update_max_min(&mut self) {
        let LinearBarSeries { series, points, .. } = self;
        series.set_data_extent_from_points(points.iter());
    }

    /// The points, and the actual base line into the y axis (observed).
    fn update_axis_max_min(&self, sink: &mut AxisRangeSink<'_>) {
        let c = &self.series;
        sink.include_points(c.x_axis_index(), c.y_axis_index(), self.points.iter());
        let log = sink.axis(c.y_axis_index()).is_some_and(|a| a.is_logarithmic());
        let base_line = if !self.base_line.is_nan() {
            self.base_line
        } else if log {
            if self.base_value > 0.0 {
                self.base_value
            } else {
                c.min_y() / 10.0
            }
        } else {
            0.0
        };
        self.computed.actual_base_line.set(base_line);
        sink.include(c.y_axis_index(), base_line);
    }

    fn set_default_values(&mut self, cycle: &mut DefaultValueCycle<'_>) {
        self.computed.actual_color = if self.fill_color.is_automatic() { cycle.next_color() } else { self.fill_color };
    }

    fn render(&mut self, rc: &mut dyn RenderContext, ctx: &PlotContext<'_>) -> Result<(), PlotterError> {
        let (Some(x), Some(y)) = (ctx.axis(self.series.x_axis_index()), ctx.axis(self.series.y_axis_index())) else {
            return Err(PlotterError::new("a linear bar series was rendered without its axes; call model.update(true) after changing the model"));
        };
        let width = self.actual_bar_width(x, y);
        let mode = self.series.element.edge_rendering_mode.get_actual(EdgeRenderingMode::PreferSharpness);
        let fill = self.computed.actual_color;
        let negative_fill = if self.negative_fill_color.is_undefined() { fill } else { self.negative_fill_color };
        let negative_stroke = if self.negative_stroke_color.is_undefined() { self.stroke_color } else { self.negative_stroke_color };
        for p in &self.points {
            if !(x.is_valid_value(p.x) && y.is_valid_value(p.y)) {
                continue;
            }
            let negative = p.y < self.base_value;
            let rect = self.bar_rect(x, y, *p, width);
            rc.draw_rectangle(rect, if negative { negative_fill } else { fill }, if negative { negative_stroke } else { self.stroke_color }, self.stroke_thickness, mode);
        }
        Ok(())
    }

    /// A square of 0.8 of the box's smaller side, in the fill and outline (observed).
    fn render_legend(&self, rc: &mut dyn RenderContext, legend_box: PlotterRect, _ctx: &PlotContext<'_>) {
        let side = legend_box.width.min(legend_box.height) * 0.8;
        let c = legend_box.center();
        let rect = PlotterRect::new(c.x - side / 2.0, c.y - side / 2.0, side, side);
        rc.draw_rectangle(rect, self.computed.actual_color, self.stroke_color, self.stroke_thickness, self.series.element.edge_rendering_mode);
    }

    fn get_nearest_point(&self, ctx: &PlotContext<'_>, point: ScreenPoint, _interpolate: bool) -> Option<TrackerHitResult> {
        self.nearest(ctx, point)
    }

    fn hit_test(&self, ctx: &PlotContext<'_>, args: &HitTestArguments) -> Option<ElementHit> {
        let hit = self.nearest(ctx, args.point)?;
        Some(ElementHit { nearest_hit_point: hit.position, item: hit.item, index: hit.index })
    }
}
