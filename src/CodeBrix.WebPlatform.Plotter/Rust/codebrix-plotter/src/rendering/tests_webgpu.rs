//! Host tests of the WebGPU render context: what it records into the scene (through the scene's
//! public counts and the context's own), the edge rules, text measured as drawn, and the errors.

use codebrix_webgpu_animation::text::{FontRegistry, TextRendering};

use super::webgpu_geometry::{plot_stroke, Placement};
use super::*;
use crate::axes::{AxisPosition, LinearAxis};
use crate::series::LineSeries;
use crate::{DataPoint, EdgeRenderingMode, HorizontalAlignment, LineJoin, LineStyle, PlotModel, PlotterColors, PlotterImage, PlotterRect, PlotterSize, ScreenPoint, VerticalAlignment};

/// The repo's test font (read at run time; absent when the crate is built from a vendor folder).
fn test_font() -> Option<Vec<u8>> {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../../tests/CodeBrix.WebPlatform.Plotter.Tests/Fonts/Roboto/Roboto.ttf");
    match std::fs::read(path) {
        Ok(bytes) => Some(bytes),
        Err(_) => {
            println!("SKIPPED: the test font is not beside the crate ({path})");
            None
        }
    }
}

fn fonts_with_roboto() -> Option<FontRegistry> {
    let bytes = test_font()?;
    let fonts = FontRegistry::new();
    fonts.register_font(bytes.clone(), Some("Roboto")).expect("Roboto registers");
    fonts.register_font(bytes, Some("Roboto Bold")).expect("Roboto Bold registers");
    Some(fonts)
}

/// The number of times `what` occurs in the scene's debug text (the scene has no public item list;
/// its derived Debug output names each recorded item by its kind).
fn count_items(rc: &WebGpuRenderContext, what: &str) -> usize {
    format!("{:?}", rc.scene()).matches(what).count()
}

fn line() -> Vec<ScreenPoint> {
    vec![ScreenPoint::new(10.0, 10.0), ScreenPoint::new(100.0, 50.0), ScreenPoint::new(200.0, 20.0)]
}

#[test]
fn every_call_path_records_into_the_scene_without_a_font() {
    let mut rc = WebGpuRenderContext::new(FontRegistry::new());
    rc.begin(2.0);
    rc.draw_line(&line(), PlotterColors::BLACK, 1.0, EdgeRenderingMode::Automatic, None, LineJoin::Miter);
    rc.draw_line_segments(&line()[..2], PlotterColors::BLACK, 1.0, EdgeRenderingMode::PreferSharpness, Some(&[4.0, 1.0]), LineJoin::Round);
    rc.draw_polygon(&line(), PlotterColors::RED, PlotterColors::BLUE, 2.0, EdgeRenderingMode::Automatic, None, LineJoin::Bevel);
    rc.draw_polygons(&[&line()[..], &line()[..]], PlotterColors::RED, PlotterColors::UNDEFINED, 1.0, EdgeRenderingMode::Automatic, None, LineJoin::Miter);
    rc.draw_rectangle(PlotterRect::new(5.0, 5.0, 50.0, 20.0), PlotterColors::YELLOW, PlotterColors::BLACK, 1.0, EdgeRenderingMode::Automatic);
    rc.draw_rectangles(&[PlotterRect::new(0.0, 0.0, 3.0, 3.0)], PlotterColors::GREEN, PlotterColors::UNDEFINED, 0.0, EdgeRenderingMode::PreferSharpness);
    rc.draw_ellipse(PlotterRect::new(20.0, 20.0, 10.0, 6.0), PlotterColors::RED, PlotterColors::BLACK, 1.0, EdgeRenderingMode::Automatic);
    rc.draw_ellipses(&[PlotterRect::new(0.0, 0.0, 4.0, 4.0)], PlotterColors::RED, PlotterColors::UNDEFINED, 1.0, EdgeRenderingMode::Automatic);
    let image = PlotterImage::from_rgba(2, 2, vec![255; 16]).unwrap();
    rc.draw_image(&image, 0.0, 0.0, 2.0, 2.0, 30.0, 30.0, 20.0, 20.0, 0.5, true);
    rc.draw_image(&image, 0.0, 0.0, 1.0, 1.0, 30.0, 30.0, 20.0, 20.0, 1.0, false);
    rc.push_clip(PlotterRect::EVERYTHING);
    rc.push_clip(PlotterRect::new(1.5, 1.5, 10.0, 10.0));
    assert_eq!(rc.clip_count(), 2);
    rc.set_tool_tip("ignored");
    rc.pop_clip();
    rc.pop_clip();
    rc.pop_clip(); // an extra pop changes nothing
    assert_eq!(rc.clip_count(), 0);
    let stats = rc.stats();
    assert_eq!(stats.fills, 7, "{stats:?}");
    assert_eq!(stats.strokes, 4, "{stats:?}");
    assert_eq!(stats.sharp_strokes, 1, "only the PreferSharpness segments: {stats:?}");
    assert_eq!(stats.images, 2);
    assert_eq!(stats.clips, 2);
    assert_eq!(rc.scene().draw_count(), stats.fills + stats.strokes + stats.sharp_strokes + stats.images);
    assert_eq!(count_items(&rc, "PushClip {"), 2);
    assert_eq!(count_items(&rc, "Pop"), 2);
    assert!(rc.take_error().is_none(), "nothing failed");
    // The two pictures share one upload.
    assert_eq!(count_items(&rc, "Image("), 2);
}

#[test]
fn invisible_colours_and_degenerate_input_draw_nothing() {
    let mut rc = WebGpuRenderContext::new(FontRegistry::new());
    rc.begin(1.0);
    rc.draw_line(&line(), PlotterColors::UNDEFINED, 1.0, EdgeRenderingMode::Automatic, None, LineJoin::Miter);
    rc.draw_line(&line()[..1], PlotterColors::BLACK, 1.0, EdgeRenderingMode::Automatic, None, LineJoin::Miter);
    rc.draw_line(&line(), PlotterColors::BLACK, 0.0, EdgeRenderingMode::Automatic, None, LineJoin::Miter);
    rc.draw_line(&[ScreenPoint::new(f64::NAN, 0.0), ScreenPoint::new(1.0, 1.0)], PlotterColors::BLACK, 1.0, EdgeRenderingMode::Automatic, None, LineJoin::Miter);
    rc.draw_rectangle(PlotterRect::new(0.0, 0.0, 10.0, 10.0), PlotterColors::TRANSPARENT, PlotterColors::UNDEFINED, 1.0, EdgeRenderingMode::Automatic);
    let image = PlotterImage::from_rgba(1, 1, vec![0; 4]).unwrap();
    rc.draw_image(&image, 0.0, 0.0, 1.0, 1.0, 0.0, 0.0, 0.0, 5.0, 1.0, true);
    rc.draw_text(ScreenPoint::new(0.0, 0.0), "", PlotterColors::BLACK, None, 12.0, 400.0, 0.0, HorizontalAlignment::Left, VerticalAlignment::Top, None);
    assert!(rc.scene().is_empty(), "{:?}", rc.stats());
    assert!(rc.take_error().is_none());
}

#[test]
fn a_nan_point_breaks_the_line_into_pieces() {
    let mut rc = WebGpuRenderContext::new(FontRegistry::new());
    rc.begin(1.0);
    let pts = [ScreenPoint::new(0.0, 0.0), ScreenPoint::new(1.0, 1.0), ScreenPoint::new(f64::NAN, f64::NAN), ScreenPoint::new(2.0, 2.0), ScreenPoint::new(3.0, 1.0)];
    rc.draw_line(&pts, PlotterColors::BLACK, 1.0, EdgeRenderingMode::Automatic, None, LineJoin::Miter);
    assert_eq!(rc.stats().strokes, 1);
    assert_eq!(count_items(&rc, "MoveTo"), 2, "two pieces in one path");
}

#[test]
fn text_without_a_registered_font_is_not_drawn_and_is_reported() {
    let mut rc = WebGpuRenderContext::new(FontRegistry::new());
    rc.begin(1.0);
    let size = rc.measure_text("Plot", None, 12.0, 400.0);
    assert_eq!(size, PlotterSize::EMPTY);
    let error = rc.take_error().expect("an error");
    assert!(error.to_string().contains("measure"), "{error}");
    rc.draw_text(ScreenPoint::new(5.0, 5.0), "Plot", PlotterColors::BLACK, None, 12.0, 400.0, 0.0, HorizontalAlignment::Left, VerticalAlignment::Top, None);
    assert!(rc.scene().is_empty());
    assert!(rc.take_error().is_some(), "drawing reports it too");
    assert!(rc.take_error().is_none(), "taken once");
}

#[test]
fn a_model_rendered_without_fonts_reports_the_missing_font_as_its_plot_error() {
    let mut model = PlotModel { title: "No font".into(), ..Default::default() };
    model.axes.push(LinearAxis::new(AxisPosition::Bottom));
    model.axes.push(LinearAxis::new(AxisPosition::Left));
    model.series.push(LineSeries::from_points((0..10).map(|i| DataPoint::new(i as f64, (i * i) as f64))));
    model.update(true);
    let mut rc = WebGpuRenderContext::new(FontRegistry::new());
    rc.begin(1.0);
    model.render(&mut rc, PlotterRect::new(0.0, 0.0, 400.0, 300.0));
    assert!(model.get_last_plot_error().is_some(), "no font: the model says so");
    assert_eq!(rc.stats().texts, 0);
    assert!(rc.stats().strokes + rc.stats().sharp_strokes > 0, "the lines are still drawn");
    assert_eq!(rc.clip_count(), 0, "every clip closed");
}

#[test]
fn measure_and_draw_agree_and_texts_are_laid_out_once() {
    let Some(fonts) = fonts_with_roboto() else { return };
    let mut rc = WebGpuRenderContext::new(fonts.clone());
    let measurer = FontTextMeasurer::new(fonts);
    let mut cache = super::webgpu_text::TextCache::default();
    rc.begin(1.0);
    for text in ["Plot", "0.25", "Sine wave\nsecond line", "-1000"] {
        let measured = rc.measure_text(text, None, 12.0, 400.0);
        assert_eq!(measured, measurer.measure_text(text, None, 12.0, 400.0).unwrap(), "{text}");
        let laid_out = cache.get(&measurer, text, None, 12.0, 400.0, HorizontalAlignment::Center).unwrap();
        assert_eq!(laid_out.size, measured, "the drawn text is placed by the measured size: {text}");
        assert!((laid_out.layout_size.width - measured.width).abs() < 0.5, "the glyphs fill the measured width: {text} {:?} {:?}", laid_out.layout_size, measured);
        assert!((laid_out.layout_size.height - measured.height).abs() < 0.01, "{text} {:?} {:?}", laid_out.layout_size, measured);
    }
    let roboto_12 = rc.measure_text("Plot", None, 12.0, 400.0);
    assert!((roboto_12.height - 14.0625).abs() < 1e-9, "the .NET height of Roboto at 12: {roboto_12:?}");
    let before = rc.cached_text_count();
    for _ in 0..3 {
        rc.draw_text(ScreenPoint::new(50.0, 50.0), "Plot", PlotterColors::BLACK, None, 12.0, 400.0, 90.0, HorizontalAlignment::Right, VerticalAlignment::Bottom, None);
    }
    assert_eq!(rc.cached_text_count(), before + 1, "laid out once, drawn three times");
    assert_eq!(rc.stats().texts, 3);
    // Coverage text (the default): one glyph run per text, no outline fill.
    assert_eq!((rc.stats().coverage_texts, rc.scene().coverage_runs().len(), count_items(&rc, "Fill {")), (3, 3, 0));
    assert!(rc.take_error().is_none());
    // As outlines: one filled outline per text, no glyph run.
    rc.set_text_rendering(TextRendering::Outlines);
    rc.begin(1.0);
    for _ in 0..3 {
        rc.draw_text(ScreenPoint::new(50.0, 50.0), "Plot", PlotterColors::BLACK, None, 12.0, 400.0, 90.0, HorizontalAlignment::Right, VerticalAlignment::Bottom, None);
    }
    assert_eq!(rc.cached_text_count(), before + 1, "the same laid-out text");
    assert_eq!((rc.stats().texts, rc.stats().coverage_texts, rc.scene().coverage_runs().len(), count_items(&rc, "Fill {")), (3, 0, 0, 3));
}

#[test]
fn bold_text_resolves_to_the_registered_bold_family() {
    let Some(fonts) = fonts_with_roboto() else { return };
    let mut rc = WebGpuRenderContext::new(fonts);
    rc.begin(1.0);
    rc.draw_text(ScreenPoint::new(0.0, 0.0), "Title", PlotterColors::BLACK, Some("Roboto"), 18.0, 700.0, 0.0, HorizontalAlignment::Center, VerticalAlignment::Top, None);
    assert_eq!(rc.measurer().resolve_family(Some("Roboto"), 700.0).as_deref(), Some("Roboto Bold"));
    assert_eq!(rc.stats().texts, 1);
    rc.draw_text(ScreenPoint::new(0.0, 0.0), "x", PlotterColors::BLACK, Some("No Such Family"), 12.0, 400.0, 0.0, HorizontalAlignment::Left, VerticalAlignment::Top, None);
    assert_eq!(rc.stats().texts, 1, "an unknown family draws nothing");
    assert!(rc.take_error().is_some(), "and says so");
}

#[test]
fn max_size_clips_the_text_and_rotation_keeps_the_count() {
    let Some(fonts) = fonts_with_roboto() else { return };
    for rendering in [TextRendering::COVERAGE, TextRendering::Outlines] {
        let mut rc = WebGpuRenderContext::new(fonts.clone());
        rc.set_text_rendering(rendering);
        rc.begin(2.0);
        rc.draw_text(ScreenPoint::new(10.0, 10.0), "A long axis title", PlotterColors::BLACK, None, 12.0, 400.0, -90.0, HorizontalAlignment::Center, VerticalAlignment::Middle, Some(PlotterSize::new(20.0, 10.0)));
        assert_eq!(rc.stats().clips, 1);
        assert_eq!(count_items(&rc, "PushClip {"), 1);
        assert_eq!(count_items(&rc, "Pop"), 1);
        rc.draw_text(ScreenPoint::new(10.0, 10.0), "Fits", PlotterColors::BLACK, None, 12.0, 400.0, 0.0, HorizontalAlignment::Left, VerticalAlignment::Top, Some(PlotterSize::new(500.0, 500.0)));
        assert_eq!(rc.stats().clips, 1, "a text that fits needs no clip");
        assert_eq!(rc.clip_count(), 0, "a text clip is not one of the plot's clips");
        // The texts themselves: two glyph runs (coverage text) or two filled outlines.
        let (runs, fills) = (rc.scene().coverage_runs().len(), count_items(&rc, "Fill {"));
        assert_eq!((runs, fills), if rendering.is_coverage() { (2, 0) } else { (0, 2) }, "{rendering:?}");
        // The run sits between the text's clip and its pop: "PushClip ... Glyphs/Fill ... Pop".
        let text = format!("{:?}", rc.scene());
        let (clip, pop) = (text.find("PushClip {").unwrap(), text.find("Pop").unwrap());
        let drawn = text.find(if rendering.is_coverage() { "Glyphs {" } else { "Fill {" }).unwrap();
        assert!(clip < drawn && drawn < pop, "{rendering:?}: the clipped text is drawn inside its clip");
    }
}

#[test]
fn a_missing_glyph_is_reported_once_per_font_and_character() {
    let Some(fonts) = fonts_with_roboto() else { return };
    let mut rc = WebGpuRenderContext::new(fonts);
    rc.begin(1.0);
    let snowman = "\u{2603}";
    rc.draw_text(ScreenPoint::new(0.0, 0.0), snowman, PlotterColors::BLACK, None, 12.0, 400.0, 0.0, HorizontalAlignment::Left, VerticalAlignment::Top, None);
    let error = rc.take_error().expect("reported");
    assert!(error.to_string().contains("U+2603"), "{error}");
    rc.draw_text(ScreenPoint::new(0.0, 0.0), snowman, PlotterColors::BLACK, None, 12.0, 400.0, 0.0, HorizontalAlignment::Left, VerticalAlignment::Top, None);
    rc.begin(1.0);
    rc.draw_text(ScreenPoint::new(0.0, 0.0), snowman, PlotterColors::BLACK, None, 14.0, 400.0, 0.0, HorizontalAlignment::Left, VerticalAlignment::Top, None);
    assert!(rc.take_error().is_none(), "not again, even in a new scene or at another size");
    assert_eq!(rc.stats().texts, 1, "still drawn (as the font's box)");
}

#[test]
fn a_whole_model_renders_with_text_axes_and_series() {
    let Some(fonts) = fonts_with_roboto() else { return };
    let mut model = PlotModel { title: "Trigonometric functions".into(), subtitle: "sin(x)".into(), ..Default::default() };
    model.axes.push(LinearAxis::new(AxisPosition::Bottom));
    model.axes.push(LinearAxis::new(AxisPosition::Left));
    model.series.push(LineSeries::from_points((0..=200).map(|i| {
        let x = -10.0 + i as f64 * 0.1;
        DataPoint::new(x, x.sin())
    })));
    model.update(true);
    let mut rc = WebGpuRenderContext::new(fonts);
    rc.begin(1.5);
    model.render(&mut rc, PlotterRect::new(0.0, 0.0, 800.0, 500.0));
    assert!(model.get_last_plot_error().is_none(), "{:?}", model.get_last_plot_error());
    let stats = rc.stats();
    assert!(stats.texts > 10, "title, subtitle, tick labels: {stats:?}");
    assert!(stats.sharp_strokes > 0, "axes and gridlines are sharp: {stats:?}");
    assert!(stats.strokes > 0, "the series is anti-aliased: {stats:?}");
    assert_eq!(rc.clip_count(), 0);
    assert_eq!(count_items(&rc, "PushClip {"), stats.clips);
    // Coverage text: every text one glyph run; the fills are the plot's own shapes only.
    assert_eq!(stats.coverage_texts, stats.texts, "{stats:?}");
    assert_eq!(rc.scene().coverage_runs().len(), stats.texts);
    assert_eq!(count_items(&rc, "Fill {"), stats.fills);
    assert_eq!(rc.scene().draw_count(), stats.fills + stats.strokes + stats.sharp_strokes + stats.images + stats.texts);
    // The same model again: every label comes from the cache.
    let cached = rc.cached_text_count();
    rc.begin(1.5);
    model.render(&mut rc, PlotterRect::new(0.0, 0.0, 800.0, 500.0));
    assert_eq!(rc.cached_text_count(), cached);
    assert_eq!(rc.stats(), stats, "the same scene again");
    // As outlines: the same texts, each one filled outline.
    rc.set_text_rendering(TextRendering::Outlines);
    rc.begin(1.5);
    model.render(&mut rc, PlotterRect::new(0.0, 0.0, 800.0, 500.0));
    let outlines = rc.stats();
    assert_eq!(outlines, WebGpuRenderStats { coverage_texts: 0, ..stats }, "the same scene but the text's kind");
    assert!(rc.scene().coverage_runs().is_empty());
    assert_eq!(count_items(&rc, "Fill {"), stats.fills + stats.texts);
    assert_eq!(rc.cached_text_count(), cached, "laid out once for both");
}

#[test]
fn sharp_placement_snaps_to_device_pixels_by_width_parity() {
    // One CSS pixel at ratio 2: a two-device-pixel line sits on a pixel edge.
    let p = Placement::resolve(EdgeRenderingMode::PreferSharpness, 2.0, false);
    assert!(p.sharp);
    assert_eq!(p.device_width(1.0), 2.0);
    assert_eq!(p.stroke_coordinate(10.3, 2.0), 10.5);
    // A hairline (0.5 CSS at ratio 2 = one device pixel) sits on a pixel centre.
    assert_eq!(p.device_width(0.5), 1.0);
    assert_eq!(p.stroke_coordinate(10.3, 1.0), 10.25);
    assert_eq!(p.device_width(0.1), 1.0, "never thinner than a device pixel");
    assert_eq!(p.fill_coordinate(10.3), 10.5);
    let exact = Placement::resolve(EdgeRenderingMode::Automatic, 2.0, true);
    assert!(!exact.sharp);
    assert_eq!(exact.stroke_coordinate(10.3, 2.0), 10.3);
    assert!(Placement::resolve(EdgeRenderingMode::Adaptive, 1.0, true).sharp);
    assert!(!Placement::resolve(EdgeRenderingMode::Adaptive, 1.0, false).sharp);
    assert!(Placement::resolve(EdgeRenderingMode::PreferSpeed, 1.0, false).sharp);
    assert!(!Placement::resolve(EdgeRenderingMode::PreferGeometricAccuracy, 1.0, true).sharp);
}

#[test]
fn dash_arrays_are_multiples_of_the_width() {
    let dashed = plot_stroke(2.0, LineJoin::Round, LineStyle::DashDot.dash_array(), 2.0);
    assert_eq!(dashed.dash_pattern.as_slice(), &[8.0, 2.0, 2.0, 2.0]);
    assert_eq!(dashed.width, 2.0);
    let solid = plot_stroke(2.0, LineJoin::Miter, None, 2.0);
    assert!(solid.dash_pattern.is_empty());
    let zeros = plot_stroke(2.0, LineJoin::Miter, Some(&[0.0, 0.0]), 2.0);
    assert!(zeros.dash_pattern.is_empty(), "an all-zero pattern is solid");
    let device = plot_stroke(3.0, LineJoin::Miter, Some(&[1.0, 1.0]), 3.0);
    assert_eq!(device.dash_pattern.as_slice(), &[3.0, 3.0]);
}

#[test]
fn begin_ignores_a_ratio_that_is_not_a_positive_number() {
    let mut rc = WebGpuRenderContext::new(FontRegistry::new());
    rc.begin(f64::NAN);
    assert_eq!(rc.pixel_ratio(), 1.0);
    rc.begin(-2.0);
    assert_eq!(rc.pixel_ratio(), 1.0);
    rc.begin(1.25);
    assert_eq!(rc.pixel_ratio(), 1.25);
}

#[test]
fn clean_up_closes_clips_a_plot_left_open() {
    let mut rc = WebGpuRenderContext::new(FontRegistry::new());
    rc.begin(1.0);
    rc.push_clip(PlotterRect::new(0.0, 0.0, 5.0, 5.0));
    rc.push_clip(PlotterRect::new(0.0, 0.0, 4.0, 4.0));
    rc.clean_up();
    assert_eq!(rc.clip_count(), 0);
    assert_eq!(count_items(&rc, "Pop"), 2);
}
