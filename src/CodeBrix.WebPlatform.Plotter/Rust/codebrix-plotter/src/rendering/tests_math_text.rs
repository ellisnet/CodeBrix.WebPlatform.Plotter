//! Math text (`rendering::math_text`): the observed .NET records reproduced, measuring against
//! drawing, rotation, malformed input, and where the library draws math text.

#[path = "tests_math_text_data.rs"]
mod data;

use super::math_text::{parse_math_text, MathRunKind};
use super::{draw_math_text, is_math_text, measure_math_text, DrawCall, RecordingRenderContext, RenderContext};
use crate::{HorizontalAlignment, PlotterColors, PlotterRect, PlotterSize, ScreenPoint, VerticalAlignment};

const EPS: f64 = 1e-9;

/// The text calls of a recording: (text, x, y, size, rotation, alignments).
fn runs(rc: &RecordingRenderContext) -> Vec<(String, f64, f64, f64, f64, HorizontalAlignment, VerticalAlignment)> {
    rc.calls
        .iter()
        .filter_map(|c| match c {
            DrawCall::Text { position, text, font_size, rotation, horizontal_alignment, vertical_alignment, .. } => {
                Some((text.clone(), position.x, position.y, *font_size, *rotation, *horizontal_alignment, *vertical_alignment))
            }
            _ => None,
        })
        .collect()
}

#[test]
fn the_dotnet_measured_math_text_sizes_are_reproduced() {
    for (text, w, h) in data::MEASURED {
        let mut rc = RecordingRenderContext::new();
        let size = measure_math_text(&mut rc, text, Some("Roboto"), 12.0, 400.0);
        assert!((size.width - w).abs() < EPS && (size.height - h).abs() < EPS, "{text:?}: {size:?} vs {w} x {h}");
    }
}

#[test]
fn the_dotnet_math_text_draw_records_are_reproduced_call_for_call() {
    for (text, size, weight, ha, va, rot, expected) in data::DRAWN {
        let mut rc = RecordingRenderContext::new();
        draw_math_text(&mut rc, ScreenPoint::new(100.0, 200.0), text, PlotterColors::BLACK, Some("Roboto"), *size, *weight, *rot, *ha, *va, None);
        let got = runs(&rc);
        assert_eq!(got.len(), expected.len(), "{text:?} {size} {ha:?}/{va:?} rot {rot}: {got:?}");
        for (g, e) in got.iter().zip(expected.iter()) {
            assert_eq!(g.0, e.0, "{text:?}");
            // .NET turns a math text with sine and cosine rounded to 5 decimals (observed: 2 x cos 30
            // = 1.73206); this crate does not round them, so a turned run lies up to about 1e-3 away.
            let tol = if rot % 90.0 == 0.0 { EPS } else { 1e-3 };
            assert!((g.1 - e.1).abs() < tol && (g.2 - e.2).abs() < tol, "{text:?} {size} {ha:?}/{va:?} rot {rot}: run {:?} at ({}, {}) vs ({}, {})", g.0, g.1, g.2, e.1, e.2);
            assert!((g.3 - e.3).abs() < EPS && (g.4 - e.4).abs() < EPS, "{text:?}: size / rotation {g:?} vs {e:?}");
            assert_eq!((g.5, g.6), (e.5, e.6), "{text:?}: alignments");
        }
        for c in &rc.calls {
            if let DrawCall::Text { font_weight, font_family, max_size, .. } = c {
                assert_eq!(*font_weight, *weight);
                assert_eq!(font_family.as_deref(), Some("Roboto"));
                assert!(max_size.is_none() || !is_math_text(text));
            }
        }
    }
}

#[test]
fn braces_are_required_and_unbalanced_braces_stay_literal() {
    assert!(!is_math_text("x^2") && !is_math_text("H_2O") && !is_math_text("{x}") && !is_math_text("a}") && !is_math_text(""));
    assert!(is_math_text("x^{2}") && is_math_text("H_{2}O") && is_math_text("a^{"));
    let kinds = |t: &str| parse_math_text(t).iter().map(|r| (r.text.to_string(), r.kind)).collect::<Vec<_>>();
    use MathRunKind::{Plain as P, Subscript as Sub, Superscript as Sup};
    assert_eq!(kinds("a^{"), vec![("a".into(), P), ("^{".into(), P)]);
    assert_eq!(kinds("x^{y^{z}}"), vec![("x".into(), P), ("y^{z".into(), Sup), ("}".into(), P)]);
    assert_eq!(kinds("a_{c}^{b}"), vec![("a".into(), P), ("c".into(), Sub), ("b".into(), Sup)]);
    assert_eq!(kinds("a^b^{c}"), vec![("a".into(), P), ("^b".into(), P), ("c".into(), Sup)]);
    // A plain text keeps its alignments and its maximum size (one call, as given).
    let mut rc = RecordingRenderContext::new();
    let max = Some(PlotterSize::new(10.0, 5.0));
    draw_math_text(&mut rc, ScreenPoint::new(1.0, 2.0), "x^2", PlotterColors::RED, None, 12.0, 400.0, 30.0, HorizontalAlignment::Right, VerticalAlignment::Bottom, max);
    assert!(matches!(&rc.calls[..], [DrawCall::Text { text, rotation, horizontal_alignment: HorizontalAlignment::Right, vertical_alignment: VerticalAlignment::Bottom, max_size, .. }] if text == "x^2" && *rotation == 30.0 && *max_size == max));
    // The empty text draws nothing.
    let mut rc = RecordingRenderContext::new();
    draw_math_text(&mut rc, ScreenPoint::new(1.0, 2.0), "", PlotterColors::RED, None, 12.0, 400.0, 0.0, HorizontalAlignment::Left, VerticalAlignment::Top, None);
    assert!(rc.calls.is_empty());
}

/// The block every run of a drawn math text covers (unrotated, drawn at the origin top left).
fn drawn_extent(rc: &mut RecordingRenderContext, text: &str, size: f64) -> PlotterRect {
    rc.clear();
    draw_math_text(rc, ScreenPoint::new(0.0, 0.0), text, PlotterColors::BLACK, None, size, 400.0, 0.0, HorizontalAlignment::Left, VerticalAlignment::Top, None);
    let calls = rc.calls.clone();
    let (mut right, mut bottom) = (0.0f64, 0.0f64);
    for c in calls {
        if let DrawCall::Text { position, text, font_size, .. } = c {
            let s = rc.measurer.measure(&text, font_size);
            right = right.max(position.x + s.width);
            bottom = bottom.max(position.y + s.height);
        }
    }
    PlotterRect::new(0.0, 0.0, right, bottom)
}

/// Strings from a small alphabet of markup characters, multi-byte characters and line breaks, by
/// a 32-bit LCG (the catalogue's generator).
fn generated_strings() -> Vec<String> {
    let alphabet = ['a', 'Q', '^', '_', '{', '}', '{', '}', ' ', '\u{b7}', '\u{e9}', '\u{1d400}', '\n', '\\', '2'];
    let mut state: u32 = 7;
    let mut out = vec![
        "\u{b7}10^{5}".to_string(),
        "\u{e9}^{\u{fc}}_{\u{1d400}}".to_string(),
        "^{".to_string(),
        "_{".to_string(),
        "}{".to_string(),
        "^{}_{}".to_string(),
        "x^{2".to_string(),
        "_{_{_{".to_string(),
        "^^{{}}__{{}}".to_string(),
    ];
    for _ in 0..400 {
        state = state.wrapping_mul(1664525).wrapping_add(1013904223);
        let len = (state >> 24) as usize % 14;
        let mut s = String::new();
        for _ in 0..len {
            state = state.wrapping_mul(1664525).wrapping_add(1013904223);
            s.push(alphabet[(state >> 16) as usize % alphabet.len()]);
        }
        out.push(s);
    }
    out
}

#[test]
fn malformed_and_multibyte_input_never_panics_and_measure_equals_the_drawn_extent() {
    let mut rc = RecordingRenderContext::new();
    for text in generated_strings() {
        for size in [12.0, 20.0] {
            let measured = measure_math_text(&mut rc, &text, None, size, 400.0);
            if !is_math_text(&text) {
                continue;
            }
            let drawn = drawn_extent(&mut rc, &text, size);
            // The block starts 2 units in (the first run's gap), so its width is the furthest right
            // any run reaches; its height the lowest bottom.
            assert!((drawn.width - measured.width).abs() < EPS && (drawn.height - measured.height).abs() < EPS, "{text:?}: drawn {drawn:?} measured {measured:?}");
        }
    }
}

#[test]
fn a_rotated_math_text_turns_as_one_block_about_its_anchor() {
    let anchor = ScreenPoint::new(50.0, 60.0);
    for angle in [0.0f64, 30.0, 90.0, -90.0, 180.0, 233.0] {
        for (ha, va) in [(HorizontalAlignment::Left, VerticalAlignment::Top), (HorizontalAlignment::Center, VerticalAlignment::Middle), (HorizontalAlignment::Right, VerticalAlignment::Bottom)] {
            let mut flat = RecordingRenderContext::new();
            draw_math_text(&mut flat, anchor, "E_{kin} = mc^{2}", PlotterColors::BLACK, None, 14.0, 400.0, 0.0, ha, va, None);
            let mut turned = RecordingRenderContext::new();
            draw_math_text(&mut turned, anchor, "E_{kin} = mc^{2}", PlotterColors::BLACK, None, 14.0, 400.0, angle, ha, va, None);
            let (s, c) = angle.to_radians().sin_cos();
            for (f, t) in runs(&flat).iter().zip(runs(&turned).iter()) {
                let (dx, dy) = (f.1 - anchor.x, f.2 - anchor.y);
                let expected = (anchor.x + dx * c - dy * s, anchor.y + dx * s + dy * c);
                assert!((t.1 - expected.0).abs() < 1e-9 && (t.2 - expected.1).abs() < 1e-9, "angle {angle}: {t:?} vs {expected:?}");
                assert_eq!(t.4, angle);
            }
        }
    }
}

#[test]
fn a_non_finite_rotation_places_the_runs_unrotated() {
    let mut rc = RecordingRenderContext::new();
    draw_math_text(&mut rc, ScreenPoint::new(0.0, 0.0), "x^{2}", PlotterColors::BLACK, None, 10.0, 400.0, f64::NAN, HorizontalAlignment::Left, VerticalAlignment::Top, None);
    let r = runs(&rc);
    assert_eq!((r[0].1, r[0].2), (2.0, 0.0));
    assert!((r[1].1 - 8.0).abs() < EPS && r[1].2 == 0.0);
}

/// A recording context whose text height is 2.0 x the size (observed: the subscript offset follows
/// the FONT SIZE, not the measured height).
#[test]
fn the_subscript_offset_follows_the_font_size_not_the_line_height() {
    let mut rc = RecordingRenderContext::new();
    rc.measurer.char_width_factor = 0.5;
    rc.measurer.line_height_factor = 2.0;
    // Observed with these factors: 'H_{2}O' at 10 -> H (2,0), 2 (7,6) at 6.2, O (12.1,0); 17.1 x 20.
    draw_math_text(&mut rc, ScreenPoint::new(0.0, 0.0), "H_{2}O", PlotterColors::BLACK, None, 10.0, 400.0, 0.0, HorizontalAlignment::Left, VerticalAlignment::Top, None);
    let r = runs(&rc);
    let expected = [("H", 2.0, 0.0, 10.0), ("2", 7.0, 6.0, 6.2), ("O", 12.1, 0.0, 10.0)];
    for (g, e) in r.iter().zip(expected.iter()) {
        assert!(g.0 == e.0 && (g.1 - e.1).abs() < EPS && (g.2 - e.2).abs() < EPS && (g.3 - e.3).abs() < EPS, "{g:?} vs {e:?}");
    }
    let size = measure_math_text(&mut rc, "H_{2}O", None, 10.0, 400.0);
    assert!((size.width - 17.1).abs() < EPS && (size.height - 20.0).abs() < EPS, "{size:?}");
}

#[test]
fn math_text_draws_through_any_render_context_as_plain_text_calls() {
    // A context that knows nothing of math text gets only ordinary draw_text calls.
    struct Count(RecordingRenderContext, usize);
    impl RenderContext for Count {
        fn draw_ellipse(&mut self, _: PlotterRect, _: crate::PlotterColor, _: crate::PlotterColor, _: f64, _: crate::EdgeRenderingMode) {}
        fn draw_line(&mut self, _: &[ScreenPoint], _: crate::PlotterColor, _: f64, _: crate::EdgeRenderingMode, _: Option<&[f64]>, _: crate::LineJoin) {}
        fn draw_line_segments(&mut self, _: &[ScreenPoint], _: crate::PlotterColor, _: f64, _: crate::EdgeRenderingMode, _: Option<&[f64]>, _: crate::LineJoin) {}
        fn draw_polygon(&mut self, _: &[ScreenPoint], _: crate::PlotterColor, _: crate::PlotterColor, _: f64, _: crate::EdgeRenderingMode, _: Option<&[f64]>, _: crate::LineJoin) {}
        fn draw_rectangle(&mut self, _: PlotterRect, _: crate::PlotterColor, _: crate::PlotterColor, _: f64, _: crate::EdgeRenderingMode) {}
        fn draw_text(&mut self, p: ScreenPoint, t: &str, f: crate::PlotterColor, ff: Option<&str>, fs: f64, fw: f64, r: f64, ha: HorizontalAlignment, va: VerticalAlignment, ms: Option<PlotterSize>) {
            self.1 += 1;
            self.0.draw_text(p, t, f, ff, fs, fw, r, ha, va, ms)
        }
        fn measure_text(&mut self, t: &str, ff: Option<&str>, fs: f64, fw: f64) -> PlotterSize {
            self.0.measure_text(t, ff, fs, fw)
        }
        fn draw_image(&mut self, _: &crate::PlotterImage, _: f64, _: f64, _: f64, _: f64, _: f64, _: f64, _: f64, _: f64, _: f64, _: bool) {}
        fn push_clip(&mut self, _: PlotterRect) {}
        fn pop_clip(&mut self) {}
        fn clip_count(&self) -> usize {
            0
        }
    }
    let mut rc = Count(RecordingRenderContext::new(), 0);
    draw_math_text(&mut rc, ScreenPoint::new(0.0, 0.0), "x^{2}y_{3}z", PlotterColors::BLACK, None, 12.0, 400.0, 0.0, HorizontalAlignment::Center, VerticalAlignment::Middle, None);
    assert_eq!(rc.1, 5);
}

/// The repo's test font (read at run time; absent when the crate is built from a vendor folder).
fn roboto() -> Option<codebrix_webgpu_animation::text::FontRegistry> {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../../tests/CodeBrix.WebPlatform.Plotter.Tests/Fonts/Roboto/Roboto.ttf");
    let Ok(bytes) = std::fs::read(path) else {
        println!("SKIPPED: the test font is not beside the crate ({path})");
        return None;
    };
    let fonts = codebrix_webgpu_animation::text::FontRegistry::new();
    fonts.register_font(bytes.clone(), Some("Roboto")).expect("Roboto registers");
    fonts.register_font(bytes, Some("Roboto Bold")).expect("Roboto Bold registers");
    Some(fonts)
}

#[test]
fn the_math_text_model_draws_into_the_webgpu_context_with_a_real_font() {
    let Some(fonts) = roboto() else { return };
    let mut m = super::tests_catalogue::catalogue_model("math-text").unwrap();
    let mut rc = super::WebGpuRenderContext::new(fonts.clone());
    rc.begin(2.0);
    m.render(&mut rc, PlotterRect::new(0.0, 0.0, 800.0, 500.0));
    assert!(m.get_last_plot_error().is_none(), "{:?}", m.get_last_plot_error());
    let stats = rc.stats();
    // The same texts as the recording draws: every run is one text.
    let mut rec = RecordingRenderContext::new();
    m.render(&mut rec, PlotterRect::new(0.0, 0.0, 800.0, 500.0));
    assert_eq!(stats.texts, rec.texts().len(), "{stats:?}");
    assert!(stats.strokes + stats.sharp_strokes > 0 && stats.culled == 0, "{stats:?}");

    // Measuring with the real font is consistent with drawing: the runs' measured boxes end where
    // measure_math_text says.
    let mut rc = super::WebGpuRenderContext::new(fonts);
    for text in ["E_{kin} [kg m^{2} s^{-2}]", "H_{2}O", "x^{2}y_{3}z", "\u{b7}10^{-3}"] {
        let size = measure_math_text(&mut rc, text, Some("Roboto"), 14.0, 400.0);
        let mut runs = RecordingRenderContext::new();
        draw_math_text(&mut runs, ScreenPoint::new(0.0, 0.0), text, PlotterColors::BLACK, Some("Roboto"), 14.0, 400.0, 0.0, HorizontalAlignment::Left, VerticalAlignment::Top, None);
        assert!(size.width > 0.0 && size.height > 0.0);
        let mut right = 0.0f64;
        let mut bottom = 0.0f64;
        let mut placed = Vec::new();
        // Lay the runs out again with the real measurer: positions from draw_math_text over rc.
        struct Spy<'a>(&'a mut super::WebGpuRenderContext, &'a mut Vec<(String, ScreenPoint, f64)>);
        impl RenderContext for Spy<'_> {
            fn draw_ellipse(&mut self, _: PlotterRect, _: crate::PlotterColor, _: crate::PlotterColor, _: f64, _: crate::EdgeRenderingMode) {}
            fn draw_line(&mut self, _: &[ScreenPoint], _: crate::PlotterColor, _: f64, _: crate::EdgeRenderingMode, _: Option<&[f64]>, _: crate::LineJoin) {}
            fn draw_line_segments(&mut self, _: &[ScreenPoint], _: crate::PlotterColor, _: f64, _: crate::EdgeRenderingMode, _: Option<&[f64]>, _: crate::LineJoin) {}
            fn draw_polygon(&mut self, _: &[ScreenPoint], _: crate::PlotterColor, _: crate::PlotterColor, _: f64, _: crate::EdgeRenderingMode, _: Option<&[f64]>, _: crate::LineJoin) {}
            fn draw_rectangle(&mut self, _: PlotterRect, _: crate::PlotterColor, _: crate::PlotterColor, _: f64, _: crate::EdgeRenderingMode) {}
            fn draw_text(&mut self, p: ScreenPoint, t: &str, _: crate::PlotterColor, _: Option<&str>, fs: f64, _: f64, _: f64, _: HorizontalAlignment, _: VerticalAlignment, _: Option<PlotterSize>) {
                self.1.push((t.to_string(), p, fs));
            }
            fn measure_text(&mut self, t: &str, ff: Option<&str>, fs: f64, fw: f64) -> PlotterSize {
                self.0.measure_text(t, ff, fs, fw)
            }
            fn draw_image(&mut self, _: &crate::PlotterImage, _: f64, _: f64, _: f64, _: f64, _: f64, _: f64, _: f64, _: f64, _: f64, _: bool) {}
            fn push_clip(&mut self, _: PlotterRect) {}
            fn pop_clip(&mut self) {}
            fn clip_count(&self) -> usize {
                0
            }
        }
        draw_math_text(&mut Spy(&mut rc, &mut placed), ScreenPoint::new(0.0, 0.0), text, PlotterColors::BLACK, Some("Roboto"), 14.0, 400.0, 0.0, HorizontalAlignment::Left, VerticalAlignment::Top, None);
        for (t, p, fs) in &placed {
            let s = rc.measure_text(t, Some("Roboto"), *fs, 400.0);
            right = right.max(p.x + s.width);
            bottom = bottom.max(p.y + s.height);
        }
        assert!((right - size.width).abs() < 1e-9 && (bottom - size.height).abs() < 1e-9, "{text}: ({right}, {bottom}) vs {size:?}");
        assert_eq!(placed.len(), runs.texts().len());
    }
}
