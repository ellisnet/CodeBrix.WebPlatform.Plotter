//! THE LIVE PAGE ("Live signals", `/live`) - streaming data in the spirit of an oscilloscope, on SIMULATED signals
//! made in the frontend (a browser has no device; [`signals`] says how they are made, rolled and rescaled):
//!
//! - four traces (a sine, a square wave, a noisy chirp, a slow drift), a selectable sample rate and window length,
//!   a ROLLING TIME WINDOW, the decimator on or off, the newest 1 % of the window or all of it, each channel shown or
//!   hidden, and the y axis rescaled WITH HYSTERESIS (it grows at once, shrinks after a second of slack);
//! - the samples are appended IN PLACE to the line series (no allocation per frame) and both axes have EXPLICIT
//!   limits, so no automatic range is worked out from the data at each frame;
//! - PAUSE stops the canvas clock: the canvas idles while it is paused (`idle_when_paused`), so no frame is drawn
//!   and no sample appended; pan, zoom and the tracker work on the paused plot (each input draws a frame); Resume
//!   goes on from the paused time;
//! - a read-out: points per trace, points drawn after culling and decimation (the WebGPU context's count), frames
//!   per second and the frame's costs (mean and worst over the last frames), from the canvas clock's frames and
//!   `performance.now()` ([`engine`]);
//! - a BENCHMARK button ([`bench`]): frame time against point count, drawn off-screen on the page's GPU.
//!
//! The plot is the plotter's `PlotLayer` on a `WebGpuCanvas` of the page's own, between two small timing layers, on a
//! clock the page runs and pauses at will; the element around the canvas hands the layer what `PlotCanvas` would (the
//! pointer leaving, the context menu, the Back / Forward buttons).

pub mod bench;
pub mod engine;
pub mod signals;

use std::cell::RefCell;
use std::rc::Rc;

use codebrix_plotter::browser::PlotLayer;
use codebrix_plotter::{PlotController, SharedPlotModel};
use codebrix_webgpu::{use_gpu, CanvasClock, CanvasLayers, GpuContext, GpuUnavailable, RendererHandle, WebGpuBoundary, WebGpuCanvas, WebGpuUnavailable};
use dioxus::prelude::*;

use self::bench::{line, run_matrix, Bench, BenchConfig, HEADER};
use self::engine::{Driver, LiveEngine, Stamp};
use self::signals::{live_model, LiveSettings, LiveState, CHANNEL_LOOKS, MAX_WINDOW_POINTS, SAMPLE_RATES, WINDOWS};
use crate::fonts::{use_fonts, FontsPending};
use crate::web;

/// The canvas element's id.
pub const CANVAS_ID: &str = "live-plot";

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

impl PartialEq for LiveHandles {
    /// The same page's handles.
    fn eq(&self, other: &LiveHandles) -> bool {
        Rc::ptr_eq(&self.engine, &other.engine)
    }
}

thread_local! {
    static HANDLES: RefCell<Option<LiveHandles>> = const { RefCell::new(None) };
}

/// The handles of the live page shown now (the self-test drives the page through them).
pub fn shown_handles() -> Option<LiveHandles> {
    HANDLES.with(|h| h.borrow().clone())
}

/// What the read-out shows, sampled from the engine a few times a second.
#[derive(Clone, Debug, Default, PartialEq)]
struct ReadOut {
    in_view: usize,
    held: usize,
    drawn: usize,
    fps: f64,
    interval: (f64, f64),
    work: (f64, f64),
    update: (f64, f64),
    build: (f64, f64),
    render: (f64, f64),
    frames: u64,
    rescales: u64,
    y_range: (f64, f64),
    data_time: f64,
    error: Option<String>,
}

fn read_out(handles: &LiveHandles) -> ReadOut {
    let e = handles.engine.borrow();
    let (in_view, held) = e.model.try_read(|m| (LiveState::points_in_view(m), LiveState::held_points(m))).unwrap_or((0, 0));
    ReadOut {
        in_view,
        held,
        drawn: e.points_drawn,
        fps: e.frames_per_second(),
        interval: e.mean_and_worst(|c| c.interval),
        work: e.mean_and_worst(|c| c.work),
        update: e.mean_and_worst(|c| c.update),
        build: e.mean_and_worst(|c| c.build),
        render: e.mean_and_worst(|c| c.render),
        frames: e.frames,
        rescales: e.state.rescaler.rescales,
        y_range: e.state.rescaler.range,
        data_time: e.state.data_time,
        error: e.last_error.clone(),
    }
}

/// The page.
#[component]
pub fn LivePage() -> Element {
    let Some(fonts) = use_fonts() else { return rsx! { FontsPending {} } };
    let handles = use_hook(|| {
        let settings = LiveSettings::default();
        let mut model = live_model(&settings);
        let mut state = LiveState::new(settings);
        state.restart(&mut model, settings, 0.0);
        let engine = Rc::new(RefCell::new(LiveEngine::new(SharedPlotModel::new(model), state)));
        let handles = LiveHandles { engine, clock: CanvasClock::new(), layers: CanvasLayers::new(Vec::new()), gpu: Rc::new(RefCell::new(None)) };
        HANDLES.with(|h| *h.borrow_mut() = Some(handles.clone()));
        handles
    });
    use_drop(|| {
        HANDLES.with(|h| *h.borrow_mut() = None);
    });
    let settings = use_signal(|| handles.settings());
    let mut paused = use_signal(|| false);
    let mut readout = use_signal(ReadOut::default);
    let mut bench_lines = use_signal(Vec::<String>::new);
    let mut bench_running = use_signal(|| false);
    // The read-out follows the engine four times a second.
    let poll = handles.clone();
    use_hook(move || {
        spawn(async move {
            loop {
                web::sleep_ms(250.0).await;
                let now = read_out(&poll);
                if *readout.peek() != now {
                    readout.set(now);
                }
            }
        });
    });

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
    let s = settings();
    let r = readout();
    let pause_handles = handles.clone();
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
    let rate_choices: Vec<f64> = SAMPLE_RATES.to_vec();
    let window_choices: Vec<f64> = WINDOWS.to_vec();
    let fits = move |rate: f64, window: f64| (rate * window) as usize <= MAX_WINDOW_POINTS;
    rsx! {
        h1 { id: "page-title", class: "text-2xl font-semibold", "Live signals" }
        p { class: "mt-1 max-w-4xl text-slate-600",
            "Four simulated channels streamed into a plot at the chosen sample rate: a rolling time window, the samples appended in place, explicit axis limits, the y axis rescaled with hysteresis. Pause stops the canvas clock (no frames are drawn while it is paused; pan, zoom and the tracker work on the paused plot)."
        }
        div { class: "mt-3 flex flex-wrap items-center gap-x-5 gap-y-2 text-sm",
            button { id: "live-pause", class: "rounded bg-indigo-600 px-3 py-1 text-white",
                onclick: move |_| {
                    let now = !paused();
                    pause_handles.set_paused(now);
                    paused.set(now);
                },
                if paused() { "Resume" } else { "Pause" }
            }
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
            label { class: "flex items-center gap-1", "Window"
                select { id: "live-window", class: "rounded border border-slate-300 px-1",
                    onchange: {
                        let change = change.clone();
                        move |e: FormEvent| {
                            if let Ok(v) = e.value().parse::<f64>() {
                                change(Box::new(move |s| s.window_seconds = v));
                            }
                        }
                    },
                    for window in window_choices {
                        option { value: "{window}", selected: window == s.window_seconds, disabled: !fits(s.sample_rate, window), "{window} s" }
                    }
                }
            }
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
        }
        WebGpuBoundary {
            fallback: move |reason: GpuUnavailable| rsx! { WebGpuUnavailable { reason, class: "mt-3 rounded border border-amber-400 bg-amber-50 p-4 text-amber-900" } },
            LiveCanvas { handles: handles.clone(), fonts: fonts.clone() }
        }
        div { id: "live-readout", class: "mt-2 grid max-w-5xl grid-cols-2 gap-x-6 font-mono text-xs text-slate-700 md:grid-cols-3",
            "data-in-view": "{r.in_view}",
            "data-drawn": "{r.drawn}",
            "data-frames": "{r.frames}",
            span { "points per trace in view: {r.in_view} (held {r.held})" }
            span { "points drawn (after culling, decimation): {r.drawn}" }
            span { "frames: {r.frames}, {r.fps:.1} per second" }
            span { "frame interval: mean {r.interval.0:.2} ms, worst {r.interval.1:.2} ms" }
            span { "frame CPU: mean {r.work.0:.2} ms, worst {r.work.1:.2} ms" }
            span { "update: {r.update.0:.2} / {r.update.1:.2} ms" }
            span { "plot build: {r.build.0:.2} / {r.build.1:.2} ms" }
            span { "renderer: {r.render.0:.2} / {r.render.1:.2} ms" }
            span { "y range {r.y_range.0:.2} .. {r.y_range.1:.2} V, {r.rescales} rescales; t = {r.data_time:.3} s" }
            if let Some(error) = &r.error {
                span { class: "text-red-700", "plot error: {error}" }
            }
        }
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
    }
}

/// A sample rate as text.
fn rate_label(rate: f64) -> String {
    if rate >= 1_000_000.0 {
        format!("{} MS/s", rate / 1_000_000.0)
    } else {
        format!("{} kS/s", rate / 1000.0)
    }
}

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
