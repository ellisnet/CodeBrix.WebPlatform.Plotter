//! Host tests of the plot layer's text setting: coverage text (with the automatic background) by
//! default for the plot and the tracker, the setting that goes back to outlines (it builds the
//! scene again), and the model's background filled into the scene as an opaque rectangle under the
//! texts (what the renderer's automatic background finds).

use codebrix_webgpu::{CanvasInput, ModifierKeys, PointerButtons, PointerKind};
use codebrix_webgpu_animation::text::{FontRegistry, TextRendering};

use super::*;
use crate::rendering::On;
use crate::axes::{AxisPosition, LinearAxis};
use crate::series::LineSeries;
use crate::{DataPoint, PlotController, PlotModel, PlotterColor, PlotterColors, SharedPlotModel};

fn fonts() -> Option<FontRegistry> {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../../tests/CodeBrix.WebPlatform.Plotter.Tests/Fonts/Roboto/Roboto.ttf");
    let Ok(bytes) = std::fs::read(path) else {
        println!("SKIPPED: the test font is not beside the crate ({path})");
        return None;
    };
    let fonts = FontRegistry::new();
    fonts.register_font(bytes, Some("Roboto")).unwrap();
    Some(fonts)
}

fn model(background: PlotterColor) -> SharedPlotModel {
    let mut m = PlotModel { title: "Signals".into(), background, ..Default::default() };
    m.axes.push(LinearAxis::new(AxisPosition::Bottom));
    m.axes.push(LinearAxis::new(AxisPosition::Left));
    m.series.push(LineSeries::from_points((0..=100).map(|i| DataPoint::new(i as f64 * 0.1, (i as f64 * 0.1).sin()))));
    SharedPlotModel::new(m)
}

fn hover(x: f64, y: f64) -> CanvasInput {
    CanvasInput::PointerMove { x, y, dx: 0.0, dy: 0.0, pressed: false, pointer_id: 1, buttons: PointerButtons::NONE, kind: PointerKind::Mouse, modifiers: ModifierKeys::NONE, movement_x: 0.0, movement_y: 0.0, pointer_locked: false }
}

#[test]
fn the_layer_draws_coverage_text_by_default_and_one_setting_goes_back_to_outlines() {
    let Some(fonts) = fonts() else { return };
    let layer = PlotLayer::new(model(PlotterColors::WHITE), fonts);
    assert_eq!(layer.text_rendering(), TextRendering::COVERAGE);
    assert!(layer.build_scenes(800.0, 500.0, 1.0));
    let (plot, _) = layer.scene_stats();
    assert!(plot.texts > 5 && plot.coverage_texts == plot.texts, "{plot:?}");
    let (texts, _) = layer.drawn_texts();
    assert!(texts.iter().all(|d| d.rendering == TextRendering::COVERAGE && d.on == On::Fill([255, 255, 255])), "the model's background is filled into the scene, a fill under every text: {texts:?}");
    let built = layer.stats().scenes_built;
    layer.set_text_rendering(TextRendering::Outlines);
    assert_eq!(layer.text_rendering(), TextRendering::Outlines);
    assert!(layer.build_scenes(800.0, 500.0, 1.0));
    assert_eq!(layer.stats().scenes_built, built + 1, "the setting builds the scene again");
    let (outlines, _) = layer.scene_stats();
    assert_eq!((outlines.texts, outlines.coverage_texts), (plot.texts, 0), "every text, as outlines");
    layer.set_text_rendering(TextRendering::Outlines);
    layer.build_scenes(800.0, 500.0, 1.0);
    assert_eq!(layer.stats().scenes_built, built + 1, "the same setting again changes nothing");
    layer.set_text_rendering(TextRendering::COVERAGE);
    layer.build_scenes(800.0, 500.0, 2.0);
    assert_eq!(layer.scene_stats().0.coverage_texts, plot.texts, "back to coverage text, at another ratio");
}

#[test]
fn a_transparent_plot_leaves_its_texts_over_the_page_and_a_dark_model_background_lies_under_them() {
    let Some(fonts) = fonts() else { return };
    let layer = PlotLayer::new(model(PlotterColors::UNDEFINED), fonts.clone());
    layer.build_scenes(800.0, 500.0, 2.0);
    let (texts, _) = layer.drawn_texts();
    assert!(texts.iter().any(|d| d.on == On::Backdrop), "outside the plot area nothing is drawn under a text: the page: {texts:?}");
    assert!(texts.iter().all(|d| d.rendering == TextRendering::COVERAGE && d.on != On::Fill([255, 255, 255])));
    // Dark theme: light text on the dark model background, which the layer fills into its scene.
    let shared = model(PlotterColor::from_rgb(30, 30, 30));
    shared.update(|m| m.text_color = PlotterColor::from_rgb(230, 230, 230));
    let layer = PlotLayer::new(shared, fonts);
    layer.build_scenes(800.0, 500.0, 1.0);
    let (texts, _) = layer.drawn_texts();
    assert!(!texts.is_empty() && texts.iter().all(|d| d.on == On::Fill([30, 30, 30])), "{texts:?}");
}

#[test]
fn the_tracker_text_follows_the_setting() {
    let Some(fonts) = fonts() else { return };
    let shared = model(PlotterColor::from_rgb(30, 30, 30));
    let layer = PlotLayer::interactive(shared.clone(), fonts, PlotController::new());
    layer.build_scenes(800.0, 500.0, 1.0);
    let (px, py) = shared.read(|m| (m.axes[0].transform(5.0), m.axes[1].transform(5f64.sin())));
    layer.handle_input(&hover(px, py));
    layer.handle_input(&hover(px + 1.0, py));
    assert!(layer.tracker().is_some());
    layer.build_scenes(800.0, 500.0, 1.0);
    let (_, overlay) = layer.drawn_texts();
    assert_eq!(overlay.len(), 1, "the tracker's text: {overlay:?}");
    assert_eq!(overlay[0].rendering, TextRendering::COVERAGE);
    // The default tracker's box: white at alpha 0xF2 (nearly opaque), its outline stroked after the fill only crosses
    // the text - the box's white lies under the tracker's text.
    assert_eq!(overlay[0].on, On::Fill([255, 255, 255]));
    assert_eq!(layer.scene_stats().1.coverage_texts, 1);
    layer.set_text_rendering(TextRendering::Outlines);
    layer.build_scenes(800.0, 500.0, 1.0);
    let (_, overlay) = layer.drawn_texts();
    assert_eq!(overlay.iter().map(|d| d.rendering).collect::<Vec<_>>(), vec![TextRendering::Outlines], "the tracker follows the setting");
    assert_eq!(layer.scene_stats().1.coverage_texts, 0);
}
