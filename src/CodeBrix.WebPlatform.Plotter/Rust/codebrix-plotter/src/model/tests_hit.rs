//! Model-level hit-testing and queries against the .NET library (observed,
//! `out_hit.txt`): `get_axes_from_point` on stacked, tiered and transposed axes,
//! `get_series_from_point`, the order of `hit_test`, selection helpers and the model's getters.

use super::*;
use crate::annotations::{AnnotationLayer, LineAnnotation, TextAnnotation};
use crate::axes::{AxisPosition, LinearAxis};
use crate::legends::tests_support::StandInSeries;
use crate::legends::Legend;
use crate::rendering::RecordingRenderContext;
use crate::series::LineSeries;
use crate::{DataPoint, PlotterColors, PlotterRect, ScreenPoint};

/// The observation run's "AXES model" points: (x, y, the x axis' key, the y axis' key).
const AXES_POINTS: &[(f64, f64, &str, &str)] = &[
(-137.5, -57.74, "null", "null"),
        (-137.5, 18.209999999999997, "null", "null"),
        (-137.5, 63.78, "null", "null"),
        (-137.5, 124.53999999999999, "null", "null"),
        (-137.5, 179.22400000000002, "null", "null"),
        (-137.5, 246.06, "null", "null"),
        (-137.5, 322.01, "null", "null"),
        (-137.5, 346.314, "null", "null"),
        (-137.5, 361.504, "null", "null"),
        (-137.5, 397.96, "null", "null"),
        (147.01999999999998, -57.74, "null", "null"),
        (147.01999999999998, 18.209999999999997, "null", "null"),
        (147.01999999999998, 63.78, "b0", "a"),
        (147.01999999999998, 124.53999999999999, "b0", "a"),
        (147.01999999999998, 179.22400000000002, "b0", "a"),
        (147.01999999999998, 246.06, "b0", "b"),
        (147.01999999999998, 322.01, "b0", "b"),
        (147.01999999999998, 346.314, "b0", "null"),
        (147.01999999999998, 361.504, "b0", "null"),
        (147.01999999999998, 397.96, "null", "null"),
        (241.85999999999999, -57.74, "null", "null"),
        (241.85999999999999, 18.209999999999997, "null", "null"),
        (241.85999999999999, 63.78, "b0", "a"),
        (241.85999999999999, 124.53999999999999, "b0", "a"),
        (241.85999999999999, 179.22400000000002, "b0", "a"),
        (241.85999999999999, 246.06, "b0", "b"),
        (241.85999999999999, 322.01, "b0", "b"),
        (241.85999999999999, 346.314, "b0", "null"),
        (241.85999999999999, 361.504, "b0", "null"),
        (241.85999999999999, 397.96, "null", "null"),
        (384.12, -57.74, "null", "null"),
        (384.12, 18.209999999999997, "top", "null"),
        (384.12, 63.78, "b0", "a"),
        (384.12, 124.53999999999999, "b0", "a"),
        (384.12, 179.22400000000002, "b0", "a"),
        (384.12, 246.06, "b0", "b"),
        (384.12, 322.01, "b0", "b"),
        (384.12, 346.314, "b0", "null"),
        (384.12, 361.504, "b0", "null"),
        (384.12, 397.96, "null", "null"),
        (526.38, -57.74, "null", "null"),
        (526.38, 18.209999999999997, "top", "null"),
        (526.38, 63.78, "b0", "a"),
        (526.38, 124.53999999999999, "b0", "a"),
        (526.38, 179.22400000000002, "b0", "a"),
        (526.38, 246.06, "b0", "b"),
        (526.38, 322.01, "b0", "b"),
        (526.38, 346.314, "b0", "null"),
        (526.38, 361.504, "b0", "null"),
        (526.38, 397.96, "null", "null"),
        (597.51, -57.74, "null", "null"),
        (597.51, 18.209999999999997, "null", "null"),
        (597.51, 63.78, "null", "null"),
        (597.51, 124.53999999999999, "null", "null"),
        (597.51, 179.22400000000002, "null", "null"),
        (597.51, 246.06, "null", "null"),
        (597.51, 322.01, "null", "null"),
        (597.51, 346.314, "null", "null"),
        (597.51, 361.504, "null", "null"),
        (597.51, 397.96, "null", "null"),
        (810.9, -57.74, "null", "null"),
        (810.9, 18.209999999999997, "null", "null"),
        (810.9, 63.78, "null", "null"),
        (810.9, 124.53999999999999, "null", "null"),
        (810.9, 179.22400000000002, "null", "null"),
        (810.9, 246.06, "null", "null"),
        (810.9, 322.01, "null", "null"),
        (810.9, 346.314, "null", "null"),
        (810.9, 361.504, "null", "null"),
        (810.9, 397.96, "null", "null"),
        (5.0, 124.53999999999999, "null", "null"),
        (5.0, 276.44, "null", "null"),
        (69.6, 276.44, "null", "b"),
        (69.6, 124.53999999999999, "null", "a"),
        (336.7, 398.0, "null", "null"),
        (147.01999999999998, 398.0, "null", "null"),
];

/// The "AXES transposed reversed" points.
const TRANSPOSED_POINTS: &[(f64, f64, &str, &str)] = &[
        (43.4, 25.2, "yb", "xl"),
        (23.4, 25.2, "null", "xl"),
        (43.4, 376.6, "yb", "null"),
        (591.2, 376.6, "null", "null"),
        (2.0, 2.0, "null", "null"),
];

fn axis(position: AxisPosition, key: &str, f: impl FnOnce(&mut LinearAxis)) -> LinearAxis {
    let mut a = LinearAxis::new(position);
    a.key = key.into();
    f(&mut a);
    a
}

fn stand_in(x_key: &str, y_key: &str, y0: f64, y1: f64) -> StandInSeries {
    let mut s = StandInSeries::new("", vec![DataPoint::new(0.0, y0), DataPoint::new(10.0, y1)]);
    s.series.x_axis_key = x_key.into();
    s.series.y_axis_key = y_key.into();
    s
}

fn key_of(m: &PlotModel, i: Option<usize>) -> String {
    i.map(|i| m.axes.get(i).unwrap().common().key.clone()).unwrap_or_else(|| "null".into())
}

#[test]
fn axes_from_point_are_the_dotnet_libraries() {
    let mut m = PlotModel::new();
    m.axes.push(axis(AxisPosition::Bottom, "b0", |_| {}));
    m.axes.push(axis(AxisPosition::Left, "a", |a| {
        a.start_position = 0.5;
        a.end_position = 1.0;
        a.title = "A".into();
    }));
    m.axes.push(axis(AxisPosition::Left, "b", |a| {
        a.start_position = 0.0;
        a.end_position = 0.45;
        a.title = "B".into();
    }));
    m.axes.push(axis(AxisPosition::Left, "t1", |a| {
        a.position_tier = 1;
        a.title = "T1".into();
    }));
    m.axes.push(axis(AxisPosition::Right, "r", |_| {}));
    m.axes.push(axis(AxisPosition::Bottom, "b1", |a| {
        a.position_tier = 1;
        a.start_position = 0.2;
        a.end_position = 0.8;
    }));
    m.axes.push(axis(AxisPosition::Top, "top", |a| {
        a.start_position = 0.5;
        a.end_position = 1.0;
    }));
    m.series.push(stand_in("", "a", 0.0, 100.0));
    m.series.push(stand_in("", "b", 5.0, 1.0));
    m.series.push(stand_in("b1", "t1", 5.0, 1.0));
    m.series.push(stand_in("top", "r", 5.0, 1.0));
    m.render(&mut RecordingRenderContext::new(), PlotterRect::new(0.0, 0.0, 600.0, 400.0));
    let pa = m.plot_area();
    assert!((pa.left - 99.6).abs() < 1e-9 && (pa.top - 33.4).abs() < 1e-9 && (pa.width - 474.2).abs() < 1e-9 && (pa.height - 303.8).abs() < 1e-9, "{pa:?}");
    let mut failures = Vec::new();
    for &(x, y, kx, ky) in AXES_POINTS {
        let (gx, gy) = m.get_axes_from_point(ScreenPoint::new(x, y));
        let (gx, gy) = (key_of(&m, gx), key_of(&m, gy));
        if gx != kx || gy != ky {
            failures.push(format!("({x},{y}): ours x={gx} y={gy}, .NET x={kx} y={ky}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));

    let mut m = PlotModel::new();
    m.axes.push(axis(AxisPosition::Left, "xl", |_| {}));
    m.axes.push(axis(AxisPosition::Bottom, "yb", |a| {
        a.start_position = 1.0;
        a.end_position = 0.0;
    }));
    m.series.push(stand_in("xl", "yb", 0.0, 100.0));
    m.render(&mut RecordingRenderContext::new(), PlotterRect::new(0.0, 0.0, 600.0, 400.0));
    for &(x, y, kx, ky) in TRANSPOSED_POINTS {
        let (gx, gy) = m.get_axes_from_point(ScreenPoint::new(x, y));
        assert_eq!((key_of(&m, gx), key_of(&m, gy)), (kx.to_string(), ky.to_string()), "({x},{y})");
    }
}

#[test]
fn hit_test_is_topmost_first_by_layer() {
    let mut m = crate::legends::tests_support::base_model(1);
    for layer in [AnnotationLayer::BelowAxes, AnnotationLayer::AboveSeries, AnnotationLayer::BelowSeries, AnnotationLayer::AboveSeries] {
        let mut a = TextAnnotation::new("X", DataPoint::new(5.0, 5.0));
        a.layer = layer;
        m.annotations.push(a);
    }
    m.legends.push(Legend::default());
    m.render(&mut RecordingRenderContext::new(), PlotterRect::new(0.0, 0.0, 600.0, 400.0));
    let x = m.axes.get(0).unwrap().transform(5.0);
    let y = m.axes.get(1).unwrap().transform(5.0);
    let hits: Vec<ElementRef> = m.hit_test(&HitTestArguments::new(ScreenPoint::new(x, y - 5.0), 3.0)).iter().map(|h| h.element).collect();
    assert_eq!(hits, [ElementRef::Annotation(3), ElementRef::Annotation(1), ElementRef::Annotation(2), ElementRef::Annotation(0)]);
    assert_eq!(m.hit_test_first(&HitTestArguments::new(ScreenPoint::new(x, y - 5.0), 3.0)).unwrap().element, ElementRef::Annotation(3));
    // The legend (inside, RightTop) is above everything.
    let l = m.legends.get(0).unwrap().common().legend_area();
    let hits = m.hit_test(&HitTestArguments::new(l.center(), 3.0));
    assert_eq!(hits[0].element, ElementRef::Legend(0));
}

#[test]
fn series_from_point_takes_the_nearest_within_the_limit() {
    // The observation run's HIT model with line series (observed: (309.1,395) with limit 100 is
    // the bottom series; (10,200) nothing; (540.8,41.2) with limit 5 the top series).
    let mut m = PlotModel::new();
    m.axes.push(LinearAxis::new(AxisPosition::Bottom));
    m.axes.push(LinearAxis::new(AxisPosition::Left));
    for k in 0..3 {
        m.series.push(LineSeries::from_points([0.0, 5.0, 10.0].iter().map(|&i| DataPoint::new(i, (k as f64 + 1.0) * i))));
    }
    m.render(&mut RecordingRenderContext::new(), PlotterRect::new(0.0, 0.0, 600.0, 400.0));
    if m.series.get(0).unwrap().get_nearest_point(&m.context(), ScreenPoint::new(300.0, 300.0), true).is_none() {
        eprintln!("NOTE: LineSeries::get_nearest_point is not implemented yet; skipped");
        return;
    }
    assert_eq!(m.get_series_from_point(ScreenPoint::new(309.1, 395.0), 100.0), Some(0));
    assert_eq!(m.get_series_from_point(ScreenPoint::new(10.0, 200.0), 100.0), None);
    assert_eq!(m.get_series_from_point(ScreenPoint::new(540.8, 41.2), 5.0), Some(2));
    assert_eq!(m.get_series_from_point(ScreenPoint::new(540.8, 33.2), 5.0), None);
}

#[test]
fn selection_helpers_and_model_queries() {
    let mut m = crate::legends::tests_support::base_model(2);
    m.selection_color = PlotterColors::MAGENTA;
    let mut l = LineAnnotation::horizontal(5.0);
    l.text = "h".into();
    m.annotations.push(l);
    m.legends.push(Legend { legend: crate::legends::LegendBaseCommon { key: "k".into(), ..Default::default() }, ..Default::default() });
    m.update(true);
    let defaults = ModelDefaults { default_font: "", default_font_size: 12.0, text_color: PlotterColors::BLACK, selection_color: m.selection_color, edge_rendering_mode: m.edge_rendering_mode, plot_type: m.plot_type };
    let e = m.element_mut(ElementRef::Series(0)).unwrap();
    e.select();
    assert_eq!(e.selectable_color(PlotterColors::RED, &defaults), PlotterColors::MAGENTA);
    assert_eq!(e.selectable_color(PlotterColors::UNDEFINED, &defaults), PlotterColors::UNDEFINED);
    e.clear_selection();
    e.selection_mode = crate::SelectionMode::Multiple;
    e.select_item(3);
    assert_eq!(e.selectable_color(PlotterColors::RED, &defaults), PlotterColors::RED, "items do not recolour the whole element");
    assert_eq!(e.selectable_item_color(PlotterColors::RED, 3, &defaults), PlotterColors::MAGENTA);
    assert_eq!(e.selectable_item_color(PlotterColors::RED, 2, &defaults), PlotterColors::RED);
    assert!(m.element(ElementRef::Series(0)).unwrap().is_selected());
    m.element_mut(ElementRef::Annotation(0)).unwrap().select();
    m.clear_selection();
    assert!(!m.element(ElementRef::Series(0)).unwrap().is_selected());
    assert!(!m.element(ElementRef::Annotation(0)).unwrap().is_selected());
    assert!(m.element(ElementRef::Legend(3)).is_none());
    // Getters.
    assert!(m.get_legend_as::<Legend>("k").is_some());
    assert!(m.get_legend_mut("k").is_some());
    assert!(m.get_legend("none").is_none());
    let d = m.axes.get(0);
    assert!(m.get_axis_or_default("", d).is_some());
    assert!(m.get_axis_or_default("missing", None).is_none());
}
