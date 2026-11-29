//! WHERE the library draws math text, against the .NET library (observed,
//! `out_where.txt`, text measured 0.6 x 1.2 of the size, 600 x 400): the text
//! "Q^{2}" set on one element at a time. Math places draw the run "Q" (and "2" at 0.62 of the
//! size) where .NET drew it; plain places draw "Q^{2}" literally, as .NET does.

use super::{DrawCall, RecordingRenderContext};
use crate::annotations::{ArrowAnnotation, EllipseAnnotation, FunctionAnnotation, FunctionAnnotationType, LineAnnotation, PointAnnotation, PolygonAnnotation, PolylineAnnotation, RectangleAnnotation, TextAnnotation};
use crate::axes::{AngleAxis, AxisPosition, CategoryAxis, LinearAxis, LinearColorAxis, MagnitudeAxis};
use crate::legends::Legend;
use crate::series::{BarItem, BarSeries, LineSeries};
use crate::{DataPoint, PlotModel, PlotType, PlotterRect};

const M: &str = "Q^{2}";

fn basic() -> PlotModel {
    let mut m = PlotModel { default_font: "Roboto".into(), ..Default::default() };
    m.axes.push(LinearAxis::new(AxisPosition::Bottom));
    m.axes.push(LinearAxis::new(AxisPosition::Left));
    m.series.push(LineSeries::from_points([DataPoint::new(0.0, 0.0), DataPoint::new(10.0, 10.0)]));
    m
}

/// The texts drawn: (text, x, y, size, weight).
fn texts(mut m: PlotModel) -> Vec<(String, f64, f64, f64, f64)> {
    let mut rc = RecordingRenderContext::new();
    m.render(&mut rc, PlotterRect::new(0.0, 0.0, 600.0, 400.0));
    assert!(m.get_last_plot_error().is_none(), "{:?}", m.get_last_plot_error());
    rc.calls
        .iter()
        .filter_map(|c| match c {
            DrawCall::Text { text, position, font_size, font_weight, .. } => Some((text.clone(), position.x, position.y, *font_size, *font_weight)),
            _ => None,
        })
        .collect()
}

/// The first "Q" run is where .NET drew it (to 1e-9), followed by its superscript "2" at 0.62 of
/// the size.
fn math_at(name: &str, m: PlotModel, x: f64, y: f64) {
    let t = texts(m);
    let i = t.iter().position(|r| r.0 == "Q").unwrap_or_else(|| panic!("{name}: no math run in {t:?}"));
    assert!((t[i].1 - x).abs() < 1e-9 && (t[i].2 - y).abs() < 1e-9, "{name}: Q at ({}, {}) vs .NET ({x}, {y})", t[i].1, t[i].2);
    assert!(t[i + 1].0 == "2" && (t[i + 1].3 - t[i].3 * 0.62).abs() < 1e-12, "{name}: {:?}", t[i + 1]);
    assert!(!t.iter().any(|r| r.0 == M), "{name}");
}

fn literal(name: &str, m: PlotModel) {
    let t = texts(m);
    assert!(t.iter().any(|r| r.0 == M), "{name}: {t:?}");
    assert!(!t.iter().any(|r| r.0 == "Q"), "{name}");
}

#[test]
fn titles_axis_titles_and_labels_legends_and_text_annotations_draw_math_text_where_dotnet_does() {
    let mut m = basic();
    m.title = M.into();
    math_at("model title", m, 301.352, 8.0);

    let mut m = basic();
    m.title = "t".into();
    m.subtitle = M.into();
    math_at("model subtitle", m, 303.29599999999994, 29.599999999999998);

    let mut m = basic();
    m.axes[0].common_mut().title = M.into();
    math_at("axis title", m, 304.268, 373.6);

    let mut m = basic();
    m.axes[1].common_mut().title = M.into();
    math_at("left axis title", m, 12.0, 195.732);

    let mut m = basic();
    m.axes[0].common_mut().label_formatter = Some(std::rc::Rc::new(|_| M.to_string()));
    math_at("axis labels", m, 33.868, 377.6);

    let mut m = basic();
    m.series[0].common_mut().title = M.into();
    m.legends.push(Legend::default());
    math_at("legend entry", m, 557.136, 31.2);

    let mut m = basic();
    m.series[0].common_mut().title = "s".into();
    m.legends.push(Legend { legend: crate::legends::LegendBaseCommon { legend_title: M.into(), ..Default::default() }, ..Default::default() });
    math_at("legend title", m, 543.5999999999999, 31.2);

    let mut m = basic();
    m.series[0].common_mut().title = "s".into();
    m.series[0].common_mut().series_group_name = M.into();
    m.legends.push(Legend::default());
    math_at("legend group", m, 543.5999999999999, 31.199999999999996);

    let mut m = basic();
    m.annotations.push(TextAnnotation::new(M, DataPoint::new(5.0, 5.0)));
    math_at("text annotation", m, 304.26800000000003, 176.50000000000003);

    let mut m = PlotModel { default_font: "Roboto".into(), ..Default::default() };
    m.axes.push(CategoryAxis::with_labels(AxisPosition::Left, [M]));
    let mut b = BarSeries::default();
    b.items.push(BarItem::new(3.0));
    m.series.push(b);
    math_at("category labels", m, 32.336, 183.70000000000005);

    let mut m = basic();
    let mut ca = LinearColorAxis { axis: crate::axes::AxisCommon { position: AxisPosition::Right, ..Default::default() }, ..Default::default() };
    ca.title = M.into();
    m.axes.push(ca);
    math_at("colour axis title", m, 573.6, 195.73200000000008);

    let mut m = basic();
    let mut ca = LinearColorAxis { axis: crate::axes::AxisCommon { position: AxisPosition::Right, ..Default::default() }, ..Default::default() };
    ca.label_formatter = Some(std::rc::Rc::new(|_| "Q^{6}".to_string()));
    m.axes.push(ca);
    let t = texts(m);
    let q = t.iter().find(|r| r.0 == "Q").expect("colour axis labels are math text");
    assert!((q.1 - 558.0).abs() < 1e-9 && (q.2 - 359.40000000000003).abs() < 1e-9, "{q:?}");
}

#[test]
fn polar_axis_labels_are_math_text() {
    let mut m = PlotModel { plot_type: PlotType::Polar, title: "t".into(), default_font: "Roboto".into(), ..Default::default() };
    let mut angle = AngleAxis::default();
    let a: &mut crate::axes::AxisCommon = &mut angle;
    a.minimum = 0.0;
    a.maximum = 360.0;
    a.major_step = 90.0;
    a.label_formatter = Some(std::rc::Rc::new(|_| "Q^{3}".to_string()));
    m.axes.push(angle);
    let mut magnitude = MagnitudeAxis::default();
    let a: &mut crate::axes::AxisCommon = &mut magnitude;
    a.label_formatter = Some(std::rc::Rc::new(|_| "Q^{5}".to_string()));
    m.axes.push(magnitude);
    m.series.push(LineSeries::from_points([DataPoint::new(1.0, 0.0), DataPoint::new(2.0, 90.0)]));
    let t = texts(m);
    assert!(t.iter().any(|r| r.0 == "3") && t.iter().any(|r| r.0 == "5"), "{t:?}");
    assert!(!t.iter().any(|r| r.0.contains("^{")), "{t:?}");
}

#[test]
fn path_and_shape_annotations_draw_their_text_literally_as_dotnet_does() {
    let with = |a: &dyn Fn(&mut PlotModel)| {
        let mut m = basic();
        a(&mut m);
        m
    };
    literal("arrow", with(&|m| {
        let mut a = ArrowAnnotation::new(DataPoint::new(2.0, 2.0), DataPoint::new(5.0, 5.0));
        a.text = M.into();
        m.annotations.push(a);
    }));
    literal("line", with(&|m| {
        let mut a = LineAnnotation::horizontal(5.0);
        a.text = M.into();
        m.annotations.push(a);
    }));
    literal("rectangle", with(&|m| {
        let mut a = RectangleAnnotation::new(1.0, 4.0, 1.0, 4.0);
        a.text = M.into();
        m.annotations.push(a);
    }));
    literal("ellipse", with(&|m| {
        let mut a = EllipseAnnotation::new(5.0, 5.0, 2.0, 2.0);
        a.text = M.into();
        m.annotations.push(a);
    }));
    literal("point", with(&|m| {
        let mut a = PointAnnotation::new(5.0, 5.0);
        a.text = M.into();
        m.annotations.push(a);
    }));
    literal("polygon", with(&|m| {
        let mut a = PolygonAnnotation::from_points([DataPoint::new(1.0, 1.0), DataPoint::new(3.0, 1.0), DataPoint::new(2.0, 3.0)]);
        a.text = M.into();
        m.annotations.push(a);
    }));
    literal("polyline", with(&|m| {
        let mut a = PolylineAnnotation::from_points([DataPoint::new(1.0, 1.0), DataPoint::new(3.0, 4.0)]);
        a.text = M.into();
        m.annotations.push(a);
    }));
    literal("function", with(&|m| {
        let mut a = FunctionAnnotation::new(FunctionAnnotationType::EquationX, |x| x);
        a.text = M.into();
        m.annotations.push(a);
    }));
}
