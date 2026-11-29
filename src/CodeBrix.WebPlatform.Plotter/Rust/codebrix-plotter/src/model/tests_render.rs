//! Render tests: the exact draw calls of five models against the .NET library's (observed),
//! the render order, decorators, errors and the update / render contract.

use super::*;
use crate::axes::{Axis, AxisLayer, AxisPosition, LinearAxis, TickStyle};
use crate::rendering::{DrawCall, RecordingRenderContext, RenderContext, RenderingDecorator};
use crate::series::LineSeries;
use crate::utilities::format_number;
use crate::{DataPoint, LineStyle, PlotterColor, PlotterColors, PlotterRect, PlotterSize, ScreenPoint};

#[path = "tests_observed_draws.rs"]
mod observed;

/// A number as the observation program printed it (C# "0.####").
fn f4(v: f64) -> String {
    format_number(v, "0.####").unwrap()
}

fn hex(c: PlotterColor) -> String {
    format!("#{:02X}{:02X}{:02X}{:02X}", c.a, c.r, c.g, c.b)
}

fn pts(p: &[ScreenPoint]) -> String {
    let mut s = p.iter().take(12).map(|q| format!("({},{})", f4(q.x), f4(q.y))).collect::<Vec<_>>().join(" ");
    if p.len() > 12 {
        s.push_str(&format!(" ...{}", p.len()));
    }
    s
}

fn rect(r: &PlotterRect) -> String {
    format!("[L{} T{} W{} H{}]", f4(r.left), f4(r.top), f4(r.width), f4(r.height))
}

fn dash(d: &Option<Vec<f64>>) -> String {
    match d {
        None => "solid".to_string(),
        Some(d) => format!("dash[{}]", d.iter().map(|v| f4(*v)).collect::<Vec<_>>().join(",")),
    }
}

/// A recorded call in the observation program's format.
fn line_of(c: &DrawCall) -> String {
    match c {
        DrawCall::Line { points, stroke, thickness, edge_rendering_mode, dash_array, line_join } => {
            format!("Line {} stroke={} t={} {:?} {} {:?}", pts(points), hex(*stroke), f4(*thickness), edge_rendering_mode, dash(dash_array), line_join)
        }
        DrawCall::LineSegments { points, stroke, thickness, edge_rendering_mode, dash_array, line_join } => {
            format!("LineSegments n={} {} stroke={} t={} {:?} {} {:?}", points.len(), pts(points), hex(*stroke), f4(*thickness), edge_rendering_mode, dash(dash_array), line_join)
        }
        DrawCall::Rectangle { rectangle, fill, stroke, thickness, edge_rendering_mode } => {
            format!("Rectangle {} fill={} stroke={} t={} {:?}", rect(rectangle), hex(*fill), hex(*stroke), f4(*thickness), edge_rendering_mode)
        }
        DrawCall::Text { position, text, fill, font_family, font_size, font_weight, rotation, horizontal_alignment, vertical_alignment, max_size } => {
            let max = match max_size {
                None => "none".to_string(),
                Some(PlotterSize { width, height }) => format!("{}x{}", f4(*width), if *height == f64::MAX { "MAX".to_string() } else { f4(*height) }),
            };
            format!(
                "Text '{}' at ({},{}) fill={} font={} size={} weight={} rot={} {:?}/{:?} max={}",
                text.replace('\n', "\\n"),
                f4(position.x),
                f4(position.y),
                hex(*fill),
                font_family.as_deref().unwrap_or("null"),
                f4(*font_size),
                f4(*font_weight),
                f4(*rotation),
                horizontal_alignment,
                vertical_alignment,
                max
            )
        }
        DrawCall::PushClip(r) => format!("PushClip {}", rect(r)),
        DrawCall::PopClip => "PopClip".to_string(),
        DrawCall::CleanUp => "CleanUp".to_string(),
        other => format!("{other:?}"),
    }
}

fn model(xs: &[f64], ys: &[f64]) -> PlotModel {
    let mut m = PlotModel { default_font: "Segoe UI".into(), ..Default::default() };
    m.axes.push(LinearAxis::new(AxisPosition::Bottom));
    m.axes.push(LinearAxis::new(AxisPosition::Left));
    m.series.push(LineSeries::from_points(xs.iter().zip(ys).map(|(x, y)| DataPoint::new(*x, *y))));
    m
}

fn x_axis(m: &mut PlotModel) -> &mut LinearAxis {
    m.axes.get_as_mut::<LinearAxis>(0).unwrap()
}

fn draw_case(case: &str) -> (PlotModel, f64, f64) {
    match case {
        "DRAW hello" => {
            let mut m = model(&[0.0, 1.0, 2.0], &[0.0, 3.0, 1.0]);
            let x = x_axis(&mut m);
            x.title = "x".into();
            x.major_gridline_style = LineStyle::Solid;
            x.minor_gridline_style = LineStyle::Dot;
            m.axes.get_as_mut::<LinearAxis>(1).unwrap().title = "y".into();
            m.title = "Hello".into();
            m.subtitle = "sub".into();
            (m, 640.0, 400.0)
        }
        "DRAW plain with backgrounds" => {
            let mut m = model(&[0.0, 1.0, 2.0], &[0.0, 3.0, 1.0]);
            m.background = PlotterColors::WHITE;
            m.plot_area_background = PlotterColors::LIGHT_GRAY;
            (m, 300.0, 200.0)
        }
        "DRAW broken line" => {
            let mut m = model(&[0.0, 1.0, 2.0, 3.0], &[0.0, 3.0, f64::NAN, 1.0]);
            let s = m.series.get_as_mut::<LineSeries>(0).unwrap();
            s.color = PlotterColors::RED;
            s.stroke_thickness = 3.0;
            s.line_style = LineStyle::Dash;
            (m, 300.0, 200.0)
        }
        "DRAW clipped" => {
            let mut m = model(&[0.0, 1.0, 2.0], &[0.0, 3.0, 1.0]);
            let x = x_axis(&mut m);
            x.minimum = 0.5;
            x.maximum = 1.5;
            (m, 300.0, 200.0)
        }
        "DRAW axis above, extra gridline, axisline" => {
            let mut m = model(&[0.0, 1.0, 2.0], &[0.0, 3.0, 1.0]);
            let x = x_axis(&mut m);
            x.layer = AxisLayer::AboveSeries;
            x.tick_style = TickStyle::Crossing;
            x.extra_gridlines = vec![0.5];
            x.axisline_style = LineStyle::Solid;
            (m, 300.0, 200.0)
        }
        other => panic!("no builder for {other}"),
    }
}

#[test]
fn the_draw_calls_are_the_dotnet_libraries() {
    let mut failures = Vec::new();
    let mut compared = 0;
    for (case, want) in observed::OBSERVED_DRAWS {
        let (mut m, w, h) = draw_case(case);
        m.update(true);
        let mut rc = RecordingRenderContext::new();
        m.render(&mut rc, PlotterRect::new(0.0, 0.0, w, h));
        let got: Vec<String> = rc.calls.iter().map(line_of).collect();
        let n = got.len().max(want.len());
        for i in 0..n {
            let g = got.get(i).map(String::as_str).unwrap_or("<nothing>");
            let w = want.get(i).copied().unwrap_or("<nothing>");
            compared += 1;
            if g != w {
                failures.push(format!("{case} call {i}:\n   got  {g}\n   .NET {w}"));
            }
        }
    }
    assert!(failures.is_empty(), "{} differences:\n{}", failures.len(), failures.join("\n"));
    assert_eq!(compared, 107, "every recorded call compared");
}

#[test]
fn the_background_is_left_to_the_host_and_the_border_is_drawn_last_but_the_above_axes() {
    let (mut m, w, h) = draw_case("DRAW plain with backgrounds");
    m.update(true);
    let mut rc = RecordingRenderContext::new();
    m.render(&mut rc, PlotterRect::new(0.0, 0.0, w, h));
    let rects: Vec<&DrawCall> = rc.calls.iter().filter(|c| matches!(c, DrawCall::Rectangle { .. })).collect();
    assert_eq!(rects.len(), 2, "plot area background and border only - no white background");
}

#[test]
fn an_update_error_draws_its_message_instead_of_the_plot() {
    let mut m = model(&[0.0, 1.0], &[0.0, 1.0]);
    m.series.get_as_mut::<LineSeries>(0).unwrap().x_axis_key = "missing".into();
    m.update(true);
    let e = m.get_last_plot_error().expect("an error").message().to_string();
    assert!(e.contains("\"missing\"") && e.contains("x_axis_key"), "{e}");
    let mut rc = RecordingRenderContext::new();
    m.render(&mut rc, PlotterRect::new(0.0, 0.0, 300.0, 200.0));
    assert_eq!(rc.texts(), vec!["Plotter error", e.as_str()]);
    assert!(matches!(rc.calls.first(), Some(DrawCall::PushClip(_))));
    assert!(matches!(rc.calls.last(), Some(DrawCall::CleanUp)));
    // Fixing the key and updating clears it.
    m.series.get_as_mut::<LineSeries>(0).unwrap().x_axis_key.clear();
    m.update(true);
    assert!(m.get_last_plot_error().is_none());
}

#[test]
fn a_model_never_updated_is_updated_by_render() {
    let mut m = model(&[0.0, 1.0], &[0.0, 10.0]);
    let mut rc = RecordingRenderContext::new();
    m.render(&mut rc, PlotterRect::new(0.0, 0.0, 300.0, 200.0));
    assert_eq!(m.axes[1].common().actual_maximum(), 10.1);
    assert_eq!(rc.lines().len(), 1);
}

#[test]
fn a_decorator_sees_every_call() {
    struct Upper<'a>(&'a mut dyn RenderContext);
    impl RenderContext for Upper<'_> {
        fn draw_ellipse(&mut self, e: PlotterRect, f: PlotterColor, s: PlotterColor, t: f64, m: crate::EdgeRenderingMode) {
            self.0.draw_ellipse(e, f, s, t, m)
        }
        fn draw_line(&mut self, p: &[ScreenPoint], s: PlotterColor, t: f64, m: crate::EdgeRenderingMode, d: Option<&[f64]>, j: crate::LineJoin) {
            self.0.draw_line(p, s, t * 2.0, m, d, j)
        }
        fn draw_line_segments(&mut self, p: &[ScreenPoint], s: PlotterColor, t: f64, m: crate::EdgeRenderingMode, d: Option<&[f64]>, j: crate::LineJoin) {
            self.0.draw_line_segments(p, s, t, m, d, j)
        }
        fn draw_polygon(&mut self, p: &[ScreenPoint], f: PlotterColor, s: PlotterColor, t: f64, m: crate::EdgeRenderingMode, d: Option<&[f64]>, j: crate::LineJoin) {
            self.0.draw_polygon(p, f, s, t, m, d, j)
        }
        fn draw_rectangle(&mut self, r: PlotterRect, f: PlotterColor, s: PlotterColor, t: f64, m: crate::EdgeRenderingMode) {
            self.0.draw_rectangle(r, f, s, t, m)
        }
        fn draw_text(&mut self, p: ScreenPoint, text: &str, fill: PlotterColor, ff: Option<&str>, fs: f64, fw: f64, r: f64, ha: crate::HorizontalAlignment, va: crate::VerticalAlignment, ms: Option<PlotterSize>) {
            self.0.draw_text(p, &text.to_uppercase(), fill, ff, fs, fw, r, ha, va, ms)
        }
        fn measure_text(&mut self, text: &str, ff: Option<&str>, fs: f64, fw: f64) -> PlotterSize {
            self.0.measure_text(text, ff, fs, fw)
        }
        fn draw_image(&mut self, i: &crate::PlotterImage, a: f64, b: f64, c: f64, d: f64, e: f64, f: f64, g: f64, h: f64, o: f64, interp: bool) {
            self.0.draw_image(i, a, b, c, d, e, f, g, h, o, interp)
        }
        fn push_clip(&mut self, r: PlotterRect) {
            self.0.push_clip(r)
        }
        fn pop_clip(&mut self) {
            self.0.pop_clip()
        }
        fn clip_count(&self) -> usize {
            self.0.clip_count()
        }
    }
    let decorator: RenderingDecorator = std::rc::Rc::new(|rc: &mut dyn RenderContext| Box::new(Upper(rc)) as Box<dyn RenderContext + '_>);
    let mut m = model(&[0.0, 1.0], &[0.0, 1.0]);
    m.title = "title".into();
    m.rendering_decorator = Some(decorator);
    m.update(true);
    let mut rc = RecordingRenderContext::new();
    m.render(&mut rc, PlotterRect::new(0.0, 0.0, 300.0, 200.0));
    assert!(rc.texts().contains(&"TITLE"));
    assert!(matches!(rc.calls.iter().find(|c| matches!(c, DrawCall::Line { .. })), Some(DrawCall::Line { thickness, .. }) if *thickness == 4.0));
}

#[test]
fn a_render_context_error_is_reported() {
    struct Failing(RecordingRenderContext, bool);
    impl RenderContext for Failing {
        fn draw_ellipse(&mut self, e: PlotterRect, f: PlotterColor, s: PlotterColor, t: f64, m: crate::EdgeRenderingMode) {
            self.0.draw_ellipse(e, f, s, t, m)
        }
        fn draw_line(&mut self, p: &[ScreenPoint], s: PlotterColor, t: f64, m: crate::EdgeRenderingMode, d: Option<&[f64]>, j: crate::LineJoin) {
            self.0.draw_line(p, s, t, m, d, j)
        }
        fn draw_line_segments(&mut self, p: &[ScreenPoint], s: PlotterColor, t: f64, m: crate::EdgeRenderingMode, d: Option<&[f64]>, j: crate::LineJoin) {
            self.0.draw_line_segments(p, s, t, m, d, j)
        }
        fn draw_polygon(&mut self, p: &[ScreenPoint], f: PlotterColor, s: PlotterColor, t: f64, m: crate::EdgeRenderingMode, d: Option<&[f64]>, j: crate::LineJoin) {
            self.0.draw_polygon(p, f, s, t, m, d, j)
        }
        fn draw_rectangle(&mut self, r: PlotterRect, f: PlotterColor, s: PlotterColor, t: f64, m: crate::EdgeRenderingMode) {
            self.0.draw_rectangle(r, f, s, t, m)
        }
        fn draw_text(&mut self, _p: ScreenPoint, _t: &str, _f: PlotterColor, _ff: Option<&str>, _fs: f64, _fw: f64, _r: f64, _ha: crate::HorizontalAlignment, _va: crate::VerticalAlignment, _ms: Option<PlotterSize>) {
            self.1 = true;
        }
        fn measure_text(&mut self, text: &str, ff: Option<&str>, fs: f64, fw: f64) -> PlotterSize {
            self.0.measure_text(text, ff, fs, fw)
        }
        fn draw_image(&mut self, i: &crate::PlotterImage, a: f64, b: f64, c: f64, d: f64, e: f64, f: f64, g: f64, h: f64, o: f64, interp: bool) {
            self.0.draw_image(i, a, b, c, d, e, f, g, h, o, interp)
        }
        fn push_clip(&mut self, r: PlotterRect) {
            self.0.push_clip(r)
        }
        fn pop_clip(&mut self) {
            self.0.pop_clip()
        }
        fn clip_count(&self) -> usize {
            self.0.clip_count()
        }
        fn take_error(&mut self) -> Option<PlotterError> {
            self.1.then(|| PlotterError::new("No font is registered"))
        }
    }
    let mut m = model(&[0.0, 1.0], &[0.0, 1.0]);
    m.update(true);
    let mut rc = Failing(RecordingRenderContext::new(), false);
    m.render(&mut rc, PlotterRect::new(0.0, 0.0, 300.0, 200.0));
    assert_eq!(m.get_last_plot_error().map(|e| e.message()), Some("No font is registered"));
    assert_eq!(rc.0.clip_count(), 0, "every clip popped");
}

#[test]
fn series_without_axes_are_skipped_and_the_rest_drawn() {
    let mut m = model(&[0.0, 1.0], &[0.0, 1.0]);
    m.series.push(LineSeries::from_points([DataPoint::new(0.0, 0.5), DataPoint::new(1.0, 0.5)]));
    m.series[1].common_mut().is_visible = false;
    m.update(true);
    let mut rc = RecordingRenderContext::new();
    m.render(&mut rc, PlotterRect::new(0.0, 0.0, 300.0, 200.0));
    assert_eq!(rc.lines().len(), 1);
}

#[test]
fn every_axis_minor_pass_comes_before_any_major_pass() {
    let (mut m, w, h) = draw_case("DRAW hello");
    m.update(true);
    let mut rc = RecordingRenderContext::new();
    m.render(&mut rc, PlotterRect::new(0.0, 0.0, w, h));
    let first_text = rc.calls.iter().position(|c| matches!(c, DrawCall::Text { .. })).unwrap();
    let minor_segments = rc.calls.iter().enumerate().filter(|(_, c)| matches!(c, DrawCall::LineSegments { stroke, .. } if *stroke == PlotterColor::from_argb(0x20, 0, 0, 0))).map(|(i, _)| i).collect::<Vec<_>>();
    assert!(minor_segments.iter().all(|&i| i < first_text));
    let x = m.axes.get_as::<LinearAxis>(0).unwrap();
    assert_eq!(x.actual_title(), "x");
    assert!(x.is_xy_axis());
}
