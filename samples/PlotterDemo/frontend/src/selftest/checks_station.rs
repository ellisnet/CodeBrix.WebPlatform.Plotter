//! Group "station": the backend-data route - the station's history through the generated REST client (and its
//! refusal of a bad count), its live readings through the generated hub client, and the station page itself: the
//! batch in the plot, Start streams readings into it and the time window moves, Stop ends the stream.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use wasm_bindgen::JsCast;

use super::{verdict, wait_for, Report, Stage};
use crate::generated::api::station;
use crate::generated::hubs::StationHub;
use crate::generated::models::SensorReading;
use crate::pages::station::{data_value, shown_model, time_window, HISTORY_COUNT, WINDOW_SECONDS};
use crate::web;

/// How many streamed readings the page must receive (two seconds at four a second).
const STREAMED: usize = 8;

const SECONDS_PER_DAY: f64 = 86_400.0;

fn counts() -> Option<(usize, usize)> {
    let element = web::element("station-counts")?;
    let read = |name: &str| element.get_attribute(name).and_then(|v| v.parse::<usize>().ok());
    Some((read("data-batch")?, read("data-streamed")?))
}

fn click(id: &str) -> bool {
    match web::element(id).and_then(|e| e.dyn_into::<web_sys::HtmlElement>().ok()) {
        Some(element) => {
            element.click();
            true
        }
        None => false,
    }
}

fn seconds(days: f64) -> f64 {
    days * SECONDS_PER_DAY
}

/// Runs the group.
pub async fn run(report: &mut Report, mut stage: Stage) {
    // The history through the generated REST client: the application's own wire types.
    let batch = station::history(HISTORY_COUNT).await;
    let last = match &batch {
        Ok(b) => {
            let times: Vec<Option<f64>> = b.readings.iter().map(data_value).collect();
            let sequences_ok = b.readings.iter().enumerate().all(|(i, r)| r.sequence == i as i64);
            let steps_ok = times.windows(2).all(|w| matches!(w, [Some(a), Some(b)] if (seconds(b - a) - 0.25).abs() < 1e-3));
            report.check(
                "station history by request",
                verdict(
                    b.readings.len() == HISTORY_COUNT as usize && sequences_ok && steps_ok && b.interval_milliseconds == 250 && !b.station_name.is_empty(),
                    format!("\"{}\", {} readings, every {} ms, sequences 0..{} in order {sequences_ok}, times 250 ms apart {steps_ok}, first at {}", b.station_name, b.readings.len(), b.interval_milliseconds, b.readings.len().saturating_sub(1), b.readings.first().map_or("-", |r| r.taken_at.as_str())),
                ),
            );
            b.readings.last().cloned()
        }
        Err(error) => {
            report.check("station history by request", Err(error.message()));
            None
        }
    };
    let refused = station::history(0).await;
    report.check(
        "station history refuses a count of 0",
        match refused {
            Ok(b) => Err(format!("answered {} readings", b.readings.len())),
            Err(error) => verdict(error.status() == Some(400), format!("status {:?}, code {}, \"{}\"", error.status(), error.code(), error.message())),
        },
    );

    // The live readings through the generated hub client, read directly.
    let received: Rc<RefCell<Vec<SensorReading>>> = Rc::new(RefCell::new(Vec::new()));
    let failed: Rc<RefCell<Option<String>>> = Rc::new(RefCell::new(None));
    let stop = Rc::new(Cell::new(false));
    let hub = StationHub::connect();
    {
        let mut stream = hub.live(HISTORY_COUNT as i64);
        let (received, failed, stop) = (received.clone(), failed.clone(), stop.clone());
        wasm_bindgen_futures::spawn_local(async move {
            while let Some(item) = stream.next().await {
                match item {
                    Ok(reading) => received.borrow_mut().push(reading),
                    Err(error) => {
                        *failed.borrow_mut() = Some(error.message());
                        return;
                    }
                }
                if stop.get() {
                    return; // dropping the stream cancels it on the backend
                }
            }
        });
    }
    let started = web::now_ms();
    let got_four = wait_for(8.0, || received.borrow().len() >= 4 || failed.borrow().is_some()).await;
    let elapsed = web::now_ms() - started;
    stop.set(true);
    {
        let got = received.borrow();
        let sequences: Vec<i64> = got.iter().map(|r| r.sequence).collect();
        let continues = match (last.as_ref().and_then(data_value), got.first().and_then(data_value)) {
            (Some(a), Some(b)) => (seconds(b - a) - 0.25).abs() < 1e-3,
            _ => false,
        };
        report.check(
            "station stream over SignalR",
            verdict(
                got_four && failed.borrow().is_none() && sequences.iter().take(4).copied().eq(HISTORY_COUNT as i64..HISTORY_COUNT as i64 + 4) && continues,
                format!("{} readings in {elapsed:.0} ms, sequences {sequences:?}, the first 250 ms after the history's last {continues}, error {:?}", got.len(), failed.borrow()),
            ),
        );
    }

    // The station page: the batch in the plot, Start, the window moves, Stop.
    stage.show_station(true).await;
    let loaded = wait_for(10.0, || counts().is_some_and(|(b, _)| b == HISTORY_COUNT as usize) && shown_model().is_some_and(|m| !m.is_invalidated() && time_window(&m.borrow()).1.is_finite())).await;
    let Some(model) = shown_model() else {
        report.check("station page shows the history", Err("the station page did not mount".to_string()));
        stage.show_station(false).await;
        return;
    };
    // The model is updated by the layer before it draws; wait until it has been (the window ends at reading 239).
    let want_end = last.as_ref().and_then(data_value).unwrap_or(f64::NAN);
    let settled = wait_for(5.0, || (time_window(&model.borrow()).1 - want_end).abs() < 1e-9).await;
    let before = time_window(&model.borrow());
    let points: Vec<usize> = model.read(|m| (0..m.series.len()).filter_map(|i| m.series.get_as::<codebrix_plotter::series::LineSeries>(i).map(|s| s.points.len())).collect());
    report.check(
        "station page shows the history",
        verdict(
            loaded && settled && (seconds(before.1 - before.0) - WINDOW_SECONDS).abs() < 1e-3 && model.read(|m| m.get_last_plot_error().is_none()),
            format!("counts {:?}, window {:.3} s wide ending at reading 239 {settled}, points per series {points:?}, plot error {:?}", counts(), seconds(before.1 - before.0), model.read(|m| m.get_last_plot_error().map(|e| e.to_string()))),
        ),
    );

    let clicked = click("station-start");
    let streamed = wait_for(15.0, || counts().is_some_and(|(_, s)| s >= STREAMED)).await;
    let moved = wait_for(3.0, || seconds(time_window(&model.borrow()).1 - before.1) >= (STREAMED as f64 - 0.5) * 0.25 && !model.is_invalidated()).await;
    let after = time_window(&model.borrow());
    let bounded = model.read(|m| (0..m.series.len()).all(|i| m.series.get_as::<codebrix_plotter::series::LineSeries>(i).is_some_and(|s| s.points.len() <= HISTORY_COUNT as usize + 2)));
    report.check(
        "station page streams and the time window moves",
        verdict(
            clicked && streamed && moved && bounded && (seconds(after.1 - after.0) - WINDOW_SECONDS).abs() < 1e-3 && after.0 > before.0 && model.read(|m| m.get_last_plot_error().is_none()),
            format!(
                "Start clicked {clicked}; counts {:?}; window start moved {:+.3} s, end {:+.3} s, width {:.3} s; points per series bounded {bounded}; plot error {:?}",
                counts(),
                seconds(after.0 - before.0),
                seconds(after.1 - before.1),
                seconds(after.1 - after.0),
                model.read(|m| m.get_last_plot_error().map(|e| e.to_string()))
            ),
        ),
    );

    let stopped_click = click("station-stop");
    web::sleep_ms(400.0).await;
    let at_stop = counts().map_or(0, |(_, s)| s);
    web::sleep_ms(1200.0).await;
    let later = counts().map_or(0, |(_, s)| s);
    let state = web::element("station-state").and_then(|e| e.text_content()).unwrap_or_default();
    report.check("station page Stop ends the stream", verdict(stopped_click && later == at_stop && state.starts_with("Ready"), format!("streamed {at_stop} at Stop + 0.4 s, {later} 1.2 s later; state \"{state}\"")));
    stage.show_station(false).await;
}
