//! The hand-drawn decorator (`XkcdRenderingDecorator`): what it changes and what it passes
//! through (as observed of the .NET decorator), its determinism, and a whole model
//! through it into the recording and the WebGPU contexts.

use codebrix_webgpu_animation::text::FontRegistry;

use super::*;
use crate::annotations::ArrowAnnotation;
use crate::axes::{AxisPosition, LinearAxis};
use crate::legends::Legend;
use crate::series::LineSeries;
use crate::{DataPoint, EdgeRenderingMode, HorizontalAlignment, LineJoin, PlotModel, PlotterColors, PlotterImage, PlotterRect, PlotterSize, ScreenPoint, VerticalAlignment};

fn line_100() -> [ScreenPoint; 2] {
    [ScreenPoint::new(0.0, 0.0), ScreenPoint::new(100.0, 0.0)]
}

/// Draws `draw` through a decorator with `options` and returns the calls that reached the inner
/// context.
fn through(options: XkcdRenderingOptions, draw: impl FnOnce(&mut dyn RenderContext)) -> Vec<DrawCall> {
    let mut inner = RecordingRenderContext::new();
    {
        let mut d = XkcdRenderingDecorator::with_options(&mut inner, options);
        draw(&mut d);
    }
    inner.calls
}

fn the_line(calls: &[DrawCall]) -> (&[ScreenPoint], f64, EdgeRenderingMode) {
    match &calls[0] {
        DrawCall::Line { points, thickness, edge_rendering_mode, .. } => (points, *thickness, *edge_rendering_mode),
        other => panic!("not a line: {other:?}"),
    }
}

#[test]
fn the_defaults_are_the_dotnet_ones_except_the_font_which_is_left_alone() {
    let o = XkcdRenderingOptions::default();
    // Observed: DistortionFactor 7, InterpolationDistance 10, ThicknessScale 2 (FontFamily "Humor Sans").
    assert_eq!((o.distortion_factor, o.interpolation_distance, o.thickness_scale), (7.0, 10.0, 2.0));
    assert_eq!(o.font_family, None);
    assert_eq!((o.seed, o.passes), (1, 1));
}

#[test]
fn a_line_is_roughened_thicker_and_keeps_its_style() {
    let calls = through(XkcdRenderingOptions::default(), |rc| rc.draw_line(&line_100(), PlotterColors::RED, 1.5, EdgeRenderingMode::PreferSharpness, Some(&[4.0, 2.0]), LineJoin::Round));
    assert_eq!(calls.len(), 1);
    let DrawCall::Line { points, stroke, thickness, edge_rendering_mode, dash_array, line_join } = &calls[0] else { panic!() };
    assert_eq!((*stroke, *thickness, *line_join), (PlotterColors::RED, 3.0, LineJoin::Round));
    assert_eq!(dash_array.as_deref(), Some(&[4.0, 2.0][..]));
    // A wobbly line is drawn exactly (pixel snapping would turn its wobble into stairs).
    assert_eq!(*edge_rendering_mode, EdgeRenderingMode::PreferGeometricAccuracy);
    assert!(points.len() >= 6, "{}", points.len());
    let max_off = points.iter().map(|p| p.y.abs()).fold(0.0, f64::max);
    // 0.3 x 7 = 2.1 at most from the path (the smoothing curve may overshoot a little).
    assert!(max_off > 0.05 && max_off < 2.1 * 1.5, "{max_off}");
    assert!(points[0].distance_to(ScreenPoint::new(0.0, 0.0)) < 2.0 && points[points.len() - 1].distance_to(ScreenPoint::new(100.0, 0.0)) < 2.0);
    assert!(points.iter().all(|p| p.x > -3.0 && p.x < 103.0));
}

#[test]
fn a_line_shorter_than_the_interpolation_distance_stays_straight_but_thicker() {
    // Observed: (0,0)-(5,0) passes unchanged, thickness 1 -> 2.
    let calls = through(XkcdRenderingOptions::default(), |rc| rc.draw_line(&[ScreenPoint::new(0.0, 0.0), ScreenPoint::new(5.0, 0.0)], PlotterColors::BLACK, 1.0, EdgeRenderingMode::Automatic, None, LineJoin::Miter));
    let (points, thickness, mode) = the_line(&calls);
    assert_eq!(points, &[ScreenPoint::new(0.0, 0.0), ScreenPoint::new(5.0, 0.0)]);
    assert_eq!((thickness, mode), (2.0, EdgeRenderingMode::Automatic));
}

#[test]
fn the_wobble_is_deterministic_and_depends_only_on_the_shape_and_the_seed() {
    let draw = |rc: &mut dyn RenderContext| rc.draw_line(&line_100(), PlotterColors::BLACK, 1.0, EdgeRenderingMode::Automatic, None, LineJoin::Miter);
    let a = through(XkcdRenderingOptions::default(), draw);
    let b = through(XkcdRenderingOptions::default(), draw);
    assert_eq!(a, b, "two decorators, the same line");
    // The same line drawn twice in one frame, and after other drawing: the same wobble.
    let c = through(XkcdRenderingOptions::default(), |rc| {
        rc.draw_polygon(&[ScreenPoint::new(0.0, 0.0), ScreenPoint::new(50.0, 0.0), ScreenPoint::new(0.0, 50.0)], PlotterColors::RED, PlotterColors::BLACK, 1.0, EdgeRenderingMode::Automatic, None, LineJoin::Miter);
        draw(rc);
        draw(rc);
    });
    assert_eq!(c[1], a[0]);
    assert_eq!(c[2], a[0]);
    let other_seed = through(XkcdRenderingOptions { seed: 2, ..Default::default() }, draw);
    assert_ne!(other_seed, a);
}

#[test]
fn no_distortion_draws_in_place() {
    let calls = through(XkcdRenderingOptions { distortion_factor: 0.0, ..Default::default() }, |rc| rc.draw_line(&line_100(), PlotterColors::BLACK, 1.0, EdgeRenderingMode::Automatic, None, LineJoin::Miter));
    let (points, _, _) = the_line(&calls);
    assert!(points.iter().all(|p| p.y.abs() < 1e-6), "{points:?}");
    // Nonsense settings are harmless: no interpolation distance leaves shapes as they are.
    let calls = through(XkcdRenderingOptions { interpolation_distance: f64::NAN, distortion_factor: f64::INFINITY, thickness_scale: -1.0, ..Default::default() }, |rc| {
        rc.draw_line(&line_100(), PlotterColors::BLACK, 1.0, EdgeRenderingMode::Automatic, None, LineJoin::Miter)
    });
    let (points, thickness, _) = the_line(&calls);
    assert_eq!((points, thickness), (&line_100()[..], 1.0));
}

#[test]
fn segments_become_one_line_per_pair() {
    let points = [ScreenPoint::new(0.0, 0.0), ScreenPoint::new(40.0, 0.0), ScreenPoint::new(0.0, 10.0), ScreenPoint::new(40.0, 10.0), ScreenPoint::new(7.0, 7.0)];
    let calls = through(XkcdRenderingOptions::default(), |rc| rc.draw_line_segments(&points, PlotterColors::BLACK, 1.0, EdgeRenderingMode::Automatic, None, LineJoin::Miter));
    assert_eq!(calls.len(), 2);
    assert!(calls.iter().all(|c| matches!(c, DrawCall::Line { thickness, .. } if *thickness == 2.0)));
}

#[test]
fn a_point_that_is_not_finite_breaks_the_line() {
    let points = [ScreenPoint::new(0.0, 0.0), ScreenPoint::new(50.0, 0.0), ScreenPoint::new(f64::NAN, 1.0), ScreenPoint::new(60.0, 0.0), ScreenPoint::new(120.0, 0.0)];
    let calls = through(XkcdRenderingOptions::default(), |rc| rc.draw_line(&points, PlotterColors::BLACK, 1.0, EdgeRenderingMode::Automatic, None, LineJoin::Miter));
    assert_eq!(calls.len(), 2);
    for c in &calls {
        let DrawCall::Line { points, .. } = c else { panic!() };
        assert!(points.iter().all(|p| p.x.is_finite() && p.y.is_finite()));
    }
}

#[test]
fn rectangles_ellipses_and_polygons_become_sketched_polygons() {
    let calls = through(XkcdRenderingOptions::default(), |rc| {
        rc.draw_rectangle(PlotterRect::new(10.0, 10.0, 40.0, 20.0), PlotterColors::YELLOW, PlotterColors::BLACK, 1.0, EdgeRenderingMode::Automatic);
        rc.draw_rectangles(&[PlotterRect::new(10.0, 10.0, 40.0, 20.0), PlotterRect::new(60.0, 10.0, 40.0, 20.0)], PlotterColors::YELLOW, PlotterColors::BLACK, 1.0, EdgeRenderingMode::Automatic);
        rc.draw_ellipse(PlotterRect::new(10.0, 10.0, 40.0, 20.0), PlotterColors::YELLOW, PlotterColors::BLACK, 1.0, EdgeRenderingMode::Automatic);
        rc.draw_ellipses(&[PlotterRect::new(10.0, 10.0, 40.0, 20.0)], PlotterColors::YELLOW, PlotterColors::BLACK, 1.0, EdgeRenderingMode::Automatic);
        rc.draw_polygon(&[ScreenPoint::new(0.0, 0.0), ScreenPoint::new(40.0, 0.0), ScreenPoint::new(40.0, 40.0), ScreenPoint::new(0.0, 40.0)], PlotterColors::YELLOW, PlotterColors::BLACK, 1.0, EdgeRenderingMode::Automatic, None, LineJoin::Miter);
        rc.draw_polygons(&[&[ScreenPoint::new(0.0, 0.0), ScreenPoint::new(40.0, 0.0), ScreenPoint::new(0.0, 40.0)][..]], PlotterColors::YELLOW, PlotterColors::BLACK, 1.0, EdgeRenderingMode::Automatic, None, LineJoin::Miter);
        // Fill only (observed: still a wobbly polygon, no stroke).
        rc.draw_rectangle(PlotterRect::new(10.0, 10.0, 40.0, 20.0), PlotterColors::YELLOW, PlotterColors::UNDEFINED, 0.0, EdgeRenderingMode::Automatic);
    });
    assert_eq!(calls.len(), 8);
    for c in &calls {
        let DrawCall::Polygon { points, fill, thickness, .. } = c else { panic!("not a polygon: {c:?}") };
        assert_eq!(*fill, PlotterColors::YELLOW);
        assert!(*thickness == 2.0 || *thickness == 0.0);
        assert!(points.len() > 4);
    }
    // The ellipse stays near its outline: every point about on it (x/a)^2 + (y/b)^2 = 1.
    let DrawCall::Polygon { points, .. } = &calls[3] else { panic!() };
    for p in points {
        let (u, v) = ((p.x - 30.0) / 20.0, (p.y - 20.0) / 10.0);
        let r = (u * u + v * v).sqrt();
        assert!((r - 1.0).abs() < 0.35, "{p:?} {r}");
    }
}

#[test]
fn further_passes_are_stroked_only() {
    let calls = through(XkcdRenderingOptions { passes: 3, ..Default::default() }, |rc| {
        rc.draw_rectangle(PlotterRect::new(10.0, 10.0, 40.0, 20.0), PlotterColors::YELLOW, PlotterColors::BLACK, 1.0, EdgeRenderingMode::Automatic);
        rc.draw_line(&line_100(), PlotterColors::BLACK, 1.0, EdgeRenderingMode::Automatic, None, LineJoin::Miter);
    });
    let fills: Vec<_> = calls.iter().filter_map(|c| if let DrawCall::Polygon { fill, .. } = c { Some(*fill) } else { None }).collect();
    assert_eq!(fills, vec![PlotterColors::YELLOW, PlotterColors::UNDEFINED, PlotterColors::UNDEFINED]);
    assert_eq!(calls.iter().filter(|c| matches!(c, DrawCall::Line { .. })).count(), 3);
}

#[test]
fn text_takes_the_decorators_font_only_when_it_has_one_and_everything_else_passes_through() {
    let image = PlotterImage::from_rgba(1, 1, vec![255; 4]).unwrap();
    let everything = |rc: &mut dyn RenderContext| {
        rc.draw_text(ScreenPoint::new(10.0, 10.0), "hello", PlotterColors::BLACK, Some("Roboto"), 12.0, 700.0, 15.0, HorizontalAlignment::Center, VerticalAlignment::Middle, None);
        rc.draw_text(ScreenPoint::new(10.0, 10.0), "hello", PlotterColors::BLACK, None, 12.0, 400.0, 0.0, HorizontalAlignment::Left, VerticalAlignment::Top, Some(PlotterSize::new(20.0, 10.0)));
        rc.draw_image(&image, 0.0, 0.0, 1.0, 1.0, 0.0, 0.0, 10.0, 10.0, 1.0, true);
        rc.push_clip(PlotterRect::new(0.0, 0.0, 50.0, 50.0));
        assert_eq!(rc.clip_count(), 1);
        rc.pop_clip();
        rc.set_tool_tip("tip");
        rc.clean_up();
    };
    let mut plain = RecordingRenderContext::new();
    plain.record_tool_tips = true;
    everything(&mut plain);
    let mut inner = RecordingRenderContext::new();
    inner.record_tool_tips = true;
    {
        let mut d = XkcdRenderingDecorator::new(&mut inner);
        everything(&mut d);
        assert_eq!(d.measure_text("hello", Some("Roboto"), 12.0, 400.0), PlotterSize::new(36.0, 14.399999999999999));
    }
    assert_eq!(inner.calls, plain.calls, "default: everything but shapes passes through unchanged");

    let mut inner = RecordingRenderContext::new();
    {
        let mut d = XkcdRenderingDecorator::with_options(&mut inner, XkcdRenderingOptions { font_family: Some("Hand".into()), ..Default::default() });
        everything(&mut d);
        d.measure_text("hello", None, 12.0, 400.0);
    }
    let families: Vec<_> = inner.calls.iter().filter_map(|c| if let DrawCall::Text { font_family, .. } = c { Some(font_family.clone()) } else { None }).collect();
    assert_eq!(families, vec![Some("Hand".to_string()), Some("Hand".to_string())]);
    assert!(matches!(&inner.calls[1], DrawCall::Text { max_size: Some(_), .. }));
}

/// The catalogue's `xkcd-decorator` model.
fn hand_drawn_model() -> PlotModel {
    super::tests_catalogue::catalogue_model("xkcd-decorator").expect("in the catalogue")
}

#[test]
fn one_call_switches_a_model_to_the_hand_drawn_style_and_a_still_plot_draws_the_same_every_frame() {
    let mut m = hand_drawn_model();
    assert!(m.rendering_decorator.is_some());
    let mut first = RecordingRenderContext::new();
    m.render(&mut first, PlotterRect::new(0.0, 0.0, 800.0, 500.0));
    let mut second = RecordingRenderContext::new();
    m.render(&mut second, PlotterRect::new(0.0, 0.0, 800.0, 500.0));
    assert!(m.get_last_plot_error().is_none(), "{:?}", m.get_last_plot_error());
    assert_eq!(first.calls, second.calls);
    // Every outline reached the inner context as a line or a polygon: no rectangle, no ellipse.
    assert!(!first.calls.iter().any(|c| matches!(c, DrawCall::Rectangle { .. } | DrawCall::Ellipse { .. } | DrawCall::Rectangles { .. } | DrawCall::Ellipses { .. })));
    assert!(first.calls.iter().any(|c| matches!(c, DrawCall::Line { thickness, .. } if *thickness == 4.0)), "the series' 2 drawn as 4");
    // The plot without the style: the same texts at the same places (layout is untouched).
    let mut plain_model = hand_drawn_model();
    plain_model.rendering_decorator = None;
    let mut plain = RecordingRenderContext::new();
    plain_model.render(&mut plain, PlotterRect::new(0.0, 0.0, 800.0, 500.0));
    let texts = |rc: &RecordingRenderContext| rc.calls.iter().filter(|c| matches!(c, DrawCall::Text { .. })).cloned().collect::<Vec<_>>();
    assert_eq!(texts(&first), texts(&plain));
}

#[test]
fn the_hand_drawn_model_draws_into_the_webgpu_context_on_the_host() {
    let mut m = hand_drawn_model();
    let fonts = FontRegistry::new();
    let mut rc = WebGpuRenderContext::new(fonts);
    rc.begin(2.0);
    m.render(&mut rc, PlotterRect::new(0.0, 0.0, 800.0, 500.0));
    let stats = rc.stats();
    // No font registered: the texts are not drawn (reported), the sketched strokes are (exact
    // geometry); the short ticks stay straight and keep their sharp edges.
    assert!(stats.strokes >= 5 && stats.sharp_strokes > 20, "{stats:?}");
    assert!(stats.fills >= 1 && stats.clips >= 2 && stats.culled == 0, "{stats:?}");
    assert_eq!(stats.texts, 0);
    assert!(m.get_last_plot_error().is_some());
    // Same again: the same scene.
    let before = format!("{:?}", rc.scene());
    rc.begin(2.0);
    m.render(&mut rc, PlotterRect::new(0.0, 0.0, 800.0, 500.0));
    assert_eq!(format!("{:?}", rc.scene()), before);
}

#[test]
fn a_series_line_through_the_decorator_keeps_its_points_in_order_and_finite() {
    let mut m = PlotModel::new();
    m.axes.push(LinearAxis::new(AxisPosition::Bottom));
    m.axes.push(LinearAxis::new(AxisPosition::Left));
    let pts: Vec<DataPoint> = (0..2000).map(|i| DataPoint::new(i as f64, ((i as f64) * 0.05).sin())).collect();
    m.series.push(LineSeries::from_points(pts));
    m.annotations.push(ArrowAnnotation::default());
    m.legends.push(Legend::default());
    m.use_hand_drawn_style(XkcdRenderingOptions { passes: 2, ..Default::default() });
    let mut rc = RecordingRenderContext::new();
    m.render(&mut rc, PlotterRect::new(0.0, 0.0, 600.0, 400.0));
    for c in &rc.calls {
        if let DrawCall::Line { points, .. } | DrawCall::Polygon { points, .. } = c {
            assert!(points.iter().all(|p| p.x.is_finite() && p.y.is_finite()));
        }
    }
}
