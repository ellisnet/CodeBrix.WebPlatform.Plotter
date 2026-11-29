//! The animation page: the plot animations beyond the .NET library (`codebrix_plotter::animation`; opt-in, OFF by
//! default) - EASED PAN, ZOOM AND RESET, DATA TRANSITIONS and ENTRANCE EFFECTS - on four plots, with the three kinds
//! switched on and off, the curve chosen (duration, easing, stagger) and, on the last plot, the canvas clock in the
//! page's hand: pause it and the plot holds still; step or seek it and the plot shows what playing to that time shows.
//!
//! The first three plots have the plot canvas's OWN clock: it runs only while an animation runs, so each "frames
//! drawn" read-out stands still while its plot is still.

use std::cell::RefCell;
use std::rc::Rc;

use codebrix_plotter::animation::{AnimationCurve, EasingKind, EntranceOptions, PlotAnimationOptions};
use codebrix_plotter::axes::{AxisCommon, AxisPosition, CategoryAxis, LinearAxis};
use codebrix_plotter::browser::{PlotCanvas, PlotLayer};
use codebrix_plotter::series::{AreaSeries, BarItem, BarSeries, LineSeries, PieSeries, PieSlice, ScatterPoint, ScatterSeries};
use codebrix_plotter::{DataPoint, LineStyle, PlotModel, PlotterColor, SharedPlotModel};
use codebrix_webgpu::CanvasClock;
use dioxus::prelude::*;

use crate::fonts::{use_fonts, FontsPending};
use crate::pages::{as_in_the_catalogue, Lcg};
use crate::web;

/// The easing curves offered (the Animation crate's; name, curve).
pub const EASINGS: &[(&str, EasingKind)] = &[
    ("CubicOut", EasingKind::CubicOut),
    ("QuartOut", EasingKind::QuartOut),
    ("SineInOut", EasingKind::SineInOut),
    ("CubicInOut", EasingKind::CubicInOut),
    ("QuintOut", EasingKind::QuintOut),
    ("BackOut", EasingKind::BackOut),
    ("ElasticOut", EasingKind::ElasticOut),
    ("BounceOut", EasingKind::BounceOut),
    ("Linear", EasingKind::Linear),
];

/// The page's choices.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Choices {
    /// Eased pan, zoom and reset.
    pub eased_view: bool,
    /// Data transitions.
    pub data_transitions: bool,
    /// Entrance effects.
    pub entrance: bool,
    /// Stagger the entrance by series.
    pub stagger: bool,
    /// The duration scale: 1 = the library's default durations.
    pub speed: f64,
    /// Index into [`EASINGS`]; `None`: each kind's default curve.
    pub easing: Option<usize>,
}

impl Default for Choices {
    fn default() -> Choices {
        Choices { eased_view: true, data_transitions: true, entrance: true, stagger: true, speed: 1.0, easing: None }
    }
}

impl Choices {
    /// The options these choices make.
    pub fn options(&self) -> PlotAnimationOptions {
        let curve = |default: AnimationCurve| AnimationCurve::new(default.duration * self.speed, self.easing.map_or(default.easing, |i| EASINGS[i].1));
        let entrance = PlotAnimationOptions::DEFAULT_ENTRANCE;
        PlotAnimationOptions {
            eased_view: self.eased_view.then(|| curve(PlotAnimationOptions::DEFAULT_EASED_VIEW)),
            data_transitions: self.data_transitions.then(|| curve(PlotAnimationOptions::DEFAULT_DATA_TRANSITIONS)),
            entrance: self.entrance.then(|| {
                let c = curve(entrance.curve());
                EntranceOptions { duration: c.duration, easing: c.easing, stagger: if self.stagger { 0.15 * self.speed } else { 0.0 } }
            }),
            ..PlotAnimationOptions::default()
        }
    }
}

fn axes(m: &mut PlotModel) {
    m.axes.push(LinearAxis { axis: AxisCommon { position: AxisPosition::Bottom, major_gridline_style: LineStyle::Solid, minor_gridline_style: LineStyle::Dot, ..Default::default() }, ..Default::default() });
    m.axes.push(LinearAxis { axis: AxisCommon { position: AxisPosition::Left, major_gridline_style: LineStyle::Solid, ..Default::default() }, ..Default::default() });
}

fn walk(seed: u32, n: usize, scale: f64) -> Vec<DataPoint> {
    let mut r = Lcg(seed);
    let mut y = 0.0;
    (0..n)
        .map(|i| {
            y += r.n() * scale;
            DataPoint::new(i as f64, y)
        })
        .collect()
}

/// Plot 1: two lines and a scatter series (pan, zoom, reset, data, entrance).
pub fn lines_model(seed: u32, options: PlotAnimationOptions) -> PlotModel {
    let mut m = PlotModel { title: "Lines and markers".into(), subtitle: "wheel, drag, Shift + drag, double-click, keys".into(), animation: options, ..Default::default() };
    axes(&mut m);
    for (i, title) in ["walk A", "walk B"].iter().enumerate() {
        let mut s = LineSeries::from_points(walk(seed * 7 + i as u32, 60, 1.0 + i as f64));
        s.title = (*title).into();
        m.series.push(s);
    }
    let mut r = Lcg(seed * 13 + 5);
    let mut s = ScatterSeries::from_points((0..25).map(|i| ScatterPoint { size: 3.0 + r.u() * 6.0, ..ScatterPoint::new(i as f64 * 2.4, r.n() * 6.0) }));
    s.title = "markers".into();
    m.series.push(s);
    as_in_the_catalogue(m)
}

/// Plot 2: bars (the bars grow on entrance and between old and new values).
pub fn bars_model(seed: u32, options: PlotAnimationOptions) -> PlotModel {
    let mut m = PlotModel { title: "Bars".into(), animation: options, ..Default::default() };
    m.axes.push(CategoryAxis { axis: AxisCommon { position: AxisPosition::Left, ..CategoryAxis::default().axis }, labels: ["North", "East", "South", "West", "Centre"].iter().map(|s| s.to_string()).collect(), ..Default::default() });
    m.axes.push(LinearAxis { axis: AxisCommon { position: AxisPosition::Bottom, minimum: 0.0, major_gridline_style: LineStyle::Solid, ..Default::default() }, ..Default::default() });
    let mut r = Lcg(seed * 31 + 1);
    for title in ["this year", "last year"] {
        let mut s = BarSeries { items: (0..5).map(|_| BarItem::new(2.0 + r.u() * 10.0)).collect(), ..Default::default() };
        s.title = title.into();
        m.series.push(s);
    }
    as_in_the_catalogue(m)
}

/// Plot 3: a pie (it sweeps open on entrance; its slices re-apportion with new data).
pub fn pie_model(seed: u32, options: PlotAnimationOptions) -> PlotModel {
    let mut m = PlotModel { title: "Pie".into(), animation: options, ..Default::default() };
    let mut r = Lcg(seed * 17 + 3);
    let slices = ["Rust", "C#", "WGSL", "HTML", "Other"].iter().map(|l| PieSlice::new(*l, 1.0 + r.u() * 9.0)).collect();
    m.series.push(PieSeries { slices, inner_diameter: 0.35, ..Default::default() });
    as_in_the_catalogue(m)
}

/// Plot 4: an area under a line, on the page's clock.
pub fn clock_model(seed: u32, options: PlotAnimationOptions) -> PlotModel {
    let mut m = PlotModel { title: "On the page's clock".into(), subtitle: "pause, step, seek, slow motion".into(), animation: options, ..Default::default() };
    axes(&mut m);
    let points: Vec<DataPoint> = walk(seed * 5 + 2, 40, 1.0).into_iter().map(|p| DataPoint::new(p.x, p.y.abs() + 1.0)).collect();
    m.series.push(AreaSeries { points: points.clone(), color: PlotterColor::from_argb(255, 70, 130, 180), fill: PlotterColor::from_argb(90, 70, 130, 180), ..Default::default() });
    let mut s = LineSeries::from_points(points.iter().map(|p| DataPoint::new(p.x, p.y * 0.5)));
    s.title = "half".into();
    m.series.push(s);
    as_in_the_catalogue(m)
}

/// The page's plots and clock, for the self-test.
#[derive(Clone)]
pub struct AnimationHandles {
    /// The four models (lines, bars, pie, the page-clock plot).
    pub models: Vec<SharedPlotModel>,
    /// Their layers, once each canvas made one.
    pub layers: Rc<RefCell<Vec<Option<PlotLayer>>>>,
    /// The page's clock (the fourth plot's).
    pub clock: CanvasClock,
}

thread_local! {
    static HANDLES: RefCell<Option<AnimationHandles>> = const { RefCell::new(None) };
}

/// The handles of the animation page shown now.
pub fn shown_handles() -> Option<AnimationHandles> {
    HANDLES.with(|h| h.borrow().clone())
}

/// New data for every plot (the data transitions show it).
fn new_data(models: &[SharedPlotModel], seed: u32) {
    let fresh = [lines_model, bars_model, pie_model, clock_model];
    for (model, make) in models.iter().zip(fresh) {
        let new = make(seed, PlotAnimationOptions::none());
        model.update(|m| {
            for (s, n) in m.series.iter_mut().zip(new.series.iter()) {
                if let (Some(s), Some(n)) = (s.downcast_mut::<LineSeries>(), n.downcast_ref::<LineSeries>()) {
                    s.points = n.points.clone();
                } else if let (Some(s), Some(n)) = (s.downcast_mut::<ScatterSeries>(), n.downcast_ref::<ScatterSeries>()) {
                    s.points = n.points.clone();
                } else if let (Some(s), Some(n)) = (s.downcast_mut::<BarSeries>(), n.downcast_ref::<BarSeries>()) {
                    s.items = n.items.clone();
                } else if let (Some(s), Some(n)) = (s.downcast_mut::<PieSeries>(), n.downcast_ref::<PieSeries>()) {
                    for (a, b) in s.slices.iter_mut().zip(&n.slices) {
                        a.value = b.value;
                    }
                } else if let (Some(s), Some(n)) = (s.downcast_mut::<AreaSeries>(), n.downcast_ref::<AreaSeries>()) {
                    s.points = n.points.clone();
                }
            }
        });
        model.invalidate_plot(true);
    }
}

/// What the read-out shows.
#[derive(Clone, Debug, Default, PartialEq)]
struct ReadOut {
    frames: Vec<u64>,
    animating: Vec<bool>,
    time: f64,
    paused: bool,
    x_shown: (f64, f64),
    x_machine: Option<(f64, f64)>,
}

/// The page.
#[component]
pub fn AnimationPage() -> Element {
    let mut choices = use_signal(Choices::default);
    let mut seed = use_signal(|| 1u32);
    let handles = use_hook(|| {
        let options = Choices::default().options();
        let models = vec![
            SharedPlotModel::new(lines_model(1, options)),
            SharedPlotModel::new(bars_model(1, options)),
            SharedPlotModel::new(pie_model(1, options)),
            SharedPlotModel::new(clock_model(1, options)),
        ];
        let h = AnimationHandles { models, layers: Rc::new(RefCell::new(vec![None; 4])), clock: CanvasClock::new() };
        HANDLES.with(|s| *s.borrow_mut() = Some(h.clone()));
        h
    });
    use_drop(|| HANDLES.with(|s| *s.borrow_mut() = None));
    let mut readout = use_signal(ReadOut::default);
    {
        let handles = handles.clone();
        use_hook(move || {
            spawn(async move {
                loop {
                    web::sleep_ms(100.0).await;
                    let layers = handles.layers.borrow().clone();
                    let r = ReadOut {
                        frames: layers.iter().map(|l| l.as_ref().map_or(0, |l| l.stats().frames_drawn)).collect(),
                        animating: handles.models.iter().map(|m| m.try_read(|m| m.is_animating()).unwrap_or(false)).collect(),
                        time: handles.clock.elapsed(),
                        paused: handles.clock.is_paused(),
                        x_shown: handles.models[3].try_read(|m| m.axes.get(0).map_or((0.0, 0.0), |a| (a.common().actual_minimum(), a.common().actual_maximum()))).unwrap_or_default(),
                        x_machine: handles.models[3].try_read(|m| m.animated_axis_range(0, handles.clock.elapsed())).flatten(),
                    };
                    if *readout.peek() != r {
                        readout.set(r);
                    }
                }
            });
        });
    }
    // The choices go to every model (the options live on the model).
    let options = choices().options();
    for model in &handles.models {
        if model.try_read(|m| m.animation != options).unwrap_or(false) {
            let _ = model.try_update(|m| m.animation = options);
        }
    }
    let Some(fonts) = use_fonts() else { return rsx! { FontsPending {} } };
    let c = choices();
    let r = readout();
    let models = handles.models.clone();
    let on_new_data = {
        let models = models.clone();
        move |_| {
            let next = seed() + 1;
            seed.set(next);
            new_data(&models, next);
        }
    };
    let on_reset = {
        let models = models.clone();
        move |_| {
            for model in &models {
                model.update(|m| m.ease_view_change(|m| m.reset_all_axes()));
                model.invalidate_plot(false);
            }
        }
    };
    let on_zoom = {
        let models = models.clone();
        move |_| {
            for model in [&models[0], &models[3]] {
                model.update(|m| m.ease_view_change(|m| m.zoom_all_axes(1.6)));
                model.invalidate_plot(false);
            }
        }
    };
    let on_replay = {
        let models = models.clone();
        move |_| {
            for model in &models {
                model.update(|m| m.replay_entrance());
                model.invalidate_plot(false);
            }
        }
    };
    let clock = handles.clock.clone();
    let (toggle, back, forward, slow) = (clock.clone(), clock.clone(), clock.clone(), clock.clone());
    let layers_for = |i: usize| {
        let layers = handles.layers.clone();
        move |layer: PlotLayer| layers.borrow_mut()[i] = Some(layer)
    };
    let frames = |i: usize| r.frames.get(i).copied().unwrap_or(0);
    let moving = |i: usize| if r.animating.get(i).copied().unwrap_or(false) { "animating" } else { "still" };
    let machine = match r.x_machine {
        Some((a, b)) => format!("[{a:.4}, {b:.4}]"),
        None => "(not animated)".to_string(),
    };
    let clock_line = format!(
        "clock t = {:.3} s ({}); frames drawn: {}; x axis shows [{:.4}, {:.4}]; the state machine at t: {machine}",
        r.time,
        if r.paused { "paused" } else { "running" },
        frames(3),
        r.x_shown.0,
        r.x_shown.1
    );
    let card = "rounded border border-slate-200 p-2";
    let plot_class = "h-[380px] w-full";
    rsx! {
        h1 { id: "page-title", class: "text-2xl font-semibold", "Animation" }
        p { class: "mt-1 max-w-4xl text-sm text-slate-600",
            "The plot animations are OPT-IN and off by default (PlotModel::animation). Each runs on the frame time of its canvas clock: "
            "the first three plots run their own clock only while they animate (their frame counters stand still otherwise); "
            "the last plot is on the page's clock - pause it, step it or play it slowly."
        }
        div { class: "mt-3 flex flex-wrap items-center gap-4 text-sm",
            label { class: "flex items-center gap-1",
                input { id: "anim-eased-view", r#type: "checkbox", checked: c.eased_view, onchange: move |e: FormEvent| choices.with_mut(|c| c.eased_view = e.checked()) }
                "Eased pan / zoom / reset"
            }
            label { class: "flex items-center gap-1",
                input { id: "anim-data", r#type: "checkbox", checked: c.data_transitions, onchange: move |e: FormEvent| choices.with_mut(|c| c.data_transitions = e.checked()) }
                "Data transitions"
            }
            label { class: "flex items-center gap-1",
                input { id: "anim-entrance", r#type: "checkbox", checked: c.entrance, onchange: move |e: FormEvent| choices.with_mut(|c| c.entrance = e.checked()) }
                "Entrance effects"
            }
            label { class: "flex items-center gap-1",
                input { id: "anim-stagger", r#type: "checkbox", checked: c.stagger, onchange: move |e: FormEvent| choices.with_mut(|c| c.stagger = e.checked()) }
                "Stagger the entrance by series"
            }
            label { class: "flex items-center gap-1",
                "Easing"
                select {
                    id: "anim-easing",
                    class: "rounded border border-slate-300 px-1",
                    onchange: move |e: FormEvent| choices.with_mut(|c| c.easing = e.value().parse::<usize>().ok()),
                    option { value: "default", selected: c.easing.is_none(), "each kind's default" }
                    for (i, (name, _)) in EASINGS.iter().enumerate() {
                        option { value: "{i}", selected: c.easing == Some(i), "{name}" }
                    }
                }
            }
            label { class: "flex items-center gap-1",
                "Durations x"
                select {
                    id: "anim-speed",
                    class: "rounded border border-slate-300 px-1",
                    onchange: move |e: FormEvent| choices.with_mut(|c| c.speed = e.value().parse::<f64>().unwrap_or(1.0)),
                    for s in ["0.5", "1", "1.5", "2", "4"] {
                        option { value: "{s}", selected: format!("{}", c.speed) == s, "{s}" }
                    }
                }
            }
        }
        div { class: "mt-2 flex flex-wrap items-center gap-2 text-sm",
            button { id: "anim-new-data", class: "rounded bg-indigo-600 px-3 py-1 text-white", onclick: on_new_data, "New data" }
            button { id: "anim-zoom", class: "rounded border border-slate-300 px-3 py-1", onclick: on_zoom, "Zoom in (programmatic, eased)" }
            button { id: "anim-reset", class: "rounded border border-slate-300 px-3 py-1", onclick: on_reset, "Reset the views" }
            button { id: "anim-replay", class: "rounded border border-slate-300 px-3 py-1", onclick: on_replay, "Replay the entrance" }
        }
        div { class: "mt-3 grid grid-cols-1 gap-3 xl:grid-cols-2",
            div { class: card,
                PlotCanvas { model: models[0].clone(), fonts: fonts.clone(), on_layer: layers_for(0), id: "anim-plot-lines", label: "Two lines and markers, animated", class: plot_class }
                p { id: "anim-frames-0", class: "mt-1 font-mono text-xs text-slate-600", "frames drawn: {frames(0)} ({moving(0)})" }
            }
            div { class: card,
                PlotCanvas { model: models[1].clone(), fonts: fonts.clone(), on_layer: layers_for(1), id: "anim-plot-bars", label: "Bars, animated", class: plot_class }
                p { id: "anim-frames-1", class: "mt-1 font-mono text-xs text-slate-600", "frames drawn: {frames(1)} ({moving(1)})" }
            }
            div { class: card,
                PlotCanvas { model: models[2].clone(), fonts: fonts.clone(), on_layer: layers_for(2), id: "anim-plot-pie", label: "A pie, animated", class: plot_class }
                p { id: "anim-frames-2", class: "mt-1 font-mono text-xs text-slate-600", "frames drawn: {frames(2)} ({moving(2)})" }
            }
            div { class: card,
                PlotCanvas { model: models[3].clone(), fonts: fonts.clone(), clock: Some(clock.clone()), on_layer: layers_for(3), id: "anim-plot-clock", label: "An area and a line on the page's clock", class: plot_class }
                div { class: "mt-1 flex flex-wrap items-center gap-2 text-xs",
                    button { id: "anim-clock-toggle", class: "rounded border border-slate-300 px-2 py-0.5", onclick: move |_| { toggle.toggle(); }, if r.paused { "Play" } else { "Pause" } }
                    button { id: "anim-clock-back", class: "rounded border border-slate-300 px-2 py-0.5", onclick: move |_| back.seek((back.elapsed() - 0.05).max(0.0)), "- 0.05 s" }
                    button { id: "anim-clock-forward", class: "rounded border border-slate-300 px-2 py-0.5", onclick: move |_| forward.seek(forward.elapsed() + 0.05), "+ 0.05 s" }
                    label { class: "flex items-center gap-1",
                        "speed"
                        select {
                            id: "anim-clock-speed",
                            class: "rounded border border-slate-300 px-1",
                            onchange: move |e: FormEvent| slow.set_speed(e.value().parse::<f64>().unwrap_or(1.0)),
                            for s in ["1", "0.5", "0.25", "0.1"] {
                                option { value: "{s}", "{s} x" }
                            }
                        }
                    }
                }
                p { id: "anim-clock-readout", class: "mt-1 font-mono text-xs text-slate-600", "{clock_line}" }
            }
        }
        ul { class: "mt-3 list-disc pl-6 text-sm text-slate-600",
            li { "Wheel, keys (canvas focused), Shift + drag and double-click are eased; a drag pans 1:1 and stops a running easing where it is." }
            li { "Wheel notches in quick succession add up on the target: the end is where the same notches end without animation." }
            li { "Pause the page's clock, then zoom: the plot holds still; step it with +/- 0.05 s: the plot shows exactly the state at that time." }
            li { "The visitor's reduced-motion setting turns every animation off (PlotAnimationOptions::honour_reduced_motion)." }
        }
    }
}
