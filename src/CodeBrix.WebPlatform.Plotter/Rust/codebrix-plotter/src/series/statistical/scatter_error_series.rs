//! `ScatterErrorSeries` and `ScatterErrorPoint` (C# `ScatterErrorSeries`,
//! `ScatterSeries<ScatterErrorPoint>`, `ScatterErrorPoint`): a scatter series whose points carry
//! an x and a y error, drawn as error bars with stops. It BUILDS ON [`ScatterSeries`]: the markers,
//! colour axis, binning, labels and legend symbol are the scatter series' own (it keeps one inside
//! and hands it its members and points). Observed in the .NET library
//! (the observation program, sections bs4defaults, bs4draw, bs4track, bs4legend, bs4probe,
//! bs4probe3):
//!
//! - first everything a scatter series draws (markers, labels), then ALL the error bars in one
//!   `draw_line_segments` call (the error bar colour - the selection colour while the whole
//!   series is selected - and thickness, the series' edge mode, solid, bevel joined);
//! - per point (whose x and y the axes can show), the x error, then the y error, each as three
//!   segments: the error line from `v - error / 2` to `v + error / 2` through the point (the
//!   error is the bar's whole length), then the stops at its two ends, `error_bar_stop_width`
//!   units to each side;
//! - an error is drawn only when it is greater than 0 and its length on the screen is greater
//!   than `minimum_error_size` times `marker_size` (observed: C#'s documentation calls the
//!   minimum "relative to MarkerSize");
//! - the errors do not widen the axes (the data extent is the points');
//! - the tracker is the scatter series' (`interpolate` gives none), with `{5}` the colour axis'
//!   title (else "Value"), `{6}` the point's value (empty when it has none) and the named
//!   `{ErrorX}`, `{ErrorY}` too.
//!
//! DIFFERENCE FROM .NET (deliberate): an error end the axis cannot show (a negative x on a
//! logarithmic axis) is drawn at the axis' clip minimum (.NET drew it at the screen coordinate
//! -1).

use std::any::Any;
use std::fmt;
use std::ops::{Deref, DerefMut};

use crate::axes::{find_color_axis, Axis};
use crate::model::{ElementTag, PlotContext, TrackerHitResult};
use crate::rendering::RenderContext;
use crate::series::tracking::{axis_title_or, format_item, hit_result, nearest_index};
use crate::series::{AxisRangeSink, DefaultValueCycle, ScatterPoint, ScatterSeries, Series, SeriesCommon};
use crate::utilities::FormatArgument;
use crate::{DataPoint, LineJoin, MarkerType, PlotterColor, PlotterColors, PlotterError, PlotterRect, ScreenPoint};

/// A point with errors (C# `ScatterErrorPoint`).
#[derive(Clone, Debug)]
pub struct ScatterErrorPoint {
    /// The x value (C# `X`).
    pub x: f64,
    /// The y value (C# `Y`).
    pub y: f64,
    /// The error of x: the error bar's whole length, from `x - error_x / 2` to `x + error_x / 2`
    /// (C# `ErrorX`).
    pub error_x: f64,
    /// The error of y: the error bar's whole length (C# `ErrorY`).
    pub error_y: f64,
    /// The marker size of this point; NaN for the series' `marker_size` (C# `Size`).
    pub size: f64,
    /// The value the colour axis maps to the marker's colour; NaN for the series' marker fill (C#
    /// `Value`).
    pub value: f64,
    /// The application's own value (C# `Tag`).
    pub tag: Option<ElementTag>,
}

impl ScatterErrorPoint {
    /// A point with errors (C# `new ScatterErrorPoint(x, y, errorX, errorY)`).
    pub fn new(x: f64, y: f64, error_x: f64, error_y: f64) -> ScatterErrorPoint {
        ScatterErrorPoint { x, y, error_x, error_y, size: f64::NAN, value: f64::NAN, tag: None }
    }

    /// The point with a marker size of its own (C# `size` argument).
    pub fn with_size(mut self, size: f64) -> ScatterErrorPoint {
        self.size = size;
        self
    }

    /// The point with a value for the colour axis (C# `value` argument).
    pub fn with_value(mut self, value: f64) -> ScatterErrorPoint {
        self.value = value;
        self
    }

    /// The point with an application tag (C# `tag` argument).
    pub fn with_tag(mut self, tag: ElementTag) -> ScatterErrorPoint {
        self.tag = Some(tag);
        self
    }

    /// The point as a scatter point (its errors left out).
    pub fn to_scatter_point(&self) -> ScatterPoint {
        ScatterPoint { x: self.x, y: self.y, size: self.size, value: self.value, tag: self.tag.clone() }
    }
}

/// Markers with error bars (C# `ScatterErrorSeries`).
///
/// ```
/// use codebrix_plotter::series::{ScatterErrorPoint, ScatterErrorSeries};
/// use codebrix_plotter::{MarkerType, PlotModel};
///
/// let mut model = PlotModel::new();
/// model.series.push(ScatterErrorSeries {
///     marker_type: MarkerType::Circle,
///     points: vec![ScatterErrorPoint::new(1.0, 2.0, 0.2, 0.5), ScatterErrorPoint::new(2.0, 3.0, 0.0, 1.0)],
///     ..Default::default()
/// });
/// model.update(true);
/// assert_eq!(model.series[0].common().max_y(), 3.0); // the errors do not widen the axes
/// ```
#[derive(Clone)]
pub struct ScatterErrorSeries {
    /// The members every series has (the series dereferences to them).
    pub series: SeriesCommon,
    /// The points (C# `Points`).
    pub points: Vec<ScatterErrorPoint>,
    /// The marker shape (C# `MarkerType`, Square).
    pub marker_type: MarkerType,
    /// The outline of a Custom marker (C# `MarkerOutline`).
    pub marker_outline: Vec<ScreenPoint>,
    /// The marker size of points without one (C# `MarkerSize`, 5).
    pub marker_size: f64,
    /// The marker fill; Automatic for the next colour of the model's cycle (C# `MarkerFill`).
    pub marker_fill: PlotterColor,
    /// The marker outline colour (C# `MarkerStroke`, Automatic).
    pub marker_stroke: PlotterColor,
    /// The marker outline thickness (C# `MarkerStrokeThickness`, 1).
    pub marker_stroke_thickness: f64,
    /// The key of the colour axis that colours the points by value; empty for the model's first
    /// colour axis, if any (C# `ColorAxisKey`).
    pub color_axis_key: String,
    /// The screen cell size of the binning; 0 draws every point (C# `BinSize`).
    pub bin_size: i32,
    /// The composite format of the point labels; empty for none (C# `LabelFormatString`).
    pub label_format_string: String,
    /// The distance between a point and its label (C# `LabelMargin`, 6).
    pub label_margin: f64,
    /// The colour of the error bars (C# `ErrorBarColor`, black).
    pub error_bar_color: PlotterColor,
    /// The thickness of the error bars (C# `ErrorBarStrokeThickness`, 1).
    pub error_bar_stroke_thickness: f64,
    /// How far the stops reach to each side, in screen units (C# `ErrorBarStopWidth`, 4).
    pub error_bar_stop_width: f64,
    /// The smallest error drawn, relative to `marker_size`: an error bar whose length on the
    /// screen is not greater than `minimum_error_size * marker_size` is not drawn (C#
    /// `MinimumErrorSize`, 0).
    pub minimum_error_size: f64,
    /// What the series computed (read it through the getters).
    pub computed: ScatterErrorSeriesComputed,
}

/// What a scatter-error series computes: the scatter series it draws its markers with, and its
/// error-bar buffer.
#[derive(Clone, Debug, Default)]
pub struct ScatterErrorSeriesComputed {
    pub(crate) scatter: ScatterSeries,
    pub(crate) segments: Vec<ScreenPoint>,
}

impl Default for ScatterErrorSeries {
    fn default() -> ScatterErrorSeries {
        let s = ScatterSeries::default();
        ScatterErrorSeries {
            series: SeriesCommon::default(),
            points: Vec::new(),
            marker_type: s.marker_type,
            marker_outline: Vec::new(),
            marker_size: s.marker_size,
            marker_fill: s.marker_fill,
            marker_stroke: s.marker_stroke,
            marker_stroke_thickness: s.marker_stroke_thickness,
            color_axis_key: String::new(),
            bin_size: s.bin_size,
            label_format_string: String::new(),
            label_margin: s.label_margin,
            error_bar_color: PlotterColors::BLACK,
            error_bar_stroke_thickness: 1.0,
            error_bar_stop_width: 4.0,
            minimum_error_size: 0.0,
            computed: ScatterErrorSeriesComputed::default(),
        }
    }
}

impl fmt::Debug for ScatterErrorSeries {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ScatterErrorSeries")
            .field("series", &self.series)
            .field("points", &self.points.len())
            .field("marker_type", &self.marker_type)
            .field("marker_size", &self.marker_size)
            .field("error_bar_color", &self.error_bar_color)
            .field("minimum_error_size", &self.minimum_error_size)
            .finish_non_exhaustive()
    }
}

impl Deref for ScatterErrorSeries {
    type Target = SeriesCommon;
    fn deref(&self) -> &SeriesCommon {
        &self.series
    }
}

impl DerefMut for ScatterErrorSeries {
    fn deref_mut(&mut self) -> &mut SeriesCommon {
        &mut self.series
    }
}

/// A value the axis can show: itself, else the axis' clip minimum.
fn showable(axis: &dyn Axis, v: f64) -> f64 {
    if axis.is_valid_value(v) {
        v
    } else {
        axis.common().clip_minimum()
    }
}

impl ScatterErrorSeries {
    /// A scatter-error series of points, everything else default.
    pub fn from_points(points: impl IntoIterator<Item = ScatterErrorPoint>) -> ScatterErrorSeries {
        ScatterErrorSeries { points: points.into_iter().collect(), ..Default::default() }
    }

    /// The marker fill drawn, after `update` (C# `ActualMarkerFillColor`).
    pub fn actual_marker_fill_color(&self) -> PlotterColor {
        self.computed.scatter.actual_marker_fill_color()
    }

    /// The smallest value of the points, NaN for none (C# `MinValue`).
    pub fn min_value(&self) -> f64 {
        self.computed.scatter.min_value()
    }

    /// The largest value of the points, NaN for none (C# `MaxValue`).
    pub fn max_value(&self) -> f64 {
        self.computed.scatter.max_value()
    }

    /// Selects every point for which `predicate` is true (C# `SelectAll(Func<ScatterErrorPoint,
    /// bool>)`), through [`select_item`](crate::PlotElementCommon::select_item) (so the series'
    /// selection mode applies).
    pub fn select_all(&mut self, predicate: impl Fn(&ScatterErrorPoint) -> bool) {
        for i in 0..self.points.len() {
            if predicate(&self.points[i]) {
                self.series.element.select_item(i);
            }
        }
    }

    /// Hands the scatter series inside the members that matter for drawing (cheap: no points).
    fn sync_members(&mut self) {
        let s = &mut self.computed.scatter;
        s.series.clone_from(&self.series);
        s.marker_type = self.marker_type;
        s.marker_outline.clone_from(&self.marker_outline);
        s.marker_size = self.marker_size;
        s.marker_fill = self.marker_fill;
        s.marker_stroke = self.marker_stroke;
        s.marker_stroke_thickness = self.marker_stroke_thickness;
        s.color_axis_key.clone_from(&self.color_axis_key);
        s.bin_size = self.bin_size;
        s.label_format_string.clone_from(&self.label_format_string);
        s.label_margin = self.label_margin;
    }

    /// The error bars into the segment buffer (module notes).
    fn build_segments(&mut self, x: &dyn Axis, y: &dyn Axis) {
        let seg = &mut self.computed.segments;
        seg.clear();
        let sw = self.error_bar_stop_width;
        let min = self.minimum_error_size * self.marker_size;
        let transposed = x.common().is_vertical();
        // The stop offsets: (first, second) for an x error and for a y error.
        let (xs, ys) = if transposed {
            ((ScreenPoint::new(sw, 0.0), ScreenPoint::new(-sw, 0.0)), (ScreenPoint::new(0.0, sw), ScreenPoint::new(0.0, -sw)))
        } else {
            ((ScreenPoint::new(0.0, -sw), ScreenPoint::new(0.0, sw)), (ScreenPoint::new(-sw, 0.0), ScreenPoint::new(sw, 0.0)))
        };
        let offset = |p: ScreenPoint, o: ScreenPoint| ScreenPoint::new(p.x + o.x, p.y + o.y);
        let mut push = |lo: ScreenPoint, hi: ScreenPoint, stops: (ScreenPoint, ScreenPoint)| {
            seg.extend_from_slice(&[lo, hi, offset(lo, stops.0), offset(lo, stops.1), offset(hi, stops.0), offset(hi, stops.1)]);
        };
        for p in &self.points {
            if !(x.is_valid_value(p.x) && y.is_valid_value(p.y)) {
                continue;
            }
            if p.error_x > 0.0 {
                let (lo, hi) = (x.transform_xy(showable(x, p.x - p.error_x * 0.5), p.y, y), x.transform_xy(p.x + p.error_x * 0.5, p.y, y));
                if lo.distance_to(hi) > min {
                    push(lo, hi, xs);
                }
            }
            if p.error_y > 0.0 {
                let (lo, hi) = (x.transform_xy(p.x, showable(y, p.y - p.error_y * 0.5), y), x.transform_xy(p.x, p.y + p.error_y * 0.5, y));
                if lo.distance_to(hi) > min {
                    push(lo, hi, ys);
                }
            }
        }
    }
}

impl Series for ScatterErrorSeries {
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

    /// The scatter series' extent of the points (the errors do not count) and value range.
    fn update_max_min(&mut self) {
        self.sync_members();
        let s = &mut self.computed.scatter;
        s.points.clear();
        s.points.extend(self.points.iter().map(ScatterErrorPoint::to_scatter_point));
        s.update_max_min();
        let c = &s.series;
        let (a, b, d, e) = (c.min_x(), c.max_x(), c.min_y(), c.max_y());
        self.series.set_data_extent(a, b, d, e);
    }

    /// As the scatter series (the points into the x and y axes, the values into the colour
    /// axis).
    fn update_axis_max_min(&self, sink: &mut AxisRangeSink<'_>) {
        self.computed.scatter.update_axis_max_min(sink);
    }

    fn set_default_values(&mut self, cycle: &mut DefaultValueCycle<'_>) {
        self.sync_members();
        self.computed.scatter.set_default_values(cycle);
    }

    fn render(&mut self, rc: &mut dyn RenderContext, ctx: &PlotContext<'_>) -> Result<(), PlotterError> {
        let (Some(x), Some(y)) = (ctx.axis(self.series.computed.x_axis), ctx.axis(self.series.computed.y_axis)) else {
            return Err(PlotterError::new("a scatter-error series was rendered without its axes; call model.update(true) after changing the model"));
        };
        self.sync_members();
        // The markers are drawn from the points as they are NOW, as the error bars are (an
        // update without data - update(false) - after the points changed must not leave the
        // markers behind). The buffer keeps its capacity: nothing is allocated.
        let s = &mut self.computed.scatter;
        s.points.clear();
        s.points.extend(self.points.iter().map(ScatterErrorPoint::to_scatter_point));
        self.computed.scatter.render(rc, ctx)?;
        self.build_segments(x, y);
        if !self.computed.segments.is_empty() {
            let color = self.series.element.selectable_color(self.error_bar_color, &ctx.defaults);
            rc.draw_line_segments(&self.computed.segments, color, self.error_bar_stroke_thickness, self.series.element.edge_rendering_mode, None, LineJoin::Bevel);
        }
        Ok(())
    }

    /// The scatter series' symbol (observed).
    fn render_legend(&self, rc: &mut dyn RenderContext, legend_box: PlotterRect, ctx: &PlotContext<'_>) {
        self.computed.scatter.render_legend(rc, legend_box, ctx);
    }

    /// The nearest point (never interpolated: `interpolate` gives `None`, observed).
    fn get_nearest_point(&self, ctx: &PlotContext<'_>, point: ScreenPoint, interpolate: bool) -> Option<TrackerHitResult> {
        if interpolate {
            return None;
        }
        let c = &self.series;
        let (xi, yi) = (c.x_axis_index(), c.y_axis_index());
        let (x, y) = (ctx.axis(xi)?, ctx.axis(yi)?);
        let candidates = self.points.iter().enumerate().filter(|(_, p)| x.is_valid_value(p.x) && y.is_valid_value(p.y)).map(|(i, p)| (i, x.transform_xy(p.x, p.y, y)));
        let (i, _) = nearest_index(candidates, point)?;
        let p = &self.points[i];
        let color_title = find_color_axis(ctx.axes, &self.color_axis_key).ok().flatten().and_then(|ci| ctx.axis(Some(ci))).map_or("Value", |a| axis_title_or(a, "Value"));
        // {6} is the value as a NUMBER (so `{6:0.00}` formats it as .NET does), empty for none -
        // as the scatter series passes it.
        let value: &dyn FormatArgument = if p.value.is_nan() { &"" } else { &p.value };
        let (xv, yv) = (x.get_value(p.x), y.get_value(p.y));
        let args: [&dyn FormatArgument; 7] = [&c.title.as_str(), &axis_title_or(x, "X"), &*xv, &axis_title_or(y, "Y"), &*yv, &color_title, value];
        let named: [(&str, &dyn FormatArgument); 6] = [("X", &p.x), ("Y", &p.y), ("Size", &p.size), ("Value", &p.value), ("ErrorX", &p.error_x), ("ErrorY", &p.error_y)];
        let text = format_item(&c.tracker_format_string, &args, &named).unwrap_or_else(|e| e.message().to_string());
        Some(hit_result(ctx, xi, yi, DataPoint::new(p.x, p.y), x.transform_xy(p.x, p.y, y), i as f64, Some(i), text))
    }
}
