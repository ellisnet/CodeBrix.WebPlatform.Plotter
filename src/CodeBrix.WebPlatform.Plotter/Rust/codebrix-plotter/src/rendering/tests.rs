use super::*;
use crate::{EdgeRenderingMode, LineJoin, LineStyle, PlotterColors, PlotterPen, PlotterRect, PlotterSize, PlotterThickness, ScreenPoint};

#[test]
fn the_simple_measurer_uses_the_observation_factors() {
    let m = SimpleTextMeasurer::default();
    assert_eq!(m.measure("100", 12.0), PlotterSize::new(21.599999999999998, 14.399999999999999));
    assert_eq!(m.measure("A\nBCD", 10.0), PlotterSize::new(18.0, 24.0));
    assert_eq!(m.measure("", 10.0), PlotterSize::EMPTY);
}

#[test]
fn the_recording_context_lists_calls_and_clip_depth() {
    let mut rc = RecordingRenderContext::new();
    rc.push_clip(PlotterRect::new(0.0, 0.0, 10.0, 10.0));
    assert_eq!(rc.clip_count(), 1);
    rc.draw_line(&[ScreenPoint::new(0.0, 0.0), ScreenPoint::new(1.0, 1.0)], PlotterColors::RED, 2.0, EdgeRenderingMode::Automatic, Some(&[4.0, 1.0]), LineJoin::Bevel);
    rc.set_tool_tip("ignored");
    let size = rc.measure_text("ab", None, 10.0, 400.0);
    rc.pop_clip();
    rc.clean_up();
    assert_eq!(rc.clip_count(), 0);
    assert_eq!(size, PlotterSize::new(12.0, 12.0));
    assert_eq!(rc.measured.len(), 1);
    assert_eq!(rc.calls.len(), 4);
    assert_eq!(rc.lines().len(), 1);
    match &rc.calls[1] {
        DrawCall::Line { dash_array, thickness, line_join, .. } => {
            assert_eq!(dash_array.as_deref(), Some(&[4.0, 1.0][..]));
            assert_eq!(*thickness, 2.0);
            assert_eq!(*line_join, LineJoin::Bevel);
        }
        other => panic!("{other:?}"),
    }
    rc.record_tool_tips = true;
    rc.set_tool_tip("tip");
    assert_eq!(rc.calls.last(), Some(&DrawCall::ToolTip("tip".to_string())));
}

#[test]
fn reduce_points_keeps_the_ends_and_drops_close_points() {
    let pts: Vec<ScreenPoint> = (0..11).map(|i| ScreenPoint::new(i as f64 * 0.5, 0.0)).collect();
    let mut out = Vec::new();
    reduce_points(&pts, 2.0, &mut out);
    // Kept: 0, then the first point more than 2 away (2.5), then 5.0 (last point, always).
    assert_eq!(out.iter().map(|p| p.x).collect::<Vec<_>>(), vec![0.0, 2.5, 5.0]);
    reduce_points(&pts, 0.0, &mut out);
    assert_eq!(out.len(), 11);
    reduce_points(&pts[..1], 5.0, &mut out);
    assert_eq!(out.len(), 1);
    // The observed .NET case "close end": a last point 0.53 px from the one before is kept.
    let pts = [ScreenPoint::new(45.9, 363.15), ScreenPoint::new(310.9, 18.6), ScreenPoint::new(575.37, 363.15), ScreenPoint::new(575.9, 363.15)];
    reduce_points(&pts, 2.0, &mut out);
    assert_eq!(out.len(), 4);
}

#[test]
fn rectangle_thickness_draws_one_rectangle_or_four_sides() {
    let mut rc = RecordingRenderContext::new();
    let r = PlotterRect::new(0.0, 0.0, 10.0, 5.0);
    draw_rectangle_thickness(&mut rc, r, PlotterColors::BLACK, PlotterThickness::uniform(1.0), EdgeRenderingMode::PreferSharpness);
    assert!(matches!(rc.calls[0], DrawCall::Rectangle { fill, thickness, .. } if fill.is_undefined() && thickness == 1.0));
    rc.clear();
    draw_rectangle_thickness(&mut rc, r, PlotterColors::BLACK, PlotterThickness::new(1.0, 0.0, 2.0, 0.0), EdgeRenderingMode::PreferSharpness);
    assert_eq!(rc.lines().len(), 2);
    rc.clear();
    draw_rectangle_thickness(&mut rc, r, PlotterColors::UNDEFINED, PlotterThickness::uniform(1.0), EdgeRenderingMode::PreferSharpness);
    assert!(rc.calls.is_empty());
}

#[test]
fn pen_helpers_draw_nothing_without_a_pen() {
    let mut rc = RecordingRenderContext::new();
    draw_line_pen(&mut rc, 0.0, 0.0, 1.0, 1.0, None, EdgeRenderingMode::Automatic);
    assert!(rc.calls.is_empty());
    let pen = PlotterPen::create(PlotterColors::RED, 1.0, LineStyle::Dot, LineJoin::Miter);
    draw_line_pen(&mut rc, 0.0, 0.0, 1.0, 1.0, pen.as_ref(), EdgeRenderingMode::Automatic);
    assert!(matches!(&rc.calls[0], DrawCall::Line { dash_array: Some(d), .. } if d == &vec![1.0, 1.0]));
}

/// A decorator that counts lines and forwards everything (the shape of the hand-drawn one).
struct Counting<'a> {
    inner: &'a mut dyn RenderContext,
    lines: std::rc::Rc<std::cell::Cell<usize>>,
}

impl RenderContext for Counting<'_> {
    fn draw_ellipse(&mut self, e: PlotterRect, f: crate::PlotterColor, s: crate::PlotterColor, t: f64, m: EdgeRenderingMode) {
        self.inner.draw_ellipse(e, f, s, t, m)
    }
    fn draw_line(&mut self, p: &[ScreenPoint], s: crate::PlotterColor, t: f64, m: EdgeRenderingMode, d: Option<&[f64]>, j: LineJoin) {
        self.lines.set(self.lines.get() + 1);
        self.inner.draw_line(p, s, t, m, d, j)
    }
    fn draw_line_segments(&mut self, p: &[ScreenPoint], s: crate::PlotterColor, t: f64, m: EdgeRenderingMode, d: Option<&[f64]>, j: LineJoin) {
        self.inner.draw_line_segments(p, s, t, m, d, j)
    }
    fn draw_polygon(&mut self, p: &[ScreenPoint], f: crate::PlotterColor, s: crate::PlotterColor, t: f64, m: EdgeRenderingMode, d: Option<&[f64]>, j: LineJoin) {
        self.inner.draw_polygon(p, f, s, t, m, d, j)
    }
    fn draw_rectangle(&mut self, r: PlotterRect, f: crate::PlotterColor, s: crate::PlotterColor, t: f64, m: EdgeRenderingMode) {
        self.inner.draw_rectangle(r, f, s, t, m)
    }
    fn draw_text(&mut self, p: ScreenPoint, text: &str, fill: crate::PlotterColor, ff: Option<&str>, fs: f64, fw: f64, rot: f64, ha: crate::HorizontalAlignment, va: crate::VerticalAlignment, ms: Option<PlotterSize>) {
        self.inner.draw_text(p, text, fill, ff, fs, fw, rot, ha, va, ms)
    }
    fn measure_text(&mut self, text: &str, ff: Option<&str>, fs: f64, fw: f64) -> PlotterSize {
        self.inner.measure_text(text, ff, fs, fw)
    }
    fn draw_image(&mut self, i: &crate::PlotterImage, a: f64, b: f64, c: f64, d: f64, e: f64, f: f64, g: f64, h: f64, o: f64, interp: bool) {
        self.inner.draw_image(i, a, b, c, d, e, f, g, h, o, interp)
    }
    fn push_clip(&mut self, r: PlotterRect) {
        self.inner.push_clip(r)
    }
    fn pop_clip(&mut self) {
        self.inner.pop_clip()
    }
    fn clip_count(&self) -> usize {
        self.inner.clip_count()
    }
}

#[test]
fn a_decorator_wraps_a_borrowed_context() {
    let count = std::rc::Rc::new(std::cell::Cell::new(0));
    let c2 = count.clone();
    let decorator: RenderingDecorator = std::rc::Rc::new(move |inner: &mut dyn RenderContext| Box::new(Counting { inner, lines: c2.clone() }) as Box<dyn RenderContext + '_>);
    let mut rc = RecordingRenderContext::new();
    {
        let mut wrapped = decorator(&mut rc);
        wrapped.draw_line(&[ScreenPoint::new(0.0, 0.0)], PlotterColors::RED, 1.0, EdgeRenderingMode::Automatic, None, LineJoin::Miter);
    }
    assert_eq!(count.get(), 1);
    assert_eq!(rc.lines().len(), 1);
}

fn roboto() -> Option<Vec<u8>> {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../../tests/CodeBrix.WebPlatform.Plotter.Tests/Fonts/Roboto/Roboto.ttf");
    match std::fs::read(path) {
        Ok(b) => Some(b),
        Err(_) => {
            println!("SKIPPED: the repo's test font is not here (built from a vendor folder): {path}");
            None
        }
    }
}

#[test]
fn the_font_measurer_measures_like_the_dotnet_library() {
    let Some(bytes) = roboto() else { return };
    let fonts = codebrix_webgpu_animation::text::FontRegistry::new();
    fonts.register_font(bytes, Some("Roboto")).unwrap();
    let m = FontTextMeasurer::new(fonts.clone());
    // Observed with the .NET library's Skia context and Roboto (OBSERVED.md). Heights
    // agree exactly; a kerned word can differ by a fraction of a pixel ("Linear axes": 60.86
    // here, 60.94 in .NET), hence the tolerance.
    let rows = [("0", 12.0, 6.75, 14.0625), ("10", 12.0, 13.5, 14.0625), ("1000", 12.0, 27.0, 14.0625), ("Linear axes", 12.0, 60.9375, 14.0625), ("A", 10.0, 6.5234375, 11.71875)];
    for (text, size, w, h) in rows {
        let s = m.measure_text(text, Some("Roboto"), size, 400.0).unwrap();
        assert!((s.width - w).abs() < 0.1, "{text}: width {} against {w}", s.width);
        assert!((s.height - h).abs() < 0.05, "{text}: height {} against {h}", s.height);
    }
    let two = m.measure_text("10\n1000", None, 12.0, 400.0).unwrap();
    assert!((two.width - 27.0).abs() < 0.05 && (two.height - 28.125).abs() < 0.1, "{two:?}");
    assert_eq!(m.measure_text("", None, 12.0, 400.0).unwrap(), PlotterSize::EMPTY);
    // No "Roboto Bold" registered: bold resolves to the family itself.
    assert_eq!(m.resolve_family(Some("Roboto"), 700.0).as_deref(), Some("Roboto"));
    let e = m.measure_text("x", Some("Nope"), 12.0, 400.0).unwrap_err();
    assert!(e.message().contains("cannot measure text"), "{e}");
}

#[test]
fn the_font_measurer_reports_a_missing_font() {
    let m = FontTextMeasurer::new(codebrix_webgpu_animation::text::FontRegistry::new());
    assert!(m.measure_text("x", None, 12.0, 400.0).is_err());
    let resolver: FontResolver = std::rc::Rc::new(|_, _, w| Some(if w >= 600.0 { "B".to_string() } else { "R".to_string() }));
    let m = FontTextMeasurer::with_resolver(codebrix_webgpu_animation::text::FontRegistry::new(), resolver);
    assert_eq!(m.resolve_family(None, 700.0).as_deref(), Some("B"));
}
