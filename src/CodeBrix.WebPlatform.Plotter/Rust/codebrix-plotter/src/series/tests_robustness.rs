//! Robustness of the series against extreme data (huge and infinite values, steps that never end,
//! empty lists, labels in view only), and the scatter label rule and tracker arguments observed in
//! the .NET library. A former hang is a bounded-count assertion run on a
//! thread with a time limit.

use std::cell::Cell;
use std::sync::mpsc;
use std::time::Duration;

use super::tracking::{defined_extent, find_window_start_index, nearest_index, nearest_on_line, nearest_on_line_by_x, nearest_point_by_x, visible_window};
use super::{BarItem, BarSeries, CanonicalSpline, CatmullRomSpline, InterpolationAlgorithm, InterpolationAlgorithms, LineSeries, PieSeries, ScatterPoint, ScatterSeries};
use crate::axes::{AxisCommon, AxisPosition, LinearAxis, LinearColorAxis};
use crate::rendering::{DrawCall, RecordingRenderContext};
use crate::{DataPoint, PlotModel, PlotterRect, ScreenPoint};

fn render(m: &mut PlotModel) -> RecordingRenderContext {
    let mut rc = RecordingRenderContext::new();
    m.render(&mut rc, PlotterRect::new(0.0, 0.0, 600.0, 400.0));
    rc
}

/// Runs `f` on a thread and fails (instead of hanging) when it takes longer than 20 s.
fn within_time_limit<T: Send + 'static>(f: impl FnOnce() -> T + Send + 'static) -> T {
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let _ = tx.send(f());
    });
    rx.recv_timeout(Duration::from_secs(20)).expect("did not finish within 20 s (the former endless loop)")
}

fn polygon_sizes(rc: &RecordingRenderContext) -> Vec<usize> {
    rc.calls.iter().filter_map(|c| if let DrawCall::Polygon { points, .. } = c { Some(points.len()) } else { None }).collect()
}

fn axes_0_10(m: &mut PlotModel) {
    let mut x = LinearAxis::new(AxisPosition::Bottom);
    (x.minimum, x.maximum) = (0.0, 10.0);
    let mut y = LinearAxis::new(AxisPosition::Left);
    (y.minimum, y.maximum) = (0.0, 10.0);
    m.axes.push(x);
    m.axes.push(y);
}

// ---- the chordal Catmull-Rom spline looped for ever -------------------------------

#[test]
fn a_chordal_catmull_rom_spline_with_a_neighbour_far_off_screen_ends() {
    let n = within_time_limit(|| {
        let s = CatmullRomSpline::new(1.0);
        let mut out = Vec::new();
        s.create_spline_screen(&[ScreenPoint::new(0.0, -1.2e18), ScreenPoint::new(0.0, 0.0), ScreenPoint::new(300.0, 280.0), ScreenPoint::new(600.0, 0.0)], false, 0.25, &mut out);
        (out.len(), out.iter().all(|p| p.x.is_finite() && p.y.is_finite()))
    });
    // At most max_segments (100) + 1 points per segment, plus the end.
    assert!(n.0 <= 3 * 101 + 1, "{} points", n.0);
    assert!(n.1, "every point finite");
}

#[test]
fn a_catmull_rom_segment_beside_a_far_neighbour_is_still_a_curve() {
    // The segment (0,0)-(300,280) beside the far neighbour: its points lie between its ends and
    // are not all on the chord (before, its knots drowned in rounding and it collapsed).
    let s = CatmullRomSpline::new(1.0);
    let mut out = Vec::new();
    s.create_spline_screen(&[ScreenPoint::new(0.0, -1.2e18), ScreenPoint::new(0.0, 0.0), ScreenPoint::new(300.0, 280.0), ScreenPoint::new(600.0, 0.0)], false, 0.25, &mut out);
    let mid: Vec<&ScreenPoint> = out.iter().filter(|p| p.x > 0.0 && p.x < 300.0 && p.y > 0.0 && p.y < 300.0).collect();
    assert!(mid.len() >= 50, "{} points on the middle segment", mid.len());
    let off_chord = mid.iter().filter(|p| (p.y - p.x * 280.0 / 300.0).abs() > 1.0).count();
    assert!(off_chord > 10, "the segment is curved");
}

// ---- the canonical spline's point count had no cap --------------------------------

#[test]
fn a_smoothed_line_with_an_outlier_samples_only_what_can_be_seen() {
    let mut m = PlotModel::new();
    m.axes.push(LinearAxis::new(AxisPosition::Bottom));
    let mut y = LinearAxis::new(AxisPosition::Left);
    (y.minimum, y.maximum) = (0.0, 10.0);
    m.axes.push(y);
    let mut l = LineSeries::from_points([DataPoint::new(0.0, 1.0), DataPoint::new(1.0, 1.0e4), DataPoint::new(2.0, 2.0)]);
    l.interpolation_algorithm = Some(InterpolationAlgorithms::canonical_spline());
    m.series.push(l);
    m.update(true);
    let rc = render(&mut m);
    let n: usize = rc.lines().iter().map(|l| l.len()).sum();
    // ~3.3e7 points were once drawn here.
    assert!(n < 50_000, "{n} line points drawn");
    assert!(n > 100, "the visible curve is drawn ({n} points)");
}

#[test]
fn the_visible_part_of_a_canonical_spline_is_sampled_as_without_a_rectangle() {
    let s = CanonicalSpline::new(0.5);
    let pts = [ScreenPoint::new(50.0, 300.0), ScreenPoint::new(200.0, 100.0), ScreenPoint::new(300.0, 1.0e6), ScreenPoint::new(450.0, 200.0)];
    let visible = PlotterRect::new(0.0, 0.0, 600.0, 400.0);
    let (mut all, mut seen) = (Vec::new(), Vec::new());
    s.create_spline_screen(&pts, false, 0.25, &mut all);
    s.create_spline_screen_in(&pts, false, 0.25, visible, &mut seen);
    assert!(all.len() > 4_000_000, "{}", all.len());
    assert!(seen.len() < 20_000, "{}", seen.len());
    // Every sampled point inside the rectangle is one the full sampling has, in the same order.
    let inside = |v: &Vec<ScreenPoint>| v.iter().copied().filter(|p| visible.contains_point(*p)).collect::<Vec<_>>();
    let (a, b) = (inside(&all), inside(&seen));
    // A piece's end point may be added where the curve leaves the rectangle (not one of the full
    // curve's samples): a handful at most.
    let samples_kept = b.iter().filter(|p| a.contains(p)).count();
    assert!(samples_kept + 16 >= b.len(), "{samples_kept} of {} visible points are the full curve's", b.len());
    assert!(a.iter().filter(|p| b.contains(p)).count() == a.len(), "no visible sample is lost");
    // A segment wholly inside is sampled exactly as before.
    let small = [ScreenPoint::new(50.0, 300.0), ScreenPoint::new(200.0, 100.0), ScreenPoint::new(300.0, 250.0)];
    s.create_spline_screen(&small, false, 0.25, &mut all);
    s.create_spline_screen_in(&small, false, 0.25, visible, &mut seen);
    assert_eq!(all, seen);
}

// ---- pies ----------------------------------------------------------------

#[test]
fn a_pie_whose_values_nearly_cancel_draws_a_bounded_number_of_points() {
    let sizes = within_time_limit(|| {
        let mut m = PlotModel::new();
        m.series.push(PieSeries::from_slices([("a", 1.0), ("b", -0.9999)]));
        m.update(true);
        polygon_sizes(&render(&mut m))
    });
    // .NET: [3600004, 3] (observed); here the first slice is one full circle.
    assert_eq!(sizes, vec![363, 3]);
}

#[test]
fn a_pie_arc_never_takes_more_than_a_bounded_number_of_steps() {
    let sizes = within_time_limit(|| {
        let mut m = PlotModel::new();
        let mut p = PieSeries::from_slices([("a", 1.0), ("b", 2.0)]);
        p.angle_increment = 1e-9;
        p.start_angle = 1.0e20; // an accumulating angle would never move
        m.series.push(p);
        m.update(true);
        polygon_sizes(&render(&mut m))
    });
    assert!(sizes.iter().all(|&n| n <= 36_004), "{sizes:?}");
}

#[test]
fn a_negative_angle_span_lays_the_slices_out_counter_clockwise() {
    let mut m = PlotModel::new();
    let mut p = PieSeries::from_slices([("a", 1.0), ("b", 2.0), ("c", 3.0)]);
    p.angle_span = -360.0;
    m.series.push(p);
    m.update(true);
    let rc = render(&mut m);
    // .NET draws three degenerate polygons of 3 points (observed); here real slices.
    assert_eq!(polygon_sizes(&rc), vec![63, 123, 183]);
    let pie = m.series.get_as::<PieSeries>(0).unwrap();
    let pa = m.plot_area();
    let (c, r) = (pa.center(), pa.width.min(pa.height) * 0.25);
    let at = |deg: f64| ScreenPoint::new(c.x + r * deg.to_radians().cos(), c.y + r * deg.to_radians().sin());
    // "a" takes 0 .. -60 degrees (above the x axis on screen), "c" -180 .. -360 (below it).
    assert_eq!(pie.slice_at(pa, at(-30.0)), Some(0));
    assert_eq!(pie.slice_at(pa, at(-120.0)), Some(1));
    assert_eq!(pie.slice_at(pa, at(30.0)), Some(2));
    // A negative value against the direction stays a line to the centre (as .NET).
    let mut m = PlotModel::new();
    let mut p = PieSeries::from_slices([("a", 2.0), ("n", -1.0), ("b", 3.0)]);
    p.angle_span = -360.0;
    m.series.push(p);
    m.update(true);
    assert_eq!(polygon_sizes(&render(&mut m))[1], 3);
}

// ---- the bar layout allocated by the largest category index -----------------------

#[test]
fn a_bar_with_a_huge_category_index_is_laid_out_without_dense_storage() {
    let placement = within_time_limit(|| {
        let mut m = PlotModel::new();
        let mut b = BarSeries::default();
        b.items.push(BarItem { category_index: 50_000_000, ..BarItem::new(1.0) });
        b.items.push(BarItem::new(2.0));
        m.series.push(b);
        m.update(true);
        let s = m.series.get_as::<BarSeries>(0).unwrap();
        (s.computed.layout.placements()[0].category, s.computed.layout.placements()[1].category, s.computed.layout.placements()[0].position)
    });
    assert_eq!((placement.0, placement.1), (Some(50_000_000), Some(1)));
    // Centred on its category, as any bar.
    assert!((placement.2 - 50_000_000.0).abs() < 0.5, "{}", placement.2);
}

// ---- the window search walked undefined tails --------------------------------------

#[test]
fn the_visible_window_of_a_buffer_with_an_undefined_tail_reads_few_points() {
    let mut pts: Vec<DataPoint> = (0..100_000).map(|i| DataPoint::new(i as f64, 0.0)).collect();
    pts.resize(1_000_000, DataPoint::UNDEFINED);
    let reads = Cell::new(0u64);
    let x_of = |p: &DataPoint| {
        reads.set(reads.get() + 1);
        p.x
    };
    // What a line series does: the extent once per update, the window per frame.
    let e = defined_extent(&pts, |p| p.x);
    assert_eq!((e.start, e.end), (0, 100_000));
    reads.set(0);
    let r = e.range(pts.len());
    let (s, t) = visible_window(&pts[r], x_of, true, 50_000.5, 50_100.5, 0);
    assert_eq!((s, t), (49_999, 50_102));
    assert!(reads.get() < 200, "{} reads per frame (2.1e6 before the fix)", reads.get());
    // The public search alone: no worse than one pass over the tail (was 2.1e6 reads).
    reads.set(0);
    assert_eq!(find_window_start_index(&pts, x_of, 50_000.5, 0), 50_000);
    assert!(reads.get() <= 1_000_000, "{} reads", reads.get());
}

#[test]
fn a_line_with_an_undefined_tail_draws_what_it_draws_without_the_tail() {
    let base: Vec<DataPoint> = (0..200).map(|i| DataPoint::new(i as f64, (i as f64 * 0.1).sin())).collect();
    let draw = |pts: Vec<DataPoint>| {
        let mut m = PlotModel::new();
        let mut x = LinearAxis::new(AxisPosition::Bottom);
        (x.minimum, x.maximum) = (50.0, 120.0);
        m.axes.push(x);
        m.axes.push(LinearAxis::new(AxisPosition::Left));
        m.series.push(LineSeries::from_points(pts));
        m.update(true);
        render(&mut m).lines().iter().map(|l| l.to_vec()).collect::<Vec<_>>()
    };
    let mut tail = base.clone();
    tail.resize(20_000, DataPoint::UNDEFINED);
    let mut head = vec![DataPoint::UNDEFINED; 500];
    head.extend(base.iter().copied());
    assert_eq!(draw(tail), draw(base.clone()));
    assert_eq!(draw(head), draw(base));
}

// ---- tracker queries were O(n) per move --------------------------------------------

#[test]
fn the_sorted_nearest_searches_answer_what_the_full_searches_answer_reading_few_points() {
    let mut m = PlotModel::new();
    m.axes.push(LinearAxis::new(AxisPosition::Bottom));
    m.axes.push(LinearAxis::new(AxisPosition::Left));
    // Sorted x with repeated x values, NaN gaps and undefined y.
    let pts: Vec<DataPoint> = (0..20_000)
        .map(|i| {
            let x = (i / 2) as f64 * 0.01;
            if i % 997 == 0 {
                DataPoint::UNDEFINED
            } else if i % 1009 == 0 {
                DataPoint::new(x, f64::NAN)
            } else {
                DataPoint::new(x, ((i % 37) as f64 * 0.7).sin())
            }
        })
        .collect();
    m.series.push(LineSeries::from_points(pts.clone()));
    m.update(true);
    let _ = render(&mut m);
    let ctx = m.context();
    let (x, y) = (ctx.axis(Some(0)).unwrap(), ctx.axis(Some(1)).unwrap());
    let reads = Cell::new(0usize);
    let at = |i: usize| {
        reads.set(reads.get() + 1);
        pts[i]
    };
    for k in 0..60 {
        let point = ScreenPoint::new(30.0 + k as f64 * 9.3, 20.0 + (k * 37 % 300) as f64);
        let full = nearest_index(pts.iter().enumerate().filter(|(_, p)| x.is_valid_value(p.x) && y.is_valid_value(p.y)).map(|(i, p)| (i, x.transform_xy(p.x, p.y, y))), point);
        reads.set(0);
        assert_eq!(nearest_point_by_x(pts.len(), at, x, y, point), full, "point {point:?}");
        let r1 = reads.get();
        let full_line = nearest_on_line(&pts, x, y, point);
        reads.set(0);
        assert_eq!(nearest_on_line_by_x(pts.len(), at, x, y, point), full_line, "line at {point:?}");
        let r2 = reads.get();
        // A full search reads 20000 points; these read the ones near the pointer.
        assert!(r1 < 8_000 && r2 < 8_000, "reads {r1} / {r2}");
    }
    // And through the series' tracker.
    let hit = m.series[0].get_nearest_point(&ctx, ScreenPoint::new(300.0, 200.0), false).unwrap();
    let full = nearest_index(pts.iter().enumerate().filter(|(_, p)| x.is_valid_value(p.x) && y.is_valid_value(p.y)).map(|(i, p)| (i, x.transform_xy(p.x, p.y, y))), ScreenPoint::new(300.0, 200.0)).unwrap();
    assert_eq!(hit.item, Some(full.0));
}

// ---- the scatter label rule and tracker arguments (observed, out_scatter.txt) ---------------------

#[test]
fn a_scatter_label_is_drawn_only_when_its_anchor_is_inside_the_plot_area() {
    let mut m = PlotModel::new();
    axes_0_10(&mut m);
    let mut s = ScatterSeries { label_format_string: "L{0},{1}".into(), ..Default::default() };
    for (px, py) in [(5.0, 5.0), (5.0, 9.9), (5.0, 9.8), (5.0, 9.85), (5.0, 10.1), (5.0, 11.0), (5.0, -0.1), (5.0, -1.0), (-0.1, 5.0), (10.1, 5.0), (-1.0, 5.0), (11.0, 5.0), (10.1, 10.1)] {
        s.points.push(ScatterPoint::new(px, py));
    }
    m.series.push(s);
    m.update(true);
    let rc = render(&mut m);
    let labels: Vec<(String, f64, f64)> = rc.calls.iter().filter_map(|c| if let DrawCall::Text { text, position: p, .. } = c { text.starts_with('L').then(|| (text.clone(), p.x, p.y)) } else { None }).collect();
    // Observed .NET: exactly these three, at these anchors.
    let want = [("L5,5", 309.1, 184.90000000000003), ("L5,9.8", 309.1, 16.228000000000016), ("L5,-0.1", 309.1, 364.11400000000003)];
    assert_eq!(labels.len(), 3, "{labels:?}");
    for ((t, x, y), (wt, wx, wy)) in labels.iter().zip(want) {
        assert_eq!(t, wt);
        assert!((x - wx).abs() < 1e-9 && (y - wy).abs() < 1e-9, "{t} at ({x}, {y})");
    }
    // A larger margin moves the anchor up: only the 9 of 9, 9.5, 9.6, 9.7 (observed).
    let mut m = PlotModel::new();
    axes_0_10(&mut m);
    let mut s = ScatterSeries { label_format_string: "M{1}".into(), label_margin: 20.0, ..Default::default() };
    for py in [9.0, 9.5, 9.6, 9.7] {
        s.points.push(ScatterPoint::new(5.0, py));
    }
    m.series.push(s);
    m.update(true);
    let rc = render(&mut m);
    assert_eq!(rc.texts().into_iter().filter(|t| t.starts_with('M')).collect::<Vec<_>>(), ["M9"]);
}

#[test]
fn the_scatter_tracker_has_the_colour_axis_title_and_the_value() {
    for (with_axis, title) in [(false, "Value"), (true, "Temp")] {
        let mut m = PlotModel::new();
        axes_0_10(&mut m);
        if with_axis {
            m.axes.push(LinearColorAxis { axis: AxisCommon { position: AxisPosition::Right, title: "Temp".into(), ..Default::default() }, ..Default::default() });
        }
        let mut s = ScatterSeries { series: tracker_format_string_override(), ..Default::default() };
        s.series.title = "S".into();
        s.points.push(ScatterPoint::new(2.0, 2.0).with_value(1.5));
        s.points.push(ScatterPoint::new(8.0, 8.0));
        s.points.push(ScatterPoint::new(5.0, 5.0).with_size(7.0).with_value(2.25));
        m.series.push(s);
        m.update(true);
        let _ = render(&mut m);
        let ctx = m.context();
        let (x, y) = (ctx.axis(Some(0)).unwrap(), ctx.axis(Some(1)).unwrap());
        let want = [((2.0, 2.0), "S|X|2|Y|2|{t}|1.5|1.50"), ((8.0, 8.0), "S|X|8|Y|8|{t}||"), ((5.0, 5.0), "S|X|5|Y|5|{t}|2.25|2.25")];
        for ((px, py), text) in want {
            let hit = m.series[0].get_nearest_point(&ctx, x.transform_xy(px, py, y), false).unwrap();
            assert_eq!(hit.text, text.replace("{t}", title), "colour axis {with_axis}");
        }
    }
}

/// The tracker format the observation used.
fn tracker_format_string_override() -> super::SeriesCommon {
    super::SeriesCommon { tracker_format_string: "{0}|{1}|{2}|{3}|{4}|{5}|{6}|{6:0.00}".into(), ..Default::default() }
}

// ---- a NaN category value -----------------------------------------------------------------------

#[test]
fn a_nan_category_value_names_no_category() {
    let c = crate::axes::CategoryAxis::with_labels(AxisPosition::Left, ["first", "second"]);
    assert_eq!(c.get_value(f64::NAN), None);
    assert_eq!(c.get_value(0.4).as_deref(), Some("first"));
}
