# CodeBrix.WebPlatform.Plotter Blueprints: Animation and interaction

These recipes cover what a plot does over time and under the pointer. The
first half is the plotter's animation, which is opt-in and off by default:
turning on eased pan and zoom, data transitions and entrances per kind with
curves of your choosing, pushing changed options into every model of a page,
models whose data shows each plot type's entrance, feeding new data so the
transitions show it, easing a zoom or reset started from a button, and running
a plot on a clock of the page's own so it can be paused, stepped, sought and
slowed - with a read-out of each plot's layer and animation state.

The second half is interaction through the plot's controller: switching
between the web bindings and the desktop preset at run time, leaving the plain
wheel to a page that scrolls, a reset button, a key bound to a command of your
own (one that writes the clipboard and survives a browser that refuses), the
tracker's text shown in the page or drawn your own way, and hit testing and
selection driven from DOM events on a wrapper element. Reach for this file when
a plot should move rather than jump, or when the defaults of pan, zoom and the
tracker are not quite what your page needs.

This file is one of the CodeBrix.WebPlatform.Plotter blueprints. The [index](BLUEPRINTS-Index.md)
lists every recipe across all of the blueprint files and explains the
conventions the code blocks follow.

## Recipes in this file

- [Turn on the plot animations per kind and choose their curves](#turn-on-the-plot-animations-per-kind-and-choose-their-curves)
- [Push changed animation options into every model](#push-changed-animation-options-into-every-model)
- [Give each plot type a model that shows its entrance](#give-each-plot-type-a-model-that-shows-its-entrance)
- [Feed new data so the data transitions show it](#feed-new-data-so-the-data-transitions-show-it)
- [Ease a programmatic zoom or reset, and replay the entrance](#ease-a-programmatic-zoom-or-reset-and-replay-the-entrance)
- [Drive a plot's animation from the page's own clock: pause, step, seek, slow motion](#drive-a-plots-animation-from-the-pages-own-clock-pause-step-seek-slow-motion)
- [Keep each plot's layer and read its animation state](#keep-each-plots-layer-and-read-its-animation-state)
- [Switch a plot between the web bindings and the desktop preset at run time](#switch-a-plot-between-the-web-bindings-and-the-desktop-preset-at-run-time)
- [Leave the wheel to a scrolling page](#leave-the-wheel-to-a-scrolling-page)
- [Reset a plot's axes from a button](#reset-a-plots-axes-from-a-button)
- [Bind a key to a command that writes the clipboard, and expect a refusal on an insecure page](#bind-a-key-to-a-command-that-writes-the-clipboard-and-expect-a-refusal-on-an-insecure-page)
- [Show the tracker's text in the page](#show-the-trackers-text-in-the-page)
- [Draw your own tracker look that may call its own layer](#draw-your-own-tracker-look-that-may-call-its-own-layer)
- [Find what is under the pointer with the model's hit test](#find-what-is-under-the-pointer-with-the-models-hit-test)
- [Select the element or item under a click, but not after a drag](#select-the-element-or-item-under-a-click-but-not-after-a-drag)

## Related blueprints

- [BLUEPRINTS-Plotter-TestingPlots.md](BLUEPRINTS-Plotter-TestingPlots.md) - the checks that prove an eased zoom ends exactly, a page clock is followed, and the wheel is claimed only where it acts
- [BLUEPRINTS-Plotter-CustomElements.md](BLUEPRINTS-Plotter-CustomElements.md) - the custom series, axis and annotation the hit-test and selection recipes work on
- [BLUEPRINTS-Plotter-Export.md](BLUEPRINTS-Plotter-Export.md) - exports, which show the final state even in the middle of an animation
- [BLUEPRINTS-Plotter-LiveData.md](BLUEPRINTS-Plotter-LiveData.md) - a plot on a canvas of your own, paused with its clock
- [BLUEPRINTS-Plotter-GettingStarted.md](BLUEPRINTS-Plotter-GettingStarted.md) - PlotCanvas and the model these recipes change
- [BLUEPRINTS-NotYetCovered.md](BLUEPRINTS-NotYetCovered.md) - controller tables, reduced-motion overrides and other input and animation topics no sample shows yet

---

## Turning animation on

### Turn on the plot animations per kind and choose their curves

**When you want this.** A plot should ease its pan, zoom and reset, ease old data
into new, or draw itself on when it first appears - each switchable, with a
duration and easing you choose. All three are opt-in and off by default.

**The shape.** The switch is the model's `animation` field, a
`PlotAnimationOptions` with three `Option`s: `eased_view` and
`data_transitions` (an `AnimationCurve` each) and `entrance` (an
`EntranceOptions` with a stagger between series). The page keeps its choices in
a small `Choices` struct and turns them into options, starting from the
library's default curves (`DEFAULT_EASED_VIEW`, `DEFAULT_DATA_TRANSITIONS`,
`DEFAULT_ENTRANCE`) and scaling their durations.

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/animation.rs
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
```

**Watch for.** `..PlotAnimationOptions::default()` keeps `honour_reduced_motion`
true, so a visitor who asks for reduced motion sees no animation at all.

**See also.** AGENT-README "ANIMATION (OPT-IN, OFF BY DEFAULT)".

### Push changed animation options into every model

**When you want this.** Animation settings are page state (a signal), but the
options live on each model; changing a checkbox must reach every plot.

**The shape.** In the component body, after reading the `choices` signal, the
page compares each model's `animation` with the new options and writes only
when they differ, with `try_read` / `try_update` so a model that is busy in a
frame is skipped rather than panicking.

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/animation.rs
    // The choices go to every model (the options live on the model).
    let options = choices().options();
    for model in &handles.models {
        if model.try_read(|m| m.animation != options).unwrap_or(false) {
            let _ = model.try_update(|m| m.animation = options);
        }
    }
```

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/animation.rs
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
```

**Watch for.** No `invalidate_plot` follows: the options take effect at the next
animation the model starts.

### Give each plot type a model that shows its entrance

**When you want this.** Choosing data for an animated plot: line-type series draw
on, bars grow from their base, a pie sweeps open, scatter markers grow, areas
rise from their baseline.

**The shape.** One builder per plot takes a seed and the options and sets
`animation` in the `PlotModel` literal. The data comes from the gallery's
deterministic `Lcg` generator, so "New data" is reproducible.

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/animation.rs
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
```

**See also.** AGENT-README "WHAT ANIMATES" (which series animate, and which show the
new state at once).

## Animating changes and following a clock

### Feed new data so the data transitions show it

**When you want this.** New values arrive for a plot that is already shown, and
they should ease from the old values instead of jumping.

**The shape.** Inside `model.update(..)` the page replaces each series' values in
place - `points` of a line, scatter or area series, `items` of a bar series,
each slice's `value` of a pie (keeping the slices themselves) - reaching the
concrete type with `downcast_mut` / `downcast_ref`, then calls
`invalidate_plot(true)`. The fresh values are built with animation off
(`PlotAnimationOptions::none()`).

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/animation.rs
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
```

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/animation.rs
    let on_new_data = {
        let models = models.clone();
        move |_| {
            let next = seed() + 1;
            seed.set(next);
            new_data(&models, next);
        }
    };
```

**Watch for.**
- Values of the same length ease point by point; added points grow, removed
  points drop at once (AGENT-README).
- Keep data transitions OFF for streaming plots: every batch would start a new
  transition.

### Ease a programmatic zoom or reset, and replay the entrance

**When you want this.** Buttons outside the plot that zoom, reset or re-run the
entrance, animated the same way the user's own gestures are.

**The shape.** `model.ease_view_change(|m| m.zoom_all_axes(1.6))` (or
`reset_all_axes()`, a pan) runs the change as an eased view change when
`eased_view` is on; `replay_entrance()` starts the entrance again. Each is
followed by `invalidate_plot(false)`: only the view changed, not the data.

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/animation.rs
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
```

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/animation.rs
        div { class: "mt-2 flex flex-wrap items-center gap-2 text-sm",
            button { id: "anim-new-data", class: "rounded bg-indigo-600 px-3 py-1 text-white", onclick: on_new_data, "New data" }
            button { id: "anim-zoom", class: "rounded border border-slate-300 px-3 py-1", onclick: on_zoom, "Zoom in (programmatic, eased)" }
            button { id: "anim-reset", class: "rounded border border-slate-300 px-3 py-1", onclick: on_reset, "Reset the views" }
            button { id: "anim-replay", class: "rounded border border-slate-300 px-3 py-1", onclick: on_replay, "Replay the entrance" }
        }
```

**Watch for.** The axis' view holds the un-animated target, so the end of an eased
zoom is exactly what the same call gives without animation; wheel notches during
an ease add up on the target (AGENT-README "WHAT ANIMATES").

### Drive a plot's animation from the page's own clock: pause, step, seek, slow motion

**When you want this.** To freeze an animation, step through it frame by frame, or
play it slowly - for a demonstration, a test or a synchronized display.

**The shape.** `PlotCanvas` normally runs a clock of its own only while something
animates. Giving it `clock: Some(clock)` puts it on an application
`CanvasClock` instead; the page then calls `toggle()`, `seek(t)`,
`elapsed()` and `set_speed(s)` on that clock. Nothing drawn reads a clock: a
paused clock holds the plot still, and a seek shows exactly what playing to
that time shows.

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/animation.rs
    let clock = handles.clock.clone();
    let (toggle, back, forward, slow) = (clock.clone(), clock.clone(), clock.clone(), clock.clone());
```

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/animation.rs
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
```

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/animation.rs
        ul { class: "mt-3 list-disc pl-6 text-sm text-slate-600",
            li { "Wheel, keys (canvas focused), Shift + drag and double-click are eased; a drag pans 1:1 and stops a running easing where it is." }
            li { "Wheel notches in quick succession add up on the target: the end is where the same notches end without animation." }
            li { "Pause the page's clock, then zoom: the plot holds still; step it with +/- 0.05 s: the plot shows exactly the state at that time." }
            li { "The visitor's reduced-motion setting turns every animation off (PlotAnimationOptions::honour_reduced_motion)." }
        }
```

**Watch for.**
- On a paused application clock an eased command starts and waits at its start
  until the clock moves; a drag acts at once (AGENT-README COMMON PITFALLS).
- `PlotCanvas` takes `clock` at its first render only.

**See also.** "Check that a plot on the page's own clock pauses, seeks and plays
exactly" in BLUEPRINTS-Plotter-TestingPlots.md.

### Keep each plot's layer and read its animation state

**Also seen in.** `frontend/src/pages/export.rs` (`on_layer` for export),
`frontend/src/pages/text_rendering/mod.rs`

**When you want this.** A read-out of frames drawn per plot, whether each model is
animating, and the axis range the animation shows at a clock time.

**The shape.** `PlotCanvas`'s `on_layer` hands over the `PlotLayer` once; the page
stores it in a shared `Vec<Option<PlotLayer>>` by index. A 100 ms polling loop
reads `layer.stats().frames_drawn`, `model.is_animating()`,
`axis.common().actual_minimum()` / `actual_maximum()` and
`model.animated_axis_range(0, clock.elapsed())`, and sets the read-out signal
only when it changed.

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/animation.rs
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
```

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/animation.rs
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
```

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/animation.rs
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
```

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/animation.rs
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
```

**Watch for.** With `PlotCanvas`'s own clock the "frames drawn" counter stands
still while the plot is still: a still plot costs no frames.

## Input bindings, the wheel and commands

### Switch a plot between the web bindings and the desktop preset at run time

**Also seen in.** AGENT-README "INPUT: THE CONTROLLER, BINDINGS AND COMMANDS"

**When you want this.** Users who expect desktop plotting gestures (left button
tracks, right button pans) should be able to switch from the web defaults
(hover tracks, left drag pans) without reloading the plot.

**The shape.** The page makes one `Rc<RefCell<PlotController>>` in `use_hook`
(`PlotController::new()` is the web table) and hands it to `PlotCanvas`'s
`controller`. A button calls `bind_desktop_defaults()` or `bind_web_defaults()`
on the shared controller; the canvas uses the same controller, so the change
counts at once - including whether the right button keeps the browser's context
menu.

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/interaction.rs
/// The plot of the interaction page: two series over linear axes with gridlines.
pub fn interaction_model() -> PlotModel {
    let mut m = PlotModel { title: "Pan, zoom and track".into(), subtitle: "drag, wheel, Shift + drag, double-click".into(), ..Default::default() };
    m.axes.push(LinearAxis { axis: AxisCommon { position: AxisPosition::Bottom, title: "x".into(), major_gridline_style: LineStyle::Solid, minor_gridline_style: LineStyle::Dot, ..Default::default() }, ..Default::default() });
    m.axes.push(LinearAxis { axis: AxisCommon { position: AxisPosition::Left, title: "y".into(), major_gridline_style: LineStyle::Solid, ..Default::default() }, ..Default::default() });
    for (title, phase) in [("sin(x)", 0.0), ("cos(x)", std::f64::consts::FRAC_PI_2)] {
        let mut s = LineSeries::from_points((0..=400).map(|i| {
            let x = i as f64 * 0.05;
            DataPoint::new(x, (x + phase).sin())
        }));
        s.title = title.into();
        m.series.push(s);
    }
    as_in_the_catalogue(m)
}
```

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/interaction.rs
/// The page.
#[component]
pub fn InteractionPage() -> Element {
    let model = use_hook(|| SharedPlotModel::new(interaction_model()));
    let controller = use_hook(|| Rc::new(RefCell::new(PlotController::new())));
    let mut desktop = use_signal(|| false);
    let mut leave_wheel = use_signal(|| false);
    let mut tracker = use_signal(|| Option::<TrackerHitResult>::None);
    let Some(fonts) = use_fonts() else { return rsx! { FontsPending {} } };
    let toggle_bindings = {
        let controller = controller.clone();
        move |_| {
            let now_desktop = !desktop();
            if now_desktop {
                controller.borrow_mut().bind_desktop_defaults();
            } else {
                controller.borrow_mut().bind_web_defaults();
            }
            desktop.set(now_desktop);
        }
    };
```

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/interaction.rs
    rsx! {
        h1 { id: "page-title", class: "text-2xl font-semibold", "Interaction" }
        div { class: "mt-2 flex flex-wrap items-center gap-3 text-sm",
            button { id: "toggle-bindings", class: "rounded bg-indigo-600 px-3 py-1 text-white", onclick: toggle_bindings,
                if desktop() { "Use the web bindings" } else { "Use the desktop preset" }
            }
            label { class: "flex items-center gap-1",
                input { id: "leave-wheel", r#type: "checkbox", checked: leave_wheel(), onchange: move |e: FormEvent| leave_wheel.set(e.checked()) }
                "Leave the wheel to the page (zoom with Ctrl + wheel)"
            }
            button { id: "reset-axes", class: "rounded border border-slate-300 px-3 py-1", onclick: reset, "Reset the axes" }
            span { id: "bindings-state", class: "text-slate-600", "Bindings: {bindings}" }
        }
        PlotCanvas {
            model: model.clone(),
            fonts,
            controller: controller.clone(),
            leave_wheel_to_page: leave_wheel(),
            on_tracker: move |hit: Option<TrackerHitResult>| tracker.set(hit),
            id: "interaction-plot",
            label: "An interactive plot: drag to pan, wheel to zoom, Shift + drag to zoom a rectangle, double-click to reset",
            class: "mt-3 h-[480px] w-full rounded border border-slate-200",
            unavailable_class: "mt-3 rounded border border-amber-400 bg-amber-50 p-4 text-amber-900",
        }
```

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/interaction.rs
        if desktop() {
            ul { class: "mt-2 list-disc pl-6 text-sm text-slate-600",
                li { "Left button: snapping tracker; Ctrl: free tracker; Shift: points only" }
                li { "Right button or Alt + left: pan; middle button or Ctrl + right: zoom rectangle; their double-click: reset" }
                li { "Wheel: zoom (Ctrl: fine); arrows: pan; + / -, PageUp / PageDown: zoom; A or Home: reset" }
            }
        } else {
            ul { class: "mt-2 list-disc pl-6 text-sm text-slate-600",
                li { "Pointer over the plot: tracker; left drag: pan; Shift + left drag: zoom rectangle; double-click: reset" }
                li { "Wheel: zoom at the pointer (Ctrl: fine); touch: drag pans, pinch zooms, tap or hold tracks" }
                li { "With the canvas focused: arrows pan, + / - zoom, A or Home reset" }
            }
        }
```

**Watch for.**
- `PlotCanvas` takes `controller` at its first render: change bindings on the
  shared controller, never by handing in a new one.
- Ctrl + PageUp / PageDown never reach a page in Chrome, so the desktop preset's
  fine-zoom bindings on them do nothing there (AGENT-README).

### Leave the wheel to a scrolling page

**Also seen in.** `frontend/src/pages/text_rendering/mod.rs`

**When you want this.** A plot in a long page that scrolls: the plain wheel over
the plot should scroll the page, and zooming should need Ctrl + wheel.

**The shape.** `PlotCanvas { leave_wheel_to_page: true, .. }`. The interaction page
binds it to a checkbox; the gallery sets it on every plot card.

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/shell.rs
/// One plot of a gallery page: its catalogue id and description above it, the live plot (800 x 500 CSS pixels, the
/// size of the reference pictures) and, when the reference pictures were chosen, the picture of the same id beside it.
/// The plots take the web bindings, but leave the plain wheel to the page (a gallery page is long and scrolls): zoom
/// with Ctrl + wheel, drag to pan, double-click to reset.
#[component]
fn PlotCard(id: &'static str, fonts: codebrix_webgpu_animation::text::FontRegistry) -> Element {
    let Some(entry): Option<&'static PlotEntry> = crate::pages::entry(id) else {
        return rsx! { p { "There is no plot \"{id}\"." } };
    };
    let model = use_hook(|| SharedPlotModel::new((entry.build)()));
    let picture = reference::picture(id);
    rsx! {
        figure { id: "card-{id}", class: "rounded border border-slate-200 p-3",
            figcaption { class: "mb-2",
                span { class: "font-mono text-sm font-semibold text-slate-800", "{id}" }
                span { class: "ml-2 text-sm text-slate-600", "{entry.description}" }
            }
            div { class: "flex flex-wrap gap-4",
                div { class: "flex flex-col gap-1",
                    if picture.is_some() {
                        span { class: "text-xs text-slate-500", "Live (this library, WebGPU)" }
                    }
                    PlotCanvas { model, fonts, id: "plot-{id}", label: "Catalogue plot {id}", leave_wheel_to_page: true, class: "h-[500px] w-[800px]", unavailable_class: "w-[800px] rounded border border-amber-400 bg-amber-50 p-4 text-amber-900" }
```

**Watch for.** Without it, the plot claims the wheel only over the plot area (or an
axis that can zoom); elsewhere on the canvas the page scrolls anyway.

**See also.** "Show a list of plots, each with its own model, on a long
scrolling page" in BLUEPRINTS-Plotter-ShowcasesAndPlotPages.md; "Check that the
wheel and the zoom keys are claimed only where they act" in
BLUEPRINTS-Plotter-TestingPlots.md.

### Reset a plot's axes from a button

**Also seen in.** `frontend/src/pages/animation.rs` (eased, with
`ease_view_change`), `frontend/src/custom/mod.rs` (with the selection)

**When you want this.** A visible "Reset" for users who do not know the
double-click or the A / Home keys.

**The shape.** `model.update(|m| m.reset_all_axes())`, then
`invalidate_plot(false)` (only the view changed).

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/interaction.rs
    let reset = {
        let model = model.clone();
        move |_| {
            model.update(|m| m.reset_all_axes());
            model.invalidate_plot(false);
        }
    };
```

### Bind a key to a command that writes the clipboard, and expect a refusal on an insecure page

**When you want this.** You add a command of your own (copy the plot's text) and
the page may be served from an address where the browser offers no clipboard
(not a secure context). The command must not throw into the WebAssembly - that
would end everything after it.

**The shape.** `PlotController::without_bindings()` plus
`bind_key_down(PlotterKey::C, DelegatePlotCommand::new(..))`; the command calls
`view.set_clipboard_text(..)` and marks the event handled. A `PlotLayer` made with
`PlotLayer::interactive` - no canvas, no GPU - is enough to run it through
`handle_input`. Afterwards `browser::last_clipboard_error()` holds the reason
when the browser refused ("navigator.clipboard is missing").

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/selftest/checks_robustness.rs
/// Text for the clipboard on a page whose browser offers none (an insecure address) is refused with a
/// reason instead of throwing into the WebAssembly (which would end the self-test here, without its DONE line).
async fn clipboard_check(report: &mut Report) {
    let secure = js_sys::Reflect::get(&web::window(), &"isSecureContext".into()).ok().and_then(|v| v.as_bool()).unwrap_or(false);
    let has_clipboard = js_sys::Reflect::get(&web::window().navigator(), &"clipboard".into()).is_ok_and(|c| !c.is_undefined());
    let mut controller = PlotController::without_bindings();
    controller.bind_key_down(
        PlotterKey::C,
        DelegatePlotCommand::new("CopyText", |view: &mut dyn PlotView, _c: &mut PlotController, args: &mut PlotterKeyEventArgs| {
            view.set_clipboard_text("plot text");
            args.handled = true;
        }),
    );
    let layer = PlotLayer::interactive(SharedPlotModel::new(interaction_model()), FontRegistry::new(), controller);
    let handled = layer.handle_input(&CanvasInput::KeyDown { key: "c".into(), code: "KeyC".into(), repeat: false, modifiers: NONE });
    web::sleep_ms(300.0).await;
    let error = codebrix_plotter::browser::last_clipboard_error();
    let right = handled && if has_clipboard { true } else { error.as_deref().is_some_and(|e| e.contains("navigator.clipboard is missing")) };
    report.check(
        "robustness: clipboard text on this page is taken or refused with a reason (never thrown)",
        verdict(right, format!("secure context {secure}; navigator.clipboard present {has_clipboard}; handled {handled}; refusal {error:?}")),
    );
}
```

**Watch for.**
- This group needs no GPU, so `?only=robustness-clipboard` can be run from an
  address that is not a secure context, which is exactly where the refusal shows.
- No command of the library writes the clipboard; only yours do (AGENT-README THE
  VIEW, THE CLIPBOARD).

## The tracker, hit testing and selection

### Show the tracker's text in the page

**Also seen in.** `frontend/src/custom/mod.rs` (`custom-tracker`)

**When you want this.** The tracker's text should also appear outside the canvas -
in a status line, a side panel, an HTML tooltip of your own - as the pointer
moves.

**The shape.** `PlotCanvas`'s `on_tracker` receives `Option<TrackerHitResult>` as
the tracker shows or moves, and `None` when it hides; the page stores it in a
signal and renders `hit.text` (multi-line text joined on one line).

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/interaction.rs
    let mut tracker = use_signal(|| Option::<TrackerHitResult>::None);
```

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/interaction.rs
            on_tracker: move |hit: Option<TrackerHitResult>| tracker.set(hit),
            id: "interaction-plot",
            label: "An interactive plot: drag to pan, wheel to zoom, Shift + drag to zoom a rectangle, double-click to reset",
            class: "mt-3 h-[480px] w-full rounded border border-slate-200",
            unavailable_class: "mt-3 rounded border border-amber-400 bg-amber-50 p-4 text-amber-900",
        }
        p { id: "tracker-readout", class: "mt-2 min-h-6 font-mono text-sm text-slate-700",
            match tracker() {
                Some(hit) => hit.text.replace('\n', "  "),
                None => "(no tracker)".to_string(),
            }
        }
```

**Watch for.** The tracker is drawn in the canvas either way; for an HTML tooltip
only, AGENT-README suggests a tracker look that draws nothing
(`set_tracker_look`).

### Draw your own tracker look that may call its own layer

**When you want this.** You want the tracker drawn your way - a ring of your own,
then the library's default box and lines - and your look needs something from the
layer while it draws (its client area, the current tracker).

**The shape.** `layer.set_tracker_look(Some(Rc::new(|rc, hit, ctx| ..)))` with a
closure that captures a clone of the layer, calls it, and ends with
`browser::draw_default_tracker(rc, hit, ctx)`. The layer takes its drawing
contexts out while user closures run, so calling the layer from inside the look
does not panic; the check proves it.

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/selftest/checks_robustness.rs
    // A tracker look that calls its layer.
    let looks = Rc::new(Cell::new(0u32));
    let (count, me) = (looks.clone(), layer.clone());
    layer.set_tracker_look(Some(Rc::new(move |rc, hit, ctx| {
        let _ = me.client_area();
        let _ = me.tracker();
        count.set(count.get() + 1);
        codebrix_plotter::browser::draw_default_tracker(rc, hit, ctx);
    })));
    let (tx, ty) = model.read(|m| (m.axes[0].transform(5.0), m.axes[1].transform(5f64.sin())));
    layer.handle_input(&mouse_move(tx, ty, false, NONE));
    let drawn = wait_for(2.0, || looks.get() > 0 && layer.scene_stats().1.texts > 0).await;
    report.check("robustness: a tracker look that calls its own layer draws (no panic)", verdict(drawn, format!("look ran {} times; overlay texts {}", looks.get(), layer.scene_stats().1.texts)));
    layer.set_tracker_look(None);
```

**Watch for.**
- The look runs INSIDE the layer's drawing: reach the MODEL from there only with
  the `try_` methods of SharedPlotModel (AGENT-README, THE RULE FOR CLOSURES THAT
  TOUCH THEIR OWN MODEL); the layer itself is safe to call.
- `set_tracker_look(None)` goes back to the default look.

### Find what is under the pointer with the model's hit test

**When you want this.** A page shows what the pointer is over (a series and item, an
annotation, a legend entry), or decides what a click acts on.

**The shape.** `model.hit_test_first(&HitTestArguments::new(point, tolerance))`
returns the topmost `HitTestResult`; its `element` is an `ElementRef`
(`Series(i)`, `Annotation(i)`, `Legend(i)`, `Axis(i)`) and `item` the item index.
Typed access (`get_as::<LollipopSeries>(i)`, `get_as::<BracketAnnotation>(i)`)
turns it into words. The page calls it from `onmousemove` on a wrapper element
with `e.element_coordinates()` and `model.try_read`.

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/custom/mod.rs
/// The tolerance of the page's hit test, in screen units.
pub const HIT_TOLERANCE: f64 = 4.0;

/// What the model's hit test finds topmost at a screen point, and its words for it.
pub fn hit_under(model: &PlotModel, point: ScreenPoint) -> (Option<HitTestResult>, String) {
    let hit = model.hit_test_first(&HitTestArguments::new(point, HIT_TOLERANCE));
    let words = match hit {
        None => "nothing".to_string(),
        Some(h) => match h.element {
            ElementRef::Series(i) => {
                let title = model.series.get(i).map(|s| s.common().title.clone()).unwrap_or_default();
                let label = model.series.get_as::<LollipopSeries>(i).and_then(|s| h.item.and_then(|k| s.items.get(k))).map(|it| format!(", item {}", it.label)).unwrap_or_default();
                format!("series \"{title}\"{label}")
            }
            ElementRef::Annotation(i) => match model.annotations.get_as::<BracketAnnotation>(i) {
                Some(b) => format!("the bracket \"{}\"", b.text),
                None => format!("annotation {i}"),
            },
            ElementRef::Legend(i) => format!("legend {i}"),
            ElementRef::Axis(i) => format!("axis {i}"),
        },
    };
    (hit, words)
}
```

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/custom/mod.rs
    let on_move = {
        let model = model.clone();
        move |e: MouseEvent| {
            let p = e.element_coordinates();
            if let Some((_, words)) = model.try_read(|m| hit_under(m, ScreenPoint::new(p.x, p.y))) {
                under.set(words);
            }
        }
    };
```

**Watch for.** `element_coordinates()` of the wrapper equal the canvas' screen
units only because the canvas fills the wrapper from its top-left corner.

### Select the element or item under a click, but not after a drag

**When you want this.** A click on a plot selects what is under it (drawn in the
model's selection colour), while a drag that pans the plot must not select.

**The shape.** `select_hit` clears the selection, then reaches the hit element's
`PlotElementCommon` with `model.element_mut(hit.element)` and calls
`select_item(i)` or `select()`. The page records where the button went down
(`onmousedown`) and in `onclick` acts only when the pointer is within 3 units of
that point; it runs the hit test and the selection inside `try_update` and calls
`invalidate_plot(false)`. A reset button resets the axes and clears the
selection together.

**Code.**

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/custom/mod.rs
/// Selects what a hit names (the whole element, or its item) after clearing the selection.
pub fn select_hit(model: &mut PlotModel, hit: Option<HitTestResult>) {
    model.clear_selection();
    if let Some(h) = hit {
        if let Some(e) = model.element_mut(h.element) {
            match h.item {
                Some(i) => e.select_item(i),
                None => e.select(),
            }
        }
    }
}
```

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/custom/mod.rs
    let on_click = {
        let model = model.clone();
        move |e: MouseEvent| {
            let p = e.element_coordinates();
            // A drag (a pan) ends in a click too: only a click where the button went down selects.
            let still = pressed_at().is_some_and(|(x, y)| (x - p.x).abs() < 3.0 && (y - p.y).abs() < 3.0);
            if !still {
                return;
            }
            let point = ScreenPoint::new(p.x, p.y);
            let words = model.try_update(|m| {
                let (hit, words) = hit_under(m, point);
                select_hit(m, hit);
                words
            });
            if let Ok(words) = words {
                selected.set(words);
                model.invalidate_plot(false);
            }
        }
    };
    let reset = {
        let model = model.clone();
        move |_| {
            model.update(|m| {
                m.reset_all_axes();
                m.clear_selection();
            });
            selected.set("nothing".to_string());
            model.invalidate_plot(false);
        }
    };
```

```rust
// From CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/custom/mod.rs
        div {
            id: "custom-wrapper",
            class: "mt-3 w-[900px] rounded border border-slate-200",
            onmousemove: on_move,
            onmousedown: move |e: MouseEvent| {
                let p = e.element_coordinates();
                pressed_at.set(Some((p.x, p.y)));
            },
            onclick: on_click,
            PlotCanvas {
                model: model.clone(),
                fonts,
                controller: controller.clone(),
                on_tracker: move |hit: Option<TrackerHitResult>| tracker.set(hit),
                id: "custom-plot",
                label: "A plot of custom elements: a lollipop series on a square-root axis with a bracket annotation",
                class: "h-[520px] w-full",
                unavailable_class: "rounded border border-amber-400 bg-amber-50 p-4 text-amber-900",
            }
        }
        dl { class: "mt-2 grid max-w-4xl grid-cols-[10rem_1fr] gap-x-3 gap-y-1 font-mono text-sm text-slate-700",
            dt { "Tracker" }
            dd { id: "custom-tracker",
                match tracker() {
                    Some(hit) => hit.text.replace('\n', "  "),
                    None => "(no tracker)".to_string(),
                }
            }
            dt { "Under the pointer" }
            dd { id: "custom-under", "{under}" }
            dt { "Selected" }
            dd { id: "custom-selected", "{selected}" }
        }
```

**Watch for.** AGENT-README "TRACKER, HIT-TESTING AND SELECTION" describes the
other way in: binding a `DelegatePlotCommand` of `PlotterMouseDownEventArgs` to
the click. This page uses DOM events on a wrapper element, which lets it tell a
click from the end of a drag.
