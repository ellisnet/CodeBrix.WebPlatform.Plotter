//! THE STATION PAGE - YOUR OWN WIRE TYPES -> A `PlotModel`. The plotter is a frontend library: the backend knows nothing
//! about plots. This sample's backend has an ordinary application API of its own, a simulated weather station
//! (PlotterDemo.Station): a request for its history (`GET api/station/history`, answered with the application's own
//! `ReadingBatch` of `SensorReading`s) and a SignalR stream of its live readings (`StationHub.Live`, four a second).
//! The frontend reaches both ONLY through the platform's generated client (`generated::api::station::history`,
//! `generated::hubs::StationHub`) and does the plotting itself:
//!
//! 1. [`station_model`] makes the model: a date/time axis at the bottom (key "time"), temperature on the left (key
//!    "t", for the temperature and the dew point), humidity on the right (key "h"), three line series and a legend.
//! 2. [`fill`] puts the fetched batch into it ([`append`] per reading).
//! 3. Each streamed reading goes in with [`append`], which also moves the time axis' explicit minimum and maximum (a
//!    rolling window of [`WINDOW_SECONDS`]) and drops the points that left it; then `invalidate_plot(true)`.
//!
//! A reading's time comes as RFC 3339 text (the generated struct holds the backend's `DateTimeOffset` as a `String`);
//! [`data_value`] turns it into the axis' day number with the `time` crate.

use std::cell::RefCell;

use codebrix_plotter::axes::{AxisCommon, AxisPosition, DateTimeAxis, DateTimeIntervalType, LinearAxis};
use codebrix_plotter::browser::PlotCanvas;
use codebrix_plotter::legends::{Legend, LegendOrientation, LegendPlacement, LegendPosition};
use codebrix_plotter::series::{LineSeries, SeriesCommon};
use codebrix_plotter::{DataPoint, LineStyle, PlotModel, PlotterColors, SharedPlotModel};
use dioxus::dioxus_core::Task;
use dioxus::prelude::*;
use time::format_description::well_known::Rfc3339;
use time::OffsetDateTime;

use super::as_in_the_catalogue;
use crate::fonts::{use_fonts, FontsPending};
use crate::generated::api::station;
use crate::generated::hubs::StationHub;
use crate::generated::models::{ReadingBatch, SensorReading};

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

/// The day number (the date/time axis' data value) of a reading's time; None when the text is not RFC 3339.
pub fn data_value(reading: &SensorReading) -> Option<f64> {
    OffsetDateTime::parse(&reading.taken_at, &Rfc3339).ok().map(DateTimeAxis::to_double_utc)
}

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
}
