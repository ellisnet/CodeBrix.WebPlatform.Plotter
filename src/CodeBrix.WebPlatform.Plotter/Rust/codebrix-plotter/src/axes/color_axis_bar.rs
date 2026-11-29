//! What the logarithmic, category and range colour axes share: the colour bar's
//! place and rectangles (the same geometry [`LinearColorAxis`](super::LinearColorAxis) draws,
//! observed in the .NET library: the bar lies `axis_distance` beyond the plot area on the outer
//! side of the axis line, `major_tick_size - 2` wide, each band 0.5 longer so neighbours leave no
//! seam, the low / high colours as blocks of 10 beyond the ends), the measuring of a colour axis,
//! the picture of a palette, and a macro that hands the [`Axis`](super::Axis) members to an inner
//! axis.

use super::{axis_measure, Axis, AxisCommon, AxisPosition};
use crate::model::{ModelDefaults, PlotContext};
use crate::rendering::RenderContext;
use crate::{EdgeRenderingMode, PlotterColor, PlotterColors, PlotterImage, PlotterRect, PlotterThickness};

/// How far the low and high colour blocks reach beyond the ends of the colour bar (observed).
pub(crate) const END_BLOCK_LENGTH: f64 = 10.0;

/// The colour bar of one frame: where the axis line is, which way is out, how wide the bar is.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Bar {
    pos: f64,
    out: f64,
    width: f64,
    horizontal: bool,
}

impl Bar {
    /// The bar of an axis at its position, `None` when it is not drawn (hidden, no position, no
    /// width).
    pub(crate) fn of(c: &AxisCommon, ctx: &PlotContext<'_>) -> Option<Bar> {
        let width = c.major_tick_size - 2.0;
        if !c.is_axis_visible || matches!(c.position, AxisPosition::None | AxisPosition::All) || !crate::foundation::is_positive(width) {
            return None;
        }
        let pa = ctx.plot_area;
        let shift = c.axis_distance + c.computed.position_tier_min_shift;
        let (pos, out) = match c.position {
            AxisPosition::Bottom => (pa.bottom() + shift, 1.0),
            AxisPosition::Top => (pa.top - shift, -1.0),
            AxisPosition::Left => (pa.left - shift, -1.0),
            _ => (pa.right() + shift, 1.0),
        };
        Some(Bar { pos, out, width, horizontal: c.is_horizontal() })
    }

    /// The rectangle of the bar between two screen coordinates along the axis (0.5 longer).
    pub(crate) fn rect(&self, s0: f64, s1: f64) -> PlotterRect {
        let (a, length) = (s0.min(s1), (s1 - s0).abs() + 0.5);
        let across = if self.out > 0.0 { self.pos } else { self.pos - self.width };
        if self.horizontal {
            PlotterRect::new(a, across, length, self.width)
        } else {
            PlotterRect::new(across, a, self.width, length)
        }
    }

    /// Fills the band between two screen coordinates.
    pub(crate) fn fill(&self, rc: &mut dyn RenderContext, s0: f64, s1: f64, color: PlotterColor) {
        rc.draw_rectangle(self.rect(s0, s1), color, PlotterColors::UNDEFINED, 0.0, EdgeRenderingMode::Automatic);
    }

    /// The low and high colour blocks beyond the screen ends of the axis' range (only the
    /// defined colours).
    pub(crate) fn end_blocks(&self, rc: &mut dyn RenderContext, s_min: f64, s_max: f64, low: PlotterColor, high: PlotterColor) {
        let toward_max = if s_max >= s_min { 1.0 } else { -1.0 };
        if !low.is_undefined() {
            self.fill(rc, s_min, s_min - toward_max * END_BLOCK_LENGTH, low);
        }
        if !high.is_undefined() {
            self.fill(rc, s_max, s_max + toward_max * END_BLOCK_LENGTH, high);
        }
    }

    /// Draws a picture over the bar between two screen coordinates (no extra half unit).
    pub(crate) fn draw_image(&self, rc: &mut dyn RenderContext, img: &PlotterImage, s0: f64, s1: f64) {
        let r = self.rect(s0, s1);
        let (dw, dh) = if self.horizontal { (r.width - 0.5, r.height) } else { (r.width, r.height - 0.5) };
        rc.draw_image(img, 0.0, 0.0, img.width() as f64, img.height() as f64, r.left, r.top, dw, dh, 1.0, true);
    }
}

/// The picture of a palette along a bar: one pixel per colour, the colour of the axis' minimum
/// first along the screen (`min_first`: at the left / top).
pub(crate) fn palette_image(colors: &[PlotterColor], horizontal: bool, min_first: bool) -> Option<PlotterImage> {
    let n = colors.len();
    if n == 0 {
        return None;
    }
    let mut pixels = Vec::with_capacity(n * 4);
    for i in 0..n {
        pixels.extend_from_slice(&colors[if min_first { i } else { n - 1 - i }].to_rgba32());
    }
    let (w, h) = if horizontal { (n as u32, 1) } else { (1, n as u32) };
    PlotterImage::from_rgba(w, h, pixels).ok()
}

/// Measures a colour axis as a horizontal or vertical axis, except that the labels' overhang
/// beyond the axis' ends is taken from where the end labels ARE (as `LinearColorAxis` measures,
/// observed for colour axes).
pub(crate) fn measure_color_axis<A: Axis + ?Sized>(axis: &mut A, rc: &mut dyn RenderContext, defaults: &ModelDefaults<'_>) -> PlotterThickness {
    let mut m = axis_measure::measure(axis, rc, defaults);
    let c = axis.common();
    if c.is_axis_visible && !matches!(c.position, AxisPosition::None | AxisPosition::All) {
        let (mut labels, mut majors, mut minors) = (Vec::new(), Vec::new(), Vec::new());
        axis.get_tick_values(&mut labels, &mut majors, &mut minors);
        let horizontal = c.is_horizontal();
        let (a, b) = (c.screen_min(), c.screen_max());
        let (lo_edge, hi_edge) = if horizontal { (a.x.min(b.x), a.x.max(b.x)) } else { (a.y.min(b.y), a.y.max(b.y)) };
        let (clip_lo, clip_hi) = (c.clip_minimum().min(c.clip_maximum()), c.clip_minimum().max(c.clip_maximum()));
        let tol = (clip_hi - clip_lo).abs() * 1e-9;
        let font = c.element.actual_font(defaults).map(str::to_string);
        let size = c.label_font_size(defaults);
        let (mut over_lo, mut over_hi) = (0.0f64, 0.0f64);
        for v in labels.iter().filter(|v| **v >= clip_lo - tol && **v <= clip_hi + tol) {
            let s = rc.measure_text(&axis.format_value(*v), font.as_deref(), size, c.element.font_weight).rotated_bounds(c.angle);
            let half = if horizontal { s.width } else { s.height } * 0.5;
            let t = axis.transform(*v);
            over_lo = over_lo.max(lo_edge - (t - half));
            over_hi = over_hi.max(t + half - hi_edge);
        }
        let touches_lo = c.start_position.min(c.end_position) <= 0.0;
        let touches_hi = c.start_position.max(c.end_position) >= 1.0;
        let (lo, hi) = (if touches_lo { over_lo } else { 0.0 }, if touches_hi { over_hi } else { 0.0 });
        if horizontal {
            m.left = lo;
            m.right = hi;
        } else {
            m.top = lo;
            m.bottom = hi;
        }
    }
    m
}

/// Implements the [`Axis`](super::Axis) members a colour axis takes over unchanged from the axis
/// it wraps (`$inner`, a field holding a `LogarithmicAxis`, a `CategoryAxis` ...), so that the
/// wrapped axis' behaviour - range, steps, labels, transform, pan, zoom - is the colour axis'
/// (`update_transform` is left to the colour axis, which also refreshes its picture there).
macro_rules! delegate_axis_members {
    ($inner:ident) => {
        fn common(&self) -> &$crate::axes::AxisCommon {
            self.$inner.common()
        }
        fn common_mut(&mut self) -> &mut $crate::axes::AxisCommon {
            self.$inner.common_mut()
        }
        fn is_logarithmic(&self) -> bool {
            self.$inner.is_logarithmic()
        }
        fn is_valid_value(&self, value: f64) -> bool {
            self.$inner.is_valid_value(value)
        }
        fn include(&mut self, value: f64) {
            self.$inner.include(value)
        }
        fn reset_data_max_min(&mut self) {
            self.$inner.reset_data_max_min()
        }
        fn update_actual_max_min(&mut self) {
            self.$inner.update_actual_max_min()
        }
        fn calculate_actual_interval(&self, available_size: f64, max_interval_size: f64) -> f64 {
            self.$inner.calculate_actual_interval(available_size, max_interval_size)
        }
        fn update_intervals(&mut self, plot_area: $crate::PlotterRect) {
            self.$inner.update_intervals(plot_area)
        }
        fn transform(&self, x: f64) -> f64 {
            self.$inner.transform(x)
        }
        fn inverse_transform(&self, sx: f64) -> f64 {
            self.$inner.inverse_transform(sx)
        }
        fn format_value(&self, x: f64) -> String {
            self.$inner.format_value(x)
        }
        fn check_string_format(&self) -> Result<(), $crate::PlotterError> {
            self.$inner.check_string_format()
        }
        fn get_tick_values(&self, major_labels: &mut Vec<f64>, major_ticks: &mut Vec<f64>, minor_ticks: &mut Vec<f64>) {
            self.$inner.get_tick_values(major_labels, major_ticks, minor_ticks)
        }
        fn pan(&mut self, delta: f64) {
            self.$inner.pan(delta)
        }
        fn pan_points(&mut self, previous: $crate::ScreenPoint, current: $crate::ScreenPoint) {
            self.$inner.pan_points(previous, current)
        }
        fn zoom(&mut self, new_scale: f64) {
            self.$inner.zoom(new_scale)
        }
        fn zoom_range(&mut self, x0: f64, x1: f64) {
            self.$inner.zoom_range(x0, x1)
        }
        fn zoom_at(&mut self, factor: f64, x: f64) {
            self.$inner.zoom_at(factor, x)
        }
        fn zoom_at_center(&mut self, factor: f64) {
            self.$inner.zoom_at_center(factor)
        }
        fn reset(&mut self) {
            self.$inner.reset()
        }
        fn get_value(&self, x: f64) -> Box<dyn $crate::utilities::FormatArgument> {
            $crate::axes::Axis::get_value(&self.$inner, x)
        }
        fn transform_point(&self, x: f64, y: f64, y_axis: &dyn $crate::axes::Axis) -> $crate::ScreenPoint {
            self.$inner.transform_point(x, y, y_axis)
        }
        fn inverse_transform_point(&self, sx: f64, sy: f64, y_axis: &dyn $crate::axes::Axis) -> $crate::DataPoint {
            self.$inner.inverse_transform_point(sx, sy, y_axis)
        }
    };
}
pub(crate) use delegate_axis_members;
