# CodeBrix.WebPlatform.Plotter Blueprints: Live and streaming data

These recipes cover a plot that receives data continuously: the live page of
the PlotterDemo sample, which streams several simulated channels at up to
millions of samples a second into a rolling time window. They start with the
model and the data - a model with explicit axis limits and one line per
channel, samples made from their index alone so a paused or frame-dropping page
shows the same data as a steady one, appends made in place into reserved
buffers, axis limits written for the window instead of worked out from the
data, a y axis that grows at once and shrinks only after a second, and the
settings that change only how the data looks.

The middle recipes host the plot on a canvas of the page's own, so the page
runs and pauses the clock: the plot layer sits between a driver layer that
appends up to each frame's time and a stamp layer that times the frame, the
surrounding element does what `PlotCanvas` would do for its own canvas, and
settings changed by the controls are applied at the next frame. The last
recipes measure: frame costs and the points that reached the renderer, an
off-screen benchmark against point count on the page's own GPU, an awaitable
"the GPU queue is done", and a benchmark matrix that reports each row as soon
as it is measured. Reach for this file when a plot has to follow data as it
arrives, or when you need numbers for how much a plot can carry.

This file is one of the CodeBrix.WebPlatform.Plotter blueprints. The [index](BLUEPRINTS-Index.md)
lists every recipe across all of the blueprint files and explains the
conventions the code blocks follow.

## Recipes in this file

- [Build a streaming plot model with explicit limits and one line per channel](#build-a-streaming-plot-model-with-explicit-limits-and-one-line-per-channel)
- [Make simulated samples a function of the sample index](#make-simulated-samples-a-function-of-the-sample-index)
- [Append streamed samples to a rolling window in place](#append-streamed-samples-to-a-rolling-window-in-place)
- [Set explicit axis limits for a rolling window](#set-explicit-axis-limits-for-a-rolling-window)
- [Rescale the y axis with hysteresis from per-block summaries](#rescale-the-y-axis-with-hysteresis-from-per-block-summaries)
- [Change looks without touching the data: visibility and the decimator](#change-looks-without-touching-the-data-visibility-and-the-decimator)
- [Put a PlotLayer on a canvas of your own between timing layers](#put-a-plotlayer-on-a-canvas-of-your-own-between-timing-layers)
- [Drive a live plot from a canvas layer that appends at the frame's time](#drive-a-live-plot-from-a-canvas-layer-that-appends-at-the-frames-time)
- [Pause and resume a streaming plot with the canvas clock](#pause-and-resume-a-streaming-plot-with-the-canvas-clock)
- [Apply settings at the next frame instead of in the event handler](#apply-settings-at-the-next-frame-instead-of-in-the-event-handler)
- [Measure a live plot's frame costs and points drawn](#measure-a-live-plots-frame-costs-and-points-drawn)
- [Benchmark a plot off-screen against point count](#benchmark-a-plot-off-screen-against-point-count)
- [Wait for the GPU to finish the work submitted so far](#wait-for-the-gpu-to-finish-the-work-submitted-so-far)
- [Run a benchmark matrix, skip what is already unusable, report as you go](#run-a-benchmark-matrix-skip-what-is-already-unusable-report-as-you-go)

## Related blueprints

- [BLUEPRINTS-Plotter-BackendDataEndToEnd.md](BLUEPRINTS-Plotter-BackendDataEndToEnd.md) - a slower stream that comes from the backend over SignalR
- [BLUEPRINTS-Plotter-AnimationAndInteraction.md](BLUEPRINTS-Plotter-AnimationAndInteraction.md) - pan, zoom and the tracker on the paused plot, and why data transitions stay off for streams
- [BLUEPRINTS-Plotter-TestingPlots.md](BLUEPRINTS-Plotter-TestingPlots.md) - the self-test checks and native tests that prove the window rolls in place
- [BLUEPRINTS-Plotter-GettingStarted.md](BLUEPRINTS-Plotter-GettingStarted.md) - the crates, the fonts and the ordinary PlotCanvas
- [BLUEPRINTS-ApplicationAndBuild.md](BLUEPRINTS-ApplicationAndBuild.md) - the read-out signal and the controls around the live plot
- [BLUEPRINTS-NotYetCovered.md](BLUEPRINTS-NotYetCovered.md) - a very long window updated less often than it is drawn, and a layer on the application's clock, which no sample shows yet

---

## The streaming model and its data

### Build a streaming plot model with explicit limits and one line per channel

**Also seen in.** `frontend/src/pages/station.rs` (`station_model`, a date/time
axis instead of a linear one)

**When you want this.** A plot that will receive data continuously - an
oscilloscope-style trace, sensor channels - and must not re-range its axes from
the data on every frame.

**The shape.** A plain function builds the `PlotModel`: a bottom time axis and a
left value axis, each with a `key`, gridlines and an explicit `minimum` /
`maximum`; one `LineSeries` per channel that names both axis keys, is 1 px wide
in the channel's colour and starts visible or hidden from the settings; a
legend inside the plot area. The function is browser-free, so the page, its
benchmark and native tests all call it.

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/live/signals.rs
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
```

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/live/signals.rs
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
```

**Watch for.**
- The model sets `background` and `default_font` itself; the plotter never uses a
  system font, so "Roboto" must be a family registered in the page's
  `FontRegistry`.
- `MAX_WINDOW_POINTS` is the page's own memory budget: each trace reserves about
  three windows of 16-byte points.

**See also.** AGENT-README "LIVE DATA AND PERFORMANCE" (STREAMING); "Append
streamed samples to a rolling window in place".

### Make simulated samples a function of the sample index

**Also seen in.** `backend/PlotterDemo.Station/WeatherStation.cs` (the same idea on
the backend: reading n is a fixed function of n)

**When you want this.** You are demonstrating or testing a live plot without a
device, and want a paused, resumed or frame-dropping page to show exactly the
data a steady one shows.

**The shape.** `sample(channel, index, rate)` computes a value from the sample
index alone; the noise is a splitmix64 hash of the index rather than a running
generator. Nothing reads a clock: the caller decides which indices exist.

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/live/signals.rs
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
```

**Watch for.** A stateful random generator would make the data depend on how the
frames fell; hashing the index keeps the signal reproducible and lets a native
test compare bits (see "Test the rolling window and the rescaler natively" in
BLUEPRINTS-Plotter-TestingPlots.md).

### Append streamed samples to a rolling window in place

**Also seen in.** `frontend/src/pages/station.rs` (`append`, one reading at a time
with `drain`)

**When you want this.** Thousands to millions of samples a second go into a line
series, and the frame loop must not allocate or re-sort.

**The shape.** `LiveState` sits beside the model and knows the next sample index.
`advance_to(model, t)` pushes every sample up to data time `t` onto each
series' `points` (reached with `model.series.get_as_mut::<LineSeries>(i)`), and
when a series holds more than two windows it moves the points still in the
window down over the front with `copy_within` + `truncate`, keeping one point
before the window so the line runs in from the left edge. A jump of more than a
window (a tab that was hidden) starts again at the newest window. `restart`
empties the series and reserves their capacity once.

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/live/signals.rs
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
```

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/live/signals.rs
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
```

**Watch for.**
- Reserve once (`Vec::with_capacity(capacity)`), where the capacity covers the
  hold limit plus the largest single append; the native test checks that the
  capacity never changes.
- Keep x sorted: the plotter culls a sorted line to the visible window by binary
  search, and `partition_point` here relies on it too.
- Dropping old points only when a series is full spreads the cost of the move
  over a window's worth of appends.

**See also.** AGENT-README "LIVE DATA AND PERFORMANCE"; "Set explicit axis limits
for a rolling window".

### Set explicit axis limits for a rolling window

**When you want this.** Every frame of a streaming plot moves the time window;
the axes should show exactly the window (or its newest part) without the
library computing a range from the data.

**The shape.** After appending, `set_axes` asks the rescaler for the y range,
then for each of the first two axes calls `axis.reset()` (which forgets any pan
or zoom the user made) and writes `minimum` / `maximum` through
`axis.common_mut()`. The time axis shows the whole window or its newest
`view_percent`.

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/live/signals.rs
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
```

**Watch for.**
- `reset()` throws away the user's pan and zoom at every append: a streaming
  plot is only pannable and zoomable while it is paused (the live page says so).
- `points_in_view` counts by binary search on the sorted x values, never by a
  pass over the window.

### Rescale the y axis with hysteresis from per-block summaries

**When you want this.** A live plot's value axis should follow the data, but
should not "breathe" with every frame or cost a pass over a million points.

**The shape.** While appending, each channel keeps a `VecDeque<Block>` of small
summaries (last index, min, max) of fixed-size blocks; blocks older than the
window are popped. `extent()` folds the summaries of the shown channels. The
`Rescaler` grows the range at once when data leaves it, and shrinks it only
after the data has used less than half of it for a whole second of data time,
padding by 15 % of the span each side and never going below a minimum span.

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/live/signals.rs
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
```

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/live/signals.rs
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
```

**Watch for.** The block size is a 256th of the window (`LiveState::new`), so the
extent costs a few hundred comparisons whatever the rate. Hidden channels are
skipped, so hiding a trace lets the axis shrink to the others.

### Change looks without touching the data: visibility and the decimator

**When you want this.** Toggling a channel or the decimator on a live plot should
not restart the stream or refill the window.

**The shape.** `apply_looks` walks the line series and sets
`series.is_visible` from the settings and `decimator` to
`Some(Rc::new(Decimator::decimate))` or `None`. The frame driver calls it when
only these settings changed, and `restart` when the rate, window or trace count
changed.

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/live/signals.rs
    /// Applies the settings that change no data: shown channels and the decimator.
    pub fn apply_looks(&self, model: &mut PlotModel) {
        for i in 0..model.series.len() {
            if let Some(s) = model.series.get_as_mut::<LineSeries>(i) {
                s.series.is_visible = self.settings.shown[i];
                s.decimator = if self.settings.decimate { Some(Rc::new(Decimator::decimate)) } else { None };
            }
        }
    }
```

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/live/signals.rs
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
```

**Watch for.** AGENT-README's measurements: without the decimator dense noisy data
is drawn point for point and the renderer's cost grows with it; with it the
drawn points stay about one segment per pixel column. Keep it on for dense
noisy traces.

**See also.** AGENT-README "WHAT THE NUMBERS SAY", "PERFORMANCE TIPS".

## Hosting the live plot on a clock of the page

### Put a PlotLayer on a canvas of your own between timing layers

**Also seen in.** AGENT-README "THE VIEW" (TwoPlots: several plots on one canvas)

**When you want this.** `PlotCanvas` runs a clock of its own; a page that needs
to pause and resume the clock at will, or to put layers of its own around the
plot, hosts the `PlotLayer` itself and does for its canvas what `PlotCanvas`
would.

**The shape.** Inside a `WebGpuBoundary`, a component takes the page's GPU with
`use_gpu()`, makes `PlotLayer::interactive(model, fonts, PlotController::new())`
once in `use_hook`, pushes `[Driver, PlotLayer, Stamp]` (bottom first) onto a
`CanvasLayers`, and calls `layer.attach(&layers)` so every invalidation asks
this canvas for a frame. `use_drop` detaches the layer. The `WebGpuCanvas` gets
the page's `CanvasClock` and takes `interactive`, `suppress_context_menu` and
`idle_when_paused` from `layer.canvas_settings()`, so it is set up exactly as
`PlotCanvas` sets up its own. A `div` around the canvas forwards what
`PlotCanvas` handles on its element: `onpointerleave` calls
`layer.pointer_left()` (the hover tracker hides), `onmousedown` / `onmouseup`
call `handle_extra_button` (the Back / Forward buttons are kept from the
browser only while the controller binds them), and `oncontextmenu` calls
`handle_context_menu` (the browser's menu is kept away only while the
controller binds the right button).

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/live/mod.rs
        WebGpuBoundary {
            fallback: move |reason: GpuUnavailable| rsx! { WebGpuUnavailable { reason, class: "mt-3 rounded border border-amber-400 bg-amber-50 p-4 text-amber-900" } },
            LiveCanvas { handles: handles.clone(), fonts: fonts.clone() }
        }
```

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/live/mod.rs
/// The canvas, inside the WebGPU boundary: `[Driver, PlotLayer, Stamp]` on a canvas with the page's clock.
#[component]
fn LiveCanvas(handles: LiveHandles, fonts: codebrix_webgpu_animation::text::FontRegistry) -> Element {
    let gpu = use_gpu();
    *handles.gpu.borrow_mut() = Some(gpu.clone());
    let (layer, layers) = use_hook(|| {
        let engine = handles.engine.clone();
        let model = engine.borrow().model.clone();
        let layer = PlotLayer::interactive(model, fonts.clone(), PlotController::new());
        engine.borrow_mut().layer = Some(layer.clone());
        let layers = handles.layers.clone();
        layers.push(RendererHandle::new(Driver(engine.clone())));
        layers.push(layer.handle());
        layers.push(RendererHandle::new(Stamp(engine)));
        layer.attach(&layers);
        (layer, layers)
    });
    {
        let engine = handles.engine.clone();
        let layers = layers.clone();
        use_drop(move || {
            if let Some(layer) = engine.borrow_mut().layer.take() {
                layer.detach_from(&layers);
            }
        });
    }
    // What PlotCanvas does for its own canvas, done here for the page's: the canvas properties from the layer, and on
    // the element around the canvas the pointer leaving (the hover tracker hides), the context menu and the Back /
    // Forward buttons (kept from the browser only while the controller binds those buttons).
    let settings = layer.canvas_settings();
    let leave = layer.clone();
    let menu = layer.clone();
    let (xdown, xup) = (layer.clone(), layer);
    rsx! {
        div { class: "mt-3 w-[900px] max-w-full",
            onpointerleave: move |_| leave.pointer_left(),
            onmousedown: move |event: MouseEvent| xdown.handle_extra_button(&event),
            onmouseup: move |event: MouseEvent| xup.handle_extra_button(&event),
            oncontextmenu: move |event: MouseEvent| menu.handle_context_menu(&event),
            WebGpuCanvas {
                context: gpu,
                layers,
                clock: handles.clock.clone(),
                clear_color: Some(codebrix_webgpu::wgpu::Color::WHITE),
                id: CANVAS_ID,
                label: "Four simulated signals streaming; pause to pan, zoom and track",
                class: "block h-[500px] w-full rounded border border-slate-200",
                interactive: settings.interactive,
                suppress_context_menu: settings.suppress_context_menu,
                idle_when_paused: settings.idle_when_paused,
            }
        }
    }
}
```

**Watch for.**
- Without `attach`, an idling canvas never redraws after a change (AGENT-README
  COMMON PITFALLS).
- Take the canvas properties from `canvas_settings()` rather than writing them
  out: they follow the layer's controller (no controller, no input; the right
  button kept from the browser only under the desktop preset).
- The canvas host takes `suppress_context_menu` once. `handle_context_menu`
  decides at each right-click, so a controller rebound later counts at once.
- The canvas's size comes from its `class`; give it a height (here the `div`
  gives the width and the canvas fills it).

**See also.** WebGpu AGENT-README for `WebGpuCanvas`, `CanvasLayers`,
`CanvasClock`.

### Drive a live plot from a canvas layer that appends at the frame's time

**When you want this.** The data should advance with the canvas clock - so that
pausing the clock pauses the stream and resuming goes on from the paused time -
and you want to time the update and the scene build separately.

**The shape.** `Driver` is a `CanvasRenderer` placed below the `PlotLayer` on the
same canvas. Each frame it applies pending settings, appends up to
`frame.info.time` inside `model.update(..)`, and only when something was
appended or changed calls `invalidate_plot(true)`, `update_if_invalidated()` and
`layer.build_scenes(..)` itself, so the plot layer then finds nothing to build
and only draws. It never reads a clock of its own for the data.

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/live/engine.rs
/// The page's state between frames (one per live page; the self-test reads it through the page's handles).
pub struct LiveEngine {
    /// The plot's model.
    pub model: SharedPlotModel,
    /// The streaming state beside it.
    pub state: LiveState,
    /// The plot layer (set when the canvas is made).
    pub layer: Option<PlotLayer>,
    /// Settings the page asked for, applied at the next frame.
    pub pending: Option<LiveSettings>,
    /// Frames the canvas drew (the stamp layer counts them).
    pub frames: u64,
    /// Frames in which samples were appended.
    pub frames_streamed: u64,
    /// The last [`FRAMES_KEPT`] streamed frames' costs.
    pub costs: VecDeque<FrameCost>,
    /// The points the plot's scene recorded at its last build (lines, segments, polygons - after culling and
    /// decimation; the WebGPU context's `points`).
    pub points_drawn: usize,
    /// The model's last plot error, if any.
    pub last_error: Option<String>,
    last_timestamp: Option<f64>,
    current: Option<FrameCost>,
    frame_start: f64,
    after_build: f64,
}

impl LiveEngine {
    /// An engine for a model and its state.
    pub fn new(model: SharedPlotModel, state: LiveState) -> LiveEngine {
        LiveEngine { model, state, layer: None, pending: None, frames: 0, frames_streamed: 0, costs: VecDeque::with_capacity(FRAMES_KEPT), points_drawn: 0, last_error: None, last_timestamp: None, current: None, frame_start: 0.0, after_build: 0.0 }
```

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/live/engine.rs
/// The first layer: appends, moves the axes, updates and builds (see the module's text).
pub struct Driver(pub Rc<RefCell<LiveEngine>>);

impl CanvasRenderer for Driver {
    fn render(&mut self, frame: &mut CanvasFrame<'_>) {
        let info = frame.info;
        let Ok(mut e) = self.0.try_borrow_mut() else { return };
        let start = web::now_ms();
        e.frame_start = start;
        let t = info.time;
        let model = e.model.clone();
        let mut changed = false;
        if let Some(settings) = e.pending.take() {
            let restart = settings.sample_rate != e.state.settings.sample_rate || settings.window_seconds != e.state.settings.window_seconds || settings.traces != e.state.settings.traces;
            let state = &mut e.state;
            model.update(|m| {
                if restart {
                    state.restart(m, settings, t);
                } else {
                    state.settings = settings;
                    state.apply_looks(m);
                    state.set_axes(m);
                }
            });
            changed = true;
        }
        let state = &mut e.state;
        let appended = model.update(|m| {
            let n = state.advance_to(m, t);
            if n > 0 {
                state.set_axes(m);
            }
            n
        });
        if appended == 0 && !changed {
            e.current = None;
            return;
        }
        model.invalidate_plot(true);
        let after_append = web::now_ms();
        model.update_if_invalidated();
        let after_update = web::now_ms();
        let layer = e.layer.clone();
        drop(e);
        // The scene, built here so that its time is its own (the plot layer then finds nothing to build).
        if let Some(layer) = &layer {
            layer.invalidate();
            layer.build_scenes(info.css_width, info.css_height, info.surface_ratio());
        }
        let after_build = web::now_ms();
        let Ok(mut e) = self.0.try_borrow_mut() else { return };
        e.after_build = after_build;
        if appended > 0 {
            e.frames_streamed += 1;
        }
        e.current = (appended > 0).then_some(FrameCost { append: after_append - start, update: after_update - after_append, build: after_build - after_update, ..FrameCost::default() });
    }
}
```

**Watch for.**
- `try_borrow_mut` rather than `borrow_mut`: the engine is shared with the page's
  read-out and the self-test, and a layer must never panic in a frame.
- The engine borrow is dropped (`drop(e)`) before the scene is built, then taken
  again.
- A restart is needed only for rate, window or trace-count changes; anything else
  goes through `apply_looks` and `set_axes`.

**See also.** AGENT-README "THE VIEW" (`update_if_invalidated`, PlotLayer "WHEN IT
DRAWS"); "Put a PlotLayer on a canvas of your own between timing layers".

### Pause and resume a streaming plot with the canvas clock

**When you want this.** A Pause button that stops the stream and the drawing,
while the user can still pan, zoom and track the frozen plot.

**The shape.** The page keeps a `CanvasClock` in its handles and calls
`clock.pause()` / `clock.resume()`. Because the driver appends up to the frame's
time, a paused clock appends nothing; because the canvas idles while its clock
is paused (`idle_when_paused`, true in the layer's `canvas_settings()`), no
frame is drawn while paused except those that input or a redraw request asks
for.

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/live/mod.rs
/// What the page shares with its canvas and the self-test: the engine, the clock, the canvas's layers, the GPU.
#[derive(Clone)]
pub struct LiveHandles {
    /// The engine (model, streaming state, timings).
    pub engine: Rc<RefCell<LiveEngine>>,
    /// The canvas clock (pause / resume).
    pub clock: CanvasClock,
    /// The canvas's layers (for a frame on request while paused).
    pub layers: CanvasLayers,
    /// The page's GPU context, once the canvas is made (the benchmark draws with it).
    pub gpu: Rc<RefCell<Option<GpuContext>>>,
}

impl LiveHandles {
    /// Asks for new settings (applied at the next frame, which this asks for).
    pub fn apply(&self, settings: LiveSettings) {
        self.engine.borrow_mut().pending = Some(settings);
        self.layers.request_redraw();
    }

    /// The settings in force or asked for.
    pub fn settings(&self) -> LiveSettings {
        let e = self.engine.borrow();
        e.pending.unwrap_or(e.state.settings)
    }

    /// Pauses (true) or resumes (false) the canvas clock - and with it the stream.
    pub fn set_paused(&self, paused: bool) {
        if paused {
            self.clock.pause();
        } else {
            self.clock.resume();
        }
    }
}
```

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/live/mod.rs
        div { class: "mt-3 flex flex-wrap items-center gap-x-5 gap-y-2 text-sm",
            button { id: "live-pause", class: "rounded bg-indigo-600 px-3 py-1 text-white",
                onclick: move |_| {
                    let now = !paused();
                    pause_handles.set_paused(now);
                    paused.set(now);
                },
                if paused() { "Resume" } else { "Pause" }
            }
```

**Watch for.** AGENT-README: "Pausing the canvas clock does not stop a stream (the
data does)" - it works here only because the data is made from the frame's
time. A stream from a backend has to be paused at its source or buffered.

### Apply settings at the next frame instead of in the event handler

**When you want this.** Controls change a live plot's rate, window or channels,
and the change must happen between frames, not while a frame is using the
model.

**The shape.** The page keeps a `settings` signal for what it shows and calls
`handles.apply(s)`, which stores `pending` on the engine and asks the canvas
layers for a redraw (needed when the clock is paused). The driver takes
`pending` at the start of its next frame. The `change` helper takes a boxed
closure so every control writes one field.

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/live/mod.rs
    let change = {
        let handles = handles.clone();
        move |f: Box<dyn Fn(&mut LiveSettings)>| {
            let mut s = settings();
            f(&mut s);
            let mut shown = settings;
            shown.set(s);
            handles.apply(s);
        }
    };
```

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/live/mod.rs
            label { class: "flex items-center gap-1", "Sample rate"
                select { id: "live-rate", class: "rounded border border-slate-300 px-1",
                    onchange: {
                        let change = change.clone();
                        move |e: FormEvent| {
                            if let Ok(v) = e.value().parse::<f64>() {
                                change(Box::new(move |s| s.sample_rate = v));
                            }
                        }
                    },
                    for rate in rate_choices {
                        option { value: "{rate}", selected: rate == s.sample_rate, disabled: !fits(rate, s.window_seconds), "{rate_label(rate)}" }
                    }
                }
            }
```

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/live/mod.rs
            label { class: "flex items-center gap-1",
                input { id: "live-decimate", r#type: "checkbox", checked: s.decimate,
                    onchange: {
                        let change = change.clone();
                        move |e: FormEvent| {
                            let on = e.checked();
                            change(Box::new(move |s| s.decimate = on));
                        }
                    }
                }
                "Decimator"
            }
            label { class: "flex items-center gap-1",
                input { id: "live-zoom", r#type: "checkbox", checked: s.view_percent < 100.0,
                    onchange: {
                        let change = change.clone();
                        move |e: FormEvent| {
                            let on = e.checked();
                            change(Box::new(move |s| s.view_percent = if on { 1.0 } else { 100.0 }));
                        }
                    }
                }
                "Newest 1 % only"
            }
            for (i, (title, _)) in CHANNEL_LOOKS.iter().enumerate() {
                label { class: "flex items-center gap-1",
                    input { id: "live-channel-{i}", r#type: "checkbox", checked: s.shown[i],
                        onchange: {
                            let change = change.clone();
                            move |e: FormEvent| {
                                let on = e.checked();
                                change(Box::new(move |s| s.shown[i] = on));
                            }
                        }
                    }
                    "{title}"
                }
            }
```

**Watch for.** `request_redraw()` on the layers is what makes a paused, idling
canvas pick the change up.

## Measuring what a live plot costs

### Measure a live plot's frame costs and points drawn

**When you want this.** You want a read-out of frames per second, the frame's CPU
time split into its parts, and how many points actually reached the renderer
after culling and decimation.

**The shape.** `Stamp` is a `CanvasRenderer` placed above the `PlotLayer`. It
counts frames, takes the frame interval from the browser's animation-frame
timestamps (ignoring a frame whose `delta` is 0: the first, or the one after a
resume or seek), finishes the `FrameCost` the driver started, keeps the last
120 in a ring, and copies `layer.scene_stats().0.points` and
`layer.last_plot_error()` into the engine. `mean_and_worst` and
`frames_per_second` summarise the ring.

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/live/engine.rs
/// The frames the read-out's averages are taken over.
pub const FRAMES_KEPT: usize = 120;

/// What one streamed frame cost, in milliseconds (`performance.now()`, which browsers coarsen to about 0.1 ms).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FrameCost {
    /// The browser's animation-frame timestamp minus the previous frame's (0 for the first frame after a pause).
    pub interval: f64,
    /// Making and appending the samples, moving the axes.
    pub append: f64,
    /// `update(true)` of the model.
    pub update: f64,
    /// The plot's scene built (the model rendered into the WebGPU render context).
    pub build: f64,
    /// The plot layer's drawing of the scene (the Animation renderer's CPU work: geometry, upload, encoding).
    pub render: f64,
    /// The whole CPU time of the frame in these three layers.
    pub work: f64,
}
```

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/live/engine.rs

    /// The mean and the worst of one cost over the kept frames.
    pub fn mean_and_worst(&self, of: impl Fn(&FrameCost) -> f64) -> (f64, f64) {
        let values: Vec<f64> = self.costs.iter().map(&of).filter(|v| *v > 0.0).collect();
        if values.is_empty() {
            return (0.0, 0.0);
        }
        (values.iter().sum::<f64>() / values.len() as f64, values.iter().copied().fold(0.0, f64::max))
    }

    /// Frames per second over the kept frames (from the frame intervals).
    pub fn frames_per_second(&self) -> f64 {
        let (mean, _) = self.mean_and_worst(|c| c.interval);
        if mean > 0.0 {
            1000.0 / mean
        } else {
            0.0
        }
    }
}
```

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/live/engine.rs
/// The last layer: the frame's interval and the plot layer's drawing time (see the module's text).
pub struct Stamp(pub Rc<RefCell<LiveEngine>>);

impl CanvasRenderer for Stamp {
    fn render(&mut self, frame: &mut CanvasFrame<'_>) {
        let now = web::now_ms();
        let Ok(mut e) = self.0.try_borrow_mut() else { return };
        e.frames += 1;
        // A delta of 0 is the first frame, the frame after a resume or a seek: no interval to count.
        let interval = match e.last_timestamp {
            Some(last) if frame.info.delta > 0.0 => frame.info.timestamp_ms - last,
            _ => 0.0,
        };
        e.last_timestamp = Some(frame.info.timestamp_ms);
        if let Some(mut cost) = e.current.take() {
            cost.interval = interval;
            cost.render = now - e.after_build;
            cost.work = now - e.frame_start;
            if e.costs.len() == FRAMES_KEPT {
                e.costs.pop_front();
            }
            e.costs.push_back(cost);
        }
        if let Some(layer) = e.layer.clone() {
            e.points_drawn = layer.scene_stats().0.points;
            e.last_error = layer.last_plot_error();
        }
    }
}
```

**Watch for.** `performance.now()` is coarsened by browsers to about 0.1 ms, so
single-frame numbers below that are noise; the mean over many frames is what to
read.

### Benchmark a plot off-screen against point count

**When you want this.** You need frame-time numbers for a plot at various point
counts that are not hidden by the display's frame cap, on the user's own GPU.

**The shape.** `Bench` owns an `OffscreenRenderer` (Animation crate) and a
texture of the plot's size times the device pixel ratio, on the page's
`GpuContext`. `run(config)` builds the live model for the configuration, then
per frame: appends 0.5 % of the window, `model.update(true)`, draws the model
into a `WebGpuRenderContext` (background first, as the plot layer does),
encodes a clear pass and `renderer.render(..)` into the texture, submits, and
waits for the GPU to report the work done. Warm-up frames are not counted; a
row is the median of the counted frames.

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/live/bench.rs
/// Frames drawn before the counted ones (the renderer's buffers and caches settle).
pub const WARM_UP: usize = 2;
/// Frames counted per configuration.
pub const FRAMES: usize = 7;
/// A median frame slower than this ends a series of point counts.
pub const UNUSABLE_MS: f64 = 1500.0;
/// The plot's size in CSS pixels (the gallery's).
pub const SIZE: (f64, f64) = (800.0, 500.0);

/// One configuration.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BenchConfig {
    /// Traces (line series).
    pub traces: usize,
    /// Points per trace in the window.
    pub points: usize,
    /// The decimator on.
    pub decimate: bool,
    /// The time axis shows this percentage of the window (100 or 1).
    pub view_percent: f64,
}

/// The medians of one configuration (milliseconds; counts as numbers).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BenchRow {
    /// Appending the frame's samples and moving the axes.
    pub append: f64,
    /// `model.update(true)`.
    pub update: f64,
    /// The plot rendered into the scene.
    pub build: f64,
    /// `OffscreenRenderer::render` measured around the call.
    pub renderer: f64,
    /// Its own `build_ms` (geometry: flattening, stroking, caching, batching).
    pub renderer_build: f64,
    /// Its own `encode_ms` (uploads, passes, draw calls).
    pub renderer_encode: f64,
    /// Submit until the GPU reported the work done.
    pub gpu: f64,
    /// The whole frame (update + build + renderer + GPU; the append not included).
    pub frame: f64,
    /// Points recorded into the scene.
    pub points_drawn: usize,
    /// Tessellated vertices.
    pub vertices: usize,
}

/// The outcome of a configuration.
#[derive(Clone, Debug, PartialEq)]
pub enum BenchOutcome {
    /// Measured.
    Measured(BenchRow),
    /// Not run: a smaller point count of the same series was already unusable.
    Skipped,
    /// Failed (the text says why).
    Failed(String),
}
```

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/live/bench.rs
/// The benchmark's drawing set-up: the GPU, the context, the renderer and the texture they draw into.
pub struct Bench {
    gpu: GpuContext,
    fonts: FontRegistry,
    renderer: OffscreenRenderer,
    view: wgpu::TextureView,
    width: u32,
    height: u32,
    ratio: f64,
}

impl Bench {
    /// A set-up on the page's GPU context, drawing at `ratio` device pixels per CSS pixel.
    pub fn new(gpu: GpuContext, fonts: FontRegistry, ratio: f64) -> Bench {
        let format = wgpu::TextureFormat::Rgba8UnormSrgb;
        let renderer = OffscreenRenderer::new(&gpu, format);
        let (width, height) = ((SIZE.0 * ratio).round() as u32, (SIZE.1 * ratio).round() as u32);
        let texture = gpu.device().create_texture(&wgpu::TextureDescriptor {
            label: Some("live benchmark"),
            size: wgpu::Extent3d { width, height, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
        Bench { gpu, fonts, renderer, view, width, height, ratio }
    }

    /// True when the renderer can time its own GPU work (the device has `TIMESTAMP_QUERY`); the benchmark's GPU
    /// column is the submit-to-done time either way.
    pub fn gpu_timing_supported(&self) -> bool {
        self.renderer.gpu_timing_supported()
    }

    /// Measures one configuration.
    pub async fn run(&mut self, config: BenchConfig) -> BenchOutcome {
        let settings = LiveSettings { sample_rate: config.points as f64, window_seconds: 1.0, decimate: config.decimate, traces: config.traces, view_percent: config.view_percent, ..LiveSettings::default() };
        let mut model = live_model(&settings);
        let mut state = LiveState::new(settings);
        let mut t = 1.0;
        state.restart(&mut model, settings, t);
        let mut context = WebGpuRenderContext::new(self.fonts.clone());
        let rect = PlotterRect::new(0.0, 0.0, SIZE.0, SIZE.1);
        let mut rows: Vec<BenchRow> = Vec::new();
        for frame in 0..WARM_UP + FRAMES {
            t += 0.005;
            let t0 = web::now_ms();
            state.advance_to(&mut model, t);
            state.set_axes(&mut model);
            let t1 = web::now_ms();
            model.update(true);
            let t2 = web::now_ms();
            context.begin(self.ratio);
            context.set_visible_area(Some(rect));
            // The host's part (as the plot layer): the model's background.
            context.draw_rectangle(rect, PlotterColors::WHITE, PlotterColors::UNDEFINED, 0.0, EdgeRenderingMode::PreferSharpness);
            model.render(&mut context, rect);
            let t3 = web::now_ms();
            if let Some(e) = model.get_last_plot_error() {
                return BenchOutcome::Failed(e.to_string());
            }
            let mut encoder = self.gpu.device().create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("live benchmark") });
            {
                let _clear = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                    label: Some("live benchmark clear"),
                    color_attachments: &[Some(wgpu::RenderPassColorAttachment { view: &self.view, depth_slice: None, resolve_target: None, ops: wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color::WHITE), store: wgpu::StoreOp::Store } })],
                    depth_stencil_attachment: None,
                    timestamp_writes: None,
                    occlusion_query_set: None,
                    multiview_mask: None,
                });
            }
            let stats = self.renderer.render(&self.gpu, &mut encoder, &self.view, self.width, self.height, context.scene());
            let t4 = web::now_ms();
            self.gpu.queue().submit([encoder.finish()]);
            let t5 = work_done(self.gpu.queue()).await;
            if frame >= WARM_UP {
                rows.push(BenchRow {
                    append: t1 - t0,
                    update: t2 - t1,
                    build: t3 - t2,
                    renderer: t4 - t3,
                    renderer_build: stats.build_ms,
                    renderer_encode: stats.encode_ms,
                    gpu: t5 - t4,
                    frame: t5 - t1,
                    points_drawn: context.stats().points,
                    vertices: stats.vertices,
                });
            }
            // Let the page breathe between frames.
            web::sleep_ms(0.0).await;
        }
        let m = |f: fn(&BenchRow) -> f64| median(rows.iter().map(f).collect());
        BenchOutcome::Measured(BenchRow {
            append: m(|r| r.append),
            update: m(|r| r.update),
            build: m(|r| r.build),
            renderer: m(|r| r.renderer),
            renderer_build: m(|r| r.renderer_build),
            renderer_encode: m(|r| r.renderer_encode),
            gpu: m(|r| r.gpu),
            frame: m(|r| r.frame),
            points_drawn: m(|r| r.points_drawn as f64) as usize,
            vertices: m(|r| r.vertices as f64) as usize,
        })
    }
}
```

**Watch for.**
- `context.begin(ratio)` and `set_visible_area(Some(rect))` before
  `model.render(&mut context, rect)`; the model does not paint its own
  background, so the host draws it.
- Check `model.get_last_plot_error()` after the render: errors are captured,
  never thrown.
- The GPU column is submit-to-done latency, not pure GPU time (AGENT-README
  MEASURED).
- `web::sleep_ms(0.0).await` between frames lets the page breathe.

**See also.** AGENT-README "LIVE DATA AND PERFORMANCE" (MEASURED, WHAT THE NUMBERS
SAY), "RENDERING" (WebGpuRenderContext).

### Wait for the GPU to finish the work submitted so far

**When you want this.** Timing GPU work in the browser, where nothing blocks:
you need an awaitable "the queue is done".

**The shape.** `queue.on_submitted_work_done` sets a shared slot with the time it
fired; an async loop yields with a zero-length timer until the slot is set or a
20-second limit passes (then NaN).

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/live/bench.rs
/// Waits until the GPU has finished the work submitted so far; the time it reported that (performance.now()).
async fn work_done(queue: &wgpu::Queue) -> f64 {
    let done: Arc<Mutex<Option<f64>>> = Arc::new(Mutex::new(None));
    let set = done.clone();
    queue.on_submitted_work_done(move || {
        if let Ok(mut d) = set.lock() {
            *d = Some(web::now_ms());
        }
    });
    let give_up = web::now_ms() + 20_000.0;
    loop {
        if let Some(t) = done.lock().ok().and_then(|d| *d) {
            return t;
        }
        if web::now_ms() > give_up {
            return f64::NAN;
        }
        web::sleep_ms(0.0).await;
    }
}
```

### Run a benchmark matrix, skip what is already unusable, report as you go

**When you want this.** A long benchmark should show each row as soon as it is
measured and should not spend minutes on configurations that are known to be
too slow.

**The shape.** `full_matrix()` lists traces x decimator x view x point counts
(point counts upwards last); `quick_matrix()` is a short one for the self-test.
`run_matrix` skips a configuration when a smaller point count of the same series
took more than `UNUSABLE_MS` (or was itself skipped), and calls `report` with
each outcome. The page pauses the stream first, so the benchmark does not share
the CPU and GPU with it, logs each line to the console and pushes it into a
signal shown in a `pre`.

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/live/bench.rs
/// The full matrix, in the order it runs (traces, then decimator, then view, then the point counts upwards).
pub fn full_matrix() -> Vec<BenchConfig> {
    let mut out = Vec::new();
    for traces in [1, 2, 4] {
        for decimate in [true, false] {
            for view_percent in [100.0, 1.0] {
                for points in [1_000, 10_000, 100_000, 1_000_000] {
                    out.push(BenchConfig { traces, points, decimate, view_percent });
                }
            }
        }
    }
    out
}

/// A short matrix that proves the benchmark runs (the self-test's default).
pub fn quick_matrix() -> Vec<BenchConfig> {
    [(1, 1_000, true), (1, 10_000, true), (4, 10_000, false)].into_iter().map(|(traces, points, decimate)| BenchConfig { traces, points, decimate, view_percent: 100.0 }).collect()
}

/// The table's header line.
pub const HEADER: &str = "traces | points/trace | decimator | view | update ms | build ms | renderer ms (geometry + encode) | GPU ms | frame ms | points drawn | vertices";

/// A table line of a configuration's outcome.
pub fn line(config: &BenchConfig, outcome: &BenchOutcome) -> String {
    let head = format!("{} | {} | {} | {}%", config.traces, config.points, if config.decimate { "on" } else { "off" }, config.view_percent);
    match outcome {
        BenchOutcome::Measured(r) => format!(
            "{head} | {:.2} | {:.2} | {:.2} ({:.2} + {:.2}) | {:.2} | {:.2} | {} | {}",
            r.update, r.build, r.renderer, r.renderer_build, r.renderer_encode, r.gpu, r.frame, r.points_drawn, r.vertices
        ),
        BenchOutcome::Skipped => format!("{head} | unusable: skipped (a smaller count took more than {UNUSABLE_MS} ms a frame)"),
        BenchOutcome::Failed(why) => format!("{head} | FAILED: {why}"),
    }
}
```

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/live/bench.rs
/// Runs a matrix; `report` is called with each configuration's table line as soon as it is measured. The outcomes in
/// the matrix' order.
pub async fn run_matrix(bench: &mut Bench, matrix: &[BenchConfig], mut report: impl FnMut(&BenchConfig, &BenchOutcome)) -> Vec<(BenchConfig, BenchOutcome)> {
    let mut out: Vec<(BenchConfig, BenchOutcome)> = Vec::new();
    for config in matrix {
        let unusable_before = out.iter().any(|(c, o)| c.traces == config.traces && c.decimate == config.decimate && c.view_percent == config.view_percent && c.points < config.points && matches!(o, BenchOutcome::Measured(r) if r.frame > UNUSABLE_MS) || matches!(o, BenchOutcome::Skipped) && c.traces == config.traces && c.decimate == config.decimate && c.view_percent == config.view_percent);
        let outcome = if unusable_before { BenchOutcome::Skipped } else { bench.run(*config).await };
        report(config, &outcome);
        out.push((*config, outcome));
    }
    out
}
```

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/live/mod.rs
    let bench_handles = handles.clone();
    let bench_fonts = fonts.clone();
    let run_benchmark = move |_| {
        if bench_running() {
            return;
        }
        let Some(gpu) = bench_handles.gpu.borrow().clone() else { return };
        bench_running.set(true);
        // The stream stops while the benchmark measures (it would share the CPU and the GPU).
        bench_handles.set_paused(true);
        paused.set(true);
        let fonts = bench_fonts.clone();
        spawn(async move {
            bench_lines.set(vec![HEADER.to_string()]);
            let mut bench = Bench::new(gpu, fonts, web::window().device_pixel_ratio());
            run_matrix(&mut bench, &bench::full_matrix(), |c: &BenchConfig, o| {
                let text = line(c, o);
                web::console_log(&format!("BENCH {text}"));
                bench_lines.write().push(text);
            })
            .await;
            bench_running.set(false);
        });
    };
```

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/live/mod.rs
        div { class: "mt-4",
            button { id: "live-benchmark", class: "rounded border border-slate-300 px-3 py-1 text-sm", disabled: bench_running(), onclick: run_benchmark,
                if bench_running() { "Benchmark running..." } else { "Run the benchmark (pauses the stream)" }
            }
            pre { id: "live-benchmark-table", class: "mt-2 whitespace-pre-wrap text-xs",
                for l in bench_lines.read().iter() {
                    "{l}\n"
                }
            }
        }
```

**Watch for.** The benchmark needs the page's `GpuContext`; the live page stores
it in its handles when the canvas component (inside the WebGPU boundary) first
renders, and the button does nothing until then.
