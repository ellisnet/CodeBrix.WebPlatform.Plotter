# CodeBrix.WebPlatform.Plotter Blueprints: Backend data end to end

These recipes cover the frontend half of a plot whose data the backend owns:
the PlotterDemo station page, which shows readings from the backend's own
library as the application's own wire types - no plot description travels. A
model with a date/time axis and two value axes is made empty; the readings'
times arrive as RFC 3339 text and become date-axis values; the history is
fetched once over REST when the page opens and tells the page where the live
stream continues; each streamed reading is appended to a rolling one-minute
window; and Start and Stop open and drop a SignalR stream, which stops the
work on the backend as well.

The backend half - the wire types, the deterministic data source, the
controller with its validation problem and the hub that streams an
`IAsyncEnumerable` - is in BLUEPRINTS-ApplicationAndBuild.md, with the rest of
the application around the plots. Reach for this file when a plot shows data
from your backend, whether once or as it arrives.

This file is one of the CodeBrix.WebPlatform.Plotter blueprints. The [index](BLUEPRINTS-Index.md)
lists every recipe across all of the blueprint files and explains the
conventions the code blocks follow.

## Recipes in this file

- [Build a plot model for backend data on a date/time axis with two value axes](#build-a-plot-model-for-backend-data-on-a-datetime-axis-with-two-value-axes)
- [Turn RFC 3339 times from the wire into date-axis values](#turn-rfc-3339-times-from-the-wire-into-date-axis-values)
- [Fetch a plot's history once when the page opens](#fetch-a-plots-history-once-when-the-page-opens)
- [Append each reading to a rolling time window on a date axis](#append-each-reading-to-a-rolling-time-window-on-a-date-axis)
- [Start and stop a SignalR stream into a plot](#start-and-stop-a-signalr-stream-into-a-plot)

## Related blueprints

- [BLUEPRINTS-ApplicationAndBuild.md](BLUEPRINTS-ApplicationAndBuild.md) - the backend half: wire types, data source, controller and hub
- [BLUEPRINTS-Plotter-LiveData.md](BLUEPRINTS-Plotter-LiveData.md) - rolling windows at high rates, appended in place
- [BLUEPRINTS-Plotter-TestingPlots.md](BLUEPRINTS-Plotter-TestingPlots.md) - the checks of the REST call, its error, and the moving time window
- [BLUEPRINTS-Plotter-Axes.md](BLUEPRINTS-Plotter-Axes.md) - date/time axes and keyed value axes in detail
- [BLUEPRINTS-NotYetCovered.md](BLUEPRINTS-NotYetCovered.md) - sending exports to the backend and very long windows, which no sample shows yet

---

## A model for the backend's readings

### Build a plot model for backend data on a date/time axis with two value axes

**Also seen in.** `frontend/src/pages/showcases.rs` (`showcase_temperature`, a month
axis)

**When you want this.** Time-stamped readings in different units (degrees and
percent) in one plot.

**The shape.** A `DateTimeAxis::with_interval(AxisPosition::Bottom,
DateTimeIntervalType::Seconds, "HH:mm:ss")` keyed "time", a left `LinearAxis`
keyed "t" (temperature and dew point share it) and a right one keyed "h"; each
`LineSeries` names its x and y axis keys in its `SeriesCommon`; a horizontal
legend outside at the bottom. The model starts with no data.

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/station.rs
/// How many readings the page asks for first (one minute at four readings a second).
pub const HISTORY_COUNT: i32 = 240;

/// The width of the rolling time window, in seconds.
pub const WINDOW_SECONDS: f64 = 60.0;

const SECONDS_PER_DAY: f64 = 86_400.0;

/// The series, in the model's order: title, y axis key.
const SERIES: [(&str, &str); 3] = [("Temperature", "t"), ("Dew point", "t"), ("Humidity", "h")];

/// The station's model: no data yet.
pub fn station_model(station_name: &str) -> PlotModel {
    let mut m = PlotModel { title: station_name.into(), subtitle: "History by a request, then live readings over SignalR".into(), ..Default::default() };
    let mut time_axis = DateTimeAxis::with_interval(AxisPosition::Bottom, DateTimeIntervalType::Seconds, "HH:mm:ss");
    time_axis.key = "time".into();
    time_axis.title = "Time (UTC)".into();
    time_axis.major_gridline_style = LineStyle::Solid;
    time_axis.major_gridline_color = PlotterColors::GAINSBORO;
    m.axes.push(time_axis);
    m.axes.push(LinearAxis { axis: AxisCommon { position: AxisPosition::Left, key: "t".into(), title: "Temperature".into(), unit: "°C".into(), ..Default::default() }, ..Default::default() });
    m.axes.push(LinearAxis { axis: AxisCommon { position: AxisPosition::Right, key: "h".into(), title: "Humidity".into(), unit: "%".into(), ..Default::default() }, ..Default::default() });
    for (title, key) in SERIES {
        let series = SeriesCommon { title: title.into(), x_axis_key: "time".into(), y_axis_key: key.into(), ..Default::default() };
        m.series.push(LineSeries { series, stroke_thickness: 1.5, ..Default::default() });
    }
    let mut legend = Legend::new(LegendPosition::BottomCenter, LegendPlacement::Outside);
    legend.legend_orientation = LegendOrientation::Horizontal;
    m.legends.push(legend);
    as_in_the_catalogue(m)
}
```

**Watch for.** A `DateTimeAxis` plots DAY NUMBERS, not Unix seconds
(AGENT-README COMMON PITFALLS); a window of 60 seconds is
`60.0 / 86_400.0` in axis units.

### Turn RFC 3339 times from the wire into date-axis values

**When you want this.** The generated struct holds a backend `DateTimeOffset` as
its RFC 3339 text, and the date/time axis wants a day number.

**The shape.** The `time` crate (with its `parsing` feature) reads the text with
`OffsetDateTime::parse(text, &Rfc3339)`; `DateTimeAxis::to_double_utc` turns it
into the axis' data value. A text that does not parse gives `None`, and the
reading is skipped.

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/station.rs
/// The day number (the date/time axis' data value) of a reading's time; None when the text is not RFC 3339.
pub fn data_value(reading: &SensorReading) -> Option<f64> {
    OffsetDateTime::parse(&reading.taken_at, &Rfc3339).ok().map(DateTimeAxis::to_double_utc)
}
```

```toml
# Adapted from CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/Cargo.toml
# Dates and times, at the version the platform's crate set carries (the one the plotter's date and time-span axes
# take): the date gallery's data, and reading the station's RFC 3339 reading times (`parsing`).
time = { version = "...", features = ["parsing"] }
```

**Watch for.** Name `time` at exactly the version the platform's crate set carries
(AGENT-README THE FRONTEND SIDE); the frontend's Cargo.toml is the source of
truth.

## The history, then the live stream

### Fetch a plot's history once when the page opens

**When you want this.** The plot should be filled from the backend as soon as the
page mounts, and the page must know where the live stream should continue.

**The shape.** The model is made once in `use_hook`. A second `use_hook` spawns
one task that awaits the generated `station::history(HISTORY_COUNT)`, puts the
batch into the model inside `update` (also setting the title from the batch),
calls `invalidate_plot(true)`, and records the next sequence number and the
latest reading in signals. An error becomes a `Failed` phase with the standard
error's `message()`.

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/station.rs
thread_local! {
    static SHOWN: RefCell<Option<SharedPlotModel>> = const { RefCell::new(None) };
}

/// The model of the station page shown last (the self-test reads its time window).
pub fn shown_model() -> Option<SharedPlotModel> {
    SHOWN.with(|s| s.borrow().clone())
}

/// What the page is doing.
#[derive(Clone, Debug, PartialEq)]
enum Phase {
    Loading,
    Ready,
    Streaming,
    Failed(String),
}

/// The page: the history is fetched when the page opens; Start follows the live stream from the reading after the last
/// one shown, Stop drops the stream (which cancels it on the backend).
#[component]
pub fn StationPage() -> Element {
    let model = use_hook(|| {
        let shared = SharedPlotModel::new(station_model("Weather station"));
        SHOWN.with(|s| *s.borrow_mut() = Some(shared.clone()));
        shared
    });
    let hub = StationHub::use_hub();
    let mut phase = use_signal(|| Phase::Loading);
    let mut from_batch = use_signal(|| 0usize);
    let mut streamed = use_signal(|| 0usize);
    let mut next_sequence = use_signal(|| 0i64);
    let mut latest = use_signal(|| Option::<SensorReading>::None);
    let mut task = use_signal(|| Option::<Task>::None);

    // The history, once, when the page opens.
    let history_model = model.clone();
    use_hook(move || {
        spawn(async move {
            match station::history(HISTORY_COUNT).await {
                Ok(batch) => {
                    let added = history_model.update(|m| {
                        m.title = batch.station_name.clone();
                        fill(m, &batch)
                    });
                    history_model.invalidate_plot(true);
                    from_batch.set(added);
                    next_sequence.set(batch.readings.last().map_or(0, |r| r.sequence + 1));
                    latest.set(batch.readings.last().cloned());
                    phase.set(Phase::Ready);
                }
                Err(error) => phase.set(Phase::Failed(format!("The station's history could not be fetched: {}", error.message()))),
            }
        })
    });
```

### Append each reading to a rolling time window on a date axis

**Also seen in.** `frontend/src/pages/live/signals.rs` (the high-rate version, with
`copy_within` and reserved capacity)

**When you want this.** A few readings a second go into a plot that shows the
last minute.

**The shape.** `append(model, reading)` converts the time, pushes one point per
series, drops the points before the window (keeping one so the line runs in
from the left edge), and sets the date axis' explicit `minimum` / `maximum`
through `model.axes.get_as_mut::<DateTimeAxis>(0)`. `fill` puts a whole batch in
the same way. The caller wraps it in `model.update(..)` and calls
`invalidate_plot(true)`.

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/station.rs
/// Adds one reading to the model's three series, moves the rolling window so that it ends at the reading, and drops
/// the points that left the window (keeping one so the lines run in from the left edge). False when the reading's
/// time could not be read (nothing changes then).
pub fn append(model: &mut PlotModel, reading: &SensorReading) -> bool {
    let Some(x) = data_value(reading) else { return false };
    let window_start = x - WINDOW_SECONDS / SECONDS_PER_DAY;
    let values = [reading.temperature_celsius, reading.dew_point_celsius, reading.humidity_percent];
    for (i, value) in values.into_iter().enumerate() {
        if let Some(series) = model.series.get_as_mut::<LineSeries>(i) {
            series.points.push(DataPoint::new(x, value));
            let keep_from = series.points.iter().position(|p| p.x >= window_start).unwrap_or(0).saturating_sub(1);
            if keep_from > 0 {
                series.points.drain(..keep_from);
            }
        }
    }
    if let Some(axis) = model.axes.get_as_mut::<DateTimeAxis>(0) {
        axis.minimum = window_start;
        axis.maximum = x;
    }
    true
}

/// Puts a fetched batch into the model (oldest first); the number of readings that went in.
pub fn fill(model: &mut PlotModel, batch: &ReadingBatch) -> usize {
    batch.readings.iter().filter(|r| append(model, r)).count()
}

/// The time axis' shown range (actual minimum and maximum, day numbers) after the model's last update.
pub fn time_window(model: &PlotModel) -> (f64, f64) {
    model.axes.get(0).map_or((f64::NAN, f64::NAN), |a| (a.common().actual_minimum(), a.common().actual_maximum()))
}
```

**Watch for.** `position` scans from the front on every reading - fine for a few
hundred points; at high rates use the in-place window of the live page.

### Start and stop a SignalR stream into a plot

**Also seen in.** AGENT-README "DATA FROM A BACKEND" (a sketch of this page);
`frontend/src/selftest/checks_station.rs`

**When you want this.** A Start button that follows the backend's live values
into the plot from where the history ended, and a Stop button that ends the
stream on both sides.

**The shape.** `StationHub::use_hub()` holds the hub connection while the page is
mounted. Start calls `hub.live(next_sequence)` and spawns a task that reads
`stream.next().await` items, appends each to the model (`invalidate_plot(true)`
only when it went in), and updates the counters; the task handle is kept in a
signal. Stop takes the handle and calls `cancel()`: dropping the stream with
the task tells the backend to stop.

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/station.rs
    let start_model = model.clone();
    let start = move |_| {
        if *phase.peek() != Phase::Ready {
            return;
        }
        phase.set(Phase::Streaming);
        let mut stream = hub.live(*next_sequence.peek());
        let model = start_model.clone();
        task.set(Some(spawn(async move {
            while let Some(item) = stream.next().await {
                match item {
                    Ok(reading) => {
                        if model.update(|m| append(m, &reading)) {
                            model.invalidate_plot(true);
                        }
                        next_sequence.set(reading.sequence + 1);
                        streamed += 1;
                        latest.set(Some(reading));
                    }
                    Err(error) => {
                        phase.set(Phase::Failed(format!("The live readings stopped: {}", error.message())));
                        task.set(None);
                        return;
                    }
                }
            }
            phase.set(Phase::Ready);
            task.set(None);
        })));
    };
    let stop = move |_| {
        // Dropping the stream (with the task) tells the backend to stop.
        if let Some(running) = task.take() {
            running.cancel();
        }
        if *phase.peek() == Phase::Streaming {
            phase.set(Phase::Ready);
        }
    };
```

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/station.rs
    let Some(fonts) = use_fonts() else { return rsx! { FontsPending {} } };
    let current = phase();
    let state = match &current {
        Phase::Loading => "Fetching the history...".to_string(),
        Phase::Ready => "Ready (the stream is stopped)".to_string(),
        Phase::Streaming => "Streaming".to_string(),
        Phase::Failed(message) => message.clone(),
    };
    let last = match latest() {
        Some(r) => format!("#{} at {}: {:.2} °C, dew point {:.2} °C, {:.2} %", r.sequence, r.taken_at, r.temperature_celsius, r.dew_point_celsius, r.humidity_percent),
        None => "(none yet)".to_string(),
    };
    rsx! {
        h1 { id: "page-title", class: "text-2xl font-semibold", "Station data" }
        p { class: "mt-1 max-w-4xl text-slate-600",
            "Data from the backend in the application's own types - nothing on the backend knows about plots. The page fetches the station's history with a request (240 readings, one minute), then Start follows its live readings over a SignalR stream (four a second) in a rolling one-minute window. The station is simulated: its readings are a fixed function of their number, in simulated time."
        }
        div { class: "mt-3 flex flex-wrap items-center gap-3 text-sm",
            button { id: "station-start", class: "rounded bg-indigo-600 px-3 py-1 text-white disabled:opacity-50", disabled: current != Phase::Ready, onclick: start, "Start" }
            button { id: "station-stop", class: "rounded border border-slate-300 px-3 py-1 disabled:opacity-50", disabled: current != Phase::Streaming, onclick: stop, "Stop" }
            span { id: "station-state", class: "text-slate-700", "{state}" }
            span { id: "station-counts", class: "text-slate-600", "data-batch": "{from_batch}", "data-streamed": "{streamed}", "From the history: {from_batch}; streamed: {streamed}" }
        }
        PlotCanvas {
            model: model.clone(),
            fonts,
            id: "station-plot",
            label: "The weather station's temperature, dew point and humidity over the last minute",
            class: "mt-3 h-[500px] w-[800px] rounded border border-slate-200",
            unavailable_class: "mt-3 w-[800px] rounded border border-amber-400 bg-amber-50 p-4 text-amber-900",
        }
        p { id: "station-latest", class: "mt-2 font-mono text-xs text-slate-600", "Latest reading: {last}" }
    }
```

**Watch for.**
- `*phase.peek()` in the handlers reads without subscribing.
- An `Err` item ends the loop with a `Failed` phase; a stream that ends cleanly
  returns to `Ready`.
- Pausing a canvas clock would not stop this stream; Stop does.
