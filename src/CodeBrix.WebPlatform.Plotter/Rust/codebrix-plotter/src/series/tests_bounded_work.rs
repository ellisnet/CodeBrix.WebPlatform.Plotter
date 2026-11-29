//! Bounded work (MAINTAINER-README.txt, THE CRATE'S LAYOUT - loops driven by data, generated geometry outside the view, per-item work for what
//! cannot be seen), robustness at the edges of the axes and the clip, and the parity questions
//! observed in the .NET library (`out_tidy4.txt`).

use std::cell::Cell;
use std::rc::Rc;
use std::sync::mpsc;
use std::time::Duration;

use super::{ContourSeries, HeatMapRenderMethod, HeatMapSeries, RectangleItem, RectangleSeries, ScatterErrorPoint, ScatterErrorSeries, VectorItem, VectorSeries};
use super::{FunctionSeries, InterpolationAlgorithm, LinearBarSeries, LineSeries, TwoColorAreaSeries};
use crate::annotations::{FunctionAnnotation, FunctionAnnotationType, ImageAnnotation, PolylineAnnotation};
use crate::axes::{AngleAxis, Axis, AngleAxisFullPlotArea, AxisPosition, LinearAxis, LinearColorAxis, LogarithmicAxis, LogarithmicColorAxis, MagnitudeAxis, MagnitudeAxisFullPlotArea};
use crate::rendering::{DrawCall, RecordingRenderContext};
use crate::utilities::ValueGrid;
use crate::{DataPoint, DataVector, HorizontalAlignment, MarkerType, PlotLength, PlotLengthUnit, PlotModel, PlotType, PlotterColors, PlotterImage, PlotterPalettes, PlotterRect, ScreenPoint, VerticalAlignment};

fn render(m: &mut PlotModel, w: f64, h: f64) -> RecordingRenderContext {
    let mut rc = RecordingRenderContext::new();
    m.render(&mut rc, PlotterRect::new(0.0, 0.0, w, h));
    rc
}

/// Runs `f` on a thread and fails (instead of hanging) when it takes longer than 20 s.
fn within_time_limit<T: Send + 'static>(f: impl FnOnce() -> T + Send + 'static) -> T {
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let _ = tx.send(f());
    });
    rx.recv_timeout(Duration::from_secs(20)).expect("did not finish within 20 s")
}

fn axes(m: &mut PlotModel, x: (f64, f64), y: (f64, f64)) {
    let mut a = LinearAxis::new(AxisPosition::Bottom);
    (a.minimum, a.maximum) = x;
    let mut b = LinearAxis::new(AxisPosition::Left);
    (b.minimum, b.maximum) = y;
    m.axes.push(a);
    m.axes.push(b);
}

/// A smoothing that records which entry the element called (and with what rectangle) and draws
/// straight segments.
#[derive(Debug, Default)]
struct Spy {
    plain: Cell<usize>,
    bounded: Cell<usize>,
    rect: Cell<Option<PlotterRect>>,
}

impl InterpolationAlgorithm for Spy {
    fn create_spline_screen(&self, points: &[ScreenPoint], _closed: bool, _tolerance: f64, output: &mut Vec<ScreenPoint>) {
        self.plain.set(self.plain.get() + 1);
        output.clear();
        output.extend_from_slice(points);
    }
    fn create_spline_screen_in(&self, points: &[ScreenPoint], closed: bool, tolerance: f64, visible: PlotterRect, output: &mut Vec<ScreenPoint>) {
        self.bounded.set(self.bounded.get() + 1);
        self.rect.set(Some(visible));
        self.create_spline_screen(points, closed, tolerance, output);
        self.plain.set(self.plain.get() - 1);
    }
}

// ---- smoothing and sampling bounded ----------------------------------------------------------------

#[test]
fn a_two_colour_area_and_a_polyline_annotation_smooth_only_in_the_visible_rectangle() {
    let spy = Rc::new(Spy::default());
    let mut m = PlotModel::new();
    axes(&mut m, (0.0, 10.0), (-5.0, 5.0));
    let mut s = TwoColorAreaSeries::from_points([DataPoint::new(0.0, 1.0), DataPoint::new(1.0, 1.0e6), DataPoint::new(2.0, -2.0), DataPoint::new(3.0, 1.0)]);
    s.interpolation_algorithm = Some(spy.clone());
    m.series.push(s);
    render(&mut m, 600.0, 400.0);
    assert!(spy.bounded.get() > 0 && spy.plain.get() == 0, "bounded {} plain {}", spy.bounded.get(), spy.plain.get());
    let r = spy.rect.get().expect("a rectangle");
    assert!(r.width < 1.0e5 && r.height < 1.0e5, "{r:?}");

    let spy = Rc::new(Spy::default());
    let mut m = PlotModel::new();
    axes(&mut m, (0.0, 10.0), (0.0, 10.0));
    let mut a = PolylineAnnotation::from_points([DataPoint::new(1.0, 1.0), DataPoint::new(2.0, 1.0e9), DataPoint::new(3.0, 3.0), DataPoint::new(4.0, 2.0)]);
    a.interpolation_algorithm = Some(spy.clone());
    m.annotations.push(a);
    render(&mut m, 600.0, 400.0);
    assert!(spy.bounded.get() == 1 && spy.plain.get() == 0, "bounded {} plain {}", spy.bounded.get(), spy.plain.get());
    // The real canonical spline then samples a bounded number of points.
    let mut m = PlotModel::new();
    axes(&mut m, (0.0, 10.0), (0.0, 10.0));
    let mut a = PolylineAnnotation::from_points([DataPoint::new(1.0, 1.0), DataPoint::new(2.0, 1.0e7), DataPoint::new(3.0, 3.0), DataPoint::new(4.0, 2.0)]);
    a.interpolation_algorithm = Some(super::InterpolationAlgorithms::canonical_spline());
    m.annotations.push(a);
    render(&mut m, 600.0, 400.0);
    let n = m.annotations.get_as::<PolylineAnnotation>(0).unwrap().path.screen_points().len();
    assert!(n < 100_000, "{n} smoothed points (unbounded: ~1.6e8)");
}

#[test]
fn a_function_series_with_a_huge_start_and_a_tiny_step_ends() {
    let n = within_time_limit(|| FunctionSeries::new(|x| x, 1.0e20, 1.0e20 + 1.0e6, 1.0e-3, "").points.len());
    assert!((1..=FunctionSeries::MAX_SAMPLES).contains(&n), "{n}");
    // Asking for more samples than the maximum stops at the maximum.
    let n = within_time_limit(|| FunctionSeries::new(|x| x, 0.0, 1.0e12, 1.0e-3, "").points.len());
    assert_eq!(n, FunctionSeries::MAX_SAMPLES);
    // The observed sampling is unchanged (x0, x0 + dx, ... while x <= x1 + dx / 2).
    let s = FunctionSeries::new(|x| 2.0 * x, 0.0, 1.0, 0.1, "");
    assert_eq!(s.points.len(), 11);
    let mut x = 0.0;
    for p in &s.points {
        assert_eq!(p.x, x);
        x += 0.1;
    }
}

#[test]
fn a_function_annotation_samples_at_most_its_maximum_resolution() {
    let calls = within_time_limit(|| {
        let calls = Rc::new(Cell::new(0usize));
        let c = calls.clone();
        let mut m = PlotModel::new();
        axes(&mut m, (0.0, 10.0), (0.0, 10.0));
        let mut a = FunctionAnnotation::new(FunctionAnnotationType::EquationX, move |x| {
            c.set(c.get() + 1);
            x
        });
        a.resolution = i32::MAX;
        m.annotations.push(a);
        render(&mut m, 600.0, 400.0);
        calls.get()
    });
    assert!(calls <= FunctionAnnotation::MAX_RESOLUTION as usize + 2, "{calls} samples");
}

// ---- the sweep: grid / field series, bar family, polar rings ------------------------------------

#[test]
fn contour_labels_with_a_tiny_spacing_are_bounded() {
    // label_spacing 0.001 asked for ~1e6 labels.
    let xs: Vec<f64> = (0..21).map(|i| -2.0 + 0.2 * i as f64).collect();
    let grid = ValueGrid::from_fn(21, 21, |i, j| xs[i] * xs[i] + xs[j] * xs[j]);
    let mut counts = Vec::new();
    for spacing in [150.0, 1.0, 0.001] {
        let mut m = PlotModel::new();
        m.axes.push(LinearAxis::new(AxisPosition::Bottom));
        m.axes.push(LinearAxis::new(AxisPosition::Left));
        let mut s = ContourSeries::new(grid.clone(), xs.clone(), xs.clone());
        s.contour_levels = vec![1.0];
        s.multi_label = true;
        s.label_spacing = spacing;
        m.series.push(s);
        m.update(true);
        counts.push(render(&mut m, 600.0, 400.0).texts().iter().filter(|t| **t == "1").count());
    }
    // No closer than a label's width: a spacing of 0.001 places what a spacing of 1 places.
    assert!(counts[0] >= 1 && counts[0] <= counts[1], "{counts:?}");
    assert!(counts[1] == counts[2] && counts[1] < 200, "{counts:?}");
    // Zoomed in on one part of the circle: only the labels that can be seen are placed.
    let mut m = PlotModel::new();
    axes(&mut m, (0.9, 1.1), (-0.1, 0.1));
    let mut s = ContourSeries::new(grid, xs.clone(), xs);
    s.contour_levels = vec![1.0];
    s.multi_label = true;
    s.label_spacing = 1.0;
    m.series.push(s);
    m.update(true);
    let n = render(&mut m, 600.0, 400.0).texts().iter().filter(|t| **t == "1").count();
    assert!(n < 60, "{n} labels placed in the view");
}

#[test]
fn a_heat_map_of_rectangles_visits_the_cells_in_view_only() {
    let grid = ValueGrid::from_fn(400, 300, |i, j| (i + j) as f64);
    let mut m = PlotModel::new();
    axes(&mut m, (10.0, 20.0), (5.0, 10.0));
    m.axes.push(LinearColorAxis::new(AxisPosition::Right, PlotterPalettes::jet(5)));
    let mut s = HeatMapSeries::new(0.0, 399.0, 0.0, 299.0, grid);
    s.render_method = HeatMapRenderMethod::Rectangles;
    s.label_font_size = 0.2;
    m.series.push(s);
    let rc = render(&mut m, 600.0, 400.0);
    let rects = rc.calls.iter().filter(|c| matches!(c, DrawCall::Rectangle { .. })).count();
    let texts = rc.texts().len();
    // 11 x 6 cells overlap the view (and a few labels of the axes).
    assert!(rects < 200 && texts < 150, "{rects} rectangles, {texts} texts");
    assert!(rects >= 66, "{rects}");
    // A cell zoomed to more than the plot's height labels at most the plot's height.
    let mut m = PlotModel::new();
    axes(&mut m, (10.4, 10.6), (5.4, 5.6));
    m.axes.push(LinearColorAxis::new(AxisPosition::Right, PlotterPalettes::jet(5)));
    let mut s = HeatMapSeries::new(0.0, 399.0, 0.0, 299.0, ValueGrid::from_fn(400, 300, |i, j| (i + j) as f64));
    s.render_method = HeatMapRenderMethod::Rectangles;
    s.label_font_size = 0.5;
    m.series.push(s);
    let rc = render(&mut m, 600.0, 400.0);
    let plot_height = m.plot_area().height;
    for c in &rc.calls {
        if let DrawCall::Text { text, font_size, .. } = c {
            if text == "15" {
                assert!(*font_size <= plot_height + 1e-9, "{font_size}");
            }
        }
    }
}

#[test]
fn vectors_out_of_view_are_not_drawn_and_a_short_one_draws_no_shaft() {
    let mut m = PlotModel::new();
    axes(&mut m, (0.0, 4.0), (0.0, 4.0));
    let mut s = VectorSeries::from_items((0..1000).map(|i| VectorItem::new(DataPoint::new(100.0 + i as f64, 1.0), DataVector::new(0.5, 0.0), 1.0)));
    s.items.push(VectorItem::new(DataPoint::new(1.0, 1.0), DataVector::new(1.0, 0.0), 1.0));
    s.label_font_size = 10.0;
    m.series.push(s);
    let rc = render(&mut m, 300.0, 200.0);
    let polygons = rc.calls.iter().filter(|c| matches!(c, DrawCall::Polygon { .. })).count();
    assert_eq!(polygons, 1);
    // Observed (`T4 VECTOR short 0.02`): an empty shaft, the whole head ending at the tip.
    let mut m = PlotModel::new();
    axes(&mut m, (0.0, 4.0), (0.0, 4.0));
    let mut s = VectorSeries::from_items([VectorItem::new(DataPoint::new(1.0, 1.0), DataVector::new(0.02, 0.0), 1.0)]);
    s.color = PlotterColors::RED;
    m.series.push(s);
    let rc = render(&mut m, 300.0, 200.0);
    let lines: Vec<usize> = rc.calls.iter().filter_map(|c| if let DrawCall::Line { points, stroke, .. } = c { (*stroke == PlotterColors::RED).then_some(points.len()) } else { None }).collect();
    assert_eq!(lines, [0]);
    let head = rc.calls.iter().find_map(|c| if let DrawCall::Polygon { points, .. } = c { Some(points.clone()) } else { None }).unwrap();
    let want = [(87.061, 132.75), (93.061, 128.75), (87.061, 124.75), (87.061, 128.75)];
    for (p, (x, y)) in head.iter().zip(want) {
        assert!((p.x - x).abs() < 1e-3 && (p.y - y).abs() < 1e-9, "{head:?}");
    }
}

#[test]
fn a_rectangle_series_tracker_answers_only_what_is_drawn() {
    let mut m = PlotModel::new();
    m.axes.push(LogarithmicAxis::new(AxisPosition::Bottom));
    m.axes.push(LinearAxis::new(AxisPosition::Left));
    m.axes.push(LinearColorAxis::new(AxisPosition::Right, PlotterPalettes::jet(5)));
    // The second item starts at x = -1 (a log axis cannot show it): not drawn, not tracked.
    m.series.push(RectangleSeries::from_items([RectangleItem::new(1.0, 10.0, 0.0, 1.0, 1.0), RectangleItem::new(-1.0, 100.0, 0.0, 2.0, 2.0)]));
    let rc = render(&mut m, 600.0, 400.0);
    assert!(rc.calls.iter().filter(|c| matches!(c, DrawCall::Rectangle { fill, .. } if *fill != PlotterColors::TRANSPARENT && *fill != PlotterColors::UNDEFINED)).count() >= 1);
    let ctx = m.context();
    let (x, y) = (ctx.axis(Some(0)).unwrap(), ctx.axis(Some(1)).unwrap());
    let hit = m.series[0].get_nearest_point(&ctx, x.transform_xy(3.0, 0.5, y), false).expect("the first item");
    assert_eq!(hit.item, Some(0));
    assert!(m.series[0].get_nearest_point(&ctx, x.transform_xy(50.0, 1.5, y), false).is_none());
}

#[test]
fn a_linear_bar_series_on_a_log_axis_measures_its_gap_on_the_screen() {
    let mut m = PlotModel::new();
    m.axes.push(LogarithmicAxis::new(AxisPosition::Bottom));
    m.axes.push(LinearAxis::new(AxisPosition::Left));
    let mut s = LinearBarSeries::from_points([DataPoint::new(1.0, 1.0), DataPoint::new(10.0, 2.0), DataPoint::new(100.0, 3.0)]);
    s.bar_width = 1000.0;
    m.series.push(s);
    let rc = render(&mut m, 600.0, 400.0);
    let ctx = m.context();
    let x = ctx.axis(Some(0)).unwrap();
    let gap = x.transform(10.0) - x.transform(1.0);
    let widths: Vec<f64> = rc.calls.iter().filter_map(|c| if let DrawCall::Rectangle { rectangle, fill, .. } = c { (*fill != PlotterColors::UNDEFINED && rectangle.height < 390.0).then_some(rectangle.width) } else { None }).collect();
    assert_eq!(widths.len(), 3, "{widths:?}");
    for w in widths {
        assert!((w - gap).abs() < 1e-9, "{w} against {gap}");
    }
}

// ---- robustness at the edges ------------------------------------------------------------------

#[test]
fn a_two_colour_area_on_a_log_axis_crosses_its_limit_on_the_straight_screen_line() {
    // (0,1) -> (1,100), limit 10 on a log y axis 0.5..200.
    let mut m = PlotModel::new();
    m.axes.push(LinearAxis::new(AxisPosition::Bottom));
    let mut ly = LogarithmicAxis::new(AxisPosition::Left);
    (ly.minimum, ly.maximum) = (0.5, 200.0);
    m.axes.push(ly);
    let mut s = TwoColorAreaSeries::from_points([DataPoint::new(0.0, 1.0), DataPoint::new(1.0, 100.0)]);
    s.limit = 10.0;
    m.series.push(s);
    let rc = render(&mut m, 600.0, 400.0);
    let ctx = m.context();
    let (x, y) = (ctx.axis(Some(0)).unwrap(), ctx.axis(Some(1)).unwrap());
    let (a, b) = (x.transform_xy(0.0, 1.0, y), x.transform_xy(1.0, 100.0, y));
    let t = (y.transform(10.0) - a.y) / (b.y - a.y);
    let crossing = a.x + t * (b.x - a.x);
    let lines: Vec<&Vec<ScreenPoint>> = rc.calls.iter().filter_map(|c| if let DrawCall::Line { points, .. } = c { Some(points) } else { None }).collect();
    // Both halves meet at the crossing of the straight screen segment with the limit (the
    // middle here: 10 is halfway between 1 and 100 on the log axis).
    let at_crossing = |p: &ScreenPoint| (p.x - crossing).abs() < 1e-9 && (p.y - y.transform(10.0)).abs() < 1e-9;
    assert_eq!(lines.len(), 2, "{lines:?}");
    assert!(lines.iter().all(|l| l.iter().any(at_crossing)), "{lines:?} against {crossing}");
}

#[test]
fn a_two_colour_area_on_a_log_axis_with_the_default_limit_is_filled() {
    // The limit 0 has no place on a log axis; the fill reaches the axis' end.
    let mut m = PlotModel::new();
    m.axes.push(LinearAxis::new(AxisPosition::Bottom));
    m.axes.push(LogarithmicAxis::new(AxisPosition::Left));
    m.series.push(TwoColorAreaSeries::from_points((0..10).map(|i| DataPoint::new(i as f64, 1.0 + (i % 3) as f64 * 10.0))));
    let rc = render(&mut m, 600.0, 400.0);
    let polygons: Vec<&Vec<ScreenPoint>> = rc.calls.iter().filter_map(|c| if let DrawCall::Polygon { points, .. } = c { Some(points) } else { None }).collect();
    assert!(!polygons.is_empty());
    for p in polygons {
        assert!(p.iter().all(|q| q.x.is_finite() && q.y.is_finite()), "{p:?}");
        assert!(p.len() >= 3);
    }
}

#[test]
fn a_full_plot_area_polar_pan_past_the_edge_comes_back_at_once() {
    let mut m = PlotModel { plot_type: PlotType::Polar, ..Default::default() };
    m.axes.push(AngleAxisFullPlotArea::new());
    m.axes.push(MagnitudeAxisFullPlotArea::new());
    render(&mut m, 600.0, 400.0);
    let ax = m.axes.get_as_mut::<MagnitudeAxisFullPlotArea>(1).unwrap();
    let mid0 = ax.mid_point();
    ax.pan_points(ScreenPoint::new(0.0, 0.0), ScreenPoint::new(2000.0, 0.0));
    assert_eq!(ax.midshift_h, 0.5);
    let mid1 = ax.mid_point();
    ax.pan_points(ScreenPoint::new(0.0, 0.0), ScreenPoint::new(-100.0, 0.0));
    let mid2 = ax.mid_point();
    assert!(mid1.x > mid0.x && mid2.x < mid1.x, "{mid0:?} {mid1:?} {mid2:?}");
}

#[test]
fn a_line_in_a_full_plot_area_polar_plot_reaches_into_the_corners() {
    // Observed (`T4 POLAR line beyond maximum full`): .NET draws (0,0), (2,30), (4,40), (5.5,45)
    // and culls the rest although magnitudes up to about 8.3 can be seen in the corners. This
    // library draws the points within the farthest corner's magnitude (deliberate difference).
    let pts = [(0.0, 0.0), (2.0, 30.0), (4.0, 40.0), (5.5, 45.0), (6.0, 45.0), (6.5, 45.0), (9.0, 45.0), (20.0, 45.0)];
    let mut counts = Vec::new();
    for full in [true, false] {
        let mut m = PlotModel { plot_type: PlotType::Polar, ..Default::default() };
        if full {
            m.axes.push(AngleAxisFullPlotArea { axis: crate::axes::AxisCommon { minimum: 0.0, maximum: 360.0, ..AngleAxisFullPlotArea::new().axis }, ..AngleAxisFullPlotArea::new() });
            m.axes.push(MagnitudeAxisFullPlotArea { axis: crate::axes::AxisCommon { minimum: 0.0, maximum: 5.0, ..MagnitudeAxisFullPlotArea::new().axis }, ..MagnitudeAxisFullPlotArea::new() });
        } else {
            m.axes.push(AngleAxis { axis: crate::axes::AxisCommon { minimum: 0.0, maximum: 360.0, ..AngleAxis::new().axis }, ..AngleAxis::new() });
            m.axes.push(MagnitudeAxis { axis: crate::axes::AxisCommon { minimum: 0.0, maximum: 5.0, ..MagnitudeAxis::new().axis }, ..MagnitudeAxis::new() });
        }
        m.series.push(LineSeries::from_points(pts.iter().map(|&(r, a)| DataPoint::new(r, a))));
        let rc = render(&mut m, 400.0, 300.0);
        counts.push(rc.calls.iter().find_map(|c| if let DrawCall::Line { points, stroke, .. } = c { (stroke.a == 255 && points.len() > 3).then_some(points.len()) } else { None }).unwrap_or(0));
    }
    // Full plot area: up to the first point beyond the corner (9); circle: as .NET (5.5).
    assert_eq!(counts, [7, 4]);
}

#[test]
fn an_image_annotation_placed_relative_to_the_plot_has_a_position_on_log_axes() {
    let mut m = PlotModel::new();
    m.axes.push(LogarithmicAxis::new(AxisPosition::Bottom));
    m.axes.push(LogarithmicAxis::new(AxisPosition::Left));
    m.series.push(LineSeries::from_points((1..5).map(|i| DataPoint::new(i as f64, 10.0 + i as f64))));
    let img = PlotterImage::from_rgba(2, 2, vec![255; 16]).unwrap();
    let mut a = ImageAnnotation::new(img, PlotLength::new(0.0, PlotLengthUnit::RelativeToPlotArea), PlotLength::new(0.0, PlotLengthUnit::RelativeToPlotArea));
    a.horizontal_alignment = HorizontalAlignment::Left;
    a.vertical_alignment = VerticalAlignment::Top;
    m.annotations.push(a);
    render(&mut m, 600.0, 400.0);
    let b = m.annotations.get_as::<ImageAnnotation>(0).unwrap().actual_bounds().expect("bounds");
    let pa = m.plot_area();
    assert!((b.left - pa.left).abs() < 1e-9 && (b.top - pa.top).abs() < 1e-9 && b.width == 2.0 && b.height == 2.0, "{b:?} in {pa:?}");
}

#[test]
fn scatter_error_markers_follow_the_points_after_an_update_without_data() {
    let mut m = PlotModel::new();
    axes(&mut m, (0.0, 10.0), (0.0, 10.0));
    let mut s = ScatterErrorSeries::from_points([ScatterErrorPoint::new(2.0, 2.0, 1.0, 1.0)]);
    s.marker_type = MarkerType::Square;
    m.series.push(s);
    m.update(true);
    render(&mut m, 600.0, 400.0);
    m.series.get_as_mut::<ScatterErrorSeries>(0).unwrap().points[0].y = 8.0;
    m.update(false);
    let rc = render(&mut m, 600.0, 400.0);
    let ctx = m.context();
    let (x, y) = (ctx.axis(Some(0)).unwrap(), ctx.axis(Some(1)).unwrap());
    let at = x.transform_xy(2.0, 8.0, y);
    let marker = rc.calls.iter().find_map(|c| match c {
        DrawCall::Rectangles { rectangles, .. } => rectangles.first().copied(),
        DrawCall::Rectangle { rectangle, fill, .. } if *fill != PlotterColors::UNDEFINED && rectangle.width < 50.0 => Some(*rectangle),
        _ => None,
    });
    let r = marker.expect("a marker");
    assert!((r.center().x - at.x).abs() < 1e-9 && (r.center().y - at.y).abs() < 1e-9, "{r:?} not at {at:?}");
}

#[test]
fn colour_bars_drawn_as_pictures_have_no_end_blocks() {
    // Observed (`COLORAXES linear image reversed low high`, `T4 COLORAXES log image low high`):
    // one picture, no low / high rectangles.
    for log in [false, true] {
        let mut m = PlotModel::new();
        axes(&mut m, (0.0, 2.0), (0.0, 1.0));
        if log {
            let mut a = LogarithmicColorAxis::new(AxisPosition::Right, PlotterPalettes::jet(4));
            (a.minimum, a.maximum, a.render_as_image, a.low_color, a.high_color) = (1.0, 1000.0, true, PlotterColors::BLACK, PlotterColors::WHITE);
            m.axes.push(a);
        } else {
            let mut a = LinearColorAxis::new(AxisPosition::Right, PlotterPalettes::jet(4));
            (a.render_as_image, a.low_color, a.high_color) = (true, PlotterColors::BLACK, PlotterColors::WHITE);
            m.axes.push(a);
        }
        let mut s = HeatMapSeries::new(0.0, 2.0, 0.0, 1.0, ValueGrid::from_fn(3, 2, |i, j| 10f64.powi((i + j) as i32)));
        s.interpolate = false;
        m.series.push(s);
        let rc = render(&mut m, 300.0, 200.0);
        let blocks = rc.calls.iter().filter(|c| matches!(c, DrawCall::Rectangle { fill, .. } if *fill == PlotterColors::BLACK || *fill == PlotterColors::WHITE)).count();
        let images = rc.calls.iter().filter(|c| matches!(c, DrawCall::Image { .. })).count();
        assert_eq!((blocks, images), (0, 2), "log {log}");
    }
}
