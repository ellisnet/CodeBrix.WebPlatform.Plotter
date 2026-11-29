//! Bounded rendering: the hand-drawn decorator's work bounded by the clip and its caps, the SVG
//! tool tips' nesting, a point infinite in one coordinate, text clip boxes of a sane size - and the
//! bold rule of the font measurer (bold text with no family in the registry's first family).

use codebrix_webgpu_animation::text::FontRegistry;

use super::*;
use crate::annotations::{EllipseAnnotation, RectangleAnnotation};
use crate::axes::{AxisPosition, LinearAxis};
use crate::series::{LineSeries, PieSeries};
use crate::{DataPoint, EdgeRenderingMode, HorizontalAlignment, LineJoin, PlotModel, PlotterColors, PlotterRect, PlotterSize, ScreenPoint, VerticalAlignment};

fn roboto_bytes() -> Option<Vec<u8>> {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../../tests/CodeBrix.WebPlatform.Plotter.Tests/Fonts/Roboto/Roboto.ttf");
    match std::fs::read(path) {
        Ok(bytes) => Some(bytes),
        Err(_) => {
            println!("SKIPPED: the test font is not beside the crate ({path})");
            None
        }
    }
}

fn roboto() -> Option<FontRegistry> {
    let fonts = FontRegistry::new();
    fonts.register_font(roboto_bytes()?, Some("Roboto")).unwrap();
    Some(fonts)
}

/// Every point of every line and polygon the calls hold.
fn drawn_points(calls: &[DrawCall]) -> usize {
    calls
        .iter()
        .map(|c| match c {
            DrawCall::Line { points, .. } | DrawCall::LineSegments { points, .. } | DrawCall::Polygon { points, .. } => points.len(),
            _ => 0,
        })
        .sum()
}

fn largest_coordinate(calls: &[DrawCall]) -> f64 {
    let mut m = 0.0f64;
    for c in calls {
        if let DrawCall::Line { points, .. } | DrawCall::LineSegments { points, .. } | DrawCall::Polygon { points, .. } = c {
            for p in points {
                m = m.max(p.x.abs()).max(p.y.abs());
            }
        }
    }
    m
}

/// A model drawn hand-drawn with its axes (0..100) zoomed in `zoom` times on a shape annotation
/// reaching from -100 to 100 (a rectangle, or a circle about the origin).
fn zoomed_hand_drawn(zoom: f64, ellipse: bool) -> Vec<DrawCall> {
    let mut m = PlotModel::default();
    let mut x = LinearAxis::new(AxisPosition::Bottom);
    x.minimum = 0.0;
    x.maximum = 100.0 / zoom;
    let mut y = LinearAxis::new(AxisPosition::Left);
    y.minimum = 0.0;
    y.maximum = 100.0 / zoom;
    m.axes.push(x);
    m.axes.push(y);
    m.series.push(LineSeries::from_points([DataPoint::new(0.0, 0.0), DataPoint::new(1.0, 1.0)]));
    if ellipse {
        m.annotations.push(EllipseAnnotation::new(0.0, 0.0, 200.0, 200.0));
    } else {
        m.annotations.push(RectangleAnnotation::new(-100.0, 100.0, -100.0, 100.0));
    }
    m.use_hand_drawn_style(XkcdRenderingOptions::default());
    let mut rc = RecordingRenderContext::new();
    m.render(&mut rc, PlotterRect::new(0.0, 0.0, 400.0, 300.0));
    assert!(m.get_last_plot_error().is_none(), "{:?}", m.get_last_plot_error());
    rc.calls
}

// ---- the hand-drawn style generates work in proportion to what is visible --------------

#[test]
fn a_hand_drawn_rectangle_zoomed_in_costs_what_is_visible_not_its_whole_perimeter() {
    // Before the fix: 13.5 million polygon points at x1e5, an allocation of 402 GB (abort) at x1e9.
    let normal = drawn_points(&zoomed_hand_drawn(1.0, false));
    for zoom in [1e3, 1e5, 1e9, 1e15] {
        let calls = zoomed_hand_drawn(zoom, false);
        let n = drawn_points(&calls);
        println!("zoom {zoom}: {n} points (unzoomed {normal})");
        assert!(n < 20 * normal.max(500), "zoom {zoom}: {n} points");
        // Cut to the inflated clip: within a few plots of the view, never the shape's true size.
        assert!(largest_coordinate(&calls) < 5_000.0, "zoom {zoom}: {}", largest_coordinate(&calls));
    }
}

#[test]
fn a_hand_drawn_ellipse_zoomed_in_costs_what_is_visible_not_its_whole_perimeter() {
    for zoom in [1e3, 1e6, 1e12] {
        let calls = zoomed_hand_drawn(zoom, true);
        let n = drawn_points(&calls);
        println!("zoom {zoom}: {n} points");
        assert!(n < 20_000, "zoom {zoom}: {n} points");
        assert!(largest_coordinate(&calls) < 5_000.0, "zoom {zoom}: {}", largest_coordinate(&calls));
    }
}

#[test]
fn a_rectangle_or_ellipse_larger_than_the_view_still_covers_the_view() {
    for ellipse in [false, true] {
        let calls = zoomed_hand_drawn(1e6, ellipse);
        // The shape's fill (the one polygon with a visible fill colour) covers the plot area: its
        // bounds reach past every edge of the 400 x 300 view.
        let cover = calls.iter().find_map(|c| match c {
            DrawCall::Polygon { points, fill, .. } if fill.is_visible() && points.len() >= 3 => Some(points.clone()),
            _ => None,
        });
        let points = cover.expect("the shape is drawn");
        let (l, r) = (points.iter().map(|p| p.x).fold(f64::INFINITY, f64::min), points.iter().map(|p| p.x).fold(f64::NEG_INFINITY, f64::max));
        let (t, b) = (points.iter().map(|p| p.y).fold(f64::INFINITY, f64::min), points.iter().map(|p| p.y).fold(f64::NEG_INFINITY, f64::max));
        assert!(l < 0.0 && r > 400.0 && t < 0.0 && b > 300.0, "ellipse {ellipse}: {l} {t} {r} {b}");
    }
}

#[test]
fn the_decorator_alone_bounds_a_line_to_an_extremely_far_point_and_breaks_at_nan() {
    // Before the fix: an allocation of 1.6 TB (abort). No clip is pushed: only the caps bound it.
    let mut rc = RecordingRenderContext::new();
    {
        let mut d = XkcdRenderingDecorator::new(&mut rc);
        let pts = [ScreenPoint::new(0.0, 0.0), ScreenPoint::new(1e12, 5.0), ScreenPoint::new(f64::NAN, 1.0), ScreenPoint::new(3.0, 4.0), ScreenPoint::new(30.0, 40.0)];
        d.draw_line(&pts, PlotterColors::BLACK, 1.0, EdgeRenderingMode::Automatic, None, LineJoin::Miter);
        d.draw_polygon(&pts, PlotterColors::RED, PlotterColors::BLACK, 1.0, EdgeRenderingMode::Automatic, None, LineJoin::Miter);
        d.draw_rectangle(PlotterRect::new(-1e15, -1e15, 2e15, 2e15), PlotterColors::RED, PlotterColors::BLACK, 1.0, EdgeRenderingMode::Automatic);
        d.draw_ellipse(PlotterRect::new(-1e15, -1e15, 2e15, 2e15), PlotterColors::RED, PlotterColors::BLACK, 1.0, EdgeRenderingMode::Automatic);
    }
    let n = drawn_points(&rc.calls);
    println!("{n} points");
    assert!(n < 50_000, "{n}");
    assert!(rc.calls.iter().all(|c| match c {
        DrawCall::Line { points, .. } | DrawCall::Polygon { points, .. } => points.iter().all(|p| p.x.is_finite() && p.y.is_finite()),
        _ => true,
    }));
}

#[test]
fn the_decorator_keeps_its_own_clip_stack_and_cuts_what_it_sketches_to_the_inflated_clip() {
    let mut rc = RecordingRenderContext::new();
    {
        let mut d = XkcdRenderingDecorator::new(&mut rc);
        d.push_clip(PlotterRect::new(0.0, 0.0, 400.0, 300.0));
        d.draw_line(&[ScreenPoint::new(100.0, 100.0), ScreenPoint::new(1e9, 100.0)], PlotterColors::BLACK, 1.0, EdgeRenderingMode::Automatic, None, LineJoin::Miter);
        d.draw_polygon(&[ScreenPoint::new(0.0, 0.0), ScreenPoint::new(1e9, 0.0), ScreenPoint::new(1e9, 1e9)], PlotterColors::RED, PlotterColors::BLACK, 1.0, EdgeRenderingMode::Automatic, None, LineJoin::Miter);
        d.pop_clip();
        assert_eq!(d.clip_count(), 0);
    }
    // inflated_clip of a 400 x 300 view by itself: 800 + the margin on every side.
    assert!(largest_coordinate(&rc.calls) < 1_300.0, "{}", largest_coordinate(&rc.calls));
    assert!(drawn_points(&rc.calls) < 2_000, "{}", drawn_points(&rc.calls));
}

#[test]
fn a_dense_hand_drawn_line_costs_a_bounded_amount() {
    // Before the fix: a 20,000-point zigzag (12 million pixels of line) became 1.43 million points.
    let pts: Vec<ScreenPoint> = (0..20_000).map(|i| ScreenPoint::new(i as f64 * 0.04, if i % 2 == 0 { 0.0 } else { 600.0 })).collect();
    let mut rc = RecordingRenderContext::new();
    let t = std::time::Instant::now();
    {
        let mut d = XkcdRenderingDecorator::new(&mut rc);
        d.draw_line(&pts, PlotterColors::BLACK, 1.0, EdgeRenderingMode::Automatic, None, LineJoin::Miter);
    }
    let n = drawn_points(&rc.calls);
    println!("a dense zigzag of 20,000 points -> {n} points in {:?}", t.elapsed());
    // Its own corners alone exceed what one shape may take: drawn as it is (20,000 points, thicker).
    assert!(n <= 40_000, "{n}");
}

#[test]
fn many_hand_drawn_shapes_in_one_frame_share_a_budget_and_all_still_draw() {
    // 400 long lines of 4,000 pixels each (1.6 million pixels of line): every line is drawn, the
    // sketching is thinned once the frame's budget is spent.
    let mut rc = RecordingRenderContext::new();
    {
        let mut d = XkcdRenderingDecorator::new(&mut rc);
        for k in 0..400 {
            let y = k as f64 * 0.75;
            d.draw_line(&[ScreenPoint::new(0.0, y), ScreenPoint::new(4_000.0, y + 1.0)], PlotterColors::BLACK, 1.0, EdgeRenderingMode::Automatic, None, LineJoin::Miter);
        }
    }
    let lines = rc.calls.iter().filter(|c| matches!(c, DrawCall::Line { .. })).count();
    let n = drawn_points(&rc.calls);
    println!("400 long lines -> {lines} lines, {n} points");
    assert_eq!(lines, 400);
    // Before the frame budget: 193,923 points; with it about 79,000 (the first ~160 lines sketched
    // as usual, the next ones thinned, the rest drawn as they are).
    assert!(n <= 120_000, "{n}");
    // A new frame (clean_up ends one) has its budget back: the first line sketched again alike.
    let first: Vec<ScreenPoint> = match &rc.calls[0] {
        DrawCall::Line { points, .. } => points.clone(),
        _ => unreachable!(),
    };
    assert!(first.len() > 10, "the first line is sketched: {}", first.len());
}

// ---- an SVG tool tip never stays open around later elements ---------------------------------

/// For every element `tag` written on a line of its own (not a clip path's rectangle), the tool
/// tips (`<title>`s) of the groups around it.
fn titles_around(svg: &str, tag: &str) -> Vec<Vec<String>> {
    let mut stack: Vec<Option<String>> = Vec::new();
    let mut found = Vec::new();
    let mut i = 0;
    let bytes = svg.as_bytes();
    while i < svg.len() {
        let rest = &svg[i..];
        if rest.starts_with("<g") && (bytes.get(i + 2) == Some(&b' ') || bytes.get(i + 2) == Some(&b'>')) {
            let after = &rest[rest.find('>').unwrap() + 1..];
            let title = after.strip_prefix("<title>").map(|t| t[..t.find("</title>").unwrap()].to_string());
            stack.push(title);
        } else if rest.starts_with("</g>") {
            stack.pop();
        } else if rest.starts_with(tag) && (i == 0 || bytes[i - 1] == b'\n') {
            found.push(stack.iter().flatten().cloned().collect());
        }
        i += rest.chars().next().unwrap().len_utf8();
    }
    found
}

#[test]
fn a_top_level_svg_tool_tip_ends_where_the_next_element_sets_its_own_inside_a_clip() {
    let mut rc = SvgRenderContext::new(100.0, 100.0, FontTextMeasurer::new(FontRegistry::new()));
    rc.set_tool_tip("pie");
    rc.draw_rectangle(PlotterRect::new(0.0, 0.0, 10.0, 10.0), PlotterColors::RED, PlotterColors::UNDEFINED, 0.0, EdgeRenderingMode::Automatic);
    rc.push_clip(PlotterRect::new(0.0, 0.0, 50.0, 50.0));
    rc.set_tool_tip("");
    rc.draw_line(&[ScreenPoint::new(0.0, 0.0), ScreenPoint::new(40.0, 40.0)], PlotterColors::BLUE, 1.0, EdgeRenderingMode::Automatic, None, LineJoin::Miter);
    rc.pop_clip();
    rc.set_tool_tip("after");
    rc.draw_rectangle(PlotterRect::new(60.0, 60.0, 10.0, 10.0), PlotterColors::GREEN, PlotterColors::UNDEFINED, 0.0, EdgeRenderingMode::Automatic);
    let doc = rc.finish(false);
    println!("{doc}");
    assert_eq!(titles_around(&doc, "<rect"), vec![vec!["pie".to_string()], vec!["after".to_string()]]);
    assert_eq!(titles_around(&doc, "<polyline"), vec![Vec::<String>::new()]);
    assert_eq!(doc.matches("<g").count(), doc.matches("</g>").count());
}

#[test]
fn a_tool_tip_set_before_a_clip_covers_what_is_drawn_inside_it_until_the_next_one() {
    let mut rc = SvgRenderContext::new(100.0, 100.0, FontTextMeasurer::new(FontRegistry::new()));
    rc.set_tool_tip("series");
    rc.push_clip(PlotterRect::new(0.0, 0.0, 50.0, 50.0));
    rc.draw_line(&[ScreenPoint::new(0.0, 0.0), ScreenPoint::new(40.0, 40.0)], PlotterColors::BLUE, 1.0, EdgeRenderingMode::Automatic, None, LineJoin::Miter);
    rc.pop_clip();
    rc.set_tool_tip("");
    rc.draw_rectangle(PlotterRect::new(60.0, 60.0, 10.0, 10.0), PlotterColors::GREEN, PlotterColors::UNDEFINED, 0.0, EdgeRenderingMode::Automatic);
    let doc = rc.finish(false);
    assert_eq!(titles_around(&doc, "<polyline"), vec![vec!["series".to_string()]]);
    assert_eq!(titles_around(&doc, "<rect"), vec![Vec::<String>::new()]);
}

#[test]
fn a_pie_tool_tip_does_not_cover_the_line_series_drawn_after_it() {
    let mut m = PlotModel::default();
    m.axes.push(LinearAxis::new(AxisPosition::Bottom));
    m.axes.push(LinearAxis::new(AxisPosition::Left));
    let mut pie = PieSeries::from_slices([("a", 1.0), ("b", 2.0)]);
    pie.tool_tip = "pie tip".into();
    m.series.push(pie);
    m.series.push(LineSeries::from_points([DataPoint::new(0.0, 0.0), DataPoint::new(1.0, 1.0)]));
    let svg = SvgExporter::new(300.0, 200.0).export_to_string(&mut m);
    let around_lines = titles_around(&svg, "<polyline");
    let around_slices = titles_around(&svg, "<polygon");
    println!("polylines {around_lines:?}; slices {around_slices:?}");
    assert!(around_slices.iter().all(|t| t == &vec!["pie tip".to_string()]), "the slices keep their tool tip");
    // The last polyline is the line series' (the pie's own label lines come before it).
    assert_eq!(around_lines.last(), Some(&Vec::<String>::new()), "the line series is under the pie's tool tip");
}

// ---- a coordinate that is infinite in one direction ------------------------------------------

#[test]
fn a_segment_to_a_point_infinitely_far_in_x_runs_horizontally_off_the_edge() {
    let view = PlotterRect::new(0.0, 0.0, 400.0, 300.0);
    let rect = clipping::inflated_clip(view, view, 1.0);
    let (a, b) = clipping::clip_segment(ScreenPoint::new(100.0, 100.0), ScreenPoint::new(f64::INFINITY, 200.0), rect).unwrap();
    println!("{a:?} - {b:?}");
    assert_eq!(a, ScreenPoint::new(100.0, 100.0));
    assert_eq!(b, ScreenPoint::new(rect.right(), 100.0));
    let (a, b) = clipping::clip_segment(ScreenPoint::new(f64::NEG_INFINITY, 7.0), ScreenPoint::new(50.0, 20.0), rect).unwrap();
    assert_eq!((a, b), (ScreenPoint::new(rect.left, 20.0), ScreenPoint::new(50.0, 20.0)));
    let (a, b) = clipping::clip_segment(ScreenPoint::new(30.0, 40.0), ScreenPoint::new(1.0, f64::INFINITY), rect).unwrap();
    assert_eq!((a, b), (ScreenPoint::new(30.0, 40.0), ScreenPoint::new(30.0, rect.bottom())));
    // Through a polyline too: the run off the right edge stays at y = 100.
    let mut buffers = clipping::ClipBuffers::new();
    assert_eq!(buffers.clip_polyline(&[ScreenPoint::new(10.0, 100.0), ScreenPoint::new(100.0, 100.0), ScreenPoint::new(f64::INFINITY, 200.0)], rect), clipping::ClipResult::Clipped);
    let runs: Vec<Vec<ScreenPoint>> = buffers.runs().map(|r| r.to_vec()).collect();
    assert_eq!(runs, vec![vec![ScreenPoint::new(10.0, 100.0), ScreenPoint::new(100.0, 100.0), ScreenPoint::new(rect.right(), 100.0)]]);
}

#[test]
fn a_polygon_vertex_infinitely_far_in_one_direction_keeps_its_neighbours_edges_parallel() {
    let rect = PlotterRect::new(0.0, 0.0, 100.0, 100.0);
    let mut buffers = clipping::ClipBuffers::new();
    let pts = [ScreenPoint::new(10.0, 20.0), ScreenPoint::new(f64::INFINITY, 50.0), ScreenPoint::new(10.0, 80.0)];
    assert_eq!(buffers.clip_polygon(&pts, rect), clipping::ClipResult::Clipped);
    let mut got = buffers.polygon().to_vec();
    got.sort_by(|a, b| (a.x, a.y).partial_cmp(&(b.x, b.y)).unwrap());
    assert_eq!(got, vec![ScreenPoint::new(10.0, 20.0), ScreenPoint::new(10.0, 80.0), ScreenPoint::new(100.0, 20.0), ScreenPoint::new(100.0, 80.0)]);
}

// ---- a text's clip never reaches the renderer as an absurd or non-finite size ---------------

fn scene_numbers_are_sane(rc: &WebGpuRenderContext) -> Result<(), String> {
    let text = format!("{:?}", rc.scene());
    if text.contains("NaN") || text.contains("inf") {
        return Err("a NaN or an infinity in the scene".into());
    }
    // The path elements (the clip shapes among them): `elements: [MoveTo((x, y)), ...], brushes`.
    let start = text.find("elements: [").expect("the scene prints its elements") + "elements: [".len();
    let end = start + text[start..].find("], brushes").expect("the elements end before the brushes");
    let largest = text[start..end].split(|c: char| !(c.is_ascii_digit() || c == '.' || c == '-' || c == 'e')).filter_map(|v| v.parse::<f64>().ok()).fold(0.0f64, |m, v| m.max(v.abs()));
    if largest > 1e7 {
        return Err(format!("a number of {largest} in the scene"));
    }
    Ok(())
}

#[test]
fn a_clipped_text_with_an_unbounded_height_stays_finite_at_pixel_ratio_two_and_rotated() {
    let Some(fonts) = roboto() else { return };
    for (ratio, rendering) in [1.0, 2.0, 3.0].into_iter().flat_map(|r| [(r, codebrix_webgpu_animation::text::TextRendering::COVERAGE), (r, codebrix_webgpu_animation::text::TextRendering::Outlines)]) {
        for rotation in [0.0, -90.0, 33.0] {
            let mut rc = WebGpuRenderContext::new(fonts.clone());
            rc.set_text_rendering(rendering);
            rc.begin(ratio);
            rc.push_clip(PlotterRect::new(0.0, 0.0, 400.0, 300.0));
            rc.draw_text(ScreenPoint::new(100.0, 100.0), "A long title that is clipped", PlotterColors::BLACK, None, 14.0, 700.0, rotation, HorizontalAlignment::Center, VerticalAlignment::Top, Some(PlotterSize::new(40.0, f64::MAX)));
            rc.draw_text(ScreenPoint::new(100.0, 100.0), "Another", PlotterColors::BLACK, None, 14.0, 400.0, rotation, HorizontalAlignment::Center, VerticalAlignment::Top, Some(PlotterSize::new(f64::INFINITY, f64::NAN)));
            rc.pop_clip();
            assert!(rc.stats().texts == 2, "{:?}", rc.stats());
            assert_eq!(rc.stats().coverage_texts, if rendering.is_coverage() { 2 } else { 0 }, "{rendering:?}");
            if let Err(e) = scene_numbers_are_sane(&rc) {
                panic!("ratio {ratio}, rotation {rotation}, {rendering:?}: {e}");
            }
        }
    }
}

/// A model whose title and axis titles are long and clipped (C# `ClipTitle`, the default).
fn clipped_titles_model() -> PlotModel {
    let mut m = PlotModel { title: "A very long title that cannot fit into a narrow plot at all".into(), ..Default::default() };
    let mut x = LinearAxis::new(AxisPosition::Bottom);
    x.title = "A long axis title that is clipped as well".into();
    let mut y = LinearAxis::new(AxisPosition::Left);
    y.title = "A long vertical axis title, rotated and clipped".into();
    m.axes.push(x);
    m.axes.push(y);
    m.series.push(LineSeries::from_points([DataPoint::new(0.0, 0.0), DataPoint::new(1.0, 1.0)]));
    m
}

#[test]
fn a_model_with_clipped_titles_draws_finite_clips_at_pixel_ratio_two() {
    let Some(fonts) = roboto() else { return };
    let mut m = clipped_titles_model();
    for ratio in [1.0, 2.0] {
        let mut rc = WebGpuRenderContext::new(fonts.clone());
        rc.begin(ratio);
        m.render(&mut rc, PlotterRect::new(0.0, 0.0, 160.0, 120.0));
        assert!(m.get_last_plot_error().is_none(), "{:?}", m.get_last_plot_error());
        assert!(rc.stats().clips >= 3, "{:?}", rc.stats());
        scene_numbers_are_sane(&rc).unwrap();
    }
}

#[test]
fn an_svg_of_clipped_titles_writes_no_absurd_number() {
    let Some(fonts) = roboto() else { return };
    for mode in [SvgTextMode::Text, SvgTextMode::Outlines] {
        let mut m = clipped_titles_model();
        let ex = SvgExporter { text_measurer: Some(FontTextMeasurer::new(fonts.clone())), text_mode: mode, ..SvgExporter::new(160.0, 120.0) };
        let svg = ex.export_to_string(&mut m);
        let longest = svg.split(|c: char| !(c.is_ascii_digit() || c == '.')).map(str::len).max().unwrap_or(0);
        println!("{mode:?}: longest number {longest}, {} bytes", svg.len());
        assert!(svg.contains("<clipPath"));
        assert!(longest < 24, "{mode:?}: a number {longest} characters long");
    }
}

// ---- bold text in the registry's first family ---------------------------------------------------

#[test]
fn a_bold_text_without_a_family_resolves_to_the_first_familys_bold_face() {
    let Some(bytes) = roboto_bytes() else { return };
    let fonts = FontRegistry::new();
    fonts.register_font(bytes.clone(), Some("Roboto")).unwrap();
    fonts.register_font(bytes, Some("Roboto Bold")).unwrap();
    let m = FontTextMeasurer::new(fonts.clone());
    assert_eq!(m.resolve_family(None, 700.0).as_deref(), Some("Roboto Bold"));
    assert_eq!(m.resolve_family(Some(""), 600.0).as_deref(), Some("Roboto Bold"));
    assert_eq!(m.resolve_family(None, 400.0), None);
    assert_eq!(m.resolve_family(Some("Roboto"), 700.0).as_deref(), Some("Roboto Bold"));
    // Drawing takes the same face as measuring: the WebGPU context draws a family-less bold text
    // exactly as the same text named "Roboto Bold".
    let draw = |family: Option<&str>, weight: f64, rendering: codebrix_webgpu_animation::text::TextRendering| {
        let mut rc = WebGpuRenderContext::new(fonts.clone());
        rc.set_text_rendering(rendering);
        rc.begin(1.0);
        rc.draw_text(ScreenPoint::new(10.0, 10.0), "Title", PlotterColors::BLACK, family, 14.0, weight, 0.0, HorizontalAlignment::Left, VerticalAlignment::Top, None);
        format!("{:?}", rc.scene())
    };
    for rendering in [codebrix_webgpu_animation::text::TextRendering::COVERAGE, codebrix_webgpu_animation::text::TextRendering::Outlines] {
        assert_eq!(draw(None, 700.0, rendering), draw(Some("Roboto Bold"), 400.0, rendering), "{rendering:?}");
    }
    // Without a "Roboto Bold" the first family itself.
    let only = FontRegistry::new();
    only.register_font(roboto_bytes().unwrap(), Some("Roboto")).unwrap();
    assert_eq!(FontTextMeasurer::new(only).resolve_family(None, 700.0), None);
}

