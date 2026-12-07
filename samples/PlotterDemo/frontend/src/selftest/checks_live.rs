//! Group "live": the live page (pages/live) - it streams, its window rolls in place, Pause holds the frames at 0
//! (the canvas clock paused, the canvas idle) and Resume goes on from the paused time, the read-out's numbers agree
//! (points drawn <= points in view, the decimator reduces them, a hidden channel draws nothing), the y axis rescales
//! with hysteresis, and no plot error. Then the benchmark: a short matrix by default, the whole one with
//! `?bench=full` (its table lines are logged as `BENCH ...`).

use wasm_bindgen::JsCast;

use dioxus::prelude::*;

use super::{verdict, wait_for, Report};
use crate::pages::live::bench::{self, line, run_matrix, Bench, BenchOutcome, HEADER};
use crate::pages::live::engine::LiveEngine;
use crate::pages::live::signals::{LiveSettings, LiveState};
use crate::pages::live::{shown_handles, LiveHandles, LivePage};
use crate::web;

/// True while the self-test shows the live page.
static LIVE_SHOWN: GlobalSignal<bool> = Signal::global(|| false);

/// The live page on the self-test page, while the group runs.
#[component]
pub fn LiveStage() -> Element {
    rsx! {
        if LIVE_SHOWN() {
            LivePage {}
        }
    }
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

/// A snapshot of what the checks compare.
#[derive(Clone, Debug)]
struct Snap {
    frames: u64,
    streamed: u64,
    data_time: f64,
    appended: u64,
    x_range: (f64, f64),
    in_view: usize,
    held: usize,
    capacities: Vec<usize>,
    sorted: bool,
    drawn: usize,
    error: Option<String>,
    hold_limit: usize,
}

fn snap(e: &LiveEngine) -> Snap {
    let (x_range, in_view, held, capacities, sorted) = e.model.read(|m| {
        let a = m.axes[0].common();
        let lines: Vec<&codebrix_plotter::series::LineSeries> = (0..m.series.len()).filter_map(|i| m.series.get_as::<codebrix_plotter::series::LineSeries>(i)).collect();
        ((a.minimum, a.maximum), LiveState::points_in_view(m), LiveState::held_points(m), lines.iter().map(|s| s.points.capacity()).collect(), lines.iter().all(|s| s.points.windows(2).all(|w| w[0].x < w[1].x)))
    });
    Snap { frames: e.frames, streamed: e.frames_streamed, data_time: e.state.data_time, appended: e.state.appended, x_range, in_view, held, capacities, sorted, drawn: e.points_drawn, error: e.last_error.clone(), hold_limit: e.state.hold_limit() }
}

fn now(h: &LiveHandles) -> Snap {
    snap(&h.engine.borrow())
}

/// Applies settings and waits until `frames` streamed frames have used them.
async fn settle(h: &LiveHandles, settings: LiveSettings, frames: u64) -> bool {
    h.apply(settings);
    let applied = wait_for(5.0, || h.engine.borrow().pending.is_none()).await;
    let from = now(h).streamed;
    applied && wait_for(8.0, || now(h).streamed >= from + frames).await
}

/// Runs the group.
pub async fn run(report: &mut Report, fonts: codebrix_webgpu_animation::text::FontRegistry) {
    *LIVE_SHOWN.write() = true;
    let mounted = wait_for(10.0, || shown_handles().is_some_and(|h| h.engine.borrow().frames > 10)).await;
    let Some(h) = shown_handles().filter(|_| mounted) else {
        report.check("live: the page mounts and draws", Err("no frames from the live page (no WebGPU?)".to_string()));
        *LIVE_SHOWN.write() = false;
        return;
    };
    let defaults = LiveSettings::default();
    settle(&h, defaults, 5).await;

    // Streams, and the window rolls in place.
    let a = now(&h);
    web::sleep_ms(1500.0).await;
    let b = now(&h);
    let rate = defaults.sample_rate;
    let expected_samples = ((b.data_time - a.data_time) * rate).round() as u64;
    report.check(
        "live: the page streams",
        verdict(
            b.frames >= a.frames + 30 && b.data_time > a.data_time + 1.0 && b.appended - a.appended == expected_samples && b.error.is_none() && b.in_view > 0,
            format!("{} frames and {} streamed in 1.5 s; data time {:.3} -> {:.3} s; {} samples a channel appended (= {expected_samples} at {rate} S/s); {} points per trace in view; plot error {:?}", b.frames - a.frames, b.streamed - a.streamed, a.data_time, b.data_time, b.appended - a.appended, b.in_view, b.error),
        ),
    );
    let width = b.x_range.1 - b.x_range.0;
    // The page starts at time 0: until a whole window has streamed, the window holds the samples since 0.
    let expected_in_view = (defaults.window_points() + 1).min((b.data_time * rate).round() as usize + 1);
    report.check(
        "live: the window rolls in place",
        verdict(
            (width - defaults.window_seconds).abs() < 1e-9 && (b.x_range.1 - b.data_time).abs() < 1e-9 && b.x_range.0 > a.x_range.0 + 1.0 && a.capacities == b.capacities && b.held <= b.hold_limit && b.sorted && b.in_view.abs_diff(expected_in_view) <= 1,
            format!(
                "time axis {:.3}..{:.3} s -> {:.3}..{:.3} s (width {width:.3} s, ends at the newest sample); capacities {:?} -> {:?} (no reallocation); held {} <= {}; sorted {}; in view {} (expected {expected_in_view})",
                a.x_range.0, a.x_range.1, b.x_range.0, b.x_range.1, a.capacities, b.capacities, b.held, b.hold_limit, b.sorted, b.in_view
            ),
        ),
    );

    // Pause holds the frames at 0; Resume goes on from the paused time.
    let clicked = click("live-pause");
    web::sleep_ms(300.0).await;
    let p0 = now(&h);
    web::sleep_ms(1000.0).await;
    let p1 = now(&h);
    report.check(
        "live: Pause holds the frames at 0",
        verdict(clicked && h.clock.is_paused() && p1.frames == p0.frames && p1.data_time == p0.data_time && p1.appended == p0.appended, format!("Pause clicked {clicked}; clock paused {}; frames {} -> {} in 1 s; data time {:.3} -> {:.3} s", h.clock.is_paused(), p0.frames, p1.frames, p0.data_time, p1.data_time)),
    );
    let clicked = click("live-pause");
    web::sleep_ms(1000.0).await;
    let r1 = now(&h);
    let gone_on = r1.data_time - p1.data_time;
    report.check(
        "live: Resume goes on from the paused time",
        verdict(clicked && !h.clock.is_paused() && r1.frames >= p1.frames + 20 && gone_on > 0.5 && gone_on < 1.25 && r1.error.is_none(), format!("Resume clicked {clicked}; frames +{} in 1 s; data time +{gone_on:.3} s (the 1.3 s pause not counted)", r1.frames - p1.frames)),
    );

    // The read-out: drawn <= in view, the decimator reduces, a hidden channel draws nothing.
    let busy = LiveSettings { sample_rate: 100_000.0, window_seconds: 2.0, ..defaults };
    let on_ok = settle(&h, busy, 20).await;
    let on = now(&h);
    let off_ok = settle(&h, LiveSettings { decimate: false, ..busy }, 20).await;
    let off = now(&h);
    let hidden_ok = settle(&h, LiveSettings { decimate: false, shown: [true, true, false, true], ..busy }, 20).await;
    let hidden = now(&h);
    let dom = web::element("live-readout").and_then(|e| e.get_attribute("data-drawn")).and_then(|v| v.parse::<usize>().ok());
    let (fps, interval, work) = {
        let e = h.engine.borrow();
        (e.frames_per_second(), e.mean_and_worst(|c| c.interval), e.mean_and_worst(|c| c.work))
    };
    report.check(
        "live: the read-out's numbers agree",
        verdict(
            on_ok && off_ok && hidden_ok && on.in_view.abs_diff(200_001) <= 1 && on.drawn < on.in_view && off.drawn > 4 * on.drawn && off.drawn <= 4 * off.in_view + 5_000 && hidden.drawn < off.drawn && dom.is_some() && fps > 0.0 && interval.1 >= interval.0 && work.1 >= work.0 && off.error.is_none(),
            format!(
                "100 kS/s, 2 s: in view {} a trace; drawn with the decimator {} , without {} , without and channel C hidden {}; read-out shows {:?}; {fps:.1} frames/s, interval mean {:.2} worst {:.2} ms, CPU mean {:.2} worst {:.2} ms",
                on.in_view, on.drawn, off.drawn, hidden.drawn, dom, interval.0, interval.1, work.0, work.1
            ),
        ),
    );
    let zoom_ok = settle(&h, LiveSettings { view_percent: 1.0, ..busy }, 10).await;
    let zoom = now(&h);
    report.check("live: the newest 1 % of the window", verdict(zoom_ok && zoom.in_view > 1_900 && zoom.in_view < 2_100 && zoom.drawn < on.drawn + 2_000, format!("in view {} a trace (1 % of 200,000), drawn {}", zoom.in_view, zoom.drawn)));

    // The y axis: hysteresis (few rescales), and the range holds the shown data.
    settle(&h, defaults, 60).await;
    let (rescales, streamed, range, extent) = {
        let e = h.engine.borrow();
        (e.state.rescaler.rescales, e.frames_streamed, e.state.rescaler.range, e.state.extent())
    };
    let holds = extent.is_some_and(|(lo, hi)| lo >= range.0 && hi <= range.1);
    // Only channel D shown: its data uses less than half the range - the range shrinks only after a second of that
    // (of data time, give or take the frame in which the change was applied);
    // then every channel again: the range grows at once.
    let rescaler = |h: &LiveHandles| {
        let e = h.engine.borrow();
        (e.state.rescaler.rescales, e.state.rescaler.range, e.state.data_time)
    };
    let only_d = LiveSettings { shown: [false, false, false, true], ..defaults };
    h.apply(only_d);
    wait_for(2.0, || h.engine.borrow().pending.is_none()).await;
    let (r0, _, t0) = rescaler(&h);
    web::sleep_ms(500.0).await;
    let (r_half, _, t_half) = rescaler(&h);
    let shrank = wait_for(3.0, || rescaler(&h).0 > r0).await;
    let (r1, small, t1) = rescaler(&h);
    h.apply(defaults);
    let grew = wait_for(1.0, || rescaler(&h).0 > r1).await;
    let (r2, big, t2) = rescaler(&h);
    report.check(
        "live: the y axis rescales with hysteresis",
        verdict(
            holds && rescales * 10 < streamed && r_half == r0 && shrank && t1 - t0 >= 0.95 && grew && t2 - t1 < 0.1 && big.1 - big.0 > small.1 - small.0,
            format!(
                "{rescales} rescales in {streamed} streamed frames, range {:.3}..{:.3} V holds the data {extent:?}; only D shown: no rescale after {:.2} s, shrunk to {:.3}..{:.3} V after {:.2} s of data ({shrank}); all shown again: grew to {:.3}..{:.3} V {:.3} s later ({grew}); rescales {r0} -> {r1} -> {r2}",
                range.0, range.1, t_half - t0, small.0, small.1, t1 - t0, big.0, big.1, t2 - t1
            ),
        ),
    );

    // The benchmark.
    h.set_paused(true);
    let full = codebrix_webplatform::browser::opened_query_value("bench").as_deref() == Some("full");
    let matrix = if full { bench::full_matrix() } else { bench::quick_matrix() };
    let gpu = h.gpu.borrow().clone();
    let Some(gpu) = gpu else {
        report.check("live: the benchmark", Err("no GPU context".to_string()));
        *LIVE_SHOWN.write() = false;
        return;
    };
    report.line(format!("BENCH {} matrix, {} configurations, device pixel ratio {}", if full { "full" } else { "quick" }, matrix.len(), web::window().device_pixel_ratio()));
    let mut lines = Vec::new();
    let mut bench = Bench::new(gpu, fonts, web::window().device_pixel_ratio());
    report.line(format!("BENCH the device can time GPU work (TIMESTAMP_QUERY): {}", bench.gpu_timing_supported()));
    report.line(format!("BENCH {HEADER}"));
    let outcomes = run_matrix(&mut bench, &matrix, |c, o| {
        let text = line(c, o);
        web::console_log(&format!("BENCH {text}"));
        lines.push(text);
    })
    .await;
    for l in &lines {
        report.line(format!("  {l}"));
    }
    let failed: Vec<&String> = lines.iter().filter(|l| l.contains("FAILED")).collect();
    let measured = outcomes.iter().filter(|(_, o)| matches!(o, BenchOutcome::Measured(_))).count();
    report.check("live: the benchmark runs", verdict(failed.is_empty() && measured > 0, format!("{measured} of {} configurations measured, failed {failed:?}", outcomes.len())));
    *LIVE_SHOWN.write() = false;
    web::sleep_ms(100.0).await;
}
