//! Host tests of the WebGPU render context's text as COVERAGE TEXT (the default) and as outlines:
//! what reaches the scene (`VectorScene::coverage_runs`: each coverage-text run's transform, glyphs
//! and requested background; outline fills counted from the scene's debug text, which names each
//! item by its kind), which of the library's texts lie on a box of its own for the renderer's
//! automatic background (the test-only mirror, webgpu_text_background), quarter turns, pixel
//! ratios, the PNG exporter's setting and backdrop, and where coverage text puts math text's runs
//! on the pixel grid. What the renderer then does with a run (coverage glyphs, fallbacks, the
//! atlas, the colours) needs a GPU: the sample's self-test reads it in a browser.

use codebrix_webgpu_animation::rendering::{CoverageRun, TextBackdrop};
use codebrix_webgpu_animation::text::{CoverageBackground, FontRegistry, TextRendering, COVERAGE_SUBPIXEL_STEPS, COVERAGE_TEXT_MAX_SIZE};

use super::webgpu_text_background::On;
use super::*;
use crate::annotations::TextAnnotation;
use crate::axes::{AxisCommon, AxisPosition, LinearAxis};
use crate::legends::{Legend, LegendPlacement, LegendPosition};
use crate::series::LineSeries;
use crate::{DataPoint, EdgeRenderingMode, HorizontalAlignment, LineJoin, PlotModel, PlotterColor, PlotterColors, PlotterRect, PlotterSize, ScreenPoint, VerticalAlignment};

fn fonts_with_roboto() -> Option<FontRegistry> {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../../tests/CodeBrix.WebPlatform.Plotter.Tests/Fonts/Roboto/Roboto.ttf");
    let Ok(bytes) = std::fs::read(path) else {
        println!("SKIPPED: the test font is not beside the crate ({path})");
        return None;
    };
    let fonts = FontRegistry::new();
    fonts.register_font(bytes.clone(), Some("Roboto")).expect("Roboto registers");
    fonts.register_font(bytes, Some("Roboto Bold")).expect("Roboto Bold registers");
    Some(fonts)
}

/// How often `what` occurs in the scene's debug text (outline fills: "Fill {").
fn count(rc: &WebGpuRenderContext, what: &str) -> usize {
    format!("{:?}", rc.scene()).matches(what).count()
}

/// The scene's coverage-text runs.
fn runs(rc: &WebGpuRenderContext) -> Vec<CoverageRun> {
    rc.scene().coverage_runs()
}

/// What each drawn text was handed to the scene with and what the mirror finds under it.
fn drawn(rc: &WebGpuRenderContext) -> Vec<(String, TextRendering, On)> {
    rc.drawn_texts().iter().map(|d| (d.text.clone(), d.rendering, d.on)).collect()
}

fn draw(rc: &mut WebGpuRenderContext, text: &str, x: f64, y: f64, rotation: f64) {
    rc.draw_text(ScreenPoint::new(x, y), text, PlotterColors::BLACK, None, 12.0, 400.0, rotation, HorizontalAlignment::Left, VerticalAlignment::Top, None);
}

/// The quarter turn of a transform (0..3) and its uniform scale - None for anything else (the
/// Animation renderer's test for coverage text).
fn quarter_turn(t: codebrix_webgpu_animation::kurbo::Affine) -> Option<(u8, f64)> {
    let [a, b, c, d, _, _] = t.as_coeffs();
    let s = (a * d - b * c).abs().sqrt();
    let near = |x: f64, y: f64| (x - y).abs() <= s * 1e-6;
    if near(b, 0.0) && near(c, 0.0) && near(a, d) {
        return Some((if a > 0.0 { 0 } else { 2 }, s));
    }
    if near(a, 0.0) && near(d, 0.0) && near(b, -c) {
        return Some((if b > 0.0 { 1 } else { 3 }, s));
    }
    None
}

// ---- the setting ----------------------------------------------------------------------------------

#[test]
fn coverage_text_is_the_default_one_glyph_run_per_text_and_no_outline_fill() {
    let Some(fonts) = fonts_with_roboto() else { return };
    let mut rc = WebGpuRenderContext::new(fonts);
    assert_eq!(rc.text_rendering(), TextRendering::COVERAGE);
    rc.begin(1.0);
    for (i, t) in ["Plot", "0.25", "-1000"].iter().enumerate() {
        draw(&mut rc, t, 10.0, 20.0 * i as f64, 0.0);
    }
    let stats = rc.stats();
    assert_eq!((stats.texts, stats.coverage_texts, stats.fills), (3, 3, 0), "{stats:?}");
    let all = runs(&rc);
    assert_eq!(all.len(), 3, "one coverage-text run per text");
    assert_eq!(all.iter().map(|r| r.glyphs).sum::<usize>(), "Plot0.25-1000".chars().count(), "one glyph per character");
    assert!(all.iter().all(|r| r.background == CoverageBackground::Auto));
    assert_eq!(count(&rc, "Fill {"), 0, "no glyph outline is filled");
    assert_eq!(rc.scene().draw_count(), 3);
}

#[test]
fn the_outlines_setting_fills_one_outline_per_text_exactly_as_before() {
    let Some(fonts) = fonts_with_roboto() else { return };
    let mut rc = WebGpuRenderContext::new(fonts);
    rc.set_text_rendering(TextRendering::Outlines);
    rc.begin(1.0);
    assert_eq!(rc.text_rendering(), TextRendering::Outlines, "kept across begin");
    for (i, t) in ["Plot", "0.25", "-1000"].iter().enumerate() {
        draw(&mut rc, t, 10.0, 20.0 * i as f64, 0.0);
    }
    let stats = rc.stats();
    assert_eq!((stats.texts, stats.coverage_texts, stats.fills), (3, 0, 0), "{stats:?}");
    assert_eq!(count(&rc, "Fill {"), 3, "one filled outline per text");
    assert!(runs(&rc).is_empty());
    assert_eq!(rc.scene().draw_count(), 3);
}

#[test]
fn measuring_placing_and_clipping_are_the_same_either_way() {
    let Some(fonts) = fonts_with_roboto() else { return };
    for ratio in [1.0, 1.25, 2.0] {
        for rotation in [0.0, -90.0, 33.0] {
            let place = |rendering: TextRendering| {
                let mut rc = WebGpuRenderContext::new(fonts.clone());
                rc.set_text_rendering(rendering);
                rc.begin(ratio);
                let size = rc.measure_text("A long axis title", None, 12.0, 400.0);
                rc.draw_text(ScreenPoint::new(40.3, 70.6), "A long axis title", PlotterColors::BLACK, None, 12.0, 400.0, rotation, HorizontalAlignment::Center, VerticalAlignment::Middle, Some(PlotterSize::new(30.0, 10.0)));
                // The transform the text is drawn under: the run's, or the outline fill's.
                let transform = if rendering.is_coverage() {
                    runs(&rc)[0].transform.as_coeffs().to_vec()
                } else {
                    let text = format!("{:?}", rc.scene());
                    let at = text.find("Fill { rule: NonZero, transform: Affine([").expect("the outline is in the scene") + "Fill { rule: NonZero, transform: Affine([".len();
                    text[at..at + text[at..].find("])").unwrap()].split(", ").map(|v| v.parse::<f64>().unwrap()).collect()
                };
                (size, transform, count(&rc, "PushClip {"), count(&rc, "Pop"), rc.stats().clips, rc.clip_count())
            };
            let coverage = place(TextRendering::COVERAGE);
            let outlines = place(TextRendering::Outlines);
            assert_eq!(coverage, outlines, "ratio {ratio}, rotation {rotation}");
            assert_eq!((coverage.2, coverage.3, coverage.5), (1, 1, 0), "the text's own clip, popped, not one of the plot's");
        }
    }
}

#[test]
fn the_errors_are_the_same_with_coverage_text() {
    let Some(fonts) = fonts_with_roboto() else { return };
    let mut rc = WebGpuRenderContext::new(fonts);
    rc.begin(1.0);
    rc.draw_text(ScreenPoint::new(0.0, 0.0), "\u{2603}", PlotterColors::BLACK, None, 12.0, 400.0, 0.0, HorizontalAlignment::Left, VerticalAlignment::Top, None);
    let error = rc.take_error().expect("the missing glyph is reported");
    assert!(error.to_string().contains("U+2603"), "{error}");
    assert_eq!(rc.stats().coverage_texts, 1, "still drawn (as the font's box)");
    rc.draw_text(ScreenPoint::new(0.0, 0.0), "x", PlotterColors::BLACK, Some("No Such Family"), 12.0, 400.0, 0.0, HorizontalAlignment::Left, VerticalAlignment::Top, None);
    assert!(rc.take_error().is_some(), "an unknown family is reported");
    assert_eq!(rc.stats().texts, 1, "and draws nothing");
    let mut none = WebGpuRenderContext::new(FontRegistry::new());
    none.begin(1.0);
    draw(&mut none, "Plot", 5.0, 5.0, 0.0);
    assert!(none.scene().is_empty());
    assert!(none.take_error().is_some(), "no font: reported, nothing drawn");
}

// ---- the background: Auto, and the plotter's own boxes for it --------------------------------------

#[test]
fn every_text_asks_for_the_automatic_background_and_a_chosen_one_as_chosen() {
    let Some(fonts) = fonts_with_roboto() else { return };
    let mut rc = WebGpuRenderContext::new(fonts);
    rc.begin(1.0);
    rc.draw_rectangle(PlotterRect::new(0.0, 0.0, 400.0, 300.0), PlotterColor::from_rgb(200, 0, 0), PlotterColors::UNDEFINED, 0.0, EdgeRenderingMode::PreferSharpness);
    draw(&mut rc, "on the box", 10.0, 10.0, 0.0);
    draw(&mut rc, "off the box", 500.0, 10.0, 0.0);
    assert!(drawn(&rc).iter().all(|(_, r, _)| *r == TextRendering::COVERAGE), "{:?}", drawn(&rc));
    assert!(runs(&rc).iter().all(|r| r.background == CoverageBackground::Auto), "what reaches the scene");
    for chosen in [CoverageBackground::FromTint, CoverageBackground::Page, CoverageBackground::Color(codebrix_webgpu_animation::Color::from_rgb(9, 8, 7))] {
        rc.set_text_rendering(TextRendering::Coverage(chosen));
        rc.begin(1.0);
        draw(&mut rc, "Plot", 10.0, 10.0, 0.0);
        assert_eq!(runs(&rc)[0].background, chosen, "as chosen");
    }
}

#[test]
fn the_mirror_of_auto_takes_the_topmost_fill_holding_the_text_and_passes_over_crossing_draws() {
    let Some(fonts) = fonts_with_roboto() else { return };
    let mut rc = WebGpuRenderContext::new(fonts);
    rc.begin(1.0);
    rc.draw_rectangle(PlotterRect::new(0.0, 0.0, 400.0, 300.0), PlotterColor::from_rgb(10, 20, 30), PlotterColors::UNDEFINED, 0.0, EdgeRenderingMode::PreferSharpness);
    // A box with an outline (stroked after the fill): the outline only crosses the text.
    rc.draw_rectangle(PlotterRect::new(100.0, 100.0, 120.0, 40.0), PlotterColor::from_rgb(200, 0, 0), PlotterColors::BLACK, 1.0, EdgeRenderingMode::PreferSharpness);
    draw(&mut rc, "inside", 110.0, 110.0, 0.0);
    draw(&mut rc, "over the edge of the small box", 180.0, 110.0, 0.0);
    // A nearly opaque box (white at 0xF2, a tooltip's) holds its text; a half-transparent one does not.
    rc.draw_rectangle(PlotterRect::new(0.0, 200.0, 200.0, 40.0), PlotterColor::from_argb(0xF2, 255, 255, 255), PlotterColors::UNDEFINED, 0.0, EdgeRenderingMode::PreferSharpness);
    draw(&mut rc, "nearly opaque", 10.0, 210.0, 0.0);
    rc.draw_rectangle(PlotterRect::new(200.0, 200.0, 200.0, 40.0), PlotterColor::from_argb(128, 255, 255, 255), PlotterColors::UNDEFINED, 0.0, EdgeRenderingMode::PreferSharpness);
    draw(&mut rc, "half", 210.0, 210.0, 0.0);
    // A line drawn after the background, through the text: passed over.
    rc.draw_line(&[ScreenPoint::new(0.0, 60.0), ScreenPoint::new(400.0, 60.0)], PlotterColors::BLACK, 1.0, EdgeRenderingMode::PreferSharpness, None, LineJoin::Miter);
    draw(&mut rc, "crossed by a line", 10.0, 52.0, 0.0);
    // Something under the text but no fill holding it: the tint; nothing at all: the backdrop.
    rc.draw_line(&[ScreenPoint::new(500.0, 360.0), ScreenPoint::new(900.0, 360.0)], PlotterColors::BLACK, 1.0, EdgeRenderingMode::PreferSharpness, None, LineJoin::Miter);
    draw(&mut rc, "over a line only", 510.0, 352.0, 0.0);
    draw(&mut rc, "nothing under it", 510.0, 450.0, 0.0);
    // Cut by a clip: shown only inside it.
    rc.push_clip(PlotterRect::new(500.0, 0.0, 100.0, 100.0));
    rc.draw_rectangle(PlotterRect::new(500.0, 0.0, 400.0, 300.0), PlotterColor::from_rgb(1, 2, 3), PlotterColors::UNDEFINED, 0.0, EdgeRenderingMode::PreferSharpness);
    rc.pop_clip();
    draw(&mut rc, "in the clip", 510.0, 10.0, 0.0);
    // A tall narrow box holds the text turned by -90, not the upright one.
    rc.draw_rectangle(PlotterRect::new(700.0, 0.0, 30.0, 300.0), PlotterColor::from_rgb(4, 5, 6), PlotterColors::UNDEFINED, 0.0, EdgeRenderingMode::PreferSharpness);
    rc.draw_text(ScreenPoint::new(715.0, 150.0), "amplitude (V)", PlotterColors::BLACK, None, 12.0, 400.0, -90.0, HorizontalAlignment::Center, VerticalAlignment::Middle, None);
    rc.draw_text(ScreenPoint::new(715.0, 150.0), "amplitude (V)", PlotterColors::BLACK, None, 12.0, 400.0, 0.0, HorizontalAlignment::Center, VerticalAlignment::Middle, None);
    let on: Vec<On> = drawn(&rc).into_iter().map(|d| d.2).collect();
    assert_eq!(
        on,
        vec![On::Fill([200, 0, 0]), On::Fill([10, 20, 30]), On::Fill([255, 255, 255]), On::Fill([10, 20, 30]), On::Fill([10, 20, 30]), On::Tint, On::Backdrop, On::Fill([1, 2, 3]), On::Fill([4, 5, 6]), On::Tint]
    );
    assert!(rc.draw_notes().len() > 10);
    rc.begin(1.0);
    assert_eq!(rc.draw_notes().len(), 0, "a new scene has no notes");
}

/// A model with a dark plot area, a legend and a text annotation with opaque boxes of their own
/// (no outline), a text annotation with the default outlined box, an annotation without a box, and
/// a transparent background.
fn boxes_model() -> PlotModel {
    boxes_model_with_labels_at(0.0)
}

/// The same with the bottom axis's labels turned by `angle`.
fn boxes_model_with_labels_at(angle: f64) -> PlotModel {
    let mut m = PlotModel { title: "Boxes".into(), plot_area_background: PlotterColor::from_rgb(20, 24, 28), ..Default::default() };
    m.axes.push(LinearAxis { axis: AxisCommon { position: AxisPosition::Bottom, title: "time (s)".into(), angle, ..Default::default() }, ..Default::default() });
    m.axes.push(LinearAxis { axis: AxisCommon { position: AxisPosition::Left, title: "amplitude (V)".into(), minimum: -2.0, maximum: 2.0, ..Default::default() }, ..Default::default() });
    let mut s = LineSeries::from_points((0..=100).map(|i| DataPoint::new(i as f64 * 0.1, (i as f64 * 0.1).sin())));
    s.title = "sin(x)".into();
    m.series.push(s);
    let mut legend = Legend::new(LegendPosition::TopRight, LegendPlacement::Inside);
    legend.legend.legend_background = PlotterColor::from_rgb(240, 230, 140);
    m.legends.push(legend);
    let mut boxed = TextAnnotation::new("boxed note", DataPoint::new(3.0, -1.0));
    boxed.background = PlotterColor::from_rgb(70, 130, 180);
    boxed.stroke = PlotterColors::UNDEFINED;
    m.annotations.push(boxed);
    // The default look: the box with a black outline, stroked after the fill.
    let mut outlined = TextAnnotation::new("outlined note", DataPoint::new(5.0, -1.5));
    outlined.background = PlotterColor::from_rgb(70, 130, 180);
    m.annotations.push(outlined);
    m.annotations.push(TextAnnotation::new("plain note", DataPoint::new(7.0, 1.5)));
    m
}

fn rendered(model: &mut PlotModel, rc: &mut WebGpuRenderContext, ratio: f64) {
    model.update(true);
    rc.begin(ratio);
    model.render(rc, PlotterRect::new(0.0, 0.0, 800.0, 500.0));
    assert!(model.get_last_plot_error().is_none(), "{:?}", model.get_last_plot_error());
}

fn on_of(got: &[(String, TextRendering, On)], text: &str) -> On {
    got.iter().find(|(t, _, _)| t == text).unwrap_or_else(|| panic!("{text} not drawn: {got:?}")).2
}

#[test]
fn the_plotters_own_boxes_and_backgrounds_lie_under_their_texts() {
    let Some(fonts) = fonts_with_roboto() else { return };
    let mut m = boxes_model();
    let mut rc = WebGpuRenderContext::new(fonts);
    rendered(&mut m, &mut rc, 1.0);
    let got = drawn(&rc);
    assert!(got.iter().all(|(_, r, _)| *r == TextRendering::COVERAGE));
    assert_eq!(on_of(&got, "sin(x)"), On::Fill([240, 230, 140]), "the legend's box: {got:?}");
    assert_eq!(on_of(&got, "boxed note"), On::Fill([70, 130, 180]), "the text annotation's box");
    assert_eq!(on_of(&got, "outlined note"), On::Fill([70, 130, 180]), "the box with its default outline: the outline only crosses the text");
    assert_eq!(on_of(&got, "plain note"), On::Fill([20, 24, 28]), "in the plot area over the series and gridlines: the plot area's background");
    assert_eq!(on_of(&got, "Boxes"), On::Backdrop, "the title of a plot with a transparent background: the backdrop (the page)");
    assert_eq!(on_of(&got, "amplitude (V)"), On::Backdrop);
    assert_eq!(rc.stats().coverage_texts, rc.stats().texts);
    assert!(runs(&rc).iter().all(|r| r.background == CoverageBackground::Auto));
    // As outlines: every text one fill, no run.
    rc.set_text_rendering(TextRendering::Outlines);
    rendered(&mut m, &mut rc, 1.0);
    assert!(rc.drawn_texts().iter().all(|d| d.rendering == TextRendering::Outlines));
    assert_eq!((runs(&rc).len(), rc.stats().coverage_texts), (0, 0));
    assert_eq!(count(&rc, "Fill {"), rc.stats().fills + rc.stats().texts, "the boxes and every text");
}

#[test]
fn a_bordered_legend_inside_the_plot_area_over_gridlines_and_series_on_an_opaque_model_background() {
    let Some(fonts) = fonts_with_roboto() else { return };
    // The legend with a border and NO background of its own; the plot area with none: the model's opaque
    // background (filled first, as the plot layer does) lies under its entries, gridlines and lines crossing.
    let mut m = boxes_model();
    m.background = PlotterColor::from_rgb(250, 245, 235);
    m.plot_area_background = PlotterColors::UNDEFINED;
    m.annotations.clear();
    let mut bordered = Legend::new(LegendPosition::TopRight, LegendPlacement::Inside);
    bordered.legend.legend_border = PlotterColors::BLACK;
    bordered.legend.legend_background = PlotterColors::UNDEFINED;
    m.legends.clear();
    m.legends.push(bordered);
    m.update(true);
    let mut rc = WebGpuRenderContext::new(fonts.clone());
    rc.begin(1.0);
    rc.draw_rectangle(PlotterRect::new(0.0, 0.0, 800.0, 500.0), m.background, PlotterColors::UNDEFINED, 0.0, EdgeRenderingMode::PreferSharpness);
    m.render(&mut rc, PlotterRect::new(0.0, 0.0, 800.0, 500.0));
    let got = drawn(&rc);
    assert_eq!(on_of(&got, "sin(x)"), On::Fill([250, 245, 235]), "the entry over the series line and gridlines: the model's background: {got:?}");
    assert_eq!(on_of(&got, "Boxes"), On::Fill([250, 245, 235]));
    // A bordered legend WITH a background of its own: its box.
    let mut m = boxes_model();
    m.annotations.clear();
    let mut boxed = Legend::new(LegendPosition::TopRight, LegendPlacement::Inside);
    boxed.legend.legend_border = PlotterColors::BLACK;
    boxed.legend.legend_background = PlotterColor::from_rgb(240, 230, 140);
    m.legends.clear();
    m.legends.push(boxed);
    rendered(&mut m, &mut rc, 1.0);
    assert_eq!(on_of(&drawn(&rc), "sin(x)"), On::Fill([240, 230, 140]));
}

#[test]
fn dark_theme_light_text_outside_the_plot_area_lies_on_the_dark_model_background_the_layer_fills() {
    let Some(fonts) = fonts_with_roboto() else { return };
    let mut m = boxes_model();
    m.background = PlotterColor::from_rgb(30, 30, 30);
    m.plot_area_background = PlotterColors::UNDEFINED;
    m.text_color = PlotterColor::from_rgb(230, 230, 230);
    m.legends.clear();
    m.annotations.clear();
    m.update(true);
    let mut rc = WebGpuRenderContext::new(fonts);
    rc.begin(1.0);
    // The plot layer's part (browser::tests_text_rendering): the model's background filled first.
    rc.draw_rectangle(PlotterRect::new(0.0, 0.0, 800.0, 500.0), m.background, PlotterColors::UNDEFINED, 0.0, EdgeRenderingMode::PreferSharpness);
    m.render(&mut rc, PlotterRect::new(0.0, 0.0, 800.0, 500.0));
    let got = drawn(&rc);
    for text in ["Boxes", "time (s)", "amplitude (V)", "-1", "4"] {
        assert_eq!(on_of(&got, text), On::Fill([30, 30, 30]), "{text}: {got:?}");
    }
}

// ---- turns and pixel ratios -------------------------------------------------------------------------

#[test]
fn the_y_axis_title_is_a_quarter_turn_and_a_label_at_45_degrees_is_not() {
    let Some(fonts) = fonts_with_roboto() else { return };
    let mut m = boxes_model_with_labels_at(45.0);
    let mut rc = WebGpuRenderContext::new(fonts.clone());
    rendered(&mut m, &mut rc, 1.0);
    let texts = drawn(&rc);
    let all = runs(&rc);
    assert_eq!(texts.len(), all.len(), "one run per text");
    let turn = |name: &str| quarter_turn(all[texts.iter().position(|(t, _, _)| t == name).unwrap()].transform);
    assert_eq!(turn("amplitude (V)"), Some((3, 1.0)), "-90 degrees: coverage text, drawn turned");
    assert_eq!(turn("Boxes"), Some((0, 1.0)));
    assert_eq!(turn("-1"), Some((0, 1.0)), "a left-axis label stays upright");
    assert_eq!(turn("4"), None, "a bottom-axis label at 45 degrees: the renderer draws it as outlines (RenderStats::coverage_fallbacks)");
    for angle in [90.0, 180.0, -180.0, 270.0] {
        let mut rc = WebGpuRenderContext::new(fonts.clone());
        rc.begin(1.0);
        draw(&mut rc, "turned", 100.0, 100.0, angle);
        assert!(quarter_turn(runs(&rc)[0].transform).is_some(), "{angle}");
    }
}

#[test]
fn at_pixel_ratios_1_1_25_and_2_the_run_carries_the_ratio() {
    let Some(fonts) = fonts_with_roboto() else { return };
    for ratio in [1.0, 1.25, 2.0] {
        let mut m = boxes_model();
        m.title_font_size = 40.0;
        let mut rc = WebGpuRenderContext::new(fonts.clone());
        rendered(&mut m, &mut rc, ratio);
        let all = runs(&rc);
        assert!(all.iter().all(|r| quarter_turn(r.transform).is_some_and(|(_, s)| (s - ratio).abs() < 1e-9)), "ratio {ratio}");
        // The glyphs' em size in device pixels is the CSS size times the run's scale: a 12 px label is 12, 15, 24;
        // the 40 px title 40, 50 (coverage text) and 80 (above COVERAGE_TEXT_MAX_SIZE: the renderer draws it as outlines).
        let device = |css: f64| css * ratio;
        assert!(device(12.0) <= COVERAGE_TEXT_MAX_SIZE as f64);
        assert_eq!(device(40.0) > COVERAGE_TEXT_MAX_SIZE as f64, ratio == 2.0);
    }
}

// ---- the PNG exporter -----------------------------------------------------------------------------

#[test]
fn the_png_exporter_draws_coverage_text_by_default_and_outlines_when_asked() {
    let Some(fonts) = fonts_with_roboto() else { return };
    let measurer = FontTextMeasurer::new(fonts);
    let mut m = boxes_model();
    m.background = PlotterColor::from_rgb(255, 250, 240);
    let exporter = PngExporter { scale: 2.0, ..PngExporter::new(800.0, 500.0) };
    assert_eq!(exporter.text_rendering, TextRendering::COVERAGE, "the default");
    let mut rc = WebGpuRenderContext::with_measurer(measurer.clone());
    exporter.record(&mut m, &mut rc);
    let got = drawn(&rc);
    assert_eq!(on_of(&got, "Boxes"), On::Backdrop, "the export's background is the renderer's backdrop, not a fill of the scene");
    assert_eq!(on_of(&got, "sin(x)"), On::Fill([240, 230, 140]), "the legend's box, as on the canvas");
    assert!(runs(&rc).iter().all(|r| r.background == CoverageBackground::Auto && quarter_turn(r.transform).is_some_and(|(_, s)| s == 2.0)), "rasterised at the export's scale");
    let outlines = PngExporter { text_rendering: TextRendering::Outlines, ..exporter };
    outlines.record(&mut m, &mut rc);
    assert_eq!((rc.stats().coverage_texts, runs(&rc).len()), (0, 0));
    assert!(rc.stats().texts > 10);
}

#[test]
fn the_png_exporters_backdrop_is_its_opaque_background_else_the_page_rule() {
    assert_eq!(PngExporter::text_backdrop_for(PlotterColor::from_rgb(255, 250, 240)), TextBackdrop::Color(codebrix_webgpu_animation::Color::from_rgb(255, 250, 240)));
    assert_eq!(PngExporter::text_backdrop_for(PlotterColors::UNDEFINED), TextBackdrop::Page, "a see-through PNG: plain coverage, exact once composited in encoded values");
    assert_eq!(PngExporter::text_backdrop_for(PlotterColor::from_argb(128, 255, 255, 255)), TextBackdrop::Page);
}

// ---- math text on the pixel grid ------------------------------------------------------------------

/// Where coverage text puts a glyph (the Animation crate's documented rule, upright text: rounded
/// ONCE from the exact device position - the baseline to a whole pixel row, the pen to the nearest
/// 1/COVERAGE_SUBPIXEL_STEPS of a pixel).
fn snapped((x, y): (f64, f64)) -> (f64, f64) {
    let steps = COVERAGE_SUBPIXEL_STEPS as f64;
    ((x * steps + 0.5).floor() / steps, (y + 0.5).floor())
}

#[test]
fn math_text_runs_keep_their_places_to_within_the_measured_snap_of_coverage_text() {
    let Some(fonts) = fonts_with_roboto() else { return };
    let mut worst_alone: (f64, f64) = (0.0, 0.0);
    let mut worst_between: (f64, f64) = (0.0, 0.0);
    for ratio in [1.0, 1.25, 1.5, 2.0] {
        for size in [10.0, 12.0, 14.0] {
            for step in 0..32 {
                let at = ScreenPoint::new(100.0 + step as f64 / 32.0, 50.0 + step as f64 * 0.37);
                let mut rc = WebGpuRenderContext::new(fonts.clone());
                rc.begin(ratio);
                draw_math_text(&mut rc, at, "e^{-x/4} sin(2x)", PlotterColors::BLACK, None, size, 400.0, 0.0, HorizontalAlignment::Left, VerticalAlignment::Top, None);
                assert_eq!(runs(&rc).len(), 3, "base, superscript, base");
                // Each run's first glyph: how far coverage text moves it, alone and against the run before it.
                let moved: Vec<(f64, f64)> = rc
                    .drawn_texts()
                    .iter()
                    .map(|d| {
                        let exact = d.pen.expect("an inked glyph");
                        let s = snapped(exact);
                        (s.0 - exact.0, s.1 - exact.1)
                    })
                    .collect();
                for m in &moved {
                    worst_alone = (worst_alone.0.max(m.0.abs()), worst_alone.1.max(m.1.abs()));
                }
                for pair in moved.windows(2) {
                    worst_between.0 = worst_between.0.max((pair[1].0 - pair[0].0).abs());
                    worst_between.1 = worst_between.1.max((pair[1].1 - pair[0].1).abs());
                }
            }
        }
    }
    println!("MATH TEXT SNAP: a run's glyph moves at most {:.3} device px along the line and {:.3} px across it from its exact place; a run against the next at most {:.3} px along and {:.3} px across", worst_alone.0, worst_alone.1, worst_between.0, worst_between.1);
    // Rounded once: an eighth of a pixel along, half a pixel across; two neighbouring runs each so, apart.
    assert!(worst_alone.0 <= 0.125 + 1e-9 && worst_alone.1 <= 0.5 + 1e-9, "{worst_alone:?}");
    assert!(worst_between.0 <= 0.25 + 1e-9 && worst_between.1 < 1.0, "{worst_between:?}");
}
