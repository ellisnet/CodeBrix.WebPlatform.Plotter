//! The marker helper: the observed geometry of every marker type (the full .NET draw records
//! are compared in `series/tests_line.rs` and `series/tests_scatter.rs`), per-marker sizes and
//! the automatic stroke (a deliberate difference from .NET).

use super::*;
use crate::{EdgeRenderingMode, MarkerType, PlotterColors, ScreenPoint};

fn style(t: MarkerType, outline: &[ScreenPoint]) -> MarkerStyle<'_> {
    MarkerStyle { marker_type: t, outline, fill: PlotterColors::RED, stroke: PlotterColors::BLACK, stroke_thickness: 1.0, edge_rendering_mode: EdgeRenderingMode::Automatic }
}

#[test]
fn each_marker_type_is_one_batched_call_of_the_observed_shape() {
    let pts = [ScreenPoint::new(10.0, 20.0), ScreenPoint::new(30.0, 40.0)];
    let outline = [ScreenPoint::new(0.0, -1.0), ScreenPoint::new(1.0, 1.0), ScreenPoint::new(-1.0, 1.0)];
    let mut b = MarkerBuffers::default();
    let mut rc = RecordingRenderContext::new();
    for t in [MarkerType::None, MarkerType::Circle, MarkerType::Square, MarkerType::Diamond, MarkerType::Triangle, MarkerType::Cross, MarkerType::Plus, MarkerType::Star, MarkerType::Custom] {
        draw_markers(&mut rc, &pts, MarkerSizes::Uniform(3.0), &style(t, &outline), &mut b);
    }
    assert_eq!(rc.calls.len(), 8, "None draws nothing, every other type one call");
    match &rc.calls[0] {
        DrawCall::Ellipses { extents, edge_rendering_mode, .. } => {
            assert_eq!(extents[0], crate::PlotterRect::new(7.0, 17.0, 6.0, 6.0));
            assert_eq!(*edge_rendering_mode, EdgeRenderingMode::PreferGeometricAccuracy);
        }
        other => panic!("{other:?}"),
    }
    assert!(matches!(&rc.calls[1], DrawCall::Rectangles { rectangles, .. } if rectangles.len() == 2));
    match &rc.calls[3] {
        DrawCall::Polygons { polygons, .. } => {
            let p = &polygons[0];
            assert!((p[0].y - (20.0 + 3.0 / 3f64.sqrt())).abs() < 1e-12 && (p[2].y - (20.0 - 6.0 / 3f64.sqrt())).abs() < 1e-12, "{p:?}");
        }
        other => panic!("{other:?}"),
    }
    let segments = |i: usize| match &rc.calls[i] {
        DrawCall::LineSegments { points, .. } => points.len(),
        other => panic!("{other:?}"),
    };
    assert_eq!((segments(4), segments(5), segments(6)), (8, 8, 16));
    match &rc.calls[7] {
        DrawCall::Polygons { polygons, .. } => assert_eq!(polygons[1], vec![ScreenPoint::new(30.0, 37.0), ScreenPoint::new(33.0, 43.0), ScreenPoint::new(27.0, 43.0)]),
        other => panic!("{other:?}"),
    }
}

#[test]
fn per_marker_sizes_and_a_missing_outline() {
    let pts = [ScreenPoint::new(0.0, 0.0), ScreenPoint::new(10.0, 0.0)];
    let mut b = MarkerBuffers::default();
    let mut rc = RecordingRenderContext::new();
    draw_markers(&mut rc, &pts, MarkerSizes::PerMarker(&[1.0, 4.0]), &style(MarkerType::Square, &[]), &mut b);
    draw_markers(&mut rc, &pts, MarkerSizes::Uniform(2.0), &style(MarkerType::Custom, &[]), &mut b);
    draw_marker(&mut rc, ScreenPoint::new(5.0, 5.0), 2.0, &style(MarkerType::Circle, &[]), &mut b);
    assert_eq!(rc.calls.len(), 2, "a Custom marker without an outline draws nothing");
    assert!(matches!(&rc.calls[0], DrawCall::Rectangles { rectangles, .. } if rectangles[1] == crate::PlotterRect::new(6.0, -4.0, 8.0, 8.0)));
}

#[test]
fn the_automatic_stroke_is_the_series_colour_only_for_the_stroke_only_markers() {
    let c = PlotterColors::STEEL_BLUE;
    for t in [MarkerType::Cross, MarkerType::Plus, MarkerType::Star] {
        assert!(is_stroke_only(t));
        assert_eq!(marker_stroke_for(t, PlotterColors::AUTOMATIC, c), c);
        assert_eq!(marker_stroke_for(t, PlotterColors::BLACK, c), PlotterColors::BLACK);
    }
    for t in [MarkerType::Circle, MarkerType::Square, MarkerType::Diamond, MarkerType::Triangle, MarkerType::Custom] {
        assert_eq!(marker_stroke_for(t, PlotterColors::AUTOMATIC, c), PlotterColors::AUTOMATIC);
    }
}
