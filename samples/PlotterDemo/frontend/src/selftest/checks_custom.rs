//! Group "custom": the custom-elements page's series, axis and annotation (custom/, written against the public
//! traits) - drawn into a recording context (what they draw, the automatic colour, the square-root transform, the
//! legend symbol), then on a canvas with the controller: the tracker on a lollipop, the hit test of each element and
//! selection by it, a pan, a wheel zoom and a reset of the custom axis (the trait's default pan and zoom, through
//! its own transform).

use codebrix_plotter::rendering::{DrawCall, RecordingRenderContext};
use codebrix_plotter::{ElementRef, PlotController, PlotModel, PlotterRect, ScreenPoint, SharedPlotModel, DEFAULT_COLORS};
use codebrix_webgpu::{CanvasInput, ModifierKeys, PointerButton};

use super::checks_interaction::{down, moved, rebuilt, up};
use super::{verdict, wait_for, Report, Stage};
use crate::custom::{custom_model, hit_under, select_hit, BracketAnnotation, LollipopSeries, BRACKET, REQUESTS};

const NONE: ModifierKeys = ModifierKeys::NONE;

/// The y axis' range, and its width in square-root space.
fn y_range(model: &SharedPlotModel) -> (f64, f64, f64) {
    model.read(|m| {
        let c = m.axes[1].common();
        (c.actual_minimum(), c.actual_maximum(), c.actual_maximum().sqrt() - c.actual_minimum().max(0.0).sqrt())
    })
}

/// The screen point of a data point on the model's two axes.
fn screen(m: &PlotModel, x: f64, y: f64) -> ScreenPoint {
    m.axes[0].transform_xy(x, y, &m.axes[1])
}

/// Runs the group.
pub async fn run(report: &mut Report, mut stage: Stage) {
    recorded(report);
    let Some((layer, model)) = stage.show(custom_model(), Some(PlotController::new())).await else {
        report.check("custom: the plot is drawn on a canvas", Err("no frame was drawn within 8 s (is WebGPU available?)".to_string()));
        return;
    };
    let stats = layer.stats();
    let (scene, _) = layer.scene_stats();
    report.check(
        "custom: the plot is drawn on a canvas",
        verdict(layer.last_plot_error().is_none() && stats.frames_drawn >= 1 && scene.texts > 0 && scene.fills > 0, format!("frames {}, {} texts, {} fills, {} strokes; plot error {:?}", stats.frames_drawn, scene.texts, scene.fills, scene.sharp_strokes + scene.strokes, layer.last_plot_error())),
    );

    // The tracker on the head of the April lollipop (item 3): the series' own tracker text with its item's label.
    let (apr_x, apr_v) = (4.0, REQUESTS[3].1);
    let head = model.read(|m| screen(m, apr_x, apr_v));
    layer.handle_input(&moved(head.x + 1.0, head.y, false, NONE));
    layer.handle_input(&moved(head.x, head.y, false, NONE));
    let tracked = wait_for(2.0, || layer.tracker().is_some()).await;
    let tracker = layer.tracker();
    let text = tracker.as_ref().map(|t| t.text.clone()).unwrap_or_default();
    report.check(
        "custom: hovering a lollipop shows its own tracker text",
        verdict(tracked && tracker.as_ref().is_some_and(|t| t.series == Some(0) && t.item == Some(3)) && text.contains("requests") && text.contains("Apr") && text.contains("1650"), format!("tracker {:?}", tracker.as_ref().map(|t| (t.series, t.item, t.text.clone())))),
    );
    layer.pointer_left();

    // The hit tests: the lollipop head, the bracket's bar, an empty spot; selecting through the hit.
    let (x0, x1, by, text) = BRACKET;
    let (bar, empty) = model.read(|m| (screen(m, (x0 + x1) / 2.0, by), screen(m, 10.5, 9000.0)));
    let (hit_head, head_words) = model.read(|m| hit_under(m, head));
    report.check("custom: the lollipop series answers the hit test (item 3)", verdict(hit_head.is_some_and(|h| h.element == ElementRef::Series(0) && h.item == Some(3)), format!("{hit_head:?} = {head_words}")));
    let (hit_bar, bar_words) = model.read(|m| hit_under(m, bar));
    report.check("custom: the bracket annotation answers the hit test", verdict(hit_bar.is_some_and(|h| h.element == ElementRef::Annotation(0)) && bar_words.contains(text), format!("{hit_bar:?} = {bar_words}")));
    let (hit_empty, empty_words) = model.read(|m| hit_under(m, empty));
    report.check("custom: an empty spot answers no hit", verdict(hit_empty.is_none(), format!("{hit_empty:?} = {empty_words}")));
    let scenes = layer.stats().scenes_built;
    model.update(|m| select_hit(m, hit_head));
    model.invalidate_plot(false);
    let redrawn = rebuilt(&layer, scenes).await;
    let selected = model.read(|m| m.series[0].common().is_item_selected(3) && !m.series[0].common().is_item_selected(2));
    model.update(|m| m.clear_selection());
    model.invalidate_plot(false);
    report.check("custom: a hit selects the lollipop item (drawn in the selection colour)", verdict(selected && redrawn, format!("item 3 selected {selected}, scene rebuilt {redrawn}")));

    // A vertical drag pans the square-root axis: the range moves, its width in square-root space stays.
    let start = y_range(&model);
    let area = layer.client_area();
    let (cx, cy) = (area.left + area.width / 2.0, area.top + area.height / 2.0);
    let scenes = layer.stats().scenes_built;
    layer.handle_input(&down(cx, cy, PointerButton::Primary, 1, NONE));
    for i in 1..=4 {
        layer.handle_input(&moved(cx, cy + 15.0 * i as f64, true, NONE));
    }
    layer.handle_input(&up(cx, cy + 60.0, PointerButton::Primary));
    rebuilt(&layer, scenes).await;
    let panned = y_range(&model);
    let round_trip = model.read(|m| {
        let a = &m.axes[1];
        (a.transform(a.inverse_transform(cy)) - cy).abs()
    });
    report.check(
        "custom: a drag pans the square-root axis in its own space",
        verdict(panned.1 > start.1 && (panned.2 - start.2).abs() < 1e-6 * start.2 && round_trip < 1e-6, format!("y {:.1}..{:.1} -> {:.1}..{:.1}; sqrt width {:.6} -> {:.6}; transform round trip {round_trip:.2e}", start.0, start.1, panned.0, panned.1, start.2, panned.2)),
    );

    // The wheel zooms in about the pointer: the value under it stays there.
    let at = ScreenPoint::new(cx, cy - 40.0);
    let before = model.read(|m| m.axes[1].inverse_transform(at.y));
    let scenes = layer.stats().scenes_built;
    let handled = layer.handle_input(&CanvasInput::Wheel { delta_x: 0.0, delta_y: -100.0, x: at.x, y: at.y, modifiers: NONE });
    rebuilt(&layer, scenes).await;
    let zoomed = y_range(&model);
    let after = model.read(|m| m.axes[1].inverse_transform(at.y));
    report.check(
        "custom: the wheel zooms the square-root axis about the pointer",
        verdict(handled && zoomed.2 < panned.2 && (after - before).abs() < 1e-6 * before.abs().max(1.0), format!("sqrt width {:.4} -> {:.4}; value under the pointer {before:.3} -> {after:.3}", panned.2, zoomed.2)),
    );

    // A double-click resets the custom axis.
    let scenes = layer.stats().scenes_built;
    layer.handle_input(&down(cx, cy, PointerButton::Primary, 1, NONE));
    layer.handle_input(&up(cx, cy, PointerButton::Primary));
    layer.handle_input(&down(cx, cy, PointerButton::Primary, 2, NONE));
    layer.handle_input(&up(cx, cy, PointerButton::Primary));
    rebuilt(&layer, scenes).await;
    let reset = y_range(&model);
    report.check("custom: a double-click resets the square-root axis", verdict((reset.0 - start.0).abs() < 1e-9 && (reset.1 - start.1).abs() < 1e-6, format!("y {:.3}..{:.3}, start {:.3}..{:.3}", reset.0, reset.1, start.0, start.1)));
}

/// The model drawn into a recording context at 800 x 500 (no GPU): what the custom elements drew.
fn recorded(report: &mut Report) {
    let mut m = custom_model();
    m.update(true);
    let mut rc = RecordingRenderContext::new();
    m.render(&mut rc, PlotterRect::new(0.0, 0.0, 800.0, 500.0));
    let texts: Vec<String> = rc.texts().iter().map(|t| t.to_string()).collect();
    let color = m.series.get_as::<LollipopSeries>(0).map(|s| s.actual_color());
    let heads = rc.calls.iter().filter_map(|c| match c {
        DrawCall::Ellipses { extents, .. } => Some(extents.len()),
        _ => None,
    }).sum::<usize>();
    let legend_symbol = rc.calls.iter().any(|c| matches!(c, DrawCall::Ellipse { .. }));
    let bracket = m.annotations.get_as::<BracketAnnotation>(0).is_some();
    let error = m.get_last_plot_error();
    report.check(
        "custom: recorded drawing of the lollipops, the bracket and the legend symbol",
        verdict(
            error.is_none() && heads == REQUESTS.len() && legend_symbol && bracket && texts.iter().any(|t| t == BRACKET.3) && texts.iter().any(|t| t == "requests") && texts.iter().any(|t| t == "Requests (square-root scale)") && color == Some(DEFAULT_COLORS[0]),
            format!("error {error:?}; {heads} heads; legend symbol {legend_symbol}; automatic colour {color:?}; texts {} (bracket text {})", texts.len(), texts.iter().any(|t| t == BRACKET.3)),
        ),
    );
    // The square-root axis: 2 500 lies half-way between 0 and 10 000; 70 x^2 is a straight line on it.
    let a = &m.axes[1];
    let half = (a.transform(2500.0) - a.transform(0.0)) / (a.transform(10_000.0) - a.transform(0.0));
    let p = |x: f64| screen(&m, x, 70.0 * x * x);
    let (p1, p2, p3) = (p(2.0), p(6.0), p(12.0));
    let slope = |a: ScreenPoint, b: ScreenPoint| (b.y - a.y) / (b.x - a.x);
    let straight = (slope(p1, p2) - slope(p2, p3)).abs();
    report.check("custom: the square-root axis transform", verdict((half - 0.5).abs() < 1e-9 && straight < 1e-9, format!("2500 at {half:.12} of 0..10000; slope difference of 70x² {straight:.2e}")));
}
