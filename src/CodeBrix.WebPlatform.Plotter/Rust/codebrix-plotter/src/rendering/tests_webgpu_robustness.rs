//! Robustness of the WebGPU context and the text measurer: a thin sharp fill keeps a device pixel,
//! measured sizes are cached, a dashed line to a far outlier stays bounded, the EVERYTHING clip.

use codebrix_webgpu_animation::text::FontRegistry;

use super::*;
use crate::axes::{AxisPosition, LinearAxis};
use crate::series::LineSeries;
use crate::{DataPoint, EdgeRenderingMode, LineJoin, PlotModel, PlotterColors, PlotterRect, ScreenPoint};

fn roboto() -> Option<FontRegistry> {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../../tests/CodeBrix.WebPlatform.Plotter.Tests/Fonts/Roboto/Roboto.ttf");
    let Ok(bytes) = std::fs::read(path) else {
        println!("SKIPPED: the test font is not beside the crate ({path})");
        return None;
    };
    let fonts = FontRegistry::new();
    fonts.register_font(bytes, Some("Roboto")).unwrap();
    Some(fonts)
}

/// The largest absolute coordinate of the scene's path elements (read from its debug text - the
/// scene has no public item list - where the elements print as `elements: [MoveTo((x, y)),
/// LineTo((x, y)) ...]`): every coordinate the renderer would flatten, stroke and dash.
fn largest_number_in_scene(rc: &WebGpuRenderContext) -> f64 {
    let text = format!("{:?}", rc.scene());
    let start = text.find("elements: [").expect("the scene prints its elements") + "elements: [".len();
    let end = start + text[start..].find("], brushes").expect("the elements end before the brushes");
    text[start..end]
        .split(|c: char| !(c.is_ascii_digit() || c == '.' || c == '-' || c == 'e'))
        .filter_map(|v| v.parse::<f64>().ok())
        .fold(0.0, |m, v| m.max(v.abs()))
}

// ---- thin sharp fills ---------------------------------------------------------------------------

#[test]
fn thin_sharp_bars_keep_one_device_pixel_instead_of_vanishing() {
    for ratio in [1.0, 2.0, 1.25] {
        let mut rc = WebGpuRenderContext::new(FontRegistry::new());
        rc.begin(ratio);
        for i in 0..100 {
            rc.draw_rectangle(PlotterRect::new(10.0 + i as f64 * 0.4, 10.0, 0.3, 100.0), PlotterColors::BLUE, PlotterColors::UNDEFINED, 0.0, EdgeRenderingMode::PreferSharpness);
        }
        assert_eq!(rc.stats().fills, 100, "ratio {ratio}: before the fix most of the 0.3 px bars rounded to nothing");
        rc.begin(ratio);
        for i in 0..100 {
            rc.draw_rectangle(PlotterRect::new(10.0 + i as f64 * 0.4, 10.0, 0.3, 100.0), PlotterColors::BLUE, PlotterColors::UNDEFINED, 0.0, EdgeRenderingMode::PreferGeometricAccuracy);
        }
        assert_eq!(rc.stats().fills, 100, "exact geometry: every bar");
    }
    // A rectangle of no width still draws nothing.
    let mut rc = WebGpuRenderContext::new(FontRegistry::new());
    rc.begin(1.0);
    rc.draw_rectangle(PlotterRect::new(10.0, 10.0, 0.0, 100.0), PlotterColors::BLUE, PlotterColors::UNDEFINED, 0.0, EdgeRenderingMode::PreferSharpness);
    assert_eq!(rc.stats().fills, 0);
}

// ---- text shaped once ---------------------------------------------------------------------------

#[test]
fn every_label_is_shaped_once_not_at_every_layout() {
    let Some(fonts) = roboto() else { return };
    let mut m = PlotModel { title: "Title".into(), ..Default::default() };
    m.axes.push(LinearAxis::new(AxisPosition::Bottom));
    m.axes.push(LinearAxis::new(AxisPosition::Left));
    m.series.push(LineSeries::from_points((0..100).map(|i| DataPoint::new(i as f64, (i as f64).sin()))));
    m.update(true);
    let mut rc = WebGpuRenderContext::new(fonts);
    rc.begin(1.0);
    m.render(&mut rc, PlotterRect::new(0.0, 0.0, 800.0, 500.0));
    let first = rc.measurer().measurements();
    assert!(first > 0);
    for _ in 0..3 {
        rc.begin(1.0);
        m.render(&mut rc, PlotterRect::new(0.0, 0.0, 800.0, 500.0));
    }
    assert_eq!(rc.measurer().measurements(), first, "before the fix every label was measured AND laid out again at every layout");
    // A new font in the registry starts the kept sizes again (the resolution may change).
    let size = rc.measurer().measure_text("Title", None, 12.0, 400.0).unwrap();
    assert!(size.width > 0.0);
}

// ---- a dashed line to a far outlier (the context's side) ----------------------------------------

#[test]
fn a_dashed_line_to_an_outlier_is_clipped_to_a_margin_around_the_clip() {
    let mut rc = WebGpuRenderContext::new(FontRegistry::new());
    rc.begin(1.0);
    rc.push_clip(PlotterRect::new(0.0, 0.0, 800.0, 500.0));
    let to_outlier = [ScreenPoint::new(100.0, 100.0), ScreenPoint::new(400.0, 200.0), ScreenPoint::new(1.0e9, 2.0e9)];
    rc.draw_line(&to_outlier, PlotterColors::BLACK, 1.0, EdgeRenderingMode::Automatic, Some(&[4.0, 2.0]), LineJoin::Miter);
    rc.pop_clip();
    assert!(rc.stats().culled >= 1 && rc.stats().strokes == 1);
    let largest = largest_number_in_scene(&rc);
    assert!(largest < 1.0e4, "before the fix the scene held 1e9 (about 1e8 dashes for the renderer to expand): largest {largest}");
}

#[test]
fn geometry_wholly_outside_the_clip_is_dropped_and_in_view_geometry_is_untouched() {
    let mut rc = WebGpuRenderContext::new(FontRegistry::new());
    rc.begin(1.0);
    rc.push_clip(PlotterRect::new(0.0, 0.0, 800.0, 500.0));
    let far = [ScreenPoint::new(5000.0, 5000.0), ScreenPoint::new(9000.0, 7000.0)];
    rc.draw_line(&far, PlotterColors::BLACK, 1.0, EdgeRenderingMode::Automatic, None, LineJoin::Miter);
    rc.draw_polygon(&far.map(|p| ScreenPoint::new(p.x, -p.y)), PlotterColors::RED, PlotterColors::BLACK, 1.0, EdgeRenderingMode::Automatic, None, LineJoin::Miter);
    rc.draw_ellipse(PlotterRect::new(-9000.0, 10.0, 50.0, 50.0), PlotterColors::RED, PlotterColors::UNDEFINED, 0.0, EdgeRenderingMode::Automatic);
    assert_eq!(rc.stats().culled, 3);
    assert_eq!((rc.stats().strokes, rc.stats().fills), (0, 0), "nothing of them recorded");
    let near = [ScreenPoint::new(10.0, 10.0), ScreenPoint::new(790.0, 490.0), ScreenPoint::new(900.0, 300.0)];
    rc.draw_line(&near, PlotterColors::BLACK, 1.0, EdgeRenderingMode::Automatic, Some(&[2.0, 2.0]), LineJoin::Miter);
    assert_eq!(rc.stats().culled, 3, "a line a little past the clip is handed on unchanged");
    assert_eq!(rc.stats().strokes, 1);
}

#[test]
fn a_polygon_with_a_far_vertex_is_clipped_and_still_filled() {
    let mut rc = WebGpuRenderContext::new(FontRegistry::new());
    rc.begin(2.0);
    rc.push_clip(PlotterRect::new(0.0, 0.0, 800.0, 500.0));
    let poly = [ScreenPoint::new(100.0, 100.0), ScreenPoint::new(1.0e12, 100.0), ScreenPoint::new(100.0, 400.0)];
    rc.draw_polygon(&poly, PlotterColors::RED, PlotterColors::BLACK, 1.0, EdgeRenderingMode::Automatic, Some(&[1.0, 1.0]), LineJoin::Miter);
    assert_eq!((rc.stats().fills, rc.stats().strokes), (1, 1));
    assert!(largest_number_in_scene(&rc) < 2.0e4, "device pixels, ratio 2: {}", largest_number_in_scene(&rc));
}

#[test]
fn without_any_clip_coordinates_are_bounded_by_the_visible_area_or_the_limit() {
    let far = [ScreenPoint::new(10.0, 10.0), ScreenPoint::new(3.0e15, 10.0)];
    let mut rc = WebGpuRenderContext::new(FontRegistry::new());
    rc.begin(1.0);
    rc.draw_line(&far, PlotterColors::BLACK, 1.0, EdgeRenderingMode::Automatic, None, LineJoin::Miter);
    assert!(largest_number_in_scene(&rc) <= 1.0e7 + 1.0, "{}", largest_number_in_scene(&rc));
    rc.begin(1.0);
    rc.set_visible_area(Some(PlotterRect::new(0.0, 0.0, 800.0, 500.0)));
    rc.draw_line(&far, PlotterColors::BLACK, 1.0, EdgeRenderingMode::Automatic, None, LineJoin::Miter);
    assert!(largest_number_in_scene(&rc) < 1.0e4, "{}", largest_number_in_scene(&rc));
    // An infinite clip (PlotterRect::EVERYTHING) is the ±1e7 square, never a NaN rectangle.
    rc.begin(1.0);
    rc.set_visible_area(None);
    rc.push_clip(PlotterRect::EVERYTHING);
    rc.draw_line(&far, PlotterColors::BLACK, 1.0, EdgeRenderingMode::Automatic, None, LineJoin::Miter);
    assert_eq!(rc.stats().strokes, 1);
}

#[test]
fn a_dashed_stroke_with_too_many_dashes_is_drawn_solid() {
    let mut rc = WebGpuRenderContext::new(FontRegistry::new());
    rc.begin(1.0);
    rc.push_clip(PlotterRect::new(0.0, 0.0, 800.0, 500.0));
    // 100,000 zigzag segments inside the view, each about 490 px long: some 4.9e7 px of a 2 px dash pattern.
    let zigzag: Vec<ScreenPoint> = (0..100_000).map(|i| ScreenPoint::new(10.0 + (i % 700) as f64, if i % 2 == 0 { 5.0 } else { 495.0 })).collect();
    rc.draw_line(&zigzag, PlotterColors::BLACK, 1.0, EdgeRenderingMode::Automatic, Some(&[1.0, 1.0]), LineJoin::Miter);
    assert_eq!(rc.stats().solid_for_too_many_dashes, 1);
    // An ordinary dashed line keeps its dashes.
    rc.draw_line(&[ScreenPoint::new(0.0, 0.0), ScreenPoint::new(800.0, 500.0)], PlotterColors::BLACK, 1.0, EdgeRenderingMode::Automatic, Some(&[4.0, 2.0]), LineJoin::Miter);
    assert_eq!(rc.stats().solid_for_too_many_dashes, 1);
    const { assert!(MAX_DASHES_PER_STROKE >= 100_000.0) };
}


#[test]
fn an_everything_clip_is_the_limit_square_and_keeps_what_is_drawn_inside_it() {
    // clamped_rect once computed the far edge of PlotterRect::EVERYTHING as -inf + inf = NaN, so the clip layer became Rect::ZERO and nothing inside it showed.
    let mut rc = WebGpuRenderContext::new(FontRegistry::new());
    rc.begin(1.0);
    rc.push_clip(PlotterRect::EVERYTHING);
    // The clip layer's shape alone is in the scene: its far corner is the +1e7 limit.
    assert_eq!(largest_number_in_scene(&rc), 1.0e7, "the clip layer's rectangle");
    let text = format!("{:?}", rc.scene());
    assert!(text.contains("10000000.0"), "{text}");
    rc.draw_rectangle(PlotterRect::new(10.0, 10.0, 50.0, 20.0), PlotterColors::RED, PlotterColors::UNDEFINED, 0.0, EdgeRenderingMode::Automatic);
    rc.pop_clip();
    assert!(rc.stats().fills >= 1, "{:?}", rc.stats());
    assert_eq!(super::webgpu_geometry::clamped_rect(PlotterRect::EVERYTHING).map(|r| (r.x0, r.y0, r.x1, r.y1)), Some((-1.0e7, -1.0e7, 1.0e7, 1.0e7)));
}
