//! Annotations are hit only where they can be seen; a path with no line draws no text (observed in
//! `out_fixseries.txt`).

use super::{LineAnnotation, PolylineAnnotation, TextAnnotation};
use crate::axes::{AxisPosition, LinearAxis};
use crate::model::HitTestArguments;
use crate::rendering::RecordingRenderContext;
use crate::{DataPoint, LineStyle, PlotModel, PlotterRect, ScreenPoint};

fn model() -> PlotModel {
    let mut m = PlotModel::new();
    let mut x = LinearAxis::new(AxisPosition::Bottom);
    (x.minimum, x.maximum) = (0.0, 10.0);
    let mut y = LinearAxis::new(AxisPosition::Left);
    (y.minimum, y.maximum) = (0.0, 10.0);
    m.axes.push(x);
    m.axes.push(y);
    m
}

fn render(m: &mut PlotModel) -> RecordingRenderContext {
    let mut rc = RecordingRenderContext::new();
    m.render(&mut rc, PlotterRect::new(0.0, 0.0, 600.0, 400.0));
    rc
}

#[test]
fn a_text_annotation_its_clip_hides_is_not_hit() {
    let mut m = model();
    m.annotations.push(TextAnnotation::new("Out", DataPoint::new(12.0, 5.0)));
    m.annotations.push(TextAnnotation::new("In", DataPoint::new(5.0, 5.0)));
    m.update(true);
    let _ = render(&mut m);
    // The anchors (as observed: "Out" at (695.08, 190.9), its box above it).
    let out = ScreenPoint::new(695.0799999999999, 185.90000000000003);
    // .NET answered a hit here (observed); the text is not visible there.
    assert!(m.hit_test(&HitTestArguments::new(out, 0.0)).is_empty());
    let inside = m.hit_test(&HitTestArguments::new(ScreenPoint::new(309.1, 185.90000000000003), 0.0));
    assert_eq!(inside.len(), 1);
}

#[test]
fn a_text_annotation_that_is_no_longer_drawn_is_not_hit() {
    let mut m = model();
    m.annotations.push(TextAnnotation::new("T", DataPoint::new(5.0, 5.0)));
    m.update(true);
    let _ = render(&mut m);
    let p = ScreenPoint::new(309.1, 185.90000000000003);
    assert_eq!(m.hit_test(&HitTestArguments::new(p, 0.0)).len(), 1);
    // Its axis key no longer resolves: the model does not draw it, and it is not hit.
    m.annotations[0].common_mut().x_axis_key = "missing".into();
    m.update(true);
    let _ = render(&mut m);
    assert!(m.hit_test(&HitTestArguments::new(p, 0.0)).is_empty());
}

#[test]
fn a_path_annotation_without_a_line_draws_no_text() {
    // Observed: .NET draws nothing for LineStyle None - neither the line nor the text - for line,
    // polyline and function annotations alike.
    let mut m = model();
    let mut l = LineAnnotation::horizontal(5.0);
    l.path.line_style = LineStyle::None;
    l.path.textual.text = "n".into();
    m.annotations.push(l);
    let mut p = PolylineAnnotation::from_points([DataPoint::new(1.0, 1.0), DataPoint::new(8.0, 6.0)]);
    p.path.line_style = LineStyle::None;
    p.path.textual.text = "pl".into();
    m.annotations.push(p);
    m.update(true);
    let rc = render(&mut m);
    assert!(!rc.texts().iter().any(|t| *t == "n" || *t == "pl"), "{:?}", rc.texts());
}
