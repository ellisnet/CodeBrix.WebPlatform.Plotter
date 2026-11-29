//! `ExtrapolationLineSeries`: a line drawn differently inside named x intervals (C#
//! `ExtrapolationLineSeries`), observed in the .NET library
//! (`out_extrap.txt`, `out_extra.txt`, `out_legendsym.txt`).

use std::any::Any;
use std::ops::{Deref, DerefMut};

use super::bands::{band_dashes, draw_in_band, x_band, BandLook};
use crate::model::{ElementHit, HitTestArguments, PlotContext, TrackerHitResult};
use crate::rendering::{draw_marker, MarkerBuffers, MarkerStyle, RenderContext};
use crate::series::{AxisRangeSink, DefaultValueCycle, LineSeries, Series, SeriesCommon};
use crate::{DataPoint, DataRange, LineJoin, LineStyle, MarkerType, PlotterColor, PlotterColors, PlotterError, PlotterRect, ScreenPoint};

/// A line drawn in `extrapolation_color` and `extrapolation_line_style` inside the x ranges of
/// `intervals` and as an ordinary line elsewhere (C# `ExtrapolationLineSeries`, a `LineSeries`
/// there). It holds a [`LineSeries`] (`line`) and dereferences to it.
///
/// ```
/// use codebrix_plotter::series::ExtrapolationLineSeries;
/// use codebrix_plotter::{DataPoint, DataRange, LineStyle, PlotterColors};
/// let mut s = ExtrapolationLineSeries::from_points((0..=100).map(|i| { let x = 0.1 * i as f64; DataPoint::new(x, 0.1 * x * x - x + 3.0) }));
/// s.intervals.push(DataRange::new(0.0, 2.0));
/// s.intervals.push(DataRange::new(8.0, 10.0));
/// s.color = PlotterColors::BLACK;
/// s.extrapolation_color = PlotterColors::GRAY;
/// s.extrapolation_line_style = LineStyle::Dash;
/// # let _ = s;
/// ```
///
/// DRAWING (observed): the line series' drawing (without culling to the visible x-window),
/// except that the line of each run is drawn once per x band, clipped to it, from the left end of the x axis to its right end: the
/// intervals are sorted and merged where they meet, their ends inside the axis' range cut the
/// axis into bands (ends exactly at the axis' ends give empty bands, drawn all the same), and
/// a band whose middle lies in an interval is drawn in the extrapolation style.
///
/// DEFAULTS as observed: `line.line_style` is `Dot` and `extrapolation_line_style` is `Solid`
/// (set by [`Default`] and [`from_points`](Self::from_points); a `LineSeries` literal of your
/// own brings its own style).
///
/// DIFFERENCES FROM .NET (deliberate): the ordinary bands are drawn in the ACTUAL colour (.NET
/// draws them in the raw `color`, so an automatic colour draws nothing there; the actual colour
/// is also what .NET's markers and legend use); an Automatic extrapolation colour is drawn as
/// its actual value (the series' colour) and so is an Automatic extrapolation style (Dash, the
/// observed `ActualExtrapolationLineStyle`); an extrapolation style of `None` leaves the
/// intervals out; an undefined interval is skipped (.NET cannot make one: it throws).
#[derive(Clone, Debug)]
pub struct ExtrapolationLineSeries {
    /// The line (all the `LineSeries` members; the series dereferences to it). Its default
    /// style here is `Dot`.
    pub line: LineSeries,
    /// The x ranges drawn as extrapolation (C# `Intervals`).
    pub intervals: Vec<DataRange>,
    /// The colour inside the intervals; Automatic for the line's colour (C#
    /// `ExtrapolationColor`, Black).
    pub extrapolation_color: PlotterColor,
    /// The dash style inside the intervals; Automatic for Dash (C# `ExtrapolationLineStyle`,
    /// Solid).
    pub extrapolation_line_style: LineStyle,
    /// A dash pattern of its own inside the intervals (C# `ExtrapolationDashes`, none).
    pub extrapolation_dashes: Option<Vec<f64>>,
    /// True to leave the points inside the intervals out of the axes' ranges (C#
    /// `IgnoreExtraplotationForScaling` - the spelling is the .NET library's; false).
    pub ignore_extraplotation_for_scaling: bool,
    /// What the series computed (read it through the getters).
    pub computed: ExtrapolationLineSeriesComputed,
}

/// What an extrapolation line computes: the actual extrapolation colour and style, and the
/// band buffers it keeps between frames.
#[derive(Clone, Debug, Default)]
pub struct ExtrapolationLineSeriesComputed {
    pub(crate) actual_extrapolation_color: PlotterColor,
    pub(crate) actual_extrapolation_line_style: LineStyle,
    merged: Vec<DataRange>,
    bands: Vec<(f64, f64, bool)>,
}

impl Default for ExtrapolationLineSeries {
    fn default() -> ExtrapolationLineSeries {
        ExtrapolationLineSeries {
            line: LineSeries { line_style: LineStyle::Dot, ..Default::default() },
            intervals: Vec::new(),
            extrapolation_color: PlotterColors::BLACK,
            extrapolation_line_style: LineStyle::Solid,
            extrapolation_dashes: None,
            ignore_extraplotation_for_scaling: false,
            computed: ExtrapolationLineSeriesComputed { actual_extrapolation_color: PlotterColors::BLACK, actual_extrapolation_line_style: LineStyle::Solid, ..Default::default() },
        }
    }
}

impl ExtrapolationLineSeries {
    /// An extrapolation line through points (no intervals, the observed defaults).
    pub fn from_points(points: impl IntoIterator<Item = DataPoint>) -> ExtrapolationLineSeries {
        let mut s = ExtrapolationLineSeries::default();
        s.line.points = points.into_iter().collect();
        s
    }

    /// The colour drawn inside the intervals, after `update` (C# `ActualExtrapolationColor`).
    pub fn actual_extrapolation_color(&self) -> PlotterColor {
        self.computed.actual_extrapolation_color
    }

    /// The dash style drawn inside the intervals, after `update` (C#
    /// `ActualExtrapolationLineStyle`).
    pub fn actual_extrapolation_line_style(&self) -> LineStyle {
        self.computed.actual_extrapolation_line_style
    }

    /// The dash pattern drawn inside the intervals.
    pub fn actual_extrapolation_dash_array(&self) -> Option<&[f64]> {
        band_dashes(&self.extrapolation_dashes, self.computed.actual_extrapolation_line_style, None)
    }

    /// True when a value lies in one of the intervals (ends included).
    pub fn in_intervals(&self, x: f64) -> bool {
        self.intervals.iter().any(|r| r.contains(x))
    }

    /// The points that count for the axes' ranges.
    fn scaling_points(&self) -> impl Iterator<Item = &DataPoint> {
        let ignore = self.ignore_extraplotation_for_scaling;
        self.line.points.iter().filter(move |p| !(ignore && self.in_intervals(p.x)))
    }
}

/// The bands between `lo` and `hi` (data values, lo <= hi) cut by the merged intervals: (start,
/// end, inside an interval).
fn make_bands(intervals: &[DataRange], lo: f64, hi: f64, merged: &mut Vec<DataRange>, bands: &mut Vec<(f64, f64, bool)>) {
    merged.clear();
    merged.extend(intervals.iter().copied().filter(|r| r.is_defined()));
    merged.sort_by(|a, b| a.minimum.total_cmp(&b.minimum));
    let mut k = 0;
    for i in 0..merged.len() {
        if k > 0 && merged[i].minimum <= merged[k - 1].maximum {
            merged[k - 1].maximum = merged[k - 1].maximum.max(merged[i].maximum);
        } else {
            merged[k] = merged[i];
            k += 1;
        }
    }
    merged.truncate(k);
    bands.clear();
    let mut previous = lo;
    let mut push = |v: f64, bands: &mut Vec<(f64, f64, bool)>| {
        if v >= lo && v <= hi {
            let middle = 0.5 * (previous + v);
            bands.push((previous, v, merged.iter().any(|r| r.contains(middle))));
            previous = v;
        }
    };
    for r in merged.iter() {
        push(r.minimum, bands);
        push(r.maximum, bands);
    }
    push(hi, bands);
}

impl Deref for ExtrapolationLineSeries {
    type Target = LineSeries;
    fn deref(&self) -> &LineSeries {
        &self.line
    }
}

impl DerefMut for ExtrapolationLineSeries {
    fn deref_mut(&mut self) -> &mut LineSeries {
        &mut self.line
    }
}

impl Series for ExtrapolationLineSeries {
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

    /// The line's extent; with `ignore_extraplotation_for_scaling`, without the points inside
    /// the intervals (observed).
    fn update_max_min(&mut self) {
        self.line.update_max_min();
        // Observed: the extrapolation line is not culled to the visible x-window (the bands
        // need the whole line); the line's culling is switched off by its monotonic flag.
        self.line.computed.x_monotonic = false;
        if self.ignore_extraplotation_for_scaling {
            // No list of points is made (a data transition calls this at every frame).
            let (ignore, intervals) = (self.ignore_extraplotation_for_scaling, &self.intervals);
            let in_intervals = |x: f64| intervals.iter().any(|r| r.contains(x));
            let line = &mut self.line;
            let points = &line.points;
            line.series.set_data_extent_from_xy(points.iter().filter(|p| !(ignore && in_intervals(p.x))).map(|p| (p.x, p.y)));
        }
    }

    fn update_axis_max_min(&self, sink: &mut AxisRangeSink<'_>) {
        let c = &self.line.series;
        sink.include_points(c.x_axis_index(), c.y_axis_index(), self.scaling_points());
    }

    fn set_default_values(&mut self, cycle: &mut DefaultValueCycle<'_>) {
        self.line.set_default_values(cycle);
        let c = &mut self.computed;
        c.actual_extrapolation_color = self.extrapolation_color.get_actual_color(self.line.actual_color());
        c.actual_extrapolation_line_style = if self.extrapolation_line_style == LineStyle::Automatic { LineStyle::Dash } else { self.extrapolation_line_style };
    }

    fn render(&mut self, rc: &mut dyn RenderContext, ctx: &PlotContext<'_>) -> Result<(), PlotterError> {
        let c = &self.line.series;
        let (Some(x), Some(y)) = (ctx.axis(c.x_axis_index()), ctx.axis(c.y_axis_index())) else {
            return Err(PlotterError::new("an extrapolation line series was rendered without its axes; call model.update(true) after changing the model"));
        };
        let (lo, hi) = (x.common().clip_minimum(), x.common().clip_maximum());
        let ExtrapolationLineSeries { line, intervals, extrapolation_dashes, computed, .. } = self;
        let ExtrapolationLineSeriesComputed { actual_extrapolation_color, actual_extrapolation_line_style, merged, bands } = computed;
        make_bands(intervals, lo.min(hi), lo.max(hi), merged, bands);
        let (ext_color, ext_style) = (*actual_extrapolation_color, *actual_extrapolation_line_style);
        let draw_ext = extrapolation_dashes.is_some() || ext_style != LineStyle::None;
        let ext_dashes = band_dashes(extrapolation_dashes, ext_style, None);
        let bands: &[(f64, f64, bool)] = bands;
        line.render_with(rc, ctx, &mut |rc, look, points| {
            for &(b0, b1, extrapolated) in bands {
                let band = x_band(x, y, x.transform(b0), x.transform(b1));
                if extrapolated {
                    if draw_ext {
                        draw_in_band(rc, band, look, BandLook { color: ext_color, dashes: ext_dashes }, points);
                    }
                } else {
                    draw_in_band(rc, band, look, BandLook { color: look.color, dashes: look.dashes }, points);
                }
            }
        })
    }

    /// The left half of the symbol in the line's style, the right half in the extrapolation
    /// style, the marker in the middle (observed).
    fn render_legend(&self, rc: &mut dyn RenderContext, legend_box: PlotterRect, _ctx: &PlotContext<'_>) {
        let l = &self.line;
        let mode = l.series.element.edge_rendering_mode;
        let center = legend_box.center();
        let left = [ScreenPoint::new(legend_box.left, center.y), center];
        let right = [center, ScreenPoint::new(legend_box.right(), center.y)];
        if l.line_is_visible() {
            rc.draw_line(&left, l.actual_color(), l.stroke_thickness, mode, l.actual_dash_array(), LineJoin::Miter);
        }
        if self.extrapolation_dashes.is_some() || self.computed.actual_extrapolation_line_style != LineStyle::None {
            rc.draw_line(&right, self.computed.actual_extrapolation_color, l.stroke_thickness, mode, self.actual_extrapolation_dash_array(), LineJoin::Miter);
        }
        if l.marker_type != MarkerType::None {
            let style = MarkerStyle {
                marker_type: l.marker_type,
                outline: &l.marker_outline,
                fill: l.actual_marker_fill(),
                stroke: l.actual_marker_stroke(),
                stroke_thickness: l.marker_stroke_thickness,
                edge_rendering_mode: mode,
            };
            draw_marker(rc, center, l.marker_size, &style, &mut MarkerBuffers::default());
        }
    }

    fn get_nearest_point(&self, ctx: &PlotContext<'_>, point: ScreenPoint, interpolate: bool) -> Option<TrackerHitResult> {
        self.line.nearest(ctx, point, interpolate)
    }

    fn hit_test(&self, ctx: &PlotContext<'_>, args: &HitTestArguments) -> Option<ElementHit> {
        self.line.hit_test(ctx, args)
    }
}
