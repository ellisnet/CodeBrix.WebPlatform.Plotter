//! Host tests of the SVG writer: every render-context call path into a well-formed document (read
//! back strictly by `xml_check`), the numbers, colours, dashes, joins and edge hints written,
//! escaping, the balance of clips and tool tips, pictures as PNG data, and text in both modes,
//! measured as the live plot measures it.

use std::sync::Arc;

use codebrix_webgpu::decode_png;
use codebrix_webgpu_animation::text::FontRegistry;

use super::svg_writer::{css_family, escape_attribute, escape_text, number, write_base64};
use super::xml_check::{parse, Element};
use super::{SvgRenderContext, SvgTextMode};
use crate::rendering::{FontTextMeasurer, RenderContext};
use crate::{EdgeRenderingMode, HorizontalAlignment, LineJoin, PlotterColor, PlotterColors, PlotterImage, PlotterRect, PlotterSize, ScreenPoint, VerticalAlignment};

/// The repo's test font (read at run time; absent when the crate is built from a vendor folder).
pub(crate) fn test_font() -> Option<Vec<u8>> {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../../tests/CodeBrix.WebPlatform.Plotter.Tests/Fonts/Roboto/Roboto.ttf");
    match std::fs::read(path) {
        Ok(bytes) => Some(bytes),
        Err(_) => {
            println!("SKIPPED: the test font is not beside the crate ({path})");
            None
        }
    }
}

/// A registry with Roboto as "Roboto" and "Roboto Bold" (the same face), as the sample has it.
pub(crate) fn fonts_with_roboto() -> Option<FontRegistry> {
    let bytes = test_font()?;
    let fonts = FontRegistry::new();
    fonts.register_font(bytes.clone(), Some("Roboto")).expect("Roboto registers");
    fonts.register_font(bytes, Some("Roboto Bold")).expect("Roboto Bold registers");
    Some(fonts)
}

fn context(fonts: FontRegistry) -> SvgRenderContext {
    SvgRenderContext::new(200.0, 100.0, FontTextMeasurer::new(fonts))
}

fn line() -> Vec<ScreenPoint> {
    vec![ScreenPoint::new(10.0, 10.0), ScreenPoint::new(100.0, 50.25), ScreenPoint::new(200.0, 20.0)]
}

fn read(document: &str) -> Element {
    match parse(document) {
        Ok(root) => root,
        Err(e) => panic!("not well-formed: {e}\n{document}"),
    }
}

#[test]
fn numbers_escapes_and_base64_are_written_as_svg_wants_them() {
    assert_eq!(number(1.0), "1");
    assert_eq!(number(0.5), "0.5");
    assert_eq!(number(-0.0001), "0");
    assert_eq!(number(12.34567), "12.346");
    assert_eq!(number(1e20), "100000000000000000000");
    assert_eq!(number(f64::NAN), "0");
    let mut s = String::new();
    escape_text(&mut s, "a<b & c>d \"q\" \u{1}ok");
    assert_eq!(s, "a&lt;b &amp; c&gt;d \"q\" ok");
    let mut s = String::new();
    escape_attribute(&mut s, "x\"y'z<&>\n\t\u{FFFF}");
    assert_eq!(s, "x&quot;y&apos;z&lt;&amp;&gt;&#10;&#9;");
    assert_eq!(css_family("Open Sans"), "'Open Sans'");
    assert_eq!(css_family("It's\\"), "'It\\'s\\\\'");
    for (raw, want) in [("", ""), ("f", "Zg=="), ("fo", "Zm8="), ("foo", "Zm9v"), ("foobar", "Zm9vYmFy")] {
        let mut s = String::new();
        write_base64(&mut s, raw.as_bytes());
        assert_eq!(s, want);
    }
}

#[test]
fn every_call_path_writes_a_well_formed_document() {
    let mut rc = context(FontRegistry::new());
    assert!(!rc.renders_to_screen());
    rc.draw_line(&line(), PlotterColors::BLACK, 1.0, EdgeRenderingMode::Automatic, None, LineJoin::Miter);
    rc.draw_line_segments(&line()[..2], PlotterColors::BLACK, 2.0, EdgeRenderingMode::PreferSharpness, Some(&[4.0, 1.0]), LineJoin::Round);
    rc.draw_polygon(&line(), PlotterColors::RED, PlotterColors::BLUE, 2.0, EdgeRenderingMode::Automatic, None, LineJoin::Bevel);
    rc.draw_polygons(&[&line()[..], &line()[..]], PlotterColor::from_argb(128, 0, 255, 0), PlotterColors::UNDEFINED, 1.0, EdgeRenderingMode::Automatic, None, LineJoin::Miter);
    rc.draw_rectangle(PlotterRect::new(5.0, 5.0, 50.0, 20.0), PlotterColors::YELLOW, PlotterColors::BLACK, 1.0, EdgeRenderingMode::Automatic);
    rc.draw_rectangles(&[PlotterRect::new(0.0, 0.0, 3.0, 3.0)], PlotterColors::GREEN, PlotterColors::UNDEFINED, 0.0, EdgeRenderingMode::PreferSharpness);
    rc.draw_ellipse(PlotterRect::new(20.0, 20.0, 10.0, 6.0), PlotterColors::RED, PlotterColors::BLACK, 1.0, EdgeRenderingMode::Automatic);
    rc.draw_ellipses(&[PlotterRect::new(0.0, 0.0, 4.0, 4.0)], PlotterColors::RED, PlotterColors::UNDEFINED, 1.0, EdgeRenderingMode::Automatic);
    let image = PlotterImage::from_rgba(2, 2, vec![255, 0, 0, 255, 0, 255, 0, 255, 0, 0, 255, 255, 255, 255, 255, 128]).unwrap();
    rc.draw_image(&image, 0.0, 0.0, 2.0, 2.0, 30.0, 30.0, 20.0, 20.0, 0.5, true);
    rc.draw_image(&image, 1.0, 0.0, 1.0, 1.0, 60.0, 30.0, 20.0, 20.0, 1.0, false);
    rc.push_clip(PlotterRect::EVERYTHING);
    rc.push_clip(PlotterRect::new(1.5, 1.5, 10.0, 10.0));
    assert_eq!(rc.clip_count(), 2);
    rc.set_tool_tip("tip <1>");
    rc.draw_line(&line(), PlotterColors::BLACK, 1.0, EdgeRenderingMode::Adaptive, None, LineJoin::Miter);
    rc.pop_clip();
    rc.pop_clip();
    assert_eq!(rc.clip_count(), 0);
    // Text without a font: not written, the error handed over.
    rc.draw_text(ScreenPoint::new(10.0, 10.0), "Hello", PlotterColors::BLACK, None, 12.0, 400.0, 0.0, HorizontalAlignment::Left, VerticalAlignment::Top, None);
    assert_eq!(rc.measure_text("Hello", None, 12.0, 400.0), PlotterSize::EMPTY);
    assert!(rc.take_error().is_some());
    rc.clean_up();
    let doc = rc.finish(true);
    assert!(doc.starts_with("<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"no\"?>\n<svg "));
    let root = read(&doc);
    assert_eq!(root.name, "svg");
    assert_eq!((root.attr("width"), root.attr("height"), root.attr("viewBox")), (Some("200"), Some("100"), Some("0 0 200 100")));
    assert_eq!(root.attr("xmlns"), Some("http://www.w3.org/2000/svg"));
    for (name, count) in [("polyline", 2), ("path", 1), ("polygon", 3), ("rect", 4), ("ellipse", 2), ("image", 2), ("clipPath", 2), ("title", 1), ("text", 0)] {
        assert_eq!(root.find_all(name).len(), count, "<{name}> in\n{doc}");
    }
    let poly = root.find_all("polyline")[0];
    assert_eq!(poly.attr("points"), Some("10,10 100,50.25 200,20"));
    assert_eq!((poly.attr("fill"), poly.attr("stroke"), poly.attr("stroke-width"), poly.attr("shape-rendering")), (Some("none"), Some("#000000"), Some("1"), None));
    let seg = root.find_all("path")[0];
    assert_eq!(seg.attr("d"), Some("M10,10 L100,50.25"));
    assert_eq!((seg.attr("stroke-dasharray"), seg.attr("stroke-linejoin"), seg.attr("shape-rendering")), (Some("8 2"), Some("round"), Some("crispEdges")), "dashes in multiples of the thickness");
    let polygon = root.find_all("polygon")[0];
    assert_eq!((polygon.attr("fill"), polygon.attr("stroke"), polygon.attr("stroke-linejoin")), (Some("#ff0000"), Some("#0000ff"), Some("bevel")));
    let see_through = root.find_all("polygon")[1];
    assert_eq!((see_through.attr("fill"), see_through.attr("fill-opacity"), see_through.attr("stroke")), (Some("#00ff00"), Some("0.502"), Some("none")));
    let adaptive_line = root.find_all("polyline")[1];
    assert_eq!(adaptive_line.attr("shape-rendering"), None, "a diagonal adaptive line is drawn exact");
    assert_eq!(root.find_all("title")[0].text(), "tip <1>");
    // The two pictures share ONE encoding of the pixels, which decodes back to them.
    let images = root.find_all("image");
    let href = images[0].attr("xlink:href").unwrap();
    assert_eq!(images[1].attr("xlink:href"), Some(href));
    assert_eq!((images[0].attr("opacity"), images[1].attr("image-rendering")), (Some("0.5"), Some("optimizeSpeed")));
    let svgs: Vec<&Element> = root.find_all("svg").into_iter().skip(1).collect();
    assert_eq!(svgs[1].attr("viewBox"), Some("1 0 1 1"), "the source rectangle is the nested viewport's box");
    let bytes = decode_base64(href.strip_prefix("data:image/png;base64,").unwrap());
    let decoded = decode_png(&bytes).unwrap();
    assert_eq!(decoded.rgba, image.pixels());
    // An infinite clip is clamped to a finite rectangle.
    let clip_rect = root.find_all("clipPath")[0].find_all("rect")[0];
    assert_eq!(clip_rect.attr("x"), Some("-10000000"));
}

fn decode_base64(s: &str) -> Vec<u8> {
    let value = |c: u8| -> u32 {
        match c {
            b'A'..=b'Z' => (c - b'A') as u32,
            b'a'..=b'z' => (c - b'a' + 26) as u32,
            b'0'..=b'9' => (c - b'0' + 52) as u32,
            b'+' => 62,
            _ => 63,
        }
    };
    let (mut out, mut bits, mut n) = (Vec::new(), 0u32, 0u32);
    for c in s.bytes().take_while(|c| *c != b'=') {
        bits = (bits << 6 | value(c)) & 0xFFFF;
        n += 6;
        if n >= 8 {
            n -= 8;
            out.push((bits >> n) as u8);
        }
    }
    out
}

#[test]
fn what_cannot_be_drawn_is_left_out() {
    let mut rc = context(FontRegistry::new());
    rc.draw_line(&[ScreenPoint::new(0.0, 0.0)], PlotterColors::BLACK, 1.0, EdgeRenderingMode::Automatic, None, LineJoin::Miter);
    rc.draw_line(&line(), PlotterColors::UNDEFINED, 1.0, EdgeRenderingMode::Automatic, None, LineJoin::Miter);
    rc.draw_line(&line(), PlotterColors::BLACK, 0.0, EdgeRenderingMode::Automatic, None, LineJoin::Miter);
    rc.draw_rectangle(PlotterRect::new(0.0, 0.0, 5.0, 5.0), PlotterColors::UNDEFINED, PlotterColors::UNDEFINED, 1.0, EdgeRenderingMode::Automatic);
    rc.draw_ellipse(PlotterRect::new(0.0, 0.0, 0.0, 5.0), PlotterColors::RED, PlotterColors::UNDEFINED, 1.0, EdgeRenderingMode::Automatic);
    rc.draw_polygon(&[ScreenPoint::new(f64::NAN, 0.0), ScreenPoint::new(1.0, 1.0)], PlotterColors::RED, PlotterColors::UNDEFINED, 1.0, EdgeRenderingMode::Automatic, None, LineJoin::Miter);
    rc.draw_line_segments(&[ScreenPoint::new(0.0, 0.0), ScreenPoint::new(f64::INFINITY, 1.0)], PlotterColors::BLACK, 1.0, EdgeRenderingMode::Automatic, None, LineJoin::Miter);
    let image = PlotterImage::from_rgba(1, 1, vec![0, 0, 0, 255]).unwrap();
    rc.draw_image(&image, 0.0, 0.0, 1.0, 1.0, 0.0, 0.0, 10.0, 10.0, 0.0, true);
    rc.draw_image(&image, 0.0, 0.0, 1.0, 1.0, f64::NAN, 0.0, 10.0, 10.0, 1.0, true);
    rc.pop_clip();
    assert!(rc.body().is_empty(), "{}", rc.body());
    // A line broken by an undefined point is two polylines.
    let broken = [ScreenPoint::new(0.0, 0.0), ScreenPoint::new(1.0, 1.0), ScreenPoint::new(f64::NAN, 2.0), ScreenPoint::new(3.0, 3.0), ScreenPoint::new(4.0, 4.0)];
    rc.draw_line(&broken, PlotterColors::BLACK, 1.0, EdgeRenderingMode::Automatic, Some(&[0.0, 0.0]), LineJoin::Miter);
    let root = read(&rc.finish(false));
    let lines = root.find_all("polyline");
    assert_eq!(lines.len(), 2);
    assert_eq!(lines[1].attr("points"), Some("3,3 4,4"));
    assert_eq!(lines[0].attr("stroke-dasharray"), None, "a dash array of zeros is solid");
}

#[test]
fn clips_and_tool_tips_stay_balanced_however_they_are_mixed() {
    let mut rc = context(FontRegistry::new());
    rc.set_id_prefix("9 plot two!");
    rc.set_tool_tip("outer");
    rc.push_clip(PlotterRect::new(0.0, 0.0, 10.0, 10.0));
    rc.set_tool_tip("inner a");
    rc.draw_rectangle(PlotterRect::new(1.0, 1.0, 2.0, 2.0), PlotterColors::RED, PlotterColors::UNDEFINED, 0.0, EdgeRenderingMode::Automatic);
    rc.set_tool_tip("inner b");
    rc.push_clip(PlotterRect::new(2.0, 2.0, 5.0, 5.0));
    rc.pop_clip();
    rc.set_tool_tip("");
    rc.pop_clip();
    rc.push_clip(PlotterRect::new(0.0, 0.0, 1.0, 1.0));
    // Left open: finish closes it.
    let doc = rc.finish(false);
    assert!(!doc.starts_with("<?xml"));
    let root = read(&doc);
    let titles: Vec<String> = root.find_all("title").iter().map(|t| t.text()).collect();
    // A tool tip is written with the first element drawn under it: "outer" and "inner b" cover
    // nothing (a tool tip's group opens before an element, never around a clip).
    assert_eq!(titles, ["inner a"]);
    let ids: Vec<&str> = root.find_all("clipPath").iter().map(|c| c.attr("id").unwrap()).collect();
    assert_eq!(ids, ["plot9plottwo-clip-1", "plot9plottwo-clip-2", "plot9plottwo-clip-3"], "a prefix may not start with a digit");
    let used: Vec<&str> = root.find_all("g").iter().filter_map(|g| g.attr("clip-path")).collect();
    assert_eq!(used, ["url(#plot9plottwo-clip-1)", "url(#plot9plottwo-clip-2)", "url(#plot9plottwo-clip-3)"]);
    // The rectangle drawn under "inner a" is inside the first clip group.
    let first_clip = root.find_all("g").into_iter().find(|g| g.attr("clip-path") == Some("url(#plot9plottwo-clip-1)")).unwrap();
    assert_eq!(first_clip.find_all("rect").len(), 2, "the second clip's rectangle and the drawn one");
    // Without tool tips no title is written.
    let mut rc = context(FontRegistry::new());
    rc.set_write_tool_tips(false);
    rc.set_tool_tip("x");
    assert!(!rc.finish(false).contains("title"));
}

#[test]
fn text_is_written_where_the_live_plot_puts_it_in_both_modes() {
    let Some(fonts) = fonts_with_roboto() else { return };
    let measurer = FontTextMeasurer::new(fonts.clone());
    let size = measurer.measure_text("Axis & <title>", Some("Roboto"), 14.0, 700.0).unwrap();
    let mut rc = SvgRenderContext::new(300.0, 200.0, measurer.clone());
    assert_eq!(rc.measure_text("Axis & <title>", Some("Roboto"), 14.0, 700.0), size, "measured as the live plot measures");
    rc.draw_text(ScreenPoint::new(100.0, 50.0), "Axis & <title>", PlotterColor::from_argb(200, 10, 20, 30), Some("Roboto"), 14.0, 700.0, -90.0, HorizontalAlignment::Center, VerticalAlignment::Bottom, None);
    rc.draw_text(ScreenPoint::new(10.0, 10.0), "two\nlines", PlotterColors::BLACK, None, 12.0, 400.0, 0.0, HorizontalAlignment::Right, VerticalAlignment::Top, Some(PlotterSize::new(5.0, 5.0)));
    assert!(rc.take_error().is_none());
    let root = read(&rc.finish(true));
    let texts = root.find_all("text");
    assert_eq!(texts.iter().map(|t| t.text()).collect::<Vec<_>>(), ["Axis & <title>", "two", "lines"]);
    let groups = root.find_all("g");
    let placed = groups.iter().find(|g| g.attr("transform").is_some_and(|t| t.contains("rotate(-90)"))).unwrap();
    let expected = format!("translate(100,50) rotate(-90) translate({},{})", number(-size.width / 2.0), number(-size.height));
    assert_eq!(placed.attr("transform"), Some(expected.as_str()), "alignment before rotation, about the anchor");
    let styled = groups.iter().find(|g| g.attr("font-weight") == Some("700")).unwrap();
    assert_eq!((styled.attr("font-family"), styled.attr("font-size"), styled.attr("fill"), styled.attr("fill-opacity"), styled.attr("xml:space")), (Some("'Roboto'"), Some("14"), Some("#0a141e"), Some("0.784"), Some("preserve")));
    assert_eq!(texts[0].attr("text-anchor"), Some("middle"));
    assert_eq!(texts[0].attr("x").unwrap(), number(size.width / 2.0));
    // The baseline is the text engine's: below the top by about the ascent.
    let baseline: f64 = texts[0].attr("y").unwrap().parse().unwrap();
    assert!(baseline > 10.0 && baseline < size.height, "{baseline} in {size:?}");
    // The default family is the registry's first; a text larger than max_size is clipped.
    let default_group = groups.iter().find(|g| g.attr("font-size") == Some("12")).unwrap();
    assert_eq!(default_group.attr("font-family"), Some("'Roboto'"));
    assert_eq!(default_group.attr("font-weight"), None);
    assert_eq!((texts[1].attr("text-anchor"), texts[2].attr("text-anchor")), (Some("end"), Some("end")));
    let y1: f64 = texts[1].attr("y").unwrap().parse().unwrap();
    let y2: f64 = texts[2].attr("y").unwrap().parse().unwrap();
    assert!(y2 > y1 + 10.0, "the second line one line lower");
    assert_eq!(root.find_all("clipPath").len(), 1);

    // OUTLINES: the same placement, the glyphs as one filled path.
    let mut rc = SvgRenderContext::new(300.0, 200.0, measurer);
    rc.set_text_mode(SvgTextMode::Outlines);
    assert_eq!(rc.text_mode(), SvgTextMode::Outlines);
    rc.draw_text(ScreenPoint::new(100.0, 50.0), "Axis & <title>", PlotterColor::from_argb(200, 10, 20, 30), Some("Roboto"), 14.0, 700.0, -90.0, HorizontalAlignment::Center, VerticalAlignment::Bottom, None);
    let root = read(&rc.finish(true));
    assert!(root.find_all("text").is_empty());
    let path = &root.find_all("path")[0];
    assert!(path.attr("d").unwrap().starts_with('M') && path.attr("d").unwrap().contains('Q') || path.attr("d").unwrap().contains('C'));
    assert_eq!((path.attr("fill"), path.attr("fill-opacity")), (Some("#0a141e"), Some("0.784")));
    let placed = root.find_all("g").into_iter().find(|g| g.attr("transform").is_some()).unwrap();
    assert_eq!(placed.attr("transform"), Some(expected.as_str()));
}

#[test]
fn a_missing_glyph_and_an_unknown_family_are_reported() {
    let Some(fonts) = fonts_with_roboto() else { return };
    let mut rc = context(fonts);
    rc.draw_text(ScreenPoint::new(0.0, 0.0), "x", PlotterColors::BLACK, Some("Nope Sans"), 12.0, 400.0, 0.0, HorizontalAlignment::Left, VerticalAlignment::Top, None);
    let e = rc.take_error().expect("an unknown family is reported");
    assert!(e.to_string().contains("Nope Sans"), "{e}");
    rc.draw_text(ScreenPoint::new(0.0, 0.0), "\u{4E2D}", PlotterColors::BLACK, None, 12.0, 400.0, 0.0, HorizontalAlignment::Left, VerticalAlignment::Top, None);
    let e = rc.take_error().expect("a missing glyph is reported");
    assert!(e.to_string().contains("U+4E2D"), "{e}");
    rc.draw_text(ScreenPoint::new(0.0, 0.0), "\u{4E2D}", PlotterColors::BLACK, None, 12.0, 400.0, 0.0, HorizontalAlignment::Left, VerticalAlignment::Top, None);
    assert!(rc.take_error().is_none(), "once per font and character");
    let doc = rc.finish(true);
    assert!(doc.contains("\u{4E2D}") && !doc.contains("Nope"));
    read(&doc);
}

#[test]
fn the_document_is_read_by_the_animation_crates_svg_reader() {
    let Some(bytes) = test_font() else { return };
    let fonts = FontRegistry::new();
    fonts.register_font(bytes.clone(), Some("Roboto")).unwrap();
    let mut rc = context(fonts);
    rc.draw_rectangle(PlotterRect::new(0.0, 0.0, 200.0, 100.0), PlotterColors::WHITE, PlotterColors::UNDEFINED, 0.0, EdgeRenderingMode::PreferSharpness);
    rc.push_clip(PlotterRect::new(10.0, 10.0, 100.0, 50.0));
    rc.draw_line(&line(), PlotterColors::BLACK, 1.5, EdgeRenderingMode::Automatic, Some(&[2.0, 1.0]), LineJoin::Round);
    rc.pop_clip();
    rc.draw_text(ScreenPoint::new(10.0, 90.0), "Label", PlotterColors::BLACK, None, 12.0, 400.0, 30.0, HorizontalAlignment::Left, VerticalAlignment::Bottom, None);
    let doc = rc.finish(true);
    let options = codebrix_webgpu_animation::svg::DrawingSvgOptions { fonts: vec![Arc::new(bytes)], ..Default::default() };
    let svg = codebrix_webgpu_animation::svg::DrawingSvg::from_svg(&doc, &options).expect("the reader takes the document");
    let report = svg.report();
    println!("SVG reader report: {report:?}");
    assert!(report.is_empty(), "{report:?}");
    assert!(svg.declares_size());
    let b = svg.bounds();
    assert_eq!((b.width, b.height), (200.0, 100.0));
    assert!(svg.drawn_bounds().is_some());
}
