//! `VolumeSeries`: buy and sell volume bars, the pane under a candlestick chart (C#
//! `VolumeSeries`), as observed in the .NET library
//! (`out_volume.txt`, `out_volrange.txt`, `out_track.txt`, `out_scan.txt`).

use std::any::Any;
use std::ops::{Deref, DerefMut};

use super::common::{bar_window, draw_candle_symbol, min_x_step, AUTOMATIC_WIDTH_SHARE};
use super::items::out_of_order_error;
use super::OhlcvItem;
use crate::axes::Axis;
use crate::model::{PlotContext, TrackerHitResult};
use crate::rendering::RenderContext;
use crate::series::tracking::{defined_extent, format_item, hit_result, is_x_monotonic, nearest_by_x, DefinedExtent};
use crate::series::{find_window_start_index, Series, SeriesCommon};
use crate::utilities::FormatArgument;
use crate::{DataPoint, LineJoin, LineStyle, PlotterColor, PlotterColors, PlotterError, PlotterRect, ScreenPoint};

/// The tracker format of volume series (C# `VolumeSeries.DefaultTrackerFormatString`): x, buy
/// volume, sell volume.
pub const VOLUME_SERIES_DEFAULT_TRACKER_FORMAT_STRING: &str = "Time: {0}\nBuy Volume: {1}\nSell Volume: {2}";

/// How a volume series draws its bars (C# `VolumeStyle`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum VolumeStyle {
    /// No bars (the intercept line only).
    None = 0,
    /// One bar of the buy minus the sell volume: positive colour above, negative colour for zero
    /// or less, drawn upwards from 0 at its size (the default).
    #[default]
    Combined = 1,
    /// The two volumes stacked from 0: the smaller at the bottom.
    Stacked = 2,
    /// The buy volume upwards from 0, the sell volume downwards.
    PositiveNegative = 3,
}

/// Volume bars (C# `VolumeSeries`).
///
/// ```
/// use codebrix_plotter::series::{OhlcvItem, VolumeSeries, VolumeStyle};
/// let mut v = VolumeSeries::from_items([OhlcvItem::new(0.0, 6.0, 10.0, 5.0, 9.0, 100.0, 40.0), OhlcvItem::new(1.0, 9.0, 11.0, 7.0, 8.0, 30.0, 90.0)]);
/// v.volume_style = VolumeStyle::PositiveNegative;
/// v.append(OhlcvItem::new(2.0, 8.0, 9.0, 6.0, 8.0, 50.0, 50.0)).unwrap();
/// assert!(v.append(OhlcvItem::new(1.5, 8.0, 9.0, 6.0, 8.0, 1.0, 1.0)).is_err());
/// ```
///
/// DRAWING (observed), per item: the bars of the style (see [`VolumeStyle`]) - `bar_width` data
/// units wide (0: 0.8 of the smallest x step) -, each a rectangle filled with `positive_color`
/// (buy) or `negative_color` (sell) and outlined in that colour darkened by `stroke_intensity`
/// (HSV value), `stroke_thickness` thick; in the Combined style a hollow colour
/// (`positive_hollow`, true by default, / `negative_hollow`) fills transparent - the other
/// styles always fill (as .NET). The Stacked style draws the buy bar first, then the sell bar.
/// Then the intercept line along value 0 across the x axis' range (`intercept_color`,
/// `intercept_stroke_thickness`, `intercept_line_style`; none for `LineStyle::None`). The whole
/// series selected fills and outlines the bars in the selection colour. An item whose x or a
/// price is NaN is skipped.
///
/// THE VALUE RANGE (observed, .NET's own rule - it keeps volume spikes from flattening the
/// pane): from the volumes the series computes `minimum_volume` (the lowest of minus the sell
/// volumes), `maximum_volume` (the highest buy volume) and `average_volume` (the mean of the
/// non-zero buy and sell volumes); its value extent is 0 up to `average_volume + k *
/// (maximum_volume - minimum_volume)`, k = 1/4 for Stacked and 1/8 otherwise, and both ways from
/// 0 for PositiveNegative. Bars above it are clipped.
/// DIFFERENCES: an item with a NaN volume is skipped (.NET draws it at NaN) and NaN volumes stay
/// out of the statistics (.NET's become NaN); for items sorted by x only the bars that can reach
/// the visible range are drawn; the tracker's point is the top of the item's bar (.NET puts it
/// at the item's close price measured on the volume axis).
///
/// TRACKER (observed): the item nearest to the pointer's x (nothing more than one x step
/// outside the items); the text from the tracker format string (`{0}` x, `{1}` buy volume, `{2}`
/// sell volume; `{X}`, `{Open}`, `{High}`, `{Low}`, `{Close}`, `{BuyVolume}`, `{SellVolume}` by
/// name).
#[derive(Clone, Debug)]
pub struct VolumeSeries {
    /// The members every series has (the series dereferences to them).
    pub series: SeriesCommon,
    /// The bars (C# `Items`).
    pub items: Vec<OhlcvItem>,
    /// How the bars are drawn (C# `VolumeStyle`, Combined).
    pub volume_style: VolumeStyle,
    /// The bars' outline thickness (C# `StrokeThickness`, 1).
    pub stroke_thickness: f64,
    /// The factor a bar's colour is darkened by for its outline (C# `StrokeIntensity`, 0.8).
    pub stroke_intensity: f64,
    /// The buy colour (C# `PositiveColor`, dark green).
    pub positive_color: PlotterColor,
    /// The sell colour (C# `NegativeColor`, red).
    pub negative_color: PlotterColor,
    /// The colour of the line at value 0 (C# `InterceptColor`, gray).
    pub intercept_color: PlotterColor,
    /// The thickness of the line at value 0 (C# `InterceptStrokeThickness`, 1).
    pub intercept_stroke_thickness: f64,
    /// The dash style of the line at value 0 (C# `InterceptLineStyle`, Dash).
    pub intercept_line_style: LineStyle,
    /// True to draw positive Combined bars hollow (C# `PositiveHollow`, true).
    pub positive_hollow: bool,
    /// True to draw negative Combined bars hollow (C# `NegativeHollow`, false).
    pub negative_hollow: bool,
    /// The bar width in data units; 0 for 0.8 of the smallest x step (C# `BarWidth`, 0).
    pub bar_width: f64,
    /// What the series computed (read it through the getters).
    pub computed: VolumeSeriesComputed,
}

/// What a volume series computes: the volume statistics, the automatic width and the culling
/// state.
#[derive(Clone, Debug, Default)]
pub struct VolumeSeriesComputed {
    pub(crate) minimum_volume: f64,
    pub(crate) maximum_volume: f64,
    pub(crate) average_volume: f64,
    pub(crate) min_step: f64,
    pub(crate) x_monotonic: bool,
    pub(crate) defined: DefinedExtent,
    pub(crate) window_start: usize,
}

impl Default for VolumeSeries {
    fn default() -> VolumeSeries {
        VolumeSeries {
            series: SeriesCommon { tracker_format_string: VOLUME_SERIES_DEFAULT_TRACKER_FORMAT_STRING.to_string(), ..Default::default() },
            items: Vec::new(),
            volume_style: VolumeStyle::Combined,
            stroke_thickness: 1.0,
            stroke_intensity: 0.8,
            positive_color: PlotterColors::DARK_GREEN,
            negative_color: PlotterColors::RED,
            intercept_color: PlotterColors::GRAY,
            intercept_stroke_thickness: 1.0,
            intercept_line_style: LineStyle::Dash,
            positive_hollow: true,
            negative_hollow: false,
            bar_width: 0.0,
            computed: VolumeSeriesComputed { min_step: 1.0, ..Default::default() },
        }
    }
}

impl Deref for VolumeSeries {
    type Target = SeriesCommon;
    fn deref(&self) -> &SeriesCommon {
        &self.series
    }
}

impl DerefMut for VolumeSeries {
    fn deref_mut(&mut self) -> &mut SeriesCommon {
        &mut self.series
    }
}

impl VolumeSeries {
    /// A volume series of bars, everything else default.
    pub fn from_items(items: impl IntoIterator<Item = OhlcvItem>) -> VolumeSeries {
        VolumeSeries { items: items.into_iter().collect(), ..Default::default() }
    }

    /// Appends a bar (C# `Append(bar)`); refused when its x is before the last bar's (C#
    /// throws). The statistics follow at the next `update(true)` (as .NET).
    pub fn append(&mut self, bar: OhlcvItem) -> Result<(), PlotterError> {
        if let Some(last) = self.items.last() {
            if bar.x < last.x {
                return Err(out_of_order_error(bar.x, last.x));
            }
        }
        self.items.push(bar);
        Ok(())
    }

    /// The index of the last item whose x is at most `x`, 0 when none is (C# `FindByX(x,
    /// startingIndex)`); `starting_index` is where the search looks first.
    pub fn find_by_x(&self, x: f64, starting_index: usize) -> usize {
        find_window_start_index(&self.items, |i| i.x, x, starting_index)
    }

    /// The lowest of minus the sell volumes, after `update(true)` (C# `MinimumVolume`).
    pub fn minimum_volume(&self) -> f64 {
        self.computed.minimum_volume
    }

    /// The highest buy volume, after `update(true)` (C# `MaximumVolume`).
    pub fn maximum_volume(&self) -> f64 {
        self.computed.maximum_volume
    }

    /// The mean of the non-zero buy and sell volumes, NaN for none, after `update(true)` (C#
    /// `AverageVolume`).
    pub fn average_volume(&self) -> f64 {
        self.computed.average_volume
    }

    /// The bar width drawn, in data units: `bar_width`, or 0.8 of the smallest x step.
    pub fn actual_bar_width(&self) -> f64 {
        if self.bar_width > 0.0 {
            self.bar_width
        } else {
            AUTOMATIC_WIDTH_SHARE * self.computed.min_step
        }
    }

    fn can_draw(it: &OhlcvItem, x: &dyn Axis) -> bool {
        it.is_valid() && it.buy_volume.is_finite() && it.sell_volume.is_finite() && x.is_valid_value(it.x)
    }

    /// The value the tracker points at: the top of the item's bar(s).
    fn bar_top(&self, it: &OhlcvItem) -> f64 {
        match self.volume_style {
            VolumeStyle::Combined => (it.buy_volume - it.sell_volume).abs(),
            VolumeStyle::Stacked => it.buy_volume + it.sell_volume,
            VolumeStyle::PositiveNegative | VolumeStyle::None => it.buy_volume,
        }
    }

    fn stroke_of(&self, c: PlotterColor) -> PlotterColor {
        c.change_intensity(self.stroke_intensity)
    }
}

impl Series for VolumeSeries {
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

    fn update_max_min(&mut self) {
        let (mut x0, mut x1) = (f64::NAN, f64::NAN);
        let (mut lo, mut hi, mut sum, mut n) = (f64::INFINITY, f64::NEG_INFINITY, 0.0, 0usize);
        for it in self.items.iter().filter(|i| i.is_valid() && i.buy_volume.is_finite() && i.sell_volume.is_finite()) {
            x0 = if x0.is_nan() { it.x } else { x0.min(it.x) };
            x1 = if x1.is_nan() { it.x } else { x1.max(it.x) };
            lo = lo.min(-it.sell_volume);
            hi = hi.max(it.buy_volume);
            for v in [it.buy_volume, it.sell_volume] {
                if v != 0.0 {
                    sum += v;
                    n += 1;
                }
            }
        }
        let c = &mut self.computed;
        c.minimum_volume = if lo.is_finite() { lo } else { 0.0 };
        c.maximum_volume = if hi.is_finite() { hi } else { 0.0 };
        c.average_volume = if n > 0 { sum / n as f64 } else { f64::NAN };
        c.x_monotonic = is_x_monotonic(&self.items, |i| i.x);
        c.defined = defined_extent(&self.items, |i| i.x);
        c.min_step = min_x_step(&self.items, |i| i.x);
        let k = if self.volume_style == VolumeStyle::Stacked { 0.25 } else { 0.125 };
        let top = c.average_volume + k * (c.maximum_volume - c.minimum_volume);
        let (y0, y1) = if !top.is_finite() {
            (0.0, 0.0)
        } else if self.volume_style == VolumeStyle::PositiveNegative {
            (-top, top)
        } else {
            (0.0, top)
        };
        self.series.set_data_extent(x0, x1, y0, y1);
    }

    fn render(&mut self, rc: &mut dyn RenderContext, ctx: &PlotContext<'_>) -> Result<(), PlotterError> {
        let (Some(x), Some(y)) = (ctx.axis(self.series.computed.x_axis), ctx.axis(self.series.computed.y_axis)) else {
            return Err(PlotterError::new("a volume series was rendered without its axes; call model.update(true) after changing the model"));
        };
        let half = self.actual_bar_width() / 2.0;
        let (start, end) = bar_window(&self.items, |i| i.x, self.computed.x_monotonic, &self.computed.defined, x, half, self.computed.window_start);
        self.computed.window_start = start;
        let e = &self.series.element;
        let (t, mode) = (self.stroke_thickness, e.edge_rendering_mode);
        let sel = |c: PlotterColor| e.selectable_color(c, &ctx.defaults);
        let (pos_fill, neg_fill) = (self.positive_color, self.negative_color);
        let (pos_line, neg_line) = (sel(self.stroke_of(pos_fill)), sel(self.stroke_of(neg_fill)));
        let bar = |rc: &mut dyn RenderContext, xv: f64, v0: f64, v1: f64, fill: PlotterColor, line: PlotterColor| {
            let r = PlotterRect::from_points(x.transform_xy(xv - half, v0, y), x.transform_xy(xv + half, v1, y));
            rc.draw_rectangle(r, fill, line, t, mode);
        };
        if self.volume_style != VolumeStyle::None {
            for it in &self.items[start..end] {
                if !VolumeSeries::can_draw(it, x) {
                    continue;
                }
                let (b, s) = (it.buy_volume, it.sell_volume);
                match self.volume_style {
                    VolumeStyle::Combined => {
                        let v = b - s;
                        let positive = v > 0.0;
                        let fill = match (positive, self.positive_hollow, self.negative_hollow) {
                            (true, true, _) | (false, _, true) => PlotterColors::TRANSPARENT,
                            (true, false, _) => pos_fill,
                            (false, _, false) => neg_fill,
                        };
                        bar(rc, it.x, 0.0, v.abs(), sel(fill), if positive { pos_line } else { neg_line });
                    }
                    VolumeStyle::Stacked => {
                        if b > s {
                            bar(rc, it.x, s, s + b, sel(pos_fill), pos_line);
                            bar(rc, it.x, 0.0, s, sel(neg_fill), neg_line);
                        } else {
                            bar(rc, it.x, 0.0, b, sel(pos_fill), pos_line);
                            bar(rc, it.x, b, b + s, sel(neg_fill), neg_line);
                        }
                    }
                    VolumeStyle::PositiveNegative => {
                        bar(rc, it.x, 0.0, b, sel(pos_fill), pos_line);
                        bar(rc, it.x, -s, 0.0, sel(neg_fill), neg_line);
                    }
                    VolumeStyle::None => {}
                }
            }
        }
        if self.intercept_line_style != LineStyle::None {
            let xc = x.common();
            let line = [x.transform_xy(xc.actual_minimum(), 0.0, y), x.transform_xy(xc.actual_maximum(), 0.0, y)];
            rc.draw_line(&line, self.intercept_color, self.intercept_stroke_thickness, mode, self.intercept_line_style.dash_array(), LineJoin::Miter);
        }
        Ok(())
    }

    /// The legend symbol (observed): the candle symbol in the positive colours.
    fn render_legend(&self, rc: &mut dyn RenderContext, legend_box: PlotterRect, ctx: &PlotContext<'_>) {
        draw_candle_symbol(rc, legend_box, self.stroke_of(self.positive_color), self.positive_color, self.stroke_thickness, ctx, &self.series);
    }

    fn get_nearest_point(&self, ctx: &PlotContext<'_>, point: ScreenPoint, interpolate: bool) -> Option<TrackerHitResult> {
        if interpolate {
            return None;
        }
        let c = &self.series;
        let (xi, yi) = (c.x_axis_index(), c.y_axis_index());
        let (x, y) = (ctx.axis(xi)?, ctx.axis(yi)?);
        let target = x.inverse_transform_xy(point.x, point.y, y).x;
        // The item nearest the pointer's x; items sorted by x are searched near it only (the same
        // answer as the full search - tracking::nearest_by_x).
        let r = self.computed.defined.range(self.items.len());
        let part = &self.items[r.clone()];
        let near = |i: usize| (part[i].x - target).abs();
        let distance = |i: usize| VolumeSeries::can_draw(&part[i], x).then(|| near(i));
        let sorted_target = if self.computed.x_monotonic { target } else { f64::NAN };
        let (i, d) = nearest_by_x(part.len(), |i| part[i].x, sorted_target, near, distance)?;
        let i = i + r.start;
        if d > self.computed.min_step {
            return None;
        }
        let it = &self.items[i];
        let top = self.bar_top(it);
        let xv = x.get_value(it.x);
        let args: [&dyn FormatArgument; 3] = [&*xv, &it.buy_volume, &it.sell_volume];
        let named: [(&str, &dyn FormatArgument); 7] = [("X", &it.x), ("Open", &it.open), ("High", &it.high), ("Low", &it.low), ("Close", &it.close), ("BuyVolume", &it.buy_volume), ("SellVolume", &it.sell_volume)];
        let text = format_item(&c.tracker_format_string, &args, &named).unwrap_or_else(|e| e.message().to_string());
        Some(hit_result(ctx, xi, yi, DataPoint::new(it.x, top), x.transform_xy(it.x, top, y), i as f64, Some(i), text))
    }
}
