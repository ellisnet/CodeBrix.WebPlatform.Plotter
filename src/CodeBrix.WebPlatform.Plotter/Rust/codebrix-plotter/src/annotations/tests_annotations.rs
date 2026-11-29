//! Annotation tests: every observed .NET text / line annotation case rebuilt with this crate's
//! API and compared call for call (axis ticks and labels left out), the deliberate differences,
//! hit-testing, selection and the shared helpers.

use super::tests_observed_annotations::OBSERVED_ANNOTATIONS;
use super::textual::{is_right_angle, nearest_point_on_polyline, point_in_polygon, text_box_corners};
use super::*;
use crate::axes::{AxisPosition, LinearAxis};
use crate::legends::tests_support::{compare_case, StandInSeries};
use crate::model::HitTestArguments;
use crate::rendering::{DrawCall, RecordingRenderContext};
use crate::{DataPoint, ElementRef, HorizontalAlignment, LineJoin, LineStyle, PlotModel, PlotterColors, PlotterRect, PlotterSize, PlotterThickness, ScreenPoint, ScreenVector, VerticalAlignment};

fn axes_0_10() -> PlotModel {
    let mut m = PlotModel { default_font: "Segoe UI".into(), ..Default::default() };
    for p in [AxisPosition::Bottom, AxisPosition::Left] {
        let mut a = LinearAxis::new(p);
        a.minimum = 0.0;
        a.maximum = 10.0;
        m.axes.push(a);
    }
    m
}

fn am(a: impl IntoElement<dyn Annotation>) -> PlotModel {
    let mut m = axes_0_10();
    m.annotations.push(a);
    m
}

fn text(t: &str, x: f64, y: f64, f: impl FnOnce(&mut TextAnnotation)) -> TextAnnotation {
    let mut a = TextAnnotation::new(t, DataPoint::new(x, y));
    f(&mut a);
    a
}

fn line(f: impl FnOnce(&mut LineAnnotation)) -> LineAnnotation {
    let mut a = LineAnnotation::default();
    f(&mut a);
    a
}

fn h_align(s: &str) -> HorizontalAlignment {
    match s {
        "Left" => HorizontalAlignment::Left,
        "Center" => HorizontalAlignment::Center,
        _ => HorizontalAlignment::Right,
    }
}

fn v_align(s: &str) -> VerticalAlignment {
    match s {
        "Top" => VerticalAlignment::Top,
        "Middle" => VerticalAlignment::Middle,
        _ => VerticalAlignment::Bottom,
    }
}

fn orientation(s: &str) -> AnnotationTextOrientation {
    match s {
        "Horizontal" => AnnotationTextOrientation::Horizontal,
        "Vertical" => AnnotationTextOrientation::Vertical,
        _ => AnnotationTextOrientation::AlongLine,
    }
}

/// The model of an observed case (the observation program's code, in Rust), or `None`.
fn annotation_case(label: &str) -> Option<PlotModel> {
    use LineAnnotationType::{Horizontal as H, LinearEquation as E, Vertical as V};
    let w: Vec<&str> = label.split(' ').collect();
    if label.starts_with("text align ") {
        return Some(am(text("Hg", 5.0, 5.0, |a| {
            a.text_horizontal_alignment = h_align(w[2]);
            a.text_vertical_alignment = v_align(w[3]);
            a.background = PlotterColors::YELLOW;
        })));
    }
    if label.starts_with("text rotation ") && !label.ends_with("(2)") {
        let rot: f64 = w[2].parse().unwrap();
        return Some(am(text("Rot", 5.0, 5.0, |a| {
            a.text_rotation = rot;
            a.background = PlotterColors::YELLOW;
            a.text_horizontal_alignment = HorizontalAlignment::Left;
        })));
    }
    if label.starts_with("line eq ") && (w[2] == "Horizontal" || w[2] == "Vertical" || w[2] == "AlongLine") {
        return Some(am(line(|a| {
            a.annotation_type = E;
            a.slope = 0.5;
            a.intercept = 1.0;
            a.text = "Tx".into();
            a.text_orientation = orientation(w[2]);
            a.text_line_position = w[4].parse().unwrap();
            a.text_horizontal_alignment = h_align(w[5]);
        })));
    }
    if (label.starts_with("line h ") || label.starts_with("line v ")) && w.len() == 4 && matches!(w[2], "Horizontal" | "Vertical" | "AlongLine") {
        let vertical = w[1] == "v";
        return Some(am(line(|a| {
            a.annotation_type = if vertical { V } else { H };
            a.x = 5.0;
            a.y = 5.0;
            a.text = "Tx".into();
            a.text_orientation = orientation(w[2]);
            a.text_vertical_alignment = v_align(w[3]);
        })));
    }
    if label.starts_with("line eq pos ") {
        return Some(am(line(|a| {
            a.annotation_type = E;
            a.slope = 0.5;
            a.intercept = 1.0;
            a.text = "Tx".into();
            a.text_line_position = w[3].parse().unwrap();
            a.text_horizontal_alignment = h_align(w[4]);
            a.text_padding = 2.0;
        })));
    }
    Some(match label {
        "text default" => am(text("Hello", 5.0, 5.0, |_| {})),
        "text offset" => am(text("Off", 5.0, 5.0, |a| {
            a.offset = ScreenVector::new(20.0, -20.0);
            a.text_horizontal_alignment = HorizontalAlignment::Left;
            a.text_vertical_alignment = VerticalAlignment::Bottom;
        })),
        "text offset rotated" => am(text("Off", 5.0, 5.0, |a| {
            a.offset = ScreenVector::new(20.0, -20.0);
            a.text_rotation = 45.0;
            a.background = PlotterColors::YELLOW;
        })),
        "text boxed" => am(text("Boxed", 5.0, 5.0, |a| {
            a.stroke = PlotterColors::BLACK;
            a.stroke_thickness = 2.0;
            a.background = PlotterColors::LIGHT_YELLOW;
            a.padding = PlotterThickness::new(8.0, 4.0, 6.0, 2.0);
        })),
        "text no stroke" => am(text("NS", 5.0, 5.0, |a| {
            a.stroke_thickness = 0.0;
            a.background = PlotterColors::LIGHT_YELLOW;
        })),
        "text font" => am(text("Bold", 3.0, 2.0, |a| {
            a.text_color = PlotterColors::RED;
            a.font_size = 18.0;
            a.font_weight = 700.0;
            a.font = "F".into();
        })),
        "text two lines" => am(text("Two\nlines", 8.0, 8.0, |a| a.background = PlotterColors::LAVENDER)),
        "text two lines aligned" => am(text("Two\nlines", 8.0, 8.0, |a| {
            a.text_horizontal_alignment = HorizontalAlignment::Right;
            a.text_vertical_alignment = VerticalAlignment::Top;
            a.text_rotation = 20.0;
        })),
        "text outside range" => am(text("Out", 12.0, 5.0, |_| {})),
        "text noclip" => am(text("Out", 12.0, 5.0, |a| {
            a.clip_by_x_axis = false;
            a.clip_by_y_axis = false;
        })),
        "text layers" => {
            let mut m = axes_0_10();
            for (n, l) in [("AboveSeries", AnnotationLayer::AboveSeries), ("BelowSeries", AnnotationLayer::BelowSeries), ("BelowAxes", AnnotationLayer::BelowAxes)] {
                m.annotations.push(text(n, 5.0, 5.0, |a| a.layer = l));
            }
            m
        }
        "transposed text and lines" => {
            let mut m = PlotModel { default_font: "Segoe UI".into(), ..Default::default() };
            for (p, max, key) in [(AxisPosition::Left, 10.0, "x"), (AxisPosition::Bottom, 20.0, "y")] {
                let mut a = LinearAxis::new(p);
                a.minimum = 0.0;
                a.maximum = max;
                a.key = key.into();
                m.axes.push(a);
            }
            m.annotations.push(text("T", 2.0, 15.0, |a| {
                a.x_axis_key = "x".into();
                a.y_axis_key = "y".into();
                a.offset = ScreenVector::new(10.0, 5.0);
                a.text_horizontal_alignment = HorizontalAlignment::Left;
                a.text_vertical_alignment = VerticalAlignment::Top;
            }));
            m.annotations.push(line(|a| {
                a.annotation_type = H;
                a.y = 12.0;
                a.x_axis_key = "x".into();
                a.y_axis_key = "y".into();
                a.text = "h".into();
            }));
            m.annotations.push(line(|a| {
                a.annotation_type = E;
                a.slope = 1.0;
                a.intercept = 2.0;
                a.x_axis_key = "x".into();
                a.y_axis_key = "y".into();
                a.text = "eq".into();
            }));
            m
        }
        "line default" => am(LineAnnotation::default()),
        "line h text" => am(line(|a| {
            a.annotation_type = H;
            a.y = 3.0;
            a.text = "y = 3".into();
        })),
        "line v text" => am(line(|a| {
            a.annotation_type = V;
            a.x = 4.0;
            a.text = "x = 4".into();
            a.stroke_thickness = 2.0;
            a.color = PlotterColors::RED;
            a.line_style = LineStyle::Solid;
        })),
        "line eq text" => am(line(|a| {
            a.slope = 0.5;
            a.intercept = 1.0;
            a.text = "eq".into();
        })),
        "line eq steep" => am(line(|a| {
            a.slope = 10.0;
            a.intercept = -20.0;
            a.text = "steep".into();
        })),
        "line eq negative" => am(line(|a| {
            a.slope = -1.0;
            a.intercept = 9.0;
            a.text = "neg".into();
        })),
        "line h limited" => am(line(|a| {
            a.annotation_type = H;
            a.y = 7.0;
            a.minimum_x = 2.0;
            a.maximum_x = 8.0;
            a.text = "lim".into();
            a.text_horizontal_alignment = HorizontalAlignment::Center;
        })),
        "line v limited" => am(line(|a| {
            a.annotation_type = V;
            a.x = 5.0;
            a.minimum_y = 1.0;
            a.maximum_y = 6.0;
            a.text = "vl".into();
        })),
        "line eq limited" => am(line(|a| {
            a.slope = 1.0;
            a.minimum_x = 2.0;
            a.maximum_x = 8.0;
            a.minimum_y = 3.0;
            a.maximum_y = 7.0;
            a.text = "el".into();
        })),
        "line h outside" => am(line(|a| {
            a.annotation_type = H;
            a.y = 12.0;
            a.text = "out".into();
        })),
        "line h invisible colour" => am(line(|a| {
            a.annotation_type = H;
            a.y = 5.0;
            a.color = PlotterColors::UNDEFINED;
            a.text = "nocolour".into();
        })),
        "line h noclip" => am(line(|a| {
            a.annotation_type = H;
            a.y = 5.0;
            a.clip_by_x_axis = false;
            a.text = "nc".into();
        })),
        "line margin padding" => am(line(|a| {
            a.slope = 0.5;
            a.intercept = 1.0;
            a.text = "mp".into();
            a.text_margin = 30.0;
            a.text_padding = 5.0;
        })),
        "line border" => am(line(|a| {
            a.annotation_type = H;
            a.y = 2.0;
            a.text = "bordered".into();
            a.text_horizontal_alignment = HorizontalAlignment::Left;
            a.border_background = PlotterColors::WHITE;
            a.border_stroke = PlotterColors::ORANGE_RED;
            a.border_stroke_thickness = 1.0;
            a.border_padding = PlotterThickness::new(4.0, 2.0, 4.0, 2.0);
        })),
        "line border along" => am(line(|a| {
            a.slope = 0.5;
            a.intercept = 1.0;
            a.text = "bordered".into();
            a.border_background = PlotterColors::WHITE;
            a.border_stroke = PlotterColors::ORANGE_RED;
            a.border_stroke_thickness = 2.0;
            a.border_padding = PlotterThickness::new(4.0, 2.0, 6.0, 3.0);
            a.text_padding = 3.0;
        })),
        "line text rotation" => am(line(|a| {
            a.annotation_type = H;
            a.y = 5.0;
            a.text = "rot".into();
            a.text_orientation = AnnotationTextOrientation::Horizontal;
            a.text_rotation = 30.0;
        })),
        "line text font" => am(line(|a| {
            a.annotation_type = H;
            a.y = 5.0;
            a.text = "font".into();
            a.font = "F".into();
            a.font_size = 20.0;
            a.font_weight = 700.0;
            a.text_color = PlotterColors::GREEN;
        })),
        "line text two lines" => am(line(|a| {
            a.annotation_type = H;
            a.y = 5.0;
            a.text = "two\nlines".into();
        })),
        "line dashes join thickness" => am(line(|a| {
            a.slope = 0.3;
            a.intercept = 2.0;
            a.line_style = LineStyle::DashDot;
            a.line_join = LineJoin::Round;
            a.stroke_thickness = 3.0;
        })),
        "line minimum segment length" => am(line(|a| {
            a.slope = 0.3;
            a.intercept = 2.0;
            a.minimum_segment_length = 100.0;
        })),
        "line reversed x" => {
            let mut m = axes_0_10();
            let x = m.axes.get_as_mut::<LinearAxis>(0).unwrap();
            x.start_position = 1.0;
            x.end_position = 0.0;
            m.annotations.push(line(|a| {
                a.slope = 0.5;
                a.intercept = 1.0;
                a.text = "rev".into();
            }));
            m.annotations.push(line(|a| {
                a.annotation_type = H;
                a.y = 8.0;
                a.text = "revh".into();
            }));
            m
        }
        "line with auto axes" => {
            let mut m = PlotModel { default_font: "Segoe UI".into(), ..Default::default() };
            m.axes.push(LinearAxis::new(AxisPosition::Bottom));
            m.axes.push(LinearAxis::new(AxisPosition::Left));
            m.series.push(StandInSeries::new("", (0..=10).map(|i| DataPoint::new(i as f64, (i as f64).sin())).collect()));
            m.annotations.push(line(|a| {
                a.annotation_type = H;
                a.y = 0.5;
                a.color = PlotterColors::RED;
                a.text = "y = 0.5".into();
            }));
            m
        }
        "line eq center padding (2)" => am(line(|a| {
            a.slope = 0.5;
            a.intercept = 1.0;
            a.text = "Tx".into();
            a.text_line_position = 0.5;
            a.text_horizontal_alignment = HorizontalAlignment::Center;
            a.text_padding = 7.0;
            a.text_margin = 20.0;
        })),
        "text empty string (2)" => am(text("", 5.0, 5.0, |_| {})),
        "line style none (2)" => am(line(|a| {
            a.annotation_type = H;
            a.y = 5.0;
            a.line_style = LineStyle::None;
            a.text = "n".into();
        })),
        "line vertical reversed y (2)" => {
            let mut m = axes_0_10();
            let y = m.axes.get_as_mut::<LinearAxis>(1).unwrap();
            y.start_position = 1.0;
            y.end_position = 0.0;
            m.annotations.push(line(|a| {
                a.annotation_type = V;
                a.x = 5.0;
                a.text = "rv".into();
            }));
            m
        }
        "text rotation 90 (2)" => am(text("R", 5.0, 5.0, |a| a.text_rotation = 90.0)),
        "text rotation 180 (2)" => am(text("R", 5.0, 5.0, |a| a.text_rotation = 180.0)),
        _ => return None,
    })
}

/// Cases whose draw record differs on purpose: the deliberate clipping difference (an unclipped side is
/// clipped to the plot bounds, .NET's to the plot area), and linear equations limited to their
/// visible part (`a_linear_equation_is_limited_to_where_it_is_visible`).
const DIFFERENT: &[&str] = &["text noclip", "line h noclip", "line eq steep", "line eq negative", "line eq limited"];

#[test]
fn every_observed_annotation_case_is_reproduced() {
    let mut failures = Vec::new();
    let mut compared = 0;
    for case in OBSERVED_ANNOTATIONS {
        if DIFFERENT.contains(&case.label) {
            continue;
        }
        let Some(mut m) = annotation_case(case.label) else {
            failures.push(format!("no builder for {}", case.label));
            continue;
        };
        let mut rc = RecordingRenderContext::new();
        m.update(true);
        m.render(&mut rc, PlotterRect::new(0.0, 0.0, case.width, case.height));
        failures.extend(compare_case(case, &m, &rc.calls, true));
        assert!(m.get_last_plot_error().is_none(), "{}: {:?}", case.label, m.get_last_plot_error());
        compared += 1;
    }
    assert!(failures.is_empty(), "{} differences:\n{}", failures.len(), failures.join("\n"));
    assert!(compared >= 100, "compared {compared}");
}

fn render(m: &mut PlotModel) -> RecordingRenderContext {
    let mut rc = RecordingRenderContext::new();
    m.render(&mut rc, PlotterRect::new(0.0, 0.0, 600.0, 400.0));
    rc
}

fn lines(rc: &RecordingRenderContext) -> Vec<Vec<ScreenPoint>> {
    rc.calls.iter().filter_map(|c| if let DrawCall::Line { points, .. } = c { Some(points.clone()) } else { None }).collect()
}

#[test]
fn a_linear_equation_is_limited_to_where_it_is_visible() {
    // Deliberate difference: .NET draws y = 10x - 20 across the whole x range (its text ends up
    // 2400 units above the plot); here the line runs where y is within the y axis' range, so the
    // text is on screen.
    let mut m = annotation_case("line eq steep").unwrap();
    let rc = render(&mut m);
    let l = lines(&rc);
    assert_eq!(l.len(), 1);
    let pa = m.plot_area();
    for p in &l[0] {
        assert!(p.y >= pa.top - 1e-9 && p.y <= pa.bottom() + 1e-9, "{p:?}");
    }
    let t = rc.calls.iter().find_map(|c| if let DrawCall::Text { position, text, .. } = c { (text == "steep").then_some(*position) } else { None }).unwrap();
    assert!(pa.contains_point(t), "{t:?} in {pa:?}");
    // minimum_y / maximum_y limit a linear equation too (.NET ignores them there).
    let mut m = annotation_case("line eq limited").unwrap();
    let rc = render(&mut m);
    let y = m.axes.get(1).unwrap();
    let ys: Vec<f64> = lines(&rc)[0].iter().map(|p| y.inverse_transform(p.y)).collect();
    assert!((ys[0] - 3.0).abs() < 1e-9 && (ys[1] - 7.0).abs() < 1e-9, "{ys:?}");
    // A horizontal line (slope 0) outside the y range draws nothing.
    let mut m = am(line(|a| {
        a.intercept = 12.0;
        a.text = "x".into();
    }));
    assert!(lines(&render(&mut m)).is_empty());
}

#[test]
fn an_unclipped_side_is_clipped_to_the_plot_bounds() {
    // A deliberate difference: clip_by_x_axis = false lifts the x axis' clip (the plot bounds remain).
    let mut m = annotation_case("line h noclip").unwrap();
    let rc = render(&mut m);
    let pa = m.plot_area();
    let clips: Vec<PlotterRect> = rc.calls.iter().filter_map(|c| if let DrawCall::PushClip(r) = c { Some(*r) } else { None }).collect();
    assert_eq!(clips[1], PlotterRect::create(0.0, pa.top, 600.0, pa.bottom()));
}

#[test]
fn hit_tests_follow_the_dotnet_rules() {
    // The observation run's HIT model: three stand-in series, a text and two line annotations.
    let mut m = crate::legends::tests_support::base_model(3);
    m.annotations.push(TextAnnotation::new("Hello", DataPoint::new(2.0, 20.0)));
    let mut h = LineAnnotation::horizontal(15.0);
    h.text = "h".into();
    m.annotations.push(h);
    let mut v = LineAnnotation::vertical(8.0);
    v.text = "v".into();
    m.annotations.push(v);
    render(&mut m);
    let x = m.axes.get(0).unwrap();
    let y = m.axes.get(1).unwrap();
    let (tx, ty) = (x.transform(2.0), y.transform(20.0));
    let hit = |px: f64, py: f64, tol: f64| m.hit_test(&HitTestArguments::new(ScreenPoint::new(px, py), tol));
    // Inside the text box: the point itself, whatever the tolerance.
    for d in [-12.0, -8.0, -4.0, 0.0, 4.0, 8.0] {
        let r = hit(tx + d, ty - 5.0, 2.0);
        assert_eq!(r[0].element, ElementRef::Annotation(0));
        assert_eq!(r[0].nearest_hit_point, ScreenPoint::new(tx + d, ty - 5.0));
        assert_eq!(r[0].item, None);
    }
    // The horizontal line: strictly nearer than the tolerance; the nearest point on the line.
    let hy = y.transform(15.0);
    assert_eq!(hit(300.0, hy, 2.0).iter().filter(|r| r.element == ElementRef::Annotation(1)).count(), 1);
    assert_eq!(hit(300.0, hy + 2.0, 2.0).iter().filter(|r| r.element == ElementRef::Annotation(1)).count(), 0);
    let r = hit(300.0, hy - 6.0, 10.0);
    let a1 = r.iter().find(|r| r.element == ElementRef::Annotation(1)).unwrap();
    assert!((a1.nearest_hit_point.y - hy).abs() < 1e-9 && (a1.nearest_hit_point.x - 300.0).abs() < 1e-9);
    // Where both lines are hit, the later annotation comes first (topmost).
    let vx = x.transform(8.0);
    let r = hit(vx, hy, 2.0);
    let order: Vec<ElementRef> = r.iter().map(|r| r.element).filter(|e| matches!(e, ElementRef::Annotation(_))).collect();
    assert_eq!(order, [ElementRef::Annotation(2), ElementRef::Annotation(1)]);
    // Nothing far away.
    assert!(hit(2.0, 2.0, 10.0).is_empty());
}

#[test]
fn a_rotated_text_box_is_hit_inside_its_polygon_only() {
    let mut m = crate::legends::tests_support::base_model(0);
    m.annotations.push(text("Hello", 5.0, 10.0, |a| a.text_rotation = 30.0));
    render(&mut m);
    let p0 = ScreenPoint::new(m.axes.get(0).unwrap().transform(5.0), m.axes.get(1).unwrap().transform(10.0));
    // Observed: (0,-3) hits; (10,-20), (-20,-10), (25,3), (0,5), (0,7), (-26,-5) do not, with
    // tolerance 0 or 5.
    let at = |dx: f64, dy: f64, tol: f64| !m.hit_test(&HitTestArguments::new(ScreenPoint::new(p0.x + dx, p0.y + dy), tol)).is_empty();
    assert!(at(0.0, -3.0, 0.0));
    for (dx, dy) in [(10.0, -20.0), (-20.0, -10.0), (25.0, 3.0), (0.0, 5.0), (0.0, 7.0), (-26.0, -5.0)] {
        assert!(!at(dx, dy, 0.0) && !at(dx, dy, 5.0), "({dx},{dy})");
    }
}

#[test]
fn selected_annotations_use_the_selection_colour_where_dotnet_does() {
    let mut m = crate::legends::tests_support::base_model(0);
    m.selection_color = PlotterColors::MAGENTA;
    let mut t = TextAnnotation::new("T", DataPoint::new(2.0, 2.0));
    t.select();
    m.annotations.push(t);
    let mut l = LineAnnotation::horizontal(5.0);
    l.text = "h".into();
    l.select();
    m.annotations.push(l);
    let rc = render(&mut m);
    let texts: Vec<(String, crate::PlotterColor)> = rc.calls.iter().filter_map(|c| if let DrawCall::Text { text, fill, .. } = c { Some((text.clone(), *fill)) } else { None }).collect();
    assert!(texts.contains(&("T".to_string(), PlotterColors::MAGENTA)), "the text annotation's text");
    assert!(texts.contains(&("h".to_string(), PlotterColors::BLACK)), "a line annotation's text keeps its colour");
    assert_eq!(rc.calls.iter().filter(|c| matches!(c, DrawCall::Line { stroke, .. } if *stroke == PlotterColors::MAGENTA)).count(), 1, "the line annotation's line");
}

#[test]
fn the_geometry_helpers() {
    let c = text_box_corners(ScreenPoint::new(10.0, 10.0), PlotterSize::new(20.0, 10.0), HorizontalAlignment::Left, VerticalAlignment::Top, PlotterThickness::uniform(1.0), 0.0);
    assert_eq!(c, [ScreenPoint::new(9.0, 9.0), ScreenPoint::new(31.0, 9.0), ScreenPoint::new(31.0, 21.0), ScreenPoint::new(9.0, 21.0)]);
    assert!(point_in_polygon(ScreenPoint::new(20.0, 15.0), &c));
    assert!(!point_in_polygon(ScreenPoint::new(32.0, 15.0), &c));
    assert!(is_right_angle(-90.0) && is_right_angle(180.0) && is_right_angle(0.0) && !is_right_angle(30.0));
    let (q, d) = nearest_point_on_polyline(ScreenPoint::new(5.0, 3.0), &[ScreenPoint::new(0.0, 0.0), ScreenPoint::new(10.0, 0.0)]).unwrap();
    assert_eq!((q, d), (ScreenPoint::new(5.0, 0.0), 3.0));
    assert!(nearest_point_on_polyline(ScreenPoint::new(0.0, 0.0), &[]).is_none());
    // Transform helpers on a laid-out model.
    let mut m = axes_0_10();
    m.annotations.push(TextAnnotation::new("x", DataPoint::new(5.0, 5.0)));
    render(&mut m);
    let ctx = m.context();
    let a = m.annotations.get(0).unwrap().common();
    let p = textual::transform_point(&ctx, a, DataPoint::new(5.0, 5.0)).unwrap();
    let back = textual::inverse_transform_point(&ctx, a, p).unwrap();
    assert!((back.x - 5.0).abs() < 1e-9 && (back.y - 5.0).abs() < 1e-9);
    assert!(!textual::is_transposed(&ctx, a));
    assert_eq!(textual::orientate_vector(true, ScreenVector::new(10.0, 5.0)), ScreenVector::new(-5.0, -10.0));
}

#[test]
fn the_family_structs_dereference_down_to_the_element() {
    let mut l = LineAnnotation::vertical(3.0);
    l.text = "t".into();
    l.color = PlotterColors::RED;
    l.layer = AnnotationLayer::BelowSeries;
    l.font_size = 20.0;
    assert_eq!(l.common().layer, AnnotationLayer::BelowSeries);
    assert_eq!(l.path.textual.annotation.element.font_size, 20.0);
    let s = ShapeAnnotationCommon::default();
    assert_eq!((s.fill, s.stroke, s.stroke_thickness), (PlotterColors::LIGHT_BLUE, PlotterColors::BLACK, 0.0));
    // Observed defaults (OBSERVED.md).
    let t = TextAnnotation::default();
    assert_eq!((t.text_horizontal_alignment, t.text_vertical_alignment, t.padding, t.stroke, t.stroke_thickness), (HorizontalAlignment::Center, VerticalAlignment::Bottom, PlotterThickness::uniform(4.0), PlotterColors::BLACK, 1.0));
    let d = LineAnnotation::default();
    assert_eq!((d.annotation_type, d.color, d.line_style, d.text_margin, d.text_line_position, d.text_orientation), (LineAnnotationType::LinearEquation, PlotterColors::BLUE, LineStyle::Dash, 12.0, 1.0, AnnotationTextOrientation::AlongLine));
    assert_eq!((d.text_horizontal_alignment, d.text_vertical_alignment, d.maximum_x, d.minimum_y), (HorizontalAlignment::Right, VerticalAlignment::Top, f64::MAX, -f64::MAX));
}
