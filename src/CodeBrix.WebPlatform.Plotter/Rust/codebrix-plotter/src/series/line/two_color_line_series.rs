//! `TwoColorLineSeries`: a line in one colour above a limit and another below it (C#
//! `TwoColorLineSeries`), observed in the .NET library
//! (`out_twocolor.txt`, `out_extra.txt`).

use std::any::Any;
use std::ops::{Deref, DerefMut};

use super::bands::{band_dashes, draw_in_band, limit_position, screen_ends, y_band, BandLook};
use crate::model::{ElementHit, HitTestArguments, PlotContext, TrackerHitResult};
use crate::rendering::RenderContext;
use crate::series::{AxisRangeSink, DefaultValueCycle, LineSeries, Series, SeriesCommon};
use crate::{DataPoint, LineStyle, PlotterColor, PlotterColors, PlotterError, PlotterRect, ScreenPoint};

/// A line drawn in `color` where its values are at or above `limit` and in `color2` below it
/// (C# `TwoColorLineSeries`, a `LineSeries` there).
///
/// It HOLDS a [`LineSeries`] (`line`) and dereferences to it, so every line member is there:
/// `s.points`, `s.color`, `s.marker_type`, `s.title` (through the line's own dereference to
/// [`SeriesCommon`]).
///
/// ```
/// use codebrix_plotter::series::{LineSeries, TwoColorLineSeries};
/// use codebrix_plotter::{DataPoint, LineStyle, PlotterColors};
/// let mut s = TwoColorLineSeries::from_points((0..=100).map(|i| { let x = 0.1 * i as f64; DataPoint::new(x, x.sin()) }));
/// s.color = PlotterColors::RED;
/// s.color2 = PlotterColors::BLUE;
/// s.line_style2 = LineStyle::Dash;
/// s.title = "sin(x)".into();
/// # let _ = s;
/// ```
///
/// DRAWING (observed): the line series' drawing, except that the line of each run is drawn
/// twice - first inside the band below the limit (clipped to it) in `color2`, then inside the
/// band above it in `color`. Markers, labels and the line-legend title are the line's.
///
/// DIFFERENCE FROM .NET (deliberate): `line_style2` and `dashes2` style the part below the
/// limit (.NET draws both parts with the main line's style, whatever they say); a
/// `line_style2` of `None` leaves that part out. A limit the y axis cannot place (0 on a
/// logarithmic axis) counts as below every value (.NET draws the whole line in `color2`).
#[derive(Clone, Debug)]
pub struct TwoColorLineSeries {
    /// The line (all the `LineSeries` members; the series dereferences to it).
    pub line: LineSeries,
    /// The value that separates the two colours (C# `Limit`, 0).
    pub limit: f64,
    /// The colour below the limit; Automatic for the next colour of the model's cycle (C#
    /// `Color2`, Blue).
    pub color2: PlotterColor,
    /// The dash style below the limit; Automatic for the line's (C# `LineStyle2`, Solid).
    pub line_style2: LineStyle,
    /// A dash pattern of its own below the limit, in multiples of the thickness (C# `Dashes2`,
    /// none).
    pub dashes2: Option<Vec<f64>>,
    /// What the series computed (read it through the getters).
    pub computed: TwoColorLineSeriesComputed,
}

/// What a two-colour line computes: the actual second colour and style.
#[derive(Clone, Debug, Default)]
pub struct TwoColorLineSeriesComputed {
    pub(crate) actual_color2: PlotterColor,
    pub(crate) actual_line_style2: LineStyle,
}

impl Default for TwoColorLineSeries {
    fn default() -> TwoColorLineSeries {
        TwoColorLineSeries {
            line: LineSeries::default(),
            limit: 0.0,
            color2: PlotterColors::BLUE,
            line_style2: LineStyle::Solid,
            dashes2: None,
            computed: TwoColorLineSeriesComputed { actual_color2: PlotterColors::BLUE, actual_line_style2: LineStyle::Solid },
        }
    }
}

impl TwoColorLineSeries {
    /// A two-colour line through points, everything else default (limit 0).
    pub fn from_points(points: impl IntoIterator<Item = DataPoint>) -> TwoColorLineSeries {
        TwoColorLineSeries { line: LineSeries::from_points(points), ..Default::default() }
    }

    /// The colour drawn below the limit, after `update` (C# `ActualColor2`).
    pub fn actual_color2(&self) -> PlotterColor {
        self.computed.actual_color2
    }

    /// The dash style drawn below the limit, after `update` (C# `ActualLineStyle2`).
    pub fn actual_line_style2(&self) -> LineStyle {
        self.computed.actual_line_style2
    }
}

impl Deref for TwoColorLineSeries {
    type Target = LineSeries;
    fn deref(&self) -> &LineSeries {
        &self.line
    }
}

impl DerefMut for TwoColorLineSeries {
    fn deref_mut(&mut self) -> &mut LineSeries {
        &mut self.line
    }
}

impl Series for TwoColorLineSeries {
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
        self.computed.actual_color2 = if self.color2.is_automatic() { cycle.next_color() } else { self.color2 };
        self.computed.actual_line_style2 = if self.line_style2 == LineStyle::Automatic { self.line.actual_line_style() } else { self.line_style2 };
    }

    fn render(&mut self, rc: &mut dyn RenderContext, ctx: &PlotContext<'_>) -> Result<(), PlotterError> {
        let c = &self.line.series;
        let (Some(x), Some(y)) = (ctx.axis(c.x_axis_index()), ctx.axis(c.y_axis_index())) else {
            return Err(PlotterError::new("a two-colour line series was rendered without its axes; call model.update(true) after changing the model"));
        };
        let at_limit = limit_position(y, self.limit);
        let (at_min, at_max) = screen_ends(y);
        let (below, above) = (y_band(x, y, at_limit, at_min), y_band(x, y, at_max, at_limit));
        let (color2, style2, dashes2) = (self.computed.actual_color2, self.computed.actual_line_style2, &self.dashes2);
        let draw_below = dashes2.is_some() || style2 != LineStyle::None;
        self.line.render_with(rc, ctx, &mut |rc, look, points| {
            if draw_below {
                draw_in_band(rc, below, look, BandLook { color: color2, dashes: band_dashes(dashes2, style2, look.dashes) }, points);
            }
            draw_in_band(rc, above, look, BandLook { color: look.color, dashes: look.dashes }, points);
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
