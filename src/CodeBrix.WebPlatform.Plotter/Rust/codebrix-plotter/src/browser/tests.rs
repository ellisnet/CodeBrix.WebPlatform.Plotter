//! Host tests of the view: when the layer builds its scenes, what it claims, and how canvas
//! input reaches the controller (the controller's own arithmetic is tested in `controller`).

use std::cell::RefCell;
use std::rc::Rc;

use codebrix_webgpu::{CanvasInput, CanvasRenderer, ModifierKeys, PointerButton, PointerButtons, PointerKind};
use codebrix_webgpu_animation::text::FontRegistry;

use super::input_bridge::key_of_code;
use super::*;
use crate::axes::{AxisPosition, LinearAxis};
use crate::series::LineSeries;
use crate::{CursorType, DataPoint, PlotController, PlotModel, PlotterColors, PlotterKey, PlotterRect, SharedPlotModel, TrackerHitResult};

fn fonts() -> FontRegistry {
    let fonts = FontRegistry::new();
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../../tests/CodeBrix.WebPlatform.Plotter.Tests/Fonts/Roboto/Roboto.ttf");
    if let Ok(bytes) = std::fs::read(path) {
        fonts.register_font(bytes, Some("Roboto")).unwrap();
    } else {
        println!("NOTE: no test font beside the crate; text is not drawn ({path})");
    }
    fonts
}

fn model() -> SharedPlotModel {
    let mut m = PlotModel { title: "Interaction".into(), background: PlotterColors::WHITE, ..Default::default() };
    m.axes.push(LinearAxis::new(AxisPosition::Bottom));
    m.axes.push(LinearAxis::new(AxisPosition::Left));
    m.series.push(LineSeries::from_points((0..=100).map(|i| DataPoint::new(i as f64 * 0.1, (i as f64 * 0.1).sin()))));
    SharedPlotModel::new(m)
}

fn x_range(model: &SharedPlotModel) -> (f64, f64) {
    model.read(|m| (m.axes[0].common().actual_minimum(), m.axes[0].common().actual_maximum()))
}

fn down(x: f64, y: f64, button: PointerButton, kind: PointerKind, id: i32, taps: u32, modifiers: ModifierKeys) -> CanvasInput {
    CanvasInput::PointerDown { x, y, pointer_id: id, button, buttons: PointerButtons::PRIMARY, kind, modifiers, tap_count: taps }
}

fn moved(x: f64, y: f64, pressed: bool, kind: PointerKind, id: i32) -> CanvasInput {
    let buttons = if pressed { PointerButtons::PRIMARY } else { PointerButtons::NONE };
    CanvasInput::PointerMove { x, y, dx: 0.0, dy: 0.0, pressed, pointer_id: id, buttons, kind, modifiers: ModifierKeys::NONE, movement_x: 0.0, movement_y: 0.0, pointer_locked: false }
}

fn up(x: f64, y: f64, kind: PointerKind, id: i32) -> CanvasInput {
    CanvasInput::PointerUp { x, y, pointer_id: id, button: PointerButton::Primary, buttons: PointerButtons::NONE, kind, modifiers: ModifierKeys::NONE, cancelled: false }
}

fn wheel(x: f64, y: f64, delta_y: f64, modifiers: ModifierKeys) -> CanvasInput {
    CanvasInput::Wheel { delta_x: 0.0, delta_y, x, y, modifiers }
}

fn key(code: &str, key: &str) -> CanvasInput {
    CanvasInput::KeyDown { key: key.to_string(), code: code.to_string(), repeat: false, modifiers: ModifierKeys::NONE }
}

const CTRL: ModifierKeys = ModifierKeys { ctrl: true, shift: false, alt: false, meta: false };

fn interactive_layer() -> (PlotLayer, SharedPlotModel) {
    let model = model();
    let layer = PlotLayer::interactive(model.clone(), fonts(), PlotController::new());
    assert!(layer.build_scenes(800.0, 500.0, 1.0));
    (layer, model)
}

#[test]
fn the_layer_builds_its_scene_once_until_something_changes() {
    let model = model();
    let layer = PlotLayer::new(model.clone(), fonts());
    assert_eq!(layer.stats().scenes_built, 0);
    layer.build_scenes(800.0, 500.0, 1.0);
    layer.build_scenes(800.0, 500.0, 1.0);
    layer.build_scenes(800.0, 500.0, 1.0);
    assert_eq!(layer.stats().scenes_built, 1, "kept while nothing changes");
    assert!(layer.scene_stats().0.fills > 0, "the background and more");
    model.invalidate_plot(false);
    layer.build_scenes(800.0, 500.0, 1.0);
    assert_eq!(layer.stats().scenes_built, 2, "after an invalidation");
    layer.build_scenes(640.0, 500.0, 1.0);
    assert_eq!(layer.stats().scenes_built, 3, "after a resize");
    layer.build_scenes(640.0, 500.0, 2.0);
    assert_eq!(layer.stats().scenes_built, 4, "after a new pixel ratio");
    layer.invalidate();
    layer.build_scenes(640.0, 500.0, 2.0);
    assert_eq!(layer.stats().scenes_built, 5, "after invalidate()");
    assert_eq!(layer.client_area(), PlotterRect::new(0.0, 0.0, 640.0, 500.0));
    if fonts().count() > 0 {
        assert_eq!(layer.last_plot_error(), None);
    }
}

#[test]
fn a_still_plot_claims_nothing_and_handles_nothing() {
    let model = model();
    let mut layer = PlotLayer::new(model.clone(), fonts());
    layer.build_scenes(800.0, 500.0, 1.0);
    assert!(!layer.claims_wheel(400.0, 250.0, ModifierKeys::NONE), "the page keeps its wheel");
    assert!(!layer.claims_key("ArrowLeft", ModifierKeys::NONE));
    assert!(!layer.handle_input(&wheel(400.0, 250.0, -100.0, ModifierKeys::NONE)));
    assert!(!layer.has_right_button_binding());
}

#[test]
fn the_wheel_is_claimed_only_over_the_plot_and_zooms_there() {
    let (mut layer, model) = interactive_layer();
    let area = layer.client_area();
    assert!(layer.claims_wheel(400.0, 250.0, ModifierKeys::NONE));
    assert!(layer.claims_wheel(400.0, 250.0, CTRL), "Ctrl + wheel is the fine zoom");
    assert!(!layer.claims_wheel(area.right() + 10.0, 250.0, ModifierKeys::NONE), "outside the plot the page scrolls");
    let before = x_range(&model);
    assert!(layer.handle_input(&wheel(400.0, 250.0, -100.0, ModifierKeys::NONE)), "a turn away from the visitor zooms in");
    let after = x_range(&model);
    assert!(after.1 - after.0 < before.1 - before.0, "{before:?} -> {after:?}");
    assert!(model.is_invalidated(), "the controller invalidated the plot");
    layer.set_leave_wheel_to_page(true);
    assert!(!layer.claims_wheel(400.0, 250.0, ModifierKeys::NONE), "left to the page");
    assert!(layer.claims_wheel(400.0, 250.0, CTRL), "Ctrl + wheel still zooms");
    assert!(!layer.handle_input(&wheel(400.0, 250.0, -100.0, ModifierKeys::NONE)));
}

#[test]
fn a_left_drag_pans_and_a_double_click_resets() {
    let (layer, model) = interactive_layer();
    let start = x_range(&model);
    layer.handle_input(&down(400.0, 250.0, PointerButton::Primary, PointerKind::Mouse, 1, 1, ModifierKeys::NONE));
    layer.handle_input(&moved(300.0, 250.0, true, PointerKind::Mouse, 1));
    layer.handle_input(&up(300.0, 250.0, PointerKind::Mouse, 1));
    let panned = x_range(&model);
    assert!(panned.0 > start.0 + 1e-9 && panned.1 > start.1 + 1e-9, "dragging left moves the range right: {start:?} -> {panned:?}");
    assert!(((panned.1 - panned.0) - (start.1 - start.0)).abs() < 1e-9, "a pan keeps the span");
    layer.build_scenes(800.0, 500.0, 1.0);
    layer.handle_input(&down(400.0, 250.0, PointerButton::Primary, PointerKind::Mouse, 1, 1, ModifierKeys::NONE));
    layer.handle_input(&up(400.0, 250.0, PointerKind::Mouse, 1));
    layer.handle_input(&down(400.0, 250.0, PointerButton::Primary, PointerKind::Mouse, 1, 2, ModifierKeys::NONE));
    layer.handle_input(&up(400.0, 250.0, PointerKind::Mouse, 1));
    layer.build_scenes(800.0, 500.0, 1.0);
    let reset = x_range(&model);
    assert!((reset.0 - start.0).abs() < 1e-9 && (reset.1 - start.1).abs() < 1e-9, "{start:?} -> {reset:?}");
}

#[test]
fn a_press_outside_the_plot_area_of_a_small_plot_is_not_the_plots() {
    let model = model();
    let layer = PlotLayer::interactive(model.clone(), fonts(), PlotController::new());
    layer.set_area(Some(PlotterRect::new(400.0, 0.0, 400.0, 300.0)));
    layer.build_scenes(800.0, 600.0, 1.0);
    let before = x_range(&model);
    assert!(!layer.handle_input(&down(100.0, 100.0, PointerButton::Primary, PointerKind::Mouse, 1, 1, ModifierKeys::NONE)));
    layer.handle_input(&moved(50.0, 100.0, true, PointerKind::Mouse, 1));
    layer.handle_input(&up(50.0, 100.0, PointerKind::Mouse, 1));
    assert_eq!(x_range(&model), before);
    let mut handle = layer.clone();
    assert!(!handle.claims_key("ArrowLeft", ModifierKeys::NONE), "the last press was elsewhere: the keys are not the plot's");
    layer.handle_input(&down(600.0, 150.0, PointerButton::Primary, PointerKind::Mouse, 1, 1, ModifierKeys::NONE));
    layer.handle_input(&up(600.0, 150.0, PointerKind::Mouse, 1));
    assert!(handle.claims_key("ArrowLeft", ModifierKeys::NONE), "after a press on the plot they are");
}

#[test]
fn bound_keys_are_claimed_and_act() {
    let (mut layer, model) = interactive_layer();
    assert!(layer.claims_key("ArrowLeft", ModifierKeys::NONE));
    assert!(layer.claims_key("KeyA", ModifierKeys::NONE), "A resets");
    assert!(layer.claims_key("Home", ModifierKeys::NONE));
    assert!(!layer.claims_key("KeyQ", ModifierKeys::NONE), "unbound: the page keeps it");
    assert!(!layer.claims_key("PageDown", ModifierKeys::NONE), "the web table leaves PageDown to the page");
    let before = x_range(&model);
    assert!(layer.handle_input(&key("ArrowLeft", "ArrowLeft")));
    let after = x_range(&model);
    assert!(after != before, "{before:?} -> {after:?}");
    layer.build_scenes(800.0, 500.0, 1.0);
    assert!(layer.handle_input(&key("KeyA", "a")));
    layer.build_scenes(800.0, 500.0, 1.0);
    let reset = x_range(&model);
    assert!((reset.0 - before.0).abs() < 1e-9, "{before:?} -> {reset:?}");
}

#[test]
fn key_codes_map_to_the_keys_they_stand_for() {
    assert_eq!(key_of_code("KeyA", false), PlotterKey::from_web_key("a", "KeyA"));
    assert_eq!(key_of_code("ArrowUp", false), PlotterKey::Up);
    assert_eq!(key_of_code("NumpadAdd", false), PlotterKey::Add);
    assert_eq!(key_of_code("Equal", true), PlotterKey::Add);
    assert_eq!(key_of_code("Minus", false), PlotterKey::Subtract);
    assert_eq!(key_of_code("Unidentified", false), PlotterKey::Unknown);
}

#[test]
fn the_desktop_preset_binds_the_right_button() {
    let model = model();
    let web = PlotLayer::interactive(model.clone(), fonts(), PlotController::new());
    assert!(!web.has_right_button_binding(), "the web table leaves the context menu alone");
    let desktop = PlotLayer::interactive(model, fonts(), PlotController::with_desktop_bindings());
    assert!(desktop.has_right_button_binding());
    web.controller().unwrap().borrow_mut().bind_desktop_defaults();
    assert!(web.has_right_button_binding(), "rebinding the shared controller counts at once");
}

#[test]
fn touch_pointers_pan_and_pinch_and_never_reach_the_mouse_bindings() {
    let (layer, model) = interactive_layer();
    let start = x_range(&model);
    layer.handle_input(&down(400.0, 250.0, PointerButton::Primary, PointerKind::Touch, 7, 1, ModifierKeys::NONE));
    layer.handle_input(&moved(350.0, 250.0, true, PointerKind::Touch, 7));
    layer.handle_input(&moved(300.0, 250.0, true, PointerKind::Touch, 7));
    let panned = x_range(&model);
    assert!(panned.0 > start.0, "one finger pans: {start:?} -> {panned:?}");
    layer.handle_input(&down(500.0, 250.0, PointerButton::Primary, PointerKind::Touch, 8, 1, ModifierKeys::NONE));
    layer.handle_input(&moved(250.0, 250.0, true, PointerKind::Touch, 7));
    layer.handle_input(&moved(550.0, 250.0, true, PointerKind::Touch, 8));
    let pinched = x_range(&model);
    assert!(pinched.1 - pinched.0 < panned.1 - panned.0, "spreading two fingers zooms in: {panned:?} -> {pinched:?}");
    layer.handle_input(&up(250.0, 250.0, PointerKind::Touch, 7));
    layer.handle_input(&up(550.0, 250.0, PointerKind::Touch, 8));
    assert_eq!(layer.zoom_rectangle(), None);
}

#[test]
fn shift_drag_shows_the_zoom_rectangle_then_zooms() {
    let (layer, model) = interactive_layer();
    let shift = ModifierKeys { shift: true, ..ModifierKeys::NONE };
    let start = x_range(&model);
    layer.handle_input(&down(300.0, 150.0, PointerButton::Primary, PointerKind::Mouse, 1, 1, shift));
    layer.handle_input(&moved(500.0, 350.0, true, PointerKind::Mouse, 1));
    assert!(layer.zoom_rectangle().is_some(), "shown while dragging");
    assert_eq!(layer.cursor(), CursorType::ZoomRectangle);
    layer.build_scenes(800.0, 500.0, 1.0);
    assert!(layer.scene_stats().1.fills > 0, "the zoom rectangle is drawn in the overlay");
    layer.handle_input(&up(500.0, 350.0, PointerKind::Mouse, 1));
    assert_eq!(layer.zoom_rectangle(), None);
    let zoomed = x_range(&model);
    assert!(zoomed.1 - zoomed.0 < start.1 - start.0, "{start:?} -> {zoomed:?}");
    layer.build_scenes(800.0, 500.0, 1.0);
    assert!(layer.scene_stats().1.fills == 0, "the overlay is empty again");
}

#[test]
fn hovering_reports_the_tracker_to_the_application_and_leaving_hides_it() {
    let (layer, model) = interactive_layer();
    let seen: Rc<RefCell<Vec<Option<TrackerHitResult>>>> = Rc::default();
    let sink = seen.clone();
    layer.set_tracker_callback(Some(Rc::new(move |hit: Option<&TrackerHitResult>| sink.borrow_mut().push(hit.cloned()))));
    // On the data point (5, sin 5): the hover tracker snaps to it.
    let (px, py) = model.read(|m| (m.axes[0].transform(5.0), m.axes[1].transform(5f64.sin())));
    layer.handle_input(&moved(px, py, false, PointerKind::Mouse, 1));
    layer.handle_input(&moved(px + 1.0, py, false, PointerKind::Mouse, 1));
    let shown = layer.tracker();
    assert!(shown.as_ref().is_some_and(|h| (h.data_point.x - 5.0).abs() < 1e-9), "{shown:?}");
    layer.build_scenes(800.0, 500.0, 1.0);
    let overlay = layer.scene_stats().1;
    assert!(overlay.texts == 1 || fonts().count() == 0, "the tracker text is drawn in the overlay: {overlay:?}");
    layer.pointer_left();
    assert_eq!(layer.tracker(), None, "hidden when the pointer leaves");
    let seen = seen.borrow();
    assert!(seen.first().is_some_and(|h| h.is_some()), "the application saw the hit: {seen:?}");
    assert_eq!(seen.last(), Some(&None), "and the hide");
}

#[test]
fn css_cursors_follow_the_plan() {
    assert_eq!(css_cursor(CursorType::Pan), "grabbing");
    assert_eq!(css_cursor(CursorType::ZoomRectangle), "crosshair");
    assert_eq!(css_cursor(CursorType::Default), "default");
    assert_eq!(css_cursor(CursorType::ZoomHorizontal), "ew-resize");
    assert_eq!(css_cursor(CursorType::ZoomVertical), "ns-resize");
}

#[test]
fn the_default_tracker_draws_lines_a_ring_and_its_text() {
    let fonts = fonts();
    let mut rc = crate::rendering::WebGpuRenderContext::new(fonts.clone());
    rc.begin(1.0);
    let hit = TrackerHitResult { position: crate::ScreenPoint::new(790.0, 5.0), text: "X: 1\nY: 2".into(), line_extents: PlotterRect::new(0.0, 0.0, 800.0, 500.0), ..Default::default() };
    let ctx = OverlayContext { client_area: PlotterRect::new(0.0, 0.0, 800.0, 500.0), ..Default::default() };
    draw_default_tracker(&mut rc, &hit, &ctx);
    let stats = rc.stats();
    if fonts.count() > 0 {
        assert_eq!(stats.sharp_strokes, 2, "cross-hair and the box's edge: {stats:?}");
        assert_eq!(stats.texts, 1);
    } else {
        // Without the test font (the crate built from its archive copy, where no font is beside
        // it) the text measures nothing and its box has no edge: the cross-hair alone.
        println!("SKIPPED (the box and its text): the test font is not beside the crate");
        assert_eq!(stats.sharp_strokes, 1, "cross-hair: {stats:?}");
    }
}
