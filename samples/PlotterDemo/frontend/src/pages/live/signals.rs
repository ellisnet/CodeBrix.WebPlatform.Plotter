//! The live page's data, without a browser: four SIMULATED signals (a browser has no device), the rolling window they
//! are appended to IN PLACE, and the y axis' rescaling strategy - plain Rust over the plotter's model, so that the
//! same code feeds the page, its benchmark and a host program.
//!
//! - THE SIGNALS are functions of the sample index alone ([`sample`]): the same index gives the same value however
//!   the frames fall, so a page that pauses, resumes or drops frames shows exactly the data a steady one shows. The
//!   noise is a hash of the index, not a running generator.
//! - THE ROLLING WINDOW ([`LiveState::advance_to`]): each line series holds its points in one `Vec` whose capacity is
//!   reserved once (two windows and a frame's worth); new samples are pushed at the end and, when the vector is full,
//!   the points older than the window are moved down over the front (`copy_within` + `truncate`) - no allocation per
//!   frame, the x values stay sorted, so the plotter's culling finds the visible window by binary search.
//! - EXPLICIT AXIS LIMITS: the time axis' `minimum` / `maximum` are the window, the voltage axis' come from the
//!   rescaler - no automatic range is needed, as the .NET library's performance notes advise for streaming data.
//! - THE RESCALING STRATEGY ([`Rescaler`]): the y range follows the shown channels WITH HYSTERESIS - it grows at once
//!   when a shown trace leaves it, and shrinks only after the traces have used less than half of it for a whole
//!   second; otherwise it stays, so the axis does not breathe with every frame. The data's extent comes from small
//!   per-block summaries made while appending, never from a pass over the window.

use std::collections::VecDeque;
use std::f64::consts::TAU;
use std::rc::Rc;

use codebrix_plotter::axes::{AxisCommon, AxisPosition, LinearAxis};
use codebrix_plotter::legends::{Legend, LegendPlacement, LegendPosition};
use codebrix_plotter::series::{Decimator, LineSeries, SeriesCommon};
use codebrix_plotter::{DataPoint, LineStyle, PlotModel, PlotterColor, PlotterColors};

/// The number of simulated channels.
pub const CHANNELS: usize = 4;

/// The channels: title and trace colour.
pub const CHANNEL_LOOKS: [(&str, PlotterColor); CHANNELS] =
    [("A: sine 5 Hz", PlotterColors::STEEL_BLUE), ("B: square 2 Hz", PlotterColors::CRIMSON), ("C: noisy chirp", PlotterColors::SEA_GREEN), ("D: slow drift", PlotterColors::DARK_ORANGE)];

/// The sample rates the page offers (samples per second per channel).
pub const SAMPLE_RATES: [f64; 5] = [1_000.0, 10_000.0, 50_000.0, 100_000.0, 1_000_000.0];

/// The window lengths the page offers (seconds).
pub const WINDOWS: [f64; 4] = [0.5, 2.0, 5.0, 10.0];

/// The most points a trace's window may hold on the page: a choice of rate and window beyond it is not offered (each
/// trace reserves about three windows of 16-byte points, so four traces of a million points hold about 190 MB).
pub const MAX_WINDOW_POINTS: usize = 1_000_000;

/// A deterministic hash of a channel and a sample index into [-1, 1) (splitmix64).
fn noise(channel: usize, index: u64) -> f64 {
    let mut z = index.wrapping_mul(4).wrapping_add(channel as u64).wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^= z >> 31;
    (z >> 11) as f64 / (1u64 << 52) as f64 - 1.0
}

/// The value of `channel` at sample `index` of a signal sampled `rate` times a second (volts):
/// A a 5 Hz sine around +3; B a 2 Hz square wave around +1; C a chirp from 1 to 25 Hz every 8 s, with noise, around
/// -1; D a slow drift (two slow sines, a little noise) around -3 that wanders over about three volts in a minute.
pub fn sample(channel: usize, index: u64, rate: f64) -> f64 {
    let t = index as f64 / rate;
    match channel {
        0 => 3.0 + (TAU * 5.0 * t).sin(),
        1 => {
            if (2.0 * t).fract() < 0.5 {
                1.8
            } else {
                0.2
            }
        }
        2 => {
            const PERIOD: f64 = 8.0;
            let tau = t % PERIOD;
            let phase = TAU * (tau + (25.0 - 1.0) * tau * tau / (2.0 * PERIOD));
            -1.0 + 0.7 * phase.sin() + 0.25 * (noise(2, index) + noise(6, index)) * 0.5
        }
        _ => -3.0 + 1.2 * (TAU * 0.031 * t).sin() + 0.6 * (TAU * 0.0071 * t + 1.0).sin() + 0.04 * noise(3, index),
    }
}

/// What the page lets a person choose.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LiveSettings {
    /// Samples per second per channel.
    pub sample_rate: f64,
    /// The rolling window's length, seconds.
    pub window_seconds: f64,
    /// True: every line series reduces its screen points with the plotter's decimator.
    pub decimate: bool,
    /// The channels drawn (and counted by the rescaler).
    pub shown: [bool; CHANNELS],
    /// How many channels the model has (1 to 4; the benchmark uses fewer).
    pub traces: usize,
    /// The part of the window the time axis shows, in percent: 100 shows the whole window, 1 its newest hundredth.
    pub view_percent: f64,
}

impl Default for LiveSettings {
    fn default() -> LiveSettings {
        LiveSettings { sample_rate: 10_000.0, window_seconds: 2.0, decimate: true, shown: [true; CHANNELS], traces: CHANNELS, view_percent: 100.0 }
    }
}

impl LiveSettings {
    /// The points one trace's window holds.
    pub fn window_points(&self) -> usize {
        (self.sample_rate * self.window_seconds).round().max(2.0) as usize
    }
}

/// The live plot's model: a time axis (bottom, seconds) and a voltage axis (left), both with explicit limits, one line
/// series per trace (1 px, the channel's colour), a legend inside at the top left.
pub fn live_model(settings: &LiveSettings) -> PlotModel {
    let mut m = PlotModel { title: "Live signals".into(), ..Default::default() };
    m.axes.push(LinearAxis {
        axis: AxisCommon { position: AxisPosition::Bottom, key: "t".into(), title: "Time".into(), unit: "s".into(), major_gridline_style: LineStyle::Solid, major_gridline_color: PlotterColors::GAINSBORO, minimum: 0.0, maximum: settings.window_seconds, ..Default::default() },
        ..Default::default()
    });
    m.axes.push(LinearAxis {
        axis: AxisCommon { position: AxisPosition::Left, key: "v".into(), title: "Signal".into(), unit: "V".into(), major_gridline_style: LineStyle::Solid, major_gridline_color: PlotterColors::GAINSBORO, minimum: -5.0, maximum: 5.0, ..Default::default() },
        ..Default::default()
    });
    for (i, (title, color)) in CHANNEL_LOOKS.iter().enumerate().take(settings.traces.clamp(1, CHANNELS)) {
        let series = SeriesCommon { title: (*title).into(), x_axis_key: "t".into(), y_axis_key: "v".into(), is_visible: settings.shown[i], ..Default::default() };
        m.series.push(LineSeries { series, color: *color, stroke_thickness: 1.0, ..Default::default() });
    }
    m.legends.push(Legend::new(LegendPosition::TopLeft, LegendPlacement::Inside));
    m.background = PlotterColors::WHITE;
    m.default_font = "Roboto".into();
    m
}

/// One block of samples of one channel, summarised while appending: the index of its last sample, its lowest and
/// highest value.
#[derive(Clone, Copy, Debug)]
struct Block {
    last: u64,
    min: f64,
    max: f64,
}

/// The y axis' rescaling strategy (see the module's text): it grows at once when a shown trace leaves the range,
/// shrinks only after the traces used less than half of the range for [`Rescaler::SHRINK_AFTER`] seconds, and pads
/// the data by [`Rescaler::PADDING`] of its span on each side when it moves.
#[derive(Clone, Debug)]
pub struct Rescaler {
    /// The range shown now.
    pub range: (f64, f64),
    /// The data time since which the traces have used less than half the range (None while they use more).
    small_since: Option<f64>,
    /// How many times the range moved.
    pub rescales: u64,
}

impl Rescaler {
    /// The part of the data's span added above and below it when the range moves.
    pub const PADDING: f64 = 0.15;
    /// Seconds of data time the traces must use less than half the range before it shrinks.
    pub const SHRINK_AFTER: f64 = 1.0;
    /// The smallest span the range is given (a flat trace still gets an axis), volts.
    pub const MINIMUM_SPAN: f64 = 0.2;

    /// The range for data from `lo` to `hi`, padded.
    fn padded(lo: f64, hi: f64) -> (f64, f64) {
        let span = (hi - lo).max(Rescaler::MINIMUM_SPAN);
        let middle = (lo + hi) / 2.0;
        (middle - span * (0.5 + Rescaler::PADDING), middle + span * (0.5 + Rescaler::PADDING))
    }

    /// Takes the shown data's extent at data time `t`; true when the range moved.
    pub fn observe(&mut self, extent: Option<(f64, f64)>, t: f64) -> bool {
        let Some((lo, hi)) = extent else { return false };
        let (a, b) = self.range;
        if lo < a || hi > b {
            self.range = Rescaler::padded(lo, hi);
            self.small_since = None;
            self.rescales += 1;
            return true;
        }
        if (hi - lo).max(Rescaler::MINIMUM_SPAN) < 0.5 * (b - a) {
            let since = *self.small_since.get_or_insert(t);
            if t - since >= Rescaler::SHRINK_AFTER {
                self.range = Rescaler::padded(lo, hi);
                self.small_since = None;
                self.rescales += 1;
                return true;
            }
        } else {
            self.small_since = None;
        }
        false
    }
}

/// The streaming state beside the model: the next sample to make, the per-block summaries the rescaler reads, the
/// rescaler, and the settings it was made for.
#[derive(Clone, Debug)]
pub struct LiveState {
    /// The settings in force.
    pub settings: LiveSettings,
    /// The index of the next sample to append (the same for every channel).
    pub next_index: u64,
    /// Samples per summary block.
    block_size: u64,
    blocks: Vec<VecDeque<Block>>,
    /// The y axis' strategy.
    pub rescaler: Rescaler,
    /// The data time of the newest sample appended.
    pub data_time: f64,
    /// Samples appended per channel since the state was made.
    pub appended: u64,
}

impl LiveState {
    /// A state for `settings`; the model must have been made by [`live_model`] for the same settings (or
    /// [`LiveState::restart`] it).
    pub fn new(settings: LiveSettings) -> LiveState {
        let w = settings.window_points() as u64;
        LiveState { settings, next_index: 0, block_size: (w / 256).max(1), blocks: vec![VecDeque::new(); CHANNELS], rescaler: Rescaler { range: (-5.0, 5.0), small_since: None, rescales: 0 }, data_time: 0.0, appended: 0 }
    }

    /// The most points a series holds before the old ones are dropped: two windows (dropping then moves about one
    /// window down, so the cost is spread over a window's worth of appends).
    pub fn hold_limit(&self) -> usize {
        2 * self.settings.window_points() + 2
    }

    /// The capacity each series reserves: the hold limit and the largest append [`LiveState::advance_to`] makes at
    /// once (a window).
    pub fn capacity(&self) -> usize {
        self.hold_limit() + self.settings.window_points() + 2
    }

    /// Starts again with new settings at data time `t`: the series are emptied, their capacity reserved once, the
    /// model's series visibility, decimator and trace count follow the settings, and the window up to `t` is filled.
    pub fn restart(&mut self, model: &mut PlotModel, settings: LiveSettings, t: f64) {
        *self = LiveState::new(settings);
        if model.series.len() != settings.traces.clamp(1, CHANNELS) {
            *model = live_model(&settings);
        }
        let capacity = self.capacity();
        for i in 0..model.series.len() {
            if let Some(s) = model.series.get_as_mut::<LineSeries>(i) {
                s.points = Vec::with_capacity(capacity);
            }
        }
        self.apply_looks(model);
        let first = ((t * settings.sample_rate).floor() as u64 + 1).saturating_sub(settings.window_points() as u64);
        self.next_index = first;
        self.advance_to(model, t);
        if let Some(extent) = self.extent() {
            self.rescaler.range = Rescaler::padded(extent.0, extent.1);
        }
        self.set_axes(model);
    }

    /// Applies the settings that change no data: shown channels and the decimator.
    pub fn apply_looks(&self, model: &mut PlotModel) {
        for i in 0..model.series.len() {
            if let Some(s) = model.series.get_as_mut::<LineSeries>(i) {
                s.series.is_visible = self.settings.shown[i];
                s.decimator = if self.settings.decimate { Some(Rc::new(Decimator::decimate)) } else { None };
            }
        }
    }

    /// Appends every sample up to data time `t` to every series (in place), drops the points that left the window
    /// when a series is full, updates the block summaries. A jump of more than a window (a tab that was hidden)
    /// starts at the newest window. The number of samples appended per channel.
    pub fn advance_to(&mut self, model: &mut PlotModel, t: f64) -> u64 {
        let rate = self.settings.sample_rate;
        let end = (t * rate).floor() as u64 + 1;
        let w = self.settings.window_points() as u64;
        if end <= self.next_index {
            return 0;
        }
        if end - self.next_index > w {
            self.next_index = end - w;
            for i in 0..model.series.len() {
                if let Some(s) = model.series.get_as_mut::<LineSeries>(i) {
                    s.points.clear();
                }
            }
            for b in &mut self.blocks {
                b.clear();
            }
        }
        let start = self.next_index;
        let hold = self.hold_limit();
        let window_start = (end - 1) as f64 / rate - self.settings.window_seconds;
        for c in 0..model.series.len() {
            let Some(s) = model.series.get_as_mut::<LineSeries>(c) else { continue };
            for i in start..end {
                let v = sample(c, i, rate);
                s.points.push(DataPoint::new(i as f64 / rate, v));
                let blocks = &mut self.blocks[c];
                match blocks.back_mut() {
                    Some(b) if b.last / self.block_size == i / self.block_size => {
                        b.last = i;
                        b.min = b.min.min(v);
                        b.max = b.max.max(v);
                    }
                    _ => blocks.push_back(Block { last: i, min: v, max: v }),
                }
            }
            if s.points.len() > hold {
                // Keep one point before the window so the line runs in from the left edge.
                let keep_from = s.points.partition_point(|p| p.x < window_start).saturating_sub(1);
                let n = s.points.len();
                s.points.copy_within(keep_from..n, 0);
                s.points.truncate(n - keep_from);
            }
            let oldest = (window_start * rate).floor().max(0.0) as u64;
            let blocks = &mut self.blocks[c];
            while blocks.front().is_some_and(|b| b.last < oldest) {
                blocks.pop_front();
            }
        }
        self.next_index = end;
        self.data_time = (end - 1) as f64 / rate;
        self.appended += end - start;
        end - start
    }

    /// The lowest and highest value of the shown channels in the window, from the block summaries.
    pub fn extent(&self) -> Option<(f64, f64)> {
        let mut out: Option<(f64, f64)> = None;
        for (c, blocks) in self.blocks.iter().enumerate().take(self.settings.traces.clamp(1, CHANNELS)) {
            if !self.settings.shown[c] {
                continue;
            }
            for b in blocks {
                out = Some(match out {
                    None => (b.min, b.max),
                    Some((lo, hi)) => (lo.min(b.min), hi.max(b.max)),
                });
            }
        }
        out
    }

    /// Sets both axes' explicit limits: the time axis to the window (or its newest `view_percent`), the voltage axis
    /// to the rescaler's range after it has looked at the data. Any pan or zoom view is forgotten. True when the y
    /// range moved.
    pub fn set_axes(&mut self, model: &mut PlotModel) -> bool {
        let moved = self.rescaler.observe(self.extent(), self.data_time);
        let t = self.data_time;
        let shown = self.settings.window_seconds * (self.settings.view_percent / 100.0).clamp(0.0001, 1.0);
        let (y0, y1) = self.rescaler.range;
        for (i, (lo, hi)) in [(t - shown, t), (y0, y1)].into_iter().enumerate() {
            if let Some(axis) = model.axes.get_mut(i) {
                axis.reset();
                let c = axis.common_mut();
                c.minimum = lo;
                c.maximum = hi;
            }
        }
        moved
    }

    /// The points each series holds now (in the window and up to a window before it).
    pub fn held_points(model: &PlotModel) -> usize {
        (0..model.series.len()).filter_map(|i| model.series.get_as::<LineSeries>(i)).map(|s| s.points.len()).max().unwrap_or(0)
    }

    /// The points of one trace inside the time axis' shown range (counted by binary search).
    pub fn points_in_view(model: &PlotModel) -> usize {
        let Some(axis) = model.axes.get(0) else { return 0 };
        let (lo, hi) = (axis.common().minimum, axis.common().maximum);
        model.series.get_as::<LineSeries>(0).map_or(0, |s| s.points.partition_point(|p| p.x <= hi) - s.points.partition_point(|p| p.x < lo))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn settings(rate: f64, window: f64) -> LiveSettings {
        LiveSettings { sample_rate: rate, window_seconds: window, ..Default::default() }
    }

    #[test]
    fn the_signals_depend_on_the_index_alone() {
        for c in 0..CHANNELS {
            assert_eq!(sample(c, 12_345, 1000.0).to_bits(), sample(c, 12_345, 1000.0).to_bits());
        }
        assert!((sample(0, 0, 1000.0) - 3.0).abs() < 1e-12);
        assert_eq!(sample(1, 0, 1000.0), 1.8);
        assert_eq!(sample(1, 300, 1000.0), 0.2);
    }

    #[test]
    fn the_window_rolls_in_place_without_growing_the_capacity() {
        let s = settings(1000.0, 1.0);
        let mut model = live_model(&s);
        let mut state = LiveState::new(s);
        state.restart(&mut model, s, 1.0);
        let caps: Vec<usize> = (0..4).map(|i| model.series.get_as::<LineSeries>(i).unwrap().points.capacity()).collect();
        let mut t = 1.0;
        for _ in 0..600 {
            t += 1.0 / 60.0;
            state.advance_to(&mut model, t);
            state.set_axes(&mut model);
        }
        for i in 0..4 {
            let s = model.series.get_as::<LineSeries>(i).unwrap();
            assert_eq!(s.points.capacity(), caps[i], "series {i} reallocated");
            assert!(s.points.len() <= state.hold_limit());
            assert!(s.points.windows(2).all(|w| w[0].x < w[1].x));
            assert!(s.points.first().unwrap().x <= t - 1.0);
            assert!((s.points.last().unwrap().x - state.data_time).abs() < 1e-12);
        }
        assert!((model.axes[0].common().maximum - state.data_time).abs() < 1e-12);
        assert!((model.axes[0].common().maximum - model.axes[0].common().minimum - 1.0).abs() < 1e-9);
        assert_eq!(LiveState::points_in_view(&model), 1001);
    }

    #[test]
    fn the_rescaler_grows_at_once_and_shrinks_only_after_a_second() {
        let mut r = Rescaler { range: (-1.0, 1.0), small_since: None, rescales: 0 };
        assert!(!r.observe(Some((-0.9, 0.9)), 0.0));
        assert!(r.observe(Some((-0.9, 2.0)), 0.1));
        let grown = r.range;
        assert!(grown.0 < -0.9 && grown.1 > 2.0);
        assert!(!r.observe(Some((0.0, 0.1)), 0.2));
        assert!(!r.observe(Some((0.0, 0.1)), 1.1));
        assert!(r.observe(Some((0.0, 0.1)), 1.25));
        assert_eq!(r.rescales, 2);
    }
}
