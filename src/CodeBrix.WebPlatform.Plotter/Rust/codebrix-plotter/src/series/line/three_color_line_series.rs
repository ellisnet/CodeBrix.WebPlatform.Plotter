//! `ThreeColorLineSeries`: a line with a low, a normal and a high band (C#
//! `ThreeColorLineSeries`), observed in the .NET library
//! (`out_threecolor.txt`, `out_extra.txt`).

use std::any::Any;
use std::ops::{Deref, DerefMut};

use super::bands::{band_dashes, draw_in_band, limit_position, screen_ends, y_band, BandLook};
use crate::model::{ElementHit, HitTestArguments, PlotContext, TrackerHitResult};
use crate::rendering::RenderContext;
use crate::series::{AxisRangeSink, DefaultValueCycle, LineSeries, Series, SeriesCommon};
use crate::{DataPoint, LineStyle, PlotterColor, PlotterColors, PlotterError, PlotterRect, ScreenPoint};

/// A line drawn in `color_lo` below `limit_lo`, in `color_hi` above `limit_hi` and in `color`
/// between them (C# `ThreeColorLineSeries`, a `LineSeries` there). It holds a [`LineSeries`]
/// (`line`) and dereferences to it.
///
/// ```
/// use codebrix_plotter::series::ThreeColorLineSeries;
/// use codebrix_plotter::{DataPoint, PlotterColors};
/// let mut s = ThreeColorLineSeries::from_points((0..=100).map(|i| { let x = 0.1 * i as f64; DataPoint::new(x, x.sin()) }));
/// s.limit_lo = -0.5;
/// s.limit_hi = 0.5;
/// s.color = PlotterColors::BLACK;
/// # let _ = s;
/// ```
///
/// DRAWING (observed): the line series' drawing, except that the line of each run is drawn
/// three times, each clipped to its band: the band between the limits in `color`, the band
/// below `limit_lo` in `color_lo`, the band above `limit_hi` in `color_hi` (in that order).
/// Limits outside the y axis' range give empty bands; reversed limits give overlapping ones,
/// as in .NET.
///
/// DIFFERENCE FROM .NET (deliberate): `line_style_lo` / `dashes_lo` and `line_style_hi` /
/// `dashes_hi` style their bands (.NET draws every band with the main line's style); a style
/// of `None` leaves its band out.
#[derive(Clone, Debug)]
pub struct ThreeColorLineSeries {
    /// The line (all the `LineSeries` members; the series dereferences to it).
    pub line: LineSeries,
    /// The value below which `color_lo` is used (C# `LimitLo`, -5).
    pub limit_lo: f64,
    /// The value above which `color_hi` is used (C# `LimitHi`, 5).
    pub limit_hi: f64,
    /// The colour below `limit_lo`; Automatic for the next colour of the cycle (C# `ColorLo`,
    /// Blue).
    pub color_lo: PlotterColor,
    /// The colour above `limit_hi`; Automatic for the next colour of the cycle (C# `ColorHi`,
    /// Red).
    pub color_hi: PlotterColor,
    /// The dash style below `limit_lo`; Automatic for the line's (C# `LineStyleLo`, Solid).
    pub line_style_lo: LineStyle,
    /// The dash style above `limit_hi`; Automatic for the line's (C# `LineStyleHi`, Solid).
    pub line_style_hi: LineStyle,
    /// A dash pattern of its own below `limit_lo` (C# `DashesLo`, none).
    pub dashes_lo: Option<Vec<f64>>,
    /// A dash pattern of its own above `limit_hi` (C# `DashesHi`, none).
    pub dashes_hi: Option<Vec<f64>>,
    /// What the series computed (read it through the getters).
    pub computed: ThreeColorLineSeriesComputed,
}

/// What a three-colour line computes: the actual band colours and styles.
#[derive(Clone, Debug, Default)]
pub struct ThreeColorLineSeriesComputed {
    pub(crate) actual_color_lo: PlotterColor,
    pub(crate) actual_color_hi: PlotterColor,
    pub(crate) actual_line_style_lo: LineStyle,
    pub(crate) actual_line_style_hi: LineStyle,
}

impl Default for ThreeColorLineSeries {
    fn default() -> ThreeColorLineSeries {
        ThreeColorLineSeries {
            line: LineSeries::default(),
            limit_lo: -5.0,
            limit_hi: 5.0,
            color_lo: PlotterColors::BLUE,
            color_hi: PlotterColors::RED,
            line_style_lo: LineStyle::Solid,
            line_style_hi: LineStyle::Solid,
            dashes_lo: None,
            dashes_hi: None,
            computed: ThreeColorLineSeriesComputed { actual_color_lo: PlotterColors::BLUE, actual_color_hi: PlotterColors::RED, actual_line_style_lo: LineStyle::Solid, actual_line_style_hi: LineStyle::Solid },
        }
    }
}

impl ThreeColorLineSeries {
    /// A three-colour line through points, everything else default (limits -5 and 5).
    pub fn from_points(points: impl IntoIterator<Item = DataPoint>) -> ThreeColorLineSeries {
        ThreeColorLineSeries { line: LineSeries::from_points(points), ..Default::default() }
    }

    /// The colour drawn below `limit_lo`, after `update` (C# `ActualColorLo`).
    pub fn actual_color_lo(&self) -> PlotterColor {
        self.computed.actual_color_lo
    }

    /// The colour drawn above `limit_hi`, after `update` (C# `ActualColorHi`).
    pub fn actual_color_hi(&self) -> PlotterColor {
        self.computed.actual_color_hi
    }

    /// The dash style below `limit_lo`, after `update` (C# `ActualLineStyleLo`).
    pub fn actual_line_style_lo(&self) -> LineStyle {
        self.computed.actual_line_style_lo
    }

    /// The dash style above `limit_hi`, after `update` (C# `ActualLineStyleHi`).
    pub fn actual_line_style_hi(&self) -> LineStyle {
        self.computed.actual_line_style_hi
    }
}

impl Deref for ThreeColorLineSeries {
    type Target = LineSeries;
    fn deref(&self) -> &LineSeries {
        &self.line
    }
}

impl DerefMut for ThreeColorLineSeries {
    fn deref_mut(&mut self) -> &mut LineSeries {
        &mut self.line
    }
}

impl Series for ThreeColorLineSeries {
    fn common(&self) -> &SeriesCommon {
        &self.line.series
    }
    fn common_mut(&mut self) -> &mut SeriesCommon {
        &mut self.line.series
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }

    /// The animation hook (`crate::animation`): the line's.
    fn animated_values(&self) -> Option<crate::animation::AnimatedValues> {
        self.line.animated_values()
    }

    fn animated_values_into(&self, out: &mut crate::animation::AnimatedValues) -> bool {
        self.line.animated_values_into(out)
    }

    fn set_animated_values(&mut self, values: &crate::animation::AnimatedValues) {
        self.line.set_animated_values(values);
    }

    fn entrance_values(&self, values: &crate::animation::AnimatedValues) -> Option<crate::animation::AnimatedValues> {
        self.line.entrance_values(values)
    }

    fn update_max_min(&mut self) {
        self.line.update_max_min();
    }

    fn update_axis_max_min(&self, sink: &mut AxisRangeSink<'_>) {
        self.line.update_axis_max_min(sink);
    }

    fn set_default_values(&mut self, cycle: &mut DefaultValueCycle<'_>) {
        self.line.set_default_values(cycle);
        let main = self.line.actual_line_style();
        let c = &mut self.computed;
        c.actual_color_lo = if self.color_lo.is_automatic() { cycle.next_color() } else { self.color_lo };
        c.actual_color_hi = if self.color_hi.is_automatic() { cycle.next_color() } else { self.color_hi };
        c.actual_line_style_lo = if self.line_style_lo == LineStyle::Automatic { main } else { self.line_style_lo };
        c.actual_line_style_hi = if self.line_style_hi == LineStyle::Automatic { main } else { self.line_style_hi };
    }

    fn render(&mut self, rc: &mut dyn RenderContext, ctx: &PlotContext<'_>) -> Result<(), PlotterError> {
        let c = &self.line.series;
        let (Some(x), Some(y)) = (ctx.axis(c.x_axis_index()), ctx.axis(c.y_axis_index())) else {
            return Err(PlotterError::new("a three-colour line series was rendered without its axes; call model.update(true) after changing the model"));
        };
        let (lo, hi) = (limit_position(y, self.limit_lo), limit_position(y, self.limit_hi));
        let (at_min, at_max) = screen_ends(y);
        let (middle, low, high) = (y_band(x, y, hi, lo), y_band(x, y, lo, at_min), y_band(x, y, at_max, hi));
        let k = &self.computed;
        let (color_lo, color_hi, style_lo, style_hi) = (k.actual_color_lo, k.actual_color_hi, k.actual_line_style_lo, k.actual_line_style_hi);
        let (dashes_lo, dashes_hi) = (&self.dashes_lo, &self.dashes_hi);
        let (draw_lo, draw_hi) = (dashes_lo.is_some() || style_lo != LineStyle::None, dashes_hi.is_some() || style_hi != LineStyle::None);
        self.line.render_with(rc, ctx, &mut |rc, look, points| {
            draw_in_band(rc, middle, look, BandLook { color: look.color, dashes: look.dashes }, points);
            if draw_lo {
                draw_in_band(rc, low, look, BandLook { color: color_lo, dashes: band_dashes(dashes_lo, style_lo, look.dashes) }, points);
            }
            if draw_hi {
                draw_in_band(rc, high, look, BandLook { color: color_hi, dashes: band_dashes(dashes_hi, style_hi, look.dashes) }, points);
            }
        })
    }

    fn render_legend(&self, rc: &mut dyn RenderContext, legend_box: PlotterRect, _ctx: &PlotContext<'_>) {
        self.line.render_line_legend(rc, legend_box);
    }

    fn get_nearest_point(&self, ctx: &PlotContext<'_>, point: ScreenPoint, interpolate: bool) -> Option<TrackerHitResult> {
        self.line.nearest(ctx, point, interpolate)
    }

    fn hit_test(&self, ctx: &PlotContext<'_>, args: &HitTestArguments) -> Option<ElementHit> {
        self.line.hit_test(ctx, args)
    }
}
