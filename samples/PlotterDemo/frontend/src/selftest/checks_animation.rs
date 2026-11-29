//! Group "animation": the plot animations (`codebrix_plotter::animation`) in a real browser on real canvas clocks -
//! off, a wheel zoom changes the range within one frame (as before); the eased view passes through intermediate
//! ranges and ends EXACTLY at the target the same wheel gives without animation; a second notch mid-way ends at the
//! accumulated target; the plot canvas's own clock idles (0 frames) once the animation is over; on the page's clock
//! a paused clock holds the state, a seek shows the state machine's range for that time and EXACTLY what playing to
//! that time showed; a data transition and an entrance end at exactly the drawing of the still plot; TWO canvases of
//! one model, each on its own clock, both show an eased zoom started on either (it runs on the clock of the canvas
//! acted on); an SVG export in the middle of a data transition shows the final state while the live plot animates on.

use std::cell::RefCell;

use codebrix_plotter::animation::{interpolate_range, AnimationCurve, EasingKind, EntranceOptions, PlotAnimationOptions};
use codebrix_plotter::axes::{AxisCommon, AxisPosition, LinearAxis};
use codebrix_plotter::browser::{export_svg, PlotCanvas, PlotLayer};
use codebrix_plotter::rendering::{DrawCall, RecordingRenderContext, SvgExporter};
use codebrix_plotter::series::{BarItem, BarSeries, LineSeries, ScatterPoint, ScatterSeries};
use codebrix_plotter::{DataPoint, PlotController, PlotModel, PlotterRect, PlotterThickness, SharedPlotModel};
use codebrix_webgpu::{CanvasClock, CanvasInput, ModifierKeys};
use dioxus::prelude::*;

use super::{verdict, wait_for, Report, Stage};
use crate::fonts::use_fonts;
use crate::pages::animation::{shown_handles, AnimationPage};
use crate::pages::as_in_the_catalogue;
use crate::web;

const EASED: AnimationCurve = AnimationCurve::new(0.4, EasingKind::CubicInOut);
const SLOW: AnimationCurve = AnimationCurve::new(0.6, EasingKind::CubicInOut);

thread_local! {
    static CLOCK_PLOT: RefCell<Option<(SharedPlotModel, CanvasClock)>> = const { RefCell::new(None) };
    static CLOCK_LAYER: RefCell<Option<PlotLayer>> = const { RefCell::new(None) };
    static TWO_PLOT: RefCell<Option<(SharedPlotModel, CanvasClock)>> = const { RefCell::new(None) };
    static TWO_LAYERS: RefCell<[Option<PlotLayer>; 2]> = const { RefCell::new([None, None]) };
}

/// The two-canvas plot of the group (one model, two canvases), while it runs (0: none).
static TWO_SHOWN: GlobalSignal<u64> = Signal::global(|| 0);

/// The page-clock plot of the group, while it runs (0: none).
static CLOCK_SHOWN: GlobalSignal<u64> = Signal::global(|| 0);

/// True while the group shows the animation page.
static PAGE_SHOWN: GlobalSignal<bool> = Signal::global(|| false);

/// The plot on the page's clock (a `PlotCanvas` given the application's clock), while the group runs.
#[component]
pub fn AnimationClockStage() -> Element {
    if PAGE_SHOWN() {
        return rsx! { AnimationPage {} };
    }
    let two = TWO_SHOWN();
    let fonts = use_fonts();
    if two != 0 {
        let (Some(fonts), Some((model, clock))) = (fonts, TWO_PLOT.with(|c| c.borrow().clone())) else { return rsx! {} };
        // Canvas A on a clock of the page's that runs all the time; canvas B with the plot canvas's own clock (paused
        // while nothing animates): their clocks' times differ.
        return rsx! {
            for key in [two] {
                div { key: "{key}", class: "flex gap-2",
                    PlotCanvas {
                        model: model.clone(),
                        fonts: fonts.clone(),
                        clock: Some(clock.clone()),
                        on_layer: move |layer: PlotLayer| TWO_LAYERS.with(|l| l.borrow_mut()[0] = Some(layer)),
                        id: "selftest-two-a",
                        label: "The animation self-test's first view of a shared model",
                        class: "h-[400px] w-[600px] border border-slate-200",
                    }
                    PlotCanvas {
                        model: model.clone(),
                        fonts: fonts.clone(),
                        on_layer: move |layer: PlotLayer| TWO_LAYERS.with(|l| l.borrow_mut()[1] = Some(layer)),
                        id: "selftest-two-b",
                        label: "The animation self-test's second view of a shared model",
                        class: "h-[400px] w-[600px] border border-slate-200",
                    }
                }
            }
        };
    }
    let shown = CLOCK_SHOWN();
    let (Some(fonts), Some((model, clock))) = (fonts, CLOCK_PLOT.with(|c| c.borrow().clone())) else { return rsx! {} };
    if shown == 0 {
        return rsx! {};
    }
    rsx! {
        for key in [shown] {
            div { key: "{key}",
                PlotCanvas {
                    model: model.clone(),
                    fonts: fonts.clone(),
                    clock: Some(clock.clone()),
                    on_layer: move |layer: PlotLayer| CLOCK_LAYER.with(|l| *l.borrow_mut() = Some(layer)),
                    id: "selftest-clock-plot",
                    label: "The animation self-test's plot on the page's clock",
                    class: "h-[500px] w-[800px] border border-slate-200",
                }
            }
        }
    }
}

/// The group's model: a line and markers over two linear axes, with FIXED plot margins (so that a notch acts on
/// the same plot area whatever the labels' widths - the retarget check compares exact numbers).
fn model(animation: PlotAnimationOptions) -> PlotModel {
    let mut m = PlotModel { title: "Animation self-test".into(), animation, plot_margins: PlotterThickness::new(60.0, 10.0, 20.0, 40.0), ..Default::default() };
    m.axes.push(LinearAxis { axis: AxisCommon { position: AxisPosition::Bottom, ..Default::default() }, ..Default::default() });
    m.axes.push(LinearAxis { axis: AxisCommon { position: AxisPosition::Left, ..Default::default() }, ..Default::default() });
    m.series.push(LineSeries::from_points((0..=50).map(|i| DataPoint::new(i as f64 * 0.2, (i as f64 * 0.2).sin() * 3.0))));
    m.series.push(ScatterSeries::from_points((0..10).map(|i| ScatterPoint::new(i as f64, (i % 3) as f64))));
    as_in_the_catalogue(m)
}

fn bars(values: &[f64], animation: PlotAnimationOptions) -> PlotModel {
    let mut m = PlotModel { title: "Bars".into(), animation, ..Default::default() };
    m.series.push(BarSeries { items: values.iter().map(|&v| BarItem::new(v)).collect(), ..Default::default() });
    as_in_the_catalogue(m)
}

fn x(model: &SharedPlotModel) -> (f64, f64) {
    model.try_read(|m| (m.axes[0].common().actual_minimum(), m.axes[0].common().actual_maximum())).unwrap_or((f64::NAN, f64::NAN))
}

fn wheel(delta_y: f64) -> CanvasInput {
    CanvasInput::Wheel { delta_x: 0.0, delta_y, x: 400.0, y: 250.0, modifiers: ModifierKeys::NONE }
}

fn eq(a: (f64, f64), b: (f64, f64)) -> bool {
    let tol = |v: f64| 1e-12 * v.abs().max(1.0);
    (a.0 - b.0).abs() <= tol(b.0) && (a.1 - b.1).abs() <= tol(b.1)
}

/// What the model draws now into a recording context of the canvas's size (to compare drawings exactly).
fn drawing(model: &SharedPlotModel) -> Vec<DrawCall> {
    model.update(|m| {
        let mut rc = RecordingRenderContext::new();
        m.render(&mut rc, PlotterRect::new(0.0, 0.0, 800.0, 500.0));
        rc.calls
    })
}

fn still_drawing(mut m: PlotModel) -> Vec<DrawCall> {
    m.animation = PlotAnimationOptions::none();
    m.update(true);
    let mut rc = RecordingRenderContext::new();
    m.render(&mut rc, PlotterRect::new(0.0, 0.0, 800.0, 500.0));
    rc.calls
}

/// Waits for the next frame the layer draws.
async fn next_frame(layer: &PlotLayer) -> bool {
    let f = layer.stats().frames_drawn;
    wait_for(2.0, || layer.stats().frames_drawn > f).await
}

/// Follows an animation frame by frame until it ends: every x range shown (at most `seconds`).
async fn follow(layer: &PlotLayer, model: &SharedPlotModel, seconds: f64) -> Vec<(f64, f64)> {
    let mut seen = vec![x(model)];
    let until = web::now_ms() + seconds * 1000.0;
    while web::now_ms() < until {
        next_frame(layer).await;
        let r = x(model);
        if seen.last() != Some(&r) {
            seen.push(r);
        }
        if !layer.is_animating() {
            break;
        }
    }
    seen
}

/// Runs the group.
pub async fn run(report: &mut Report, mut stage: Stage) {
    let eased = PlotAnimationOptions { eased_view: Some(EASED), ..Default::default() };
    // 1. Off: the range changes within one frame, nothing animates.
    let Some((layer, shared)) = stage.show(model(PlotAnimationOptions::none()), Some(PlotController::new())).await else {
        report.check("animation: the plot shows", Err("no frame was drawn".to_string()));
        return;
    };
    let start = x(&shared);
    layer.handle_input(&wheel(-120.0));
    next_frame(&layer).await;
    let one = x(&shared);
    web::sleep_ms(300.0).await;
    report.check("animation off: a wheel zoom changes the range within one frame", verdict(one != start && x(&shared) == one && !layer.is_animating(), format!("{start:?} -> {one:?}, 300 ms later {:?}", x(&shared))));
    layer.handle_input(&wheel(-120.0));
    next_frame(&layer).await;
    let two = x(&shared);

    // 2. Eased (the plot canvas's own clock): intermediate ranges, exactly the same end, then idle.
    let Some((layer, shared)) = stage.show(model(eased), Some(PlotController::new())).await else {
        report.check("animation eased: the plot shows", Err("no frame".to_string()));
        return;
    };
    let same_start = x(&shared);
    layer.handle_input(&wheel(-120.0));
    let seen = follow(&layer, &shared, 3.0).await;
    let between = seen.iter().filter(|r| r.0 > start.0.min(one.0) && r.0 < start.0.max(one.0) && !eq(**r, one)).count();
    let end = *seen.last().unwrap_or(&start);
    report.check(
        "animation eased: a wheel zoom passes through intermediate ranges",
        verdict(same_start == start && between >= 3, format!("{} ranges shown, {between} strictly between {start:?} and {one:?}", seen.len())),
    );
    report.check("animation eased: it ends exactly at the target of the same wheel without animation", verdict(eq(end, one), format!("end {end:?}, without animation {one:?}")));
    let clock_paused = layer.driven_clock().is_some_and(|c| c.is_paused());
    let f0 = layer.stats().frames_drawn;
    web::sleep_ms(1000.0).await;
    let f1 = layer.stats().frames_drawn;
    report.check("animation eased: idle again after the animation (0 frames in 1 s, the plot's clock paused)", verdict(f1 == f0 && clock_paused, format!("{} frames, clock paused {clock_paused}", f1 - f0)));

    // 3. A second notch mid-way: the end is the accumulated target.
    if let Some((layer, shared)) = stage.show(model(eased), Some(PlotController::new())).await {
        layer.handle_input(&wheel(-120.0));
        let t0 = shared.read(|m| m.animation_time()).unwrap_or(0.0);
        wait_for(2.0, || shared.read(|m| m.animation_time()).is_some_and(|t| t - t0 >= 0.12)).await;
        let mid = x(&shared);
        layer.handle_input(&wheel(-120.0));
        let seen = follow(&layer, &shared, 3.0).await;
        let end = *seen.last().unwrap_or(&mid);
        report.check(
            "animation eased: a notch mid-way retargets and ends at the accumulated target",
            verdict(!eq(mid, one) && !eq(mid, start) && eq(end, two), format!("mid {mid:?}; end {end:?}; two notches without animation {two:?}")),
        );
    }

    // 4. The page's clock: paused holds, seek = the state machine = playing.
    clock_checks(report).await;
    // Two canvases of one model on their own clocks.
    two_view_checks(report).await;
    // The demo page itself.
    page_checks(report).await;

    // 5. A data transition ends at the still drawing of the new data.
    let data = PlotAnimationOptions { data_transitions: Some(EASED), ..Default::default() };
    if let Some((layer, shared)) = stage.show(bars(&[2.0, 5.0, 3.0], data), None).await {
        let before = shared.read(|m| (m.axes[0].common().actual_maximum(), m.axes[1].common().actual_maximum()));
        shared.update(|m| {
            if let Some(s) = m.series.get_as_mut::<BarSeries>(0) {
                s.items = [6.0, 1.0, 9.0, 4.0].iter().map(|&v| BarItem::new(v)).collect();
            }
        });
        shared.invalidate_plot(true);
        let mut moving = 0;
        let mut ranges = Vec::new();
        let until = web::now_ms() + 3000.0;
        while web::now_ms() < until {
            next_frame(&layer).await;
            ranges.push(shared.read(|m| m.axes[0].common().actual_maximum()));
            if layer.is_animating() {
                moving += 1;
            } else {
                break;
            }
        }
        let after = drawing(&shared);
        let still = still_drawing(bars(&[6.0, 1.0, 9.0, 4.0], PlotAnimationOptions::none()));
        report.check(
            "animation data: bars transition over several frames, their value axis easing with them",
            verdict(moving >= 3 && ranges.windows(2).any(|w| w[0] != w[1]), format!("{moving} animated frames; value axis maximum {before:?} -> {:?}", ranges.last())),
        );
        report.check("animation data: the transition ends at exactly the still drawing of the new data", verdict(after == still, format!("{} draw calls, still {}", after.len(), still.len())));
    }

    // 5b. An export in the middle of a data transition: the final state; the live transition runs on as planned.
    let data = PlotAnimationOptions { data_transitions: Some(SLOW), ..Default::default() };
    if let Some((layer, shared)) = stage.show(model(data), None).await {
        let double = |m: &mut PlotModel| {
            if let Some(s) = m.series.get_as_mut::<LineSeries>(0) {
                s.points.iter_mut().for_each(|p| p.y *= 2.0);
            }
        };
        shared.update(double);
        shared.invalidate_plot(true);
        next_frame(&layer).await;
        let t0 = shared.read(|m| m.animation_time()).unwrap_or(0.0);
        wait_for(2.0, || shared.read(|m| m.animation_time()).is_some_and(|t| t - t0 >= 0.2)).await;
        let before = x(&shared);
        let mid_y = shared.read(|m| (m.axes[1].common().actual_minimum(), m.axes[1].common().actual_maximum()));
        let exported = export_svg(&layer, &SvgExporter::new(0.0, 0.0));
        let animating_after = layer.is_animating();
        let mut still = model(PlotAnimationOptions::none());
        double(&mut still);
        let area = layer.client_area();
        let expected = SvgExporter::new(area.width, area.height).export_to_string(&mut still);
        let same = exported.as_ref().is_ok_and(|doc| *doc == expected);
        let first_difference = exported.as_ref().ok().and_then(|doc| doc.lines().zip(expected.lines()).find(|(l, r)| l != r)).map(|(l, r)| format!("; first difference: {l} / {r}")).unwrap_or_default();
        let mut ys = vec![mid_y];
        let until = web::now_ms() + 3000.0;
        while web::now_ms() < until && layer.is_animating() {
            next_frame(&layer).await;
            ys.push(shared.read(|m| (m.axes[1].common().actual_minimum(), m.axes[1].common().actual_maximum())));
        }
        let t_end = shared.read(|m| m.animation_time()).unwrap_or(f64::NAN);
        let on_time = t_end - t0 <= SLOW.duration + 0.1;
        let moved_on = ys.windows(2).filter(|w| w[0] != w[1]).count();
        let after = drawing(&shared);
        let mut fin = model(PlotAnimationOptions::none());
        double(&mut fin);
        let end_still = after == still_drawing(fin);
        report.check(
            "animation export: an SVG export mid-transition shows the final state; the live transition goes on and ends as planned",
            verdict(
                same && animating_after && on_time && moved_on >= 2 && end_still && x(&shared) == before,
                format!(
                    "export = the still plot's SVG {same} ({} / {} bytes); animating after it {animating_after}; {moved_on} y-range changes after it; ended {:.3} s after the start (curve {} s); end = still drawing {end_still}{first_difference}",
                    exported.as_ref().map_or(0, |d| d.len()),
                    expected.len(),
                    t_end - t0,
                    SLOW.duration
                ),
            ),
        );
    }

    // 6. The entrance ends at the still drawing.
    let entrance = PlotAnimationOptions { entrance: Some(EntranceOptions { duration: 0.5, easing: EasingKind::CubicOut, stagger: 0.1 }), ..Default::default() };
    if let Some((layer, shared)) = stage.show(model(entrance), None).await {
        let animating_at_first = layer.is_animating();
        let built0 = layer.stats().scenes_built;
        let seen = wait_for(4.0, || !layer.is_animating()).await;
        let built = layer.stats().scenes_built - built0;
        let after = drawing(&shared);
        let still = still_drawing(model(PlotAnimationOptions::none()));
        report.check("animation entrance: the first show draws on over several frames", verdict(animating_at_first && seen && built >= 3, format!("animating at the first frame {animating_at_first}; {built} scenes built")));
        report.check("animation entrance: it ends at exactly the still drawing", verdict(after == still, format!("{} draw calls, still {}", after.len(), still.len())));
    }
}

/// The page-clock checks (a plot whose canvas has the application's clock).
async fn clock_checks(report: &mut Report) {
    let clock = CanvasClock::new();
    let shared = SharedPlotModel::new(model(PlotAnimationOptions { eased_view: Some(SLOW), ..Default::default() }));
    CLOCK_LAYER.with(|l| *l.borrow_mut() = None);
    CLOCK_PLOT.with(|c| *c.borrow_mut() = Some((shared.clone(), clock.clone())));
    *CLOCK_SHOWN.write() += 1;
    let ready = wait_for(8.0, || CLOCK_LAYER.with(|l| l.borrow().as_ref().is_some_and(|l| l.stats().frames_drawn > 3))).await;
    let Some(layer) = CLOCK_LAYER.with(|l| l.borrow().clone()).filter(|_| ready) else {
        report.check("animation clock: the plot on the page's clock shows", Err("no frames".to_string()));
        return;
    };
    clock.pause();
    web::sleep_ms(100.0).await;
    let from = x(&shared);
    layer.handle_input(&wheel(-240.0));
    let start = shared.read(|m| m.animation_time()).unwrap_or(0.0);
    let target = shared.read(|m| m.axis_animation_target(0));
    let f0 = layer.stats().frames_drawn;
    web::sleep_ms(400.0).await;
    let held = x(&shared);
    let frames = layer.stats().frames_drawn - f0;
    report.check(
        "animation clock: a paused clock holds the state (the wheel's animation waits)",
        verdict(held == from && layer.is_animating() && target.is_some() && frames <= 2, format!("shown {held:?} (from {from:?}), target {target:?}, {frames} frames in 400 ms")),
    );
    let Some(target) = target else { return };
    let expected = |t: f64| interpolate_range(from, target, SLOW.eased(start, t), false);
    let mut seek_ok = Vec::new();
    for dt in [0.3, 0.1, 0.45, 0.2, 0.0] {
        clock.seek(start + dt);
        wait_for(2.0, || shared.read(|m| m.animation_time()) == Some(start + dt)).await;
        web::sleep_ms(30.0).await;
        let shown = x(&shared);
        seek_ok.push((dt, eq(shown, expected(start + dt)), shown));
    }
    report.check(
        "animation clock: a seek to t shows the state machine's range for t (forward and back)",
        verdict(seek_ok.iter().all(|s| s.1), format!("{:?}", seek_ok.iter().map(|s| (s.0, s.1)).collect::<Vec<_>>())),
    );
    // Play from the start: every frame shows the range for its time.
    clock.seek(start);
    clock.resume();
    let mut played = Vec::new();
    let until = web::now_ms() + 3000.0;
    while web::now_ms() < until {
        next_frame(&layer).await;
        if let Some(t) = shared.read(|m| m.animation_time()) {
            played.push((t, x(&shared)));
            if t > start + 0.25 {
                break;
            }
        }
    }
    let inside: Vec<&(f64, (f64, f64))> = played.iter().filter(|(t, _)| *t > start && *t < start + SLOW.duration).collect();
    let all_match = inside.iter().all(|(t, r)| eq(*r, expected(*t)));
    // Seek back to a time that was played: exactly what playing showed.
    clock.pause();
    let probe = inside.last().map(|p| **p);
    let mut exact = false;
    let mut sought = None;
    if let Some((t, r)) = probe {
        clock.seek(start + 0.02);
        wait_for(2.0, || shared.read(|m| m.animation_time()) == Some(start + 0.02)).await;
        clock.seek(t);
        let reached = wait_for(2.0, || shared.read(|m| m.animation_time()) == Some(t)).await;
        web::sleep_ms(30.0).await;
        let shown = x(&shared);
        exact = shown == r;
        sought = Some((reached, shared.read(|m| m.animation_time()), shown));
    }
    report.check(
        "animation clock: playing shows the state machine's range at every frame, and a seek back shows EXACTLY what playing showed",
        verdict(
            inside.len() >= 3 && all_match && exact,
            format!("{} frames inside the animation, all match {all_match}; seek to a played time exact {exact} (played {probe:?}; after the seek: time reached, time, shown {sought:?})", inside.len()),
        ),
    );
    clock.resume();
    wait_for(3.0, || !layer.is_animating()).await;
    next_frame(&layer).await;
    let end = x(&shared);
    report.check(
        "animation clock: it ends at the target, and the plot never pauses the application's clock",
        verdict(eq(end, target) && !clock.is_paused(), format!("end {end:?}, target {target:?}, clock paused {}", clock.is_paused())),
    );
    *CLOCK_SHOWN.write() = 0;
    CLOCK_PLOT.with(|c| *c.borrow_mut() = None);
}

/// Two canvases of one model (A on a page clock that keeps running, B on the plot canvas's own clock): a wheel on B
/// eases on B's clock and A shows the same frames; then a wheel on A eases on A's clock and B shows it; both end
/// exactly at the target, and B's own clock idles again afterwards.
async fn two_view_checks(report: &mut Report) {
    let clock = CanvasClock::new();
    let shared = SharedPlotModel::new(model(PlotAnimationOptions { eased_view: Some(EASED), ..Default::default() }));
    TWO_LAYERS.with(|l| *l.borrow_mut() = [None, None]);
    TWO_PLOT.with(|c| *c.borrow_mut() = Some((shared.clone(), clock.clone())));
    *TWO_SHOWN.write() += 1;
    let layers = || TWO_LAYERS.with(|l| l.borrow().clone());
    let ready = wait_for(8.0, || {
        let [a, b] = layers();
        a.is_some_and(|a| a.stats().frames_drawn > 3) && b.is_some_and(|b| b.stats().frames_drawn > 0)
    })
    .await;
    let [Some(a), Some(b)] = layers() else {
        report.check("animation two views: both canvases draw", Err("no frames".to_string()));
        *TWO_SHOWN.write() = 0;
        return;
    };
    if !ready {
        report.check("animation two views: both canvases draw", Err("no frames".to_string()));
        *TWO_SHOWN.write() = 0;
        return;
    }
    // Let A's clock run ahead of B's.
    web::sleep_ms(1200.0).await;
    let b_clock = b.driven_clock();
    let run = |acted: &PlotLayer, other: &PlotLayer| {
        let acted = acted.clone();
        let other = other.clone();
        let shared = shared.clone();
        async move {
            let from = x(&shared);
            let other_built = other.stats().scenes_built;
            acted.handle_input(&wheel(-120.0));
            let target = shared.read(|m| m.axis_animation_target(0));
            let drives = shared.read(|m| m.animation_clock_driver()) == Some(acted.animation_view_id());
            let seen = follow(&acted, &shared, 3.0).await;
            let end = *seen.last().unwrap_or(&from);
            let between = seen.iter().filter(|r| !eq(**r, from) && target.is_some_and(|t| !eq(**r, t))).count();
            let other_scenes = other.stats().scenes_built - other_built;
            (drives, between, target.is_some_and(|t| eq(end, t)), other_scenes, format!("{} ranges shown, {between} between; end {end:?}, target {target:?}; the other canvas built {other_scenes} scenes", seen.len()))
        }
    };
    let (drives, between, at_target, other_scenes, detail) = run(&b, &a).await;
    report.check(
        "animation two views: a wheel on canvas B (its own clock, behind A's) eases on B's clock and A shows it too",
        verdict(drives && between >= 3 && at_target && other_scenes >= 3, format!("B drives the model's clock {drives}; {detail}")),
    );
    let (drives, between, at_target, other_scenes, detail) = run(&a, &b).await;
    report.check(
        "animation two views: a wheel on canvas A (the page's clock) eases on A's clock and B shows it too",
        verdict(drives && between >= 3 && at_target && other_scenes >= 3, format!("A drives the model's clock {drives}; {detail}")),
    );
    wait_for(2.0, || b_clock.as_ref().is_some_and(|c| c.is_paused())).await;
    let f0 = b.stats().frames_drawn;
    web::sleep_ms(700.0).await;
    let f1 = b.stats().frames_drawn;
    report.check(
        "animation two views: canvas B's own clock idles again afterwards (0 frames)",
        verdict(f1 == f0 && b_clock.as_ref().is_some_and(|c| c.is_paused()), format!("{} frames in 700 ms; B's clock paused {:?}", f1 - f0, b_clock.as_ref().map(|c| c.is_paused()))),
    );
    *TWO_SHOWN.write() = 0;
    TWO_PLOT.with(|c| *c.borrow_mut() = None);
    TWO_LAYERS.with(|l| *l.borrow_mut() = [None, None]);
    web::sleep_ms(50.0).await;
}

/// The animation page: its four plots draw; "New data" animates the three plots on their own clocks, which idle again.
async fn page_checks(report: &mut Report) {
    *PAGE_SHOWN.write() = true;
    let ready = wait_for(10.0, || shown_handles().is_some_and(|h| h.layers.borrow().iter().all(|l| l.as_ref().is_some_and(|l| l.stats().frames_drawn > 0)))).await;
    let Some(h) = shown_handles().filter(|_| ready) else {
        report.check("animation page: its four plots draw", Err("no frames".to_string()));
        *PAGE_SHOWN.write() = false;
        return;
    };
    // Its own entrances first.
    wait_for(6.0, || h.models[..3].iter().all(|m| !m.read(|m| m.is_animating()))).await;
    let errors: Vec<Option<String>> = h.layers.borrow().iter().map(|l| l.as_ref().and_then(|l| l.last_plot_error())).collect();
    report.check("animation page: its four plots draw without a plot error", verdict(errors.iter().all(|e| e.is_none()), format!("{errors:?}")));
    let clicked = web::element("anim-new-data").and_then(|e| wasm_bindgen::JsCast::dyn_into::<web_sys::HtmlElement>(e).ok()).map(|e| e.click()).is_some();
    let started = wait_for(2.0, || h.models[..3].iter().any(|m| m.read(|m| m.is_animating()))).await;
    let ended = wait_for(6.0, || h.models[..3].iter().all(|m| !m.read(|m| m.is_animating()))).await;
    web::sleep_ms(100.0).await;
    let frames = |h: &crate::pages::animation::AnimationHandles| h.layers.borrow().iter().take(3).map(|l| l.as_ref().map_or(0, |l| l.stats().frames_drawn)).collect::<Vec<_>>();
    let f0 = frames(&h);
    web::sleep_ms(700.0).await;
    let f1 = frames(&h);
    report.check(
        "animation page: New data transitions the plots on their own clocks, which idle again afterwards",
        verdict(clicked && started && ended && f0 == f1, format!("clicked {clicked}, animated {started}, ended {ended}, frames {f0:?} -> {f1:?}")),
    );
    *PAGE_SHOWN.write() = false;
    web::sleep_ms(50.0).await;
}
