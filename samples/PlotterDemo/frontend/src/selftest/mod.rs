//! The self-test (`/self-test`): every check of the plotter in a real browser, without a person, one PASS or FAIL
//! line per check in the page and the console, and a summary in the page's title ("DONE n passed, m failed"), so that
//! a headless Chrome can run it and its result be read back (`?only=render,interaction` runs only the groups whose
//! names start with one of these; the groups, in the order they run, are render, interaction, custom, station, export,
//! robustness, robustness-clipboard, animation, live, text and reference).
//!
//! THE SEAM: the checks drive the plot at the controller/event seam - `PlotLayer::handle_input` with the canvas
//! host's own `CanvasInput` values (a drag, the wheel, keys, a double-click, a hover), the same path the canvas's
//! listeners take - and read what changed (the axes' ranges, the tracker, the frames drawn). The browser-side
//! choices (does the canvas keep the wheel, the keys, the context menu from the page) are probed with synthetic DOM
//! events through the canvas's real listeners: `defaultPrevented` tells.

mod checks_animation;
mod checks_custom;
mod checks_export;
mod checks_interaction;
mod checks_live;
mod checks_render;
mod checks_robustness;
mod checks_station;
mod checks_text;

use std::cell::RefCell;

use codebrix_plotter::browser::{PlotCanvas, PlotLayer};
use codebrix_plotter::{PlotController, PlotModel, SharedPlotModel};
use codebrix_webplatform::browser::{opened_query_value, set_title};
use dioxus::prelude::*;

use crate::fonts::{use_fonts, FontsPending};
use crate::pages::station::StationPage;
use crate::web;

/// What a check reports: Ok(details) for PASS, Err(details) for FAIL.
pub type Outcome = Result<String, String>;

/// Ok when `condition`, with `detail`; else Err with it.
pub fn verdict(condition: bool, detail: String) -> Outcome {
    if condition {
        Ok(detail)
    } else {
        Err(detail)
    }
}

/// Waits until `condition` holds (checked every 20 ms), at most `seconds`; true when it held.
pub async fn wait_for(seconds: f64, mut condition: impl FnMut() -> bool) -> bool {
    let until = web::now_ms() + seconds * 1000.0;
    while web::now_ms() < until {
        if condition() {
            return true;
        }
        web::sleep_ms(20.0).await;
    }
    condition()
}

/// The running report.
pub struct Report {
    lines: Signal<Vec<String>>,
    /// Checks passed.
    pub passed: usize,
    /// Checks failed.
    pub failed: usize,
    only: Vec<String>,
}

impl Report {
    /// A line in the page and the console.
    pub fn line(&mut self, text: String) {
        web::console_log(&text);
        self.lines.write().push(text);
    }

    /// One check's outcome.
    pub fn check(&mut self, name: &str, outcome: Outcome) {
        match outcome {
            Ok(detail) => {
                self.passed += 1;
                self.line(format!("PASS {name}: {detail}"));
            }
            Err(detail) => {
                self.failed += 1;
                self.line(format!("FAIL {name}: {detail}"));
            }
        }
    }

    /// Whether a group runs (`?only=`).
    pub fn wants(&self, group: &str) -> bool {
        self.only.is_empty() || self.only.iter().any(|o| group.starts_with(o.as_str()))
    }
}

/// The canvas element's id of the plot under test.
pub const CANVAS_ID: &str = "selftest-plot";

/// The plot the self-test shows (one at a time): its model, its controller, and the layer once the canvas made it.
#[derive(Clone)]
pub struct Shown {
    /// The model.
    pub model: SharedPlotModel,
    /// The controller (None: a still plot).
    pub controller: Option<std::rc::Rc<RefCell<PlotController>>>,
}

thread_local! {
    static CURRENT: RefCell<Option<Shown>> = const { RefCell::new(None) };
    static LAYER: RefCell<Option<PlotLayer>> = const { RefCell::new(None) };
}

/// Shows plots (and the station page) on the self-test page.
#[derive(Clone, Copy)]
pub struct Stage {
    counter: Signal<u64>,
    station: Signal<bool>,
}

impl Stage {
    /// Shows `model` (in place of the plot before) and waits until its layer has drawn a frame; the layer, or None
    /// when no frame came (no WebGPU, a failure).
    pub async fn show(&mut self, model: PlotModel, controller: Option<PlotController>) -> Option<(PlotLayer, SharedPlotModel)> {
        let shared = SharedPlotModel::new(model);
        LAYER.with(|l| *l.borrow_mut() = None);
        CURRENT.with(|c| *c.borrow_mut() = Some(Shown { model: shared.clone(), controller: controller.map(|c| std::rc::Rc::new(RefCell::new(c))) }));
        let mut counter = self.counter;
        counter += 1;
        let drawn = wait_for(8.0, || LAYER.with(|l| l.borrow().as_ref().is_some_and(|layer| layer.stats().frames_drawn > 0))).await;
        if !drawn {
            return None;
        }
        LAYER.with(|l| l.borrow().clone()).map(|layer| (layer, shared))
    }

    /// Shows (true) or removes (false) the station page below the plot under test, and lets the page render.
    pub async fn show_station(&mut self, shown: bool) {
        let mut station = self.station;
        station.set(shown);
        web::sleep_ms(50.0).await;
    }
}

/// The plot under test, made anew whenever the stage shows another.
#[component]
fn CurrentPlot(shown: u64) -> Element {
    let Some(fonts) = use_fonts() else { return rsx! {} };
    let Some(current) = CURRENT.with(|c| c.borrow().clone()) else { return rsx! {} };
    let display_only = current.controller.is_none();
    // A keyed list of one: a new key makes a new canvas (and a new layer) for every plot shown.
    rsx! {
        for key in [shown] {
            div { key: "{key}",
            PlotCanvas {
                model: current.model.clone(),
                fonts: fonts.clone(),
                controller: current.controller.clone(),
                display_only,
                on_layer: move |layer: PlotLayer| LAYER.with(|l| *l.borrow_mut() = Some(layer)),
                id: CANVAS_ID,
                label: "The plot the self-test is checking",
                class: "h-[500px] w-[800px] border border-slate-200",
                unavailable_class: "rounded border border-amber-400 bg-amber-50 p-4 text-amber-900",
            }
            }
        }
    }
}

/// The self-test page: it starts by itself once the fonts are in.
#[component]
pub fn SelfTest() -> Element {
    let lines = use_signal(Vec::<String>::new);
    let counter = use_signal(|| 0u64);
    let station = use_signal(|| false);
    let mut started = use_signal(|| false);
    let fonts = use_fonts();
    if fonts.is_some() && !started() {
        started.set(true);
        let stage = Stage { counter, station };
        let fonts = fonts.clone();
        spawn(async move {
            let only = opened_query_value("only").map(|v| v.split(',').filter(|s| !s.is_empty()).map(str::to_string).collect()).unwrap_or_default();
            let mut report = Report { lines, passed: 0, failed: 0, only };
            report.line("START self-test".to_string());
            if let Some(fonts) = &fonts {
                let names = fonts.get_registered_family_names();
                report.check("fonts registered", verdict(names.len() == 3, format!("{names:?}")));
            }
            if report.wants("render") {
                checks_render::run(&mut report, stage).await;
            }
            if report.wants("interaction") {
                checks_interaction::run(&mut report, stage).await;
            }
            if report.wants("custom") {
                checks_custom::run(&mut report, stage).await;
            }
            if report.wants("station") {
                checks_station::run(&mut report, stage).await;
            }
            if report.wants("export") {
                checks_export::run(&mut report, stage, fonts.clone().unwrap_or_default()).await;
            }
            checks_robustness::run(&mut report, stage).await;
            if report.wants("animation") {
                checks_animation::run(&mut report, stage).await;
            }
            if report.wants("live") {
                checks_live::run(&mut report, fonts.clone().unwrap_or_default()).await;
            }
            if report.wants("text") {
                checks_text::run(&mut report, stage).await;
            }
            if report.wants("reference") {
                report.check("reference pictures: the data-address encoding", verdict(crate::reference::base64_matches_the_standard(), "base64 of RFC 4648's test vectors".to_string()));
            }
            CURRENT.with(|c| *c.borrow_mut() = None);
            let mut counter = stage.counter;
            counter += 1;
            let summary = format!("DONE {} passed, {} failed", report.passed, report.failed);
            report.line(summary.clone());
            set_title(&summary);
        });
    }
    rsx! {
        h1 { id: "page-title", class: "text-2xl font-semibold", "Self-test" }
        if fonts.is_none() {
            FontsPending {}
        }
        CurrentPlot { shown: counter() }
        if station() {
            StationPage {}
        }
        checks_live::LiveStage {}
        checks_animation::AnimationClockStage {}
        checks_text::TextStage {}
        checks_text::PageTextStage {}
        pre { id: "selftest-log", class: "mt-4 whitespace-pre-wrap text-xs",
            for line in lines.read().iter() {
                "{line}\n"
            }
        }
    }
}
