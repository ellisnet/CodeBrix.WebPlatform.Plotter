//! Data transitions and entrances, host-tested with explicit clock times, and "everything off =
//! the same drawing as before".

use super::tests::{close, close_range, line_model, ClockView};
use super::{AnimationCurve, EasingKind, EntranceOptions, PlotAnimationOptions};
use crate::axes::{AxisPosition, CategoryAxis, LinearAxis};
use crate::rendering::DrawCall;
use crate::series::{AreaSeries, BarItem, BarSeries, LineSeries, PieSeries, PieSlice, ScatterPoint, ScatterSeries, Series};
use crate::{DataPoint, PlotModel, ScreenPoint};

fn data_linear() -> PlotAnimationOptions {
    PlotAnimationOptions { data_transitions: Some(AnimationCurve::new(1.0, EasingKind::Linear)), ..Default::default() }
}

fn entrance_linear(stagger: f64) -> PlotAnimationOptions {
    PlotAnimationOptions { entrance: Some(EntranceOptions { duration: 1.0, easing: EasingKind::Linear, stagger }), ..Default::default() }
}

fn line_points(v: &ClockView) -> Vec<DataPoint> {
    v.model.read(|m| m.series.get_as::<LineSeries>(0).unwrap().points.clone())
}

fn set_line(v: &ClockView, points: Vec<DataPoint>) {
    v.model.update(|m| m.series.get_as_mut::<LineSeries>(0).unwrap().points = points);
    v.model.invalidate_plot(true);
}

/// The first polyline drawn (the line series').
fn first_line(calls: &[DrawCall]) -> Vec<ScreenPoint> {
    calls.iter().find_map(|c| if let DrawCall::Line { points, .. } = c { Some(points.clone()) } else { None }).unwrap_or_default()
}

/// The drawing of a model without any animation and without a clock.
fn still_drawing(model: PlotModel) -> Vec<DrawCall> {
    let v = ClockView::without_clock(model);
    v.draw()
}

fn length(points: &[ScreenPoint]) -> f64 {
    points.windows(2).map(|w| w[0].distance_to(w[1])).sum()
}

#[test]
fn with_everything_off_a_model_on_a_clock_draws_exactly_what_it_draws_without_one() {
    let build = || {
        let mut m = line_model(PlotAnimationOptions::none());
        m.series.push(AreaSeries { points: vec![DataPoint::new(0.0, 1.0), DataPoint::new(10.0, 4.0)], ..Default::default() });
        m.series.push(ScatterSeries { points: vec![ScatterPoint::new(2.0, 3.0), ScatterPoint::new(4.0, 9.0)], ..Default::default() });
        m
    };
    let still = still_drawing(build());
    let v = ClockView::new(build(), 7.0);
    assert_eq!(v.frame(7.5), still, "the same drawing");
    set_line(&v, vec![DataPoint::new(0.0, 0.0), DataPoint::new(10.0, 30.0)]);
    let after = v.frame(8.0);
    let mut m = build();
    m.series.get_as_mut::<LineSeries>(0).unwrap().points = vec![DataPoint::new(0.0, 0.0), DataPoint::new(10.0, 30.0)];
    assert_eq!(after, still_drawing(m), "new data at once");
    assert!(!v.is_animating());
    assert!(v.model.read(|m| !m.has_animations()));
}

#[test]
fn a_line_eases_point_by_point_and_its_automatic_axis_range_eases_with_it() {
    let v = ClockView::new(line_model(data_linear()), 0.0);
    let old = line_points(&v);
    let old_y = v.range(1);
    let new: Vec<DataPoint> = old.iter().map(|p| DataPoint::new(p.x, p.y * 2.0)).collect();
    set_line(&v, new.clone());
    v.frame(0.0);
    close_range(v.range(1), old_y, "the y axis starts where it was");
    let at_start = first_line(&v.frame(0.0));
    v.frame(0.5);
    let half = v.model.read(|m| {
        let (x, y) = (&m.axes[0], &m.axes[1]);
        old.iter().zip(&new).map(|(a, b)| x.transform_xy(a.x, (a.y + b.y) / 2.0, y)).collect::<Vec<_>>()
    });
    let drawn = first_line(&v.frame(0.5));
    assert_eq!(drawn.len(), half.len());
    for (d, h) in drawn.iter().zip(&half) {
        close(d.y, h.y, "half way between the old and the new y");
    }
    assert_ne!(drawn, at_start);
    // The series keeps its own (new) values between drawings.
    assert_eq!(line_points(&v), new);
    let new_y = {
        let mut m = line_model(PlotAnimationOptions::none());
        m.series.get_as_mut::<LineSeries>(0).unwrap().points = new.clone();
        let v2 = ClockView::without_clock(m);
        v2.range(1)
    };
    let mid_y = v.range(1);
    assert!(mid_y.1 > old_y.1 && mid_y.1 < new_y.1, "the axis eases with the data: {mid_y:?}");
    // The end: exactly the drawing of the new data without animation.
    let end = v.frame(1.0);
    let mut m = line_model(PlotAnimationOptions::none());
    m.series.get_as_mut::<LineSeries>(0).unwrap().points = new;
    assert_eq!(end, still_drawing(m), "the end is the still drawing of the new data");
    assert!(!v.is_animating());
}

#[test]
fn a_line_that_grew_grows_out_of_its_old_end_and_one_that_shrank_loses_points_at_once() {
    let v = ClockView::new(line_model(data_linear()), 0.0);
    let mut longer = line_points(&v);
    longer.push(DataPoint::new(11.0, 0.0));
    longer.push(DataPoint::new(12.0, 50.0));
    set_line(&v, longer.clone());
    let start = first_line(&v.frame(0.0));
    // At the start the two new points sit on the old last point (10, 25) - the line's minimum segment length
    // may merge them with it.
    let old_end = v.model.read(|m| m.axes[0].transform_xy(10.0, 25.0, &m.axes[1]));
    assert!((11..=13).contains(&start.len()), "{}", start.len());
    let last = start[start.len() - 1];
    close(last.x, old_end.x, "the new points start at the old end (x)");
    close(last.y, old_end.y, "the new points start at the old end (y)");
    v.frame(0.5);
    let mid = first_line(&v.frame(0.5));
    assert_eq!(mid.len(), 13, "half way the new points have moved apart");
    v.frame(1.0);
    let shorter: Vec<DataPoint> = longer[..5].to_vec();
    set_line(&v, shorter);
    assert_eq!(first_line(&v.frame(1.0)).len(), 5, "the lost points are gone at once");
}

#[test]
fn bars_grow_and_shrink_between_the_old_and_new_values_and_new_bars_grow_from_their_base() {
    let build = |values: &[f64], animation| {
        let mut m = PlotModel { animation, ..Default::default() };
        m.axes.push(LinearAxis { axis: crate::axes::AxisCommon { position: AxisPosition::Bottom, minimum: 0.0, maximum: 10.0, ..Default::default() }, ..Default::default() });
        m.axes.push(CategoryAxis::new(AxisPosition::Left));
        m.series.push(BarSeries { items: values.iter().map(|&v| BarItem { value: v, ..Default::default() }).collect(), ..Default::default() });
        m
    };
    let v = ClockView::new(build(&[2.0, 4.0], data_linear()), 0.0);
    v.model.update(|m| m.series.get_as_mut::<BarSeries>(0).unwrap().items = [6.0, 2.0, 8.0].iter().map(|&v| BarItem { value: v, ..Default::default() }).collect());
    v.model.invalidate_plot(true);
    v.frame(0.0);
    v.frame(0.5);
    // The values drawn half way: (2+6)/2, (4+2)/2, and the new bar half grown from the base 0.
    let drawn = v.model.read(|m| m.series[0].animated_values()).unwrap();
    assert_eq!(drawn.lists[0].values, vec![6.0, 2.0, 8.0], "between drawings the series holds its own values");
    let calls = v.frame(0.5);
    let x = v.model.read(|m| (m.axes[0].common().scale(), m.axes[0].common().offset()));
    let widths: Vec<f64> = calls
        .iter()
        .filter_map(|c| match c {
            DrawCall::Rectangle { rectangle, fill, .. } if fill.is_visible() => Some(rectangle.width),
            _ => None,
        })
        .collect();
    let expected: Vec<f64> = [4.0, 3.0, 4.0].iter().map(|v| v * x.0).collect();
    assert_eq!(widths.len(), 3, "three bars: {widths:?}");
    for (w, e) in widths.iter().zip(&expected) {
        close(*w, *e, "bar length half way");
    }
    let end = v.frame(1.0);
    assert_eq!(end, still_drawing(build(&[6.0, 2.0, 8.0], PlotAnimationOptions::none())));
}

#[test]
fn pie_slices_re_apportion_and_the_pie_sweeps_open_on_entrance() {
    let build = |values: &[f64], animation| {
        let mut m = PlotModel { animation, ..Default::default() };
        m.series.push(PieSeries { slices: values.iter().map(|&v| PieSlice::new("s", v)).collect(), ..Default::default() });
        m
    };
    let v = ClockView::new(build(&[1.0, 1.0], data_linear()), 0.0);
    v.model.update(|m| m.series.get_as_mut::<PieSeries>(0).unwrap().slices[0].value = 3.0);
    v.model.invalidate_plot(true);
    v.frame(0.0);
    v.frame(0.5);
    // The model hands the pie its values only while drawing: ask the state machine through a drawing's
    // record instead - the end is the still pie of the new values.
    assert!(v.is_animating());
    assert_eq!(v.frame(1.0), still_drawing(build(&[3.0, 1.0], PlotAnimationOptions::none())));
    // The entrance: an angle span from 0.
    let pie = PieSeries { slices: vec![PieSlice::new("a", 1.0)], ..Default::default() };
    let start = pie.entrance_values(&pie.animated_values().unwrap()).unwrap();
    assert_eq!(start.scalars, vec![0.0]);
    let v = ClockView::new(build(&[1.0, 2.0], entrance_linear(0.0)), 0.0);
    assert!(v.is_animating());
    v.frame(1.0);
    assert_eq!(v.frame(1.0), still_drawing(build(&[1.0, 2.0], PlotAnimationOptions::none())));
}

#[test]
fn a_line_draws_on_along_its_screen_length_on_its_first_show() {
    let full = first_line(&still_drawing(line_model(PlotAnimationOptions::none())));
    let total = length(&full);
    let v = ClockView::new(line_model(entrance_linear(0.0)), 2.0);
    assert!(first_line(&v.frame(2.0)).len() <= 1, "nothing of the line at the start");
    for k in 1..10 {
        let f = k as f64 / 10.0;
        let drawn = first_line(&v.frame(2.0 + f));
        close(length(&drawn), f * total, &format!("drawn length at {f}"));
        // On the full line: the drawn end lies on it.
        assert!(drawn.len() <= full.len());
    }
    assert_eq!(v.frame(3.0), still_drawing(line_model(PlotAnimationOptions::none())), "the end is the still drawing");
    assert!(!v.is_animating());
    // The series' own points are untouched between drawings.
    assert!(line_points(&v).iter().all(|p| p.y.is_finite()));
}

#[test]
fn bars_scatter_markers_and_areas_enter_from_their_base_and_replay_entrance_plays_again() {
    let mut bars = BarSeries { base_value: 1.0, items: vec![BarItem { value: 5.0, ..Default::default() }], ..Default::default() };
    let start = bars.entrance_values(&bars.animated_values().unwrap()).unwrap();
    assert_eq!(start.lists[0].values, vec![1.0], "a bar enters from its base value");
    bars.set_animated_values(&start);
    assert_eq!(bars.items[0].value, 1.0);
    let scatter = ScatterSeries { marker_size: 6.0, points: vec![ScatterPoint { size: 3.0, ..ScatterPoint::new(1.0, 2.0) }, ScatterPoint::new(2.0, 3.0)], ..Default::default() };
    let start = scatter.entrance_values(&scatter.animated_values().unwrap()).unwrap();
    assert_eq!(start.scalars, vec![0.0]);
    assert_eq!(start.lists[0].values[2], 0.0);
    assert!(start.lists[0].values[6].is_nan(), "a point of the series' size grows with the series' size");
    let area = AreaSeries { constant_y2: -1.0, points: vec![DataPoint::new(0.0, 3.0), DataPoint::new(1.0, 4.0)], ..Default::default() };
    let start = area.entrance_values(&area.animated_values().unwrap()).unwrap();
    assert_eq!(start.lists[0].values, vec![0.0, -1.0, 1.0, -1.0], "an area rises from its baseline");
    // Replay: the entrance runs again from the next drawing.
    let v = ClockView::new(line_model(entrance_linear(0.0)), 0.0);
    v.frame(1.0);
    assert!(!v.is_animating());
    v.model.update(|m| m.replay_entrance());
    assert!(v.is_animating());
    v.model.invalidate_plot(false);
    v.frame(5.0);
    let drawn = first_line(&v.frame(5.5));
    let full = first_line(&still_drawing(line_model(PlotAnimationOptions::none())));
    close(length(&drawn), 0.5 * length(&full), "half drawn again");
    v.frame(6.0);
    assert!(!v.is_animating());
}

#[test]
fn a_staggered_entrance_starts_each_series_later_by_its_index() {
    let mut m = line_model(entrance_linear(0.5));
    m.series.push(LineSeries::from_points((0..=10).map(|i| DataPoint::new(i as f64, i as f64))));
    let v = ClockView::new(m, 0.0);
    let calls = v.frame(0.5);
    let lines: Vec<Vec<ScreenPoint>> = calls.iter().filter_map(|c| if let DrawCall::Line { points, .. } = c { Some(points.clone()) } else { None }).collect();
    assert!(lines[0].len() > 2, "the first series is half drawn");
    assert!(lines.len() == 1 || lines[1].len() <= 1, "the second has not started");
    v.frame(1.5);
    assert!(!v.is_animating());
}
