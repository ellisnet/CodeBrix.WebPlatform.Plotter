//! Tests of `rendering::clipping` (geometry far outside the view, a dashed line to an outlier a
//! billion pixels away, series that generate unbounded geometry): the clippers, the cubic splitter, the clipping context, and the model drawing
//! through it.

use super::clipping::{clip_segment, dash_period, for_each_cubic_piece, inflated_clip, ClipBuffers, ClipResult, ClippingRenderContext, CubicPiece};
use super::{DrawCall, RecordingRenderContext, RenderContext};
use crate::axes::{AxisPosition, LinearAxis};
use crate::series::LineSeries;
use crate::{DataPoint, EdgeRenderingMode, LineJoin, LineStyle, PlotModel, PlotterColors, PlotterRect, ScreenPoint};

fn sp(x: f64, y: f64) -> ScreenPoint {
    ScreenPoint::new(x, y)
}

const RECT: PlotterRect = PlotterRect { left: 0.0, top: 0.0, width: 600.0, height: 400.0 };

/// Every coordinate of every recorded line, segment and polygon.
fn coordinates(rc: &RecordingRenderContext) -> Vec<f64> {
    let mut out = Vec::new();
    for c in &rc.calls {
        match c {
            DrawCall::Line { points, .. } | DrawCall::LineSegments { points, .. } | DrawCall::Polygon { points, .. } => out.extend(points.iter().flat_map(|p| [p.x, p.y])),
            DrawCall::Polygons { polygons, .. } => out.extend(polygons.iter().flatten().flat_map(|p| [p.x, p.y])),
            _ => {}
        }
    }
    out
}

/// The summed length of the recorded lines.
fn line_length(rc: &RecordingRenderContext) -> f64 {
    rc.lines().iter().map(|l| l.windows(2).map(|w| w[0].distance_to(w[1])).sum::<f64>()).sum()
}

#[test]
fn a_polyline_inside_the_rectangle_is_reported_inside_and_left_alone() {
    let mut b = ClipBuffers::new();
    let pts = [sp(0.0, 0.0), sp(600.0, 400.0), sp(300.0, 10.0)];
    assert_eq!(b.clip_polyline(&pts, RECT), ClipResult::Inside);
    // NaN points do not count (they are handed on as before clipping).
    assert_eq!(b.clip_polyline(&[sp(1.0, 1.0), sp(f64::NAN, 3.0), sp(2.0, 2.0)], RECT), ClipResult::Inside);
}

#[test]
fn a_polyline_that_leaves_and_comes_back_is_cut_into_runs() {
    let mut b = ClipBuffers::new();
    let pts = [sp(100.0, 100.0), sp(100.0, -100.0), sp(200.0, -100.0), sp(200.0, 100.0), sp(300.0, 100.0)];
    assert_eq!(b.clip_polyline(&pts, RECT), ClipResult::Clipped);
    let runs: Vec<Vec<ScreenPoint>> = b.runs().map(|r| r.to_vec()).collect();
    assert_eq!(runs, vec![vec![sp(100.0, 100.0), sp(100.0, 0.0)], vec![sp(200.0, 0.0), sp(200.0, 100.0), sp(300.0, 100.0)]]);
    // A polyline wholly outside: nothing.
    assert_eq!(b.clip_polyline(&[sp(-10.0, -10.0), sp(-20.0, 500.0)], RECT), ClipResult::Clipped);
    assert_eq!(b.runs().count(), 0);
    // A segment crossing the whole rectangle keeps its middle.
    b.clip_polyline(&[sp(-100.0, 200.0), sp(700.0, 200.0)], RECT);
    assert_eq!(b.runs().next().unwrap(), &[sp(0.0, 200.0), sp(600.0, 200.0)]);
}

#[test]
fn a_far_end_costs_no_precision_where_the_segment_crosses_the_edge() {
    // A chord at the screen to a point 1.2e18 units above.
    let (p, q) = clip_segment(sp(300.0, 200.0), sp(0.0, -1.2e18), RECT).unwrap();
    assert_eq!(p, sp(300.0, 200.0));
    assert_eq!(q.y, 0.0);
    assert!((q.x - 300.0).abs() < 1e-9, "{q:?}");
    let (p, q) = clip_segment(sp(0.0, -1.2e18), sp(300.0, 200.0), RECT).unwrap();
    assert_eq!((p.y, q), (0.0, sp(300.0, 200.0)));
    assert!((p.x - 300.0).abs() < 1e-9, "{p:?}");
    // An infinite coordinate stands for the edge on its side - reached parallel to the axis when
    // only one coordinate is infinite; NaN: nothing.
    assert_eq!(clip_segment(sp(1.0, 1.0), sp(f64::INFINITY, 2.0), RECT), Some((sp(1.0, 1.0), sp(RECT.right(), 1.0))));
    assert!(clip_segment(sp(f64::NAN, 1.0), sp(2.0, 2.0), RECT).is_none());
}

#[test]
fn segments_are_clipped_pair_by_pair_and_invisible_pairs_dropped() {
    let mut b = ClipBuffers::new();
    let pts = [sp(10.0, 10.0), sp(20.0, 20.0), sp(-50.0, -50.0), sp(-60.0, -10.0), sp(300.0, 500.0), sp(300.0, 300.0)];
    assert_eq!(b.clip_segments(&pts, RECT), ClipResult::Clipped);
    assert_eq!(b.segments(), &[sp(10.0, 10.0), sp(20.0, 20.0), sp(300.0, 400.0), sp(300.0, 300.0)]);
}

#[test]
fn a_polygon_is_cut_to_the_rectangle() {
    let mut b = ClipBuffers::new();
    // A square sticking out to the right and below.
    let sq = [sp(500.0, 300.0), sp(700.0, 300.0), sp(700.0, 500.0), sp(500.0, 500.0)];
    assert_eq!(b.clip_polygon(&sq, RECT), ClipResult::Clipped);
    let mut got = b.polygon().to_vec();
    got.dedup();
    for p in &got {
        assert!(RECT.contains_point(*p), "{p:?}");
    }
    let area = |ps: &[ScreenPoint]| (0..ps.len()).map(|i| ps[i].x * ps[(i + 1) % ps.len()].y - ps[(i + 1) % ps.len()].x * ps[i].y).sum::<f64>().abs() * 0.5;
    assert_eq!(area(&got), 100.0 * 100.0);
    // A triangle with a vertex a billion units away: bounded, and it still covers the view's part.
    let tri = [sp(100.0, 100.0), sp(200.0, 100.0), sp(150.0, 1.0e9)];
    b.clip_polygon(&tri, RECT);
    assert!(b.polygon().len() >= 3 && b.polygon().iter().all(|p| RECT.contains_point(*p)));
    // Wholly outside: nothing left.
    b.clip_polygon(&[sp(-5.0, -5.0), sp(-1.0, -5.0), sp(-1.0, -1.0)], RECT);
    assert!(b.polygon().is_empty());
}

#[test]
fn a_cubic_wholly_inside_is_one_visible_piece_and_a_huge_one_a_bounded_number() {
    let mut pieces: Vec<CubicPiece> = Vec::new();
    for_each_cubic_piece([sp(10.0, 10.0), sp(50.0, 300.0), sp(400.0, 300.0), sp(500.0, 20.0)], RECT, &mut |c| pieces.push(c));
    assert_eq!(pieces.len(), 1);
    assert!(pieces[0].visible && pieces[0].s0 == 0.0 && pieces[0].s1 == 1.0);
    pieces.clear();
    for_each_cubic_piece([sp(300.0, 200.0), sp(300.0, -4.0e11), sp(300.0, -8.0e11), sp(300.0, -1.2e12)], RECT, &mut |c| pieces.push(c));
    assert!(pieces.len() < 400, "{} pieces", pieces.len());
    // In order, contiguous, from 0 to 1, ending at the curve's end.
    assert_eq!(pieces[0].s0, 0.0);
    assert_eq!(pieces.last().unwrap().s1, 1.0);
    assert!(pieces.windows(2).all(|w| w[0].s1 == w[1].s0));
    assert_eq!(pieces.last().unwrap().end, sp(300.0, -1.2e12));
    assert!(pieces.iter().any(|c| c.visible) && pieces.iter().any(|c| !c.visible));
}

#[test]
fn the_clipping_context_hands_in_view_geometry_on_unchanged_and_clips_the_rest() {
    let mut rec = RecordingRenderContext::new();
    let mut buffers = ClipBuffers::new();
    let red = PlotterColors::RED;
    let mode = EdgeRenderingMode::Automatic;
    {
        let mut rc = ClippingRenderContext::new(&mut rec, &mut buffers);
        // No clip yet: nothing is clipped.
        rc.draw_line(&[sp(0.0, 0.0), sp(1.0e12, 0.0)], red, 1.0, mode, None, LineJoin::Miter);
        rc.push_clip(RECT);
        rc.push_clip(PlotterRect::new(100.0, 100.0, 200.0, 100.0));
        rc.draw_line(&[sp(150.0, 150.0), sp(-300.0, 120.0)], red, 1.0, mode, None, LineJoin::Miter); // within the margin
        rc.draw_line(&[sp(150.0, 150.0), sp(1.0e12, 150.0)], red, 1.0, mode, Some(&[4.0, 1.0]), LineJoin::Miter);
        let inside: [&[ScreenPoint]; 1] = [&[sp(110.0, 110.0), sp(120.0, 110.0), sp(115.0, 120.0)]];
        let far: [&[ScreenPoint]; 3] = [inside[0], &[sp(1.0e9, 0.0), sp(1.0e9 + 1.0, 0.0), sp(1.0e9, 1.0)], inside[0]];
        rc.draw_polygons(&inside, red, red, 1.0, mode, None, LineJoin::Miter);
        rc.draw_polygons(&far, red, red, 1.0, mode, None, LineJoin::Miter);
        rc.pop_clip();
        rc.pop_clip();
        assert_eq!(rc.clip_count(), 0);
    }
    let lines = rec.lines();
    assert_eq!(lines[0], &[sp(0.0, 0.0), sp(1.0e12, 0.0)]);
    assert_eq!(lines[1], &[sp(150.0, 150.0), sp(-300.0, 120.0)]);
    // Clipped at the inner clip grown by twice the outer clip's larger side plus the margin.
    let limit = inflated_clip(PlotterRect::new(100.0, 100.0, 200.0, 100.0), RECT, 1.0);
    assert_eq!(lines[2], &[sp(150.0, 150.0), sp(limit.right(), 150.0)]);
    let polys: Vec<usize> = rec.calls.iter().filter_map(|c| if let DrawCall::Polygons { polygons, .. } = c { Some(polygons.len()) } else { None }).collect();
    // The in-view batch is one call; the batch with a far polygon is split around it (dropped).
    assert_eq!(polys, vec![1, 1, 1]);
}

/// A dashed line to an outlier a billion pixels away.
#[test]
fn a_dashed_line_to_a_far_outlier_reaches_the_context_bounded() {
    let mut m = PlotModel::new();
    m.axes.push(LinearAxis::new(AxisPosition::Bottom));
    let mut y = LinearAxis::new(AxisPosition::Left);
    y.minimum = 0.0;
    y.maximum = 10.0;
    m.axes.push(y);
    let mut l = LineSeries::from_points([DataPoint::new(0.0, 1.0), DataPoint::new(1.0, 3.0e7), DataPoint::new(2.0, 2.0), DataPoint::new(3.0, 4.0)]);
    l.line_style = LineStyle::Dash;
    m.series.push(l);
    m.update(true);
    let mut rc = RecordingRenderContext::new();
    m.render(&mut rc, RECT);
    assert!(m.get_last_plot_error().is_none());
    let worst = coordinates(&rc).iter().fold(0.0f64, |a, c| a.max(c.abs()));
    // Before: about 1e9. Now: within the inflated clip (a few plot sizes).
    assert!(worst < 5_000.0, "largest coordinate {worst}");
    // The stroke the context dashes is proportional to the view, not to the outlier.
    assert!(line_length(&rc) < 20_000.0, "stroked length {}", line_length(&rc));
    // The part of the line inside the plot is still drawn: a run that ends with the last two
    // (in-view) points, unclipped.
    let pa = m.plot_area();
    let last = rc.lines().into_iter().find(|l| l.len() >= 3 && l[l.len() - 2..].iter().all(|p| pa.contains_point(*p)));
    assert!(last.is_some(), "the in-view segment is drawn");
}

// ---- infinite and huge coordinates, the dash phase of a clipped line ------------------------

#[test]
fn an_infinite_point_stands_for_the_edge_on_its_side() {
    let r = PlotterRect::new(0.0, 0.0, 100.0, 100.0);
    let mut b = ClipBuffers::new();
    // A polygon with an infinitely far vertex is cut at the bottom edge (it was left out).
    assert_eq!(b.clip_polygon(&[sp(10.0, 10.0), sp(90.0, 10.0), sp(50.0, f64::INFINITY)], r), ClipResult::Clipped);
    let p = b.polygon();
    assert!(p.len() >= 3 && p.iter().all(|q| q.x.is_finite() && q.y.is_finite()), "{p:?}");
    assert!(p.iter().any(|q| q.y == 100.0), "{p:?}");
    // A polyline to an infinitely far point runs to the edge; a NaN point still breaks it.
    assert_eq!(b.clip_polyline(&[sp(10.0, 50.0), sp(f64::INFINITY, 50.0)], r), ClipResult::Clipped);
    assert_eq!(b.runs().collect::<Vec<_>>(), [&[sp(10.0, 50.0), sp(100.0, 50.0)][..]]);
    assert_eq!(b.clip_polyline(&[sp(10.0, 10.0), sp(200.0, 10.0), sp(f64::NAN, 3.0), sp(20.0, 20.0), sp(30.0, 30.0)], r), ClipResult::Clipped);
    assert_eq!(b.runs().count(), 2);
}

#[test]
fn huge_coordinates_are_cut_without_overflowing() {
    let r = PlotterRect::new(0.0, 0.0, 100.0, 100.0);
    let (p, q) = clip_segment(sp(-1e308, -1e308), sp(1e308, 1e308), r).expect("the diagonal crosses the rectangle");
    assert!((p.x - 0.0).abs() < 1e-6 && (p.y - 0.0).abs() < 1e-6 && (q.x - 100.0).abs() < 1e-6 && (q.y - 100.0).abs() < 1e-6, "{p:?} {q:?}");
    let (p, q) = clip_segment(sp(50.0, 50.0), sp(1e305, -1e305), r).expect("from inside");
    assert_eq!(p, sp(50.0, 50.0));
    assert!((q.x - 100.0).abs() < 1e-6 && (q.y - 0.0).abs() < 1e-6, "{q:?}");
    let mut b = ClipBuffers::new();
    assert_eq!(b.clip_polygon(&[sp(-1e308, -1e308), sp(1e308, -1e308), sp(1e308, 1e308), sp(-1e308, 1e308)], r), ClipResult::Clipped);
    assert_eq!(b.polygon().len(), 4, "{:?}", b.polygon());
    // Ordinary coordinates take the same expression as before (bit for bit).
    let (_, q) = clip_segment(sp(10.0, 20.0), sp(250.0, 70.0), r).unwrap();
    assert_eq!(q.y, 20.0 + (70.0 - 20.0) * (100.0 - 10.0) / (250.0 - 10.0));
}

#[test]
fn a_clipped_dashed_run_keeps_the_dash_phase_of_the_whole_line_while_panned() {
    // The inflated rectangle of a 600 x 400 plot; a dashed line from far
    // outside, panned by a few pixels: the phase at a point fixed to the line must not move.
    let r = PlotterRect::new(-1224.0, -1224.0, 600.0 + 2448.0, 400.0 + 2448.0);
    let dashes = [4.0, 1.0];
    let period = dash_period(Some(&dashes), 2.0).unwrap();
    assert_eq!(period, 10.0);
    assert_eq!(dash_period(Some(&[3.0]), 1.0), Some(6.0));
    assert_eq!(dash_period(None, 1.0), None);
    let mut b = ClipBuffers::new();
    for dx in [0.0, 3.0, 7.0, 0.25] {
        let pts = [sp(-1.0e5 + dx, 50.0), sp(-3.0e4 + dx, 50.0), sp(300.0 + dx, 50.0)];
        assert_eq!(b.clip_polyline_dashed(&pts, r, Some(period)), ClipResult::Clipped);
        let run: Vec<ScreenPoint> = b.runs().next().unwrap().to_vec();
        let at = 100.0 + dx; // a point that moves with the line
        let phase_clipped = (at - run[0].x).rem_euclid(period);
        let phase_whole = (at - pts[0].x).rem_euclid(period);
        assert!((phase_clipped - phase_whole).abs() < 1e-6, "pan {dx}: {phase_clipped} against {phase_whole}");
        // The run still starts outside the visible plot, close to the rectangle.
        assert!(run[0].x <= r.left && run[0].x > r.left - period, "{:?}", run[0]);
    }
    // Solid: the cut is on the edge, as before.
    b.clip_polyline_dashed(&[sp(-1.0e5, 50.0), sp(300.0, 50.0)], r, None);
    assert_eq!(b.runs().next().unwrap()[0], sp(r.left, 50.0));
}
