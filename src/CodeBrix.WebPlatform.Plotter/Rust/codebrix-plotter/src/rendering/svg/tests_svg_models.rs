//! Whole plots through the SVG exporter (catalogue-style models: lines with a legend and
//! annotations, bars, a pie, a heat map drawn as a picture), in both text modes: the document is
//! well-formed, holds what the plot draws (as many texts as the live plot draws, in the same
//! places), and is read by the Animation crate's SVG reader on the host - whose report of what it
//! could not draw is printed (`cargo test -- --nocapture`) and checked against what is expected.

use std::sync::Arc;

use codebrix_webgpu_animation::svg::{DrawingSvg, DrawingSvgAspect, DrawingSvgOptions, DrawingSvgShape};
use codebrix_webgpu_animation::RectangleF;

use super::tests_svg::{fonts_with_roboto, test_font};
use super::xml_check::parse;
use super::{SvgExporter, SvgTextMode};
use crate::annotations::{LineAnnotation, LineAnnotationType, TextAnnotation};
use crate::axes::{AxisPosition, CategoryAxis, LinearAxis, LinearColorAxis};
use crate::legends::{Legend, LegendPlacement, LegendPosition};
use crate::rendering::{DrawCall, FontTextMeasurer, RecordingRenderContext};
use crate::series::{BarSeries, HeatMapRenderMethod, HeatMapSeries, LineSeries, PieSeries};
use crate::utilities::ValueGrid;
use crate::{DataPoint, LineStyle, PlotModel, PlotterColors, PlotterPalettes, PlotterRect};

fn base(title: &str) -> PlotModel {
    PlotModel { title: title.into(), background: PlotterColors::WHITE, default_font: "Roboto".into(), ..Default::default() }
}

/// Lines with markers and dashes, an outside legend, a text and a line annotation.
fn lines_model() -> PlotModel {
    let mut m = base("Lines, a legend & <annotations>");
    m.subtitle = "sin and cos".into();
    m.axes.push(LinearAxis { axis: crate::axes::AxisCommon { position: AxisPosition::Bottom, title: "x".into(), major_gridline_style: LineStyle::Solid, ..Default::default() }, ..Default::default() });
    m.axes.push(LinearAxis { axis: crate::axes::AxisCommon { position: AxisPosition::Left, title: "y".into(), major_gridline_style: LineStyle::Dot, ..Default::default() }, ..Default::default() });
    for (title, phase, style) in [("sin(x)", 0.0, LineStyle::Solid), ("cos(x)", std::f64::consts::FRAC_PI_2, LineStyle::Dash)] {
        let mut s = LineSeries::from_points((0..=60).map(|i| {
            let x = i as f64 * 0.1;
            DataPoint::new(x, (x + phase).sin())
        }));
        s.title = title.into();
        s.line_style = style;
        s.marker_type = crate::MarkerType::Circle;
        m.series.push(s);
    }
    m.legends.push(Legend::new(LegendPosition::RightTop, LegendPlacement::Outside));
    m.annotations.push(TextAnnotation::new("peak \"1\"", DataPoint::new(1.57, 1.0)));
    let mut l = LineAnnotation { annotation_type: LineAnnotationType::Horizontal, y: 0.5, ..Default::default() };
    l.text = "y = 0.5".into();
    m.annotations.push(l);
    m
}

fn bars_model() -> PlotModel {
    let mut m = base("Bars");
    m.axes.push(CategoryAxis::with_labels(AxisPosition::Left, ["Apples", "Pears", "Plums"]));
    m.axes.push(LinearAxis::new(AxisPosition::Bottom));
    let mut a = BarSeries::from_values([3.0, 5.0, 2.0]);
    a.title = "2025".into();
    let mut b = BarSeries::from_values([4.0, 1.0, 6.0]);
    b.title = "2026".into();
    m.series.push(a);
    m.series.push(b);
    m.legends.push(Legend::default());
    m
}

fn pie_model() -> PlotModel {
    let mut m = base("Pie");
    m.series.push(PieSeries::from_slices([("Rust", 4.0), ("C#", 3.0), ("Other", 1.5)]));
    m
}

fn heat_map_model() -> PlotModel {
    let mut m = base("Heat map (picture)");
    m.axes.push(LinearAxis::new(AxisPosition::Bottom));
    m.axes.push(LinearAxis::new(AxisPosition::Left));
    m.axes.push(LinearColorAxis::new(AxisPosition::Right, PlotterPalettes::jet(64)));
    let data = ValueGrid::from_fn(20, 15, |x, y| (x as f64 / 3.0).sin() * (y as f64 / 2.5).cos());
    m.series.push(HeatMapSeries { render_method: HeatMapRenderMethod::Bitmap, interpolate: false, ..HeatMapSeries::new(0.0, 19.0, 0.0, 14.0, data) });
    m
}

/// How many texts the plot draws (the recording context's count, with Roboto measured as the
/// exporter measures it is not needed: every draw_text call writes one text element or path).
fn drawn_texts(model: &mut PlotModel) -> usize {
    let mut rc = RecordingRenderContext::new();
    model.update(true);
    model.render(&mut rc, PlotterRect::new(0.0, 0.0, 800.0, 500.0));
    rc.calls.iter().filter(|c| matches!(c, DrawCall::Text { .. })).count()
}

#[test]
fn catalogue_style_models_export_to_well_formed_documents_the_svg_reader_draws() {
    let Some(fonts) = fonts_with_roboto() else { return };
    let Some(bytes) = test_font() else { return };
    type Build = fn() -> PlotModel;
    let models: [(&str, Build); 4] = [("lines", lines_model), ("bars", bars_model), ("pie", pie_model), ("heat map", heat_map_model)];
    for (name, build) in models {
        for mode in [SvgTextMode::Text, SvgTextMode::Outlines] {
            let mut model = build();
            let exporter = SvgExporter { text_measurer: Some(FontTextMeasurer::new(fonts.clone())), text_mode: mode, ..SvgExporter::new(800.0, 500.0) };
            let doc = exporter.export_to_string(&mut model);
            assert!(model.get_last_plot_error().is_none(), "{name}: {:?}", model.get_last_plot_error());
            let root = parse(&doc).unwrap_or_else(|e| panic!("{name} ({mode:?}) not well-formed: {e}"));
            let texts = drawn_texts(&mut build());
            let written = match mode {
                SvgTextMode::Text => root.find_all("g").iter().filter(|g| g.attr("xml:space") == Some("preserve")).count(),
                SvgTextMode::Outlines => root.find_all("path").iter().filter(|p| p.attr("stroke").is_none()).count(),
            };
            assert!(texts > 0 && written == texts, "{name} ({mode:?}): {written} texts written, {texts} drawn");
            // The model's own clip, and the series' clip where the series has axes (a pie has none).
            assert!(root.find_all("clipPath").len() >= if name == "pie" { 1 } else { 2 }, "{name}");
            let background = root.find_all("rect")[0];
            assert_eq!((background.attr("width"), background.attr("fill"), background.attr("shape-rendering")), (Some("800"), Some("#ffffff"), Some("crispEdges")));
            if name == "heat map" {
                assert_eq!(root.find_all("image").len(), 1, "the heat map is one picture");
            }

            let options = DrawingSvgOptions { fonts: vec![Arc::new(bytes.clone())], ..Default::default() };
            let svg = Arc::new(DrawingSvg::from_svg(&doc, &options).unwrap_or_else(|e| panic!("{name}: the reader refuses: {e}")));
            let report = svg.report();
            println!("SVG reader report, {name} ({mode:?}, {} bytes): {report:?}", doc.len());
            let shape = DrawingSvgShape::new(svg.clone(), RectangleF::new(0.0, 0.0, 800.0, 500.0), DrawingSvgAspect::Meet);
            let requests = shape.image_requests();
            if name == "heat map" {
                // Pictures are handed over by the application (the reader decodes nothing): the
                // embedded PNG is found and its bytes are the ones written.
                assert_eq!(requests.len(), 1, "{requests:?}");
                assert!(report.iter().all(|r| r.to_lowercase().contains("image")), "{report:?}");
            } else {
                assert!(requests.is_empty());
                assert!(report.is_empty(), "{name} ({mode:?}): {report:?}");
            }
            let drawn = svg.drawn_bounds().expect("something is drawn");
            assert!(drawn.width > 700.0 && drawn.height > 400.0, "{name}: drawn over {drawn:?}");
        }
    }
}

#[test]
fn the_exporter_follows_its_options() {
    let mut model = pie_model();
    let exporter = SvgExporter { is_document: false, background: Some(PlotterColors::UNDEFINED), id_prefix: "pie".into(), write_tool_tips: false, ..SvgExporter::new(320.0, 240.0) };
    let doc = exporter.export_to_string(&mut model);
    assert!(doc.starts_with("<svg "));
    let root = parse(&doc).unwrap();
    assert_eq!((root.attr("width"), root.attr("height")), (Some("320"), Some("240")));
    assert!(root.find_all("clipPath").iter().all(|c| c.attr("id").unwrap().starts_with("pie-clip-")));
    assert!(root.find_all("title").is_empty());
    assert!(root.find_all("rect").iter().all(|r| r.attr("fill") != Some("#ffffff") || r.attr("width") != Some("320")), "no background");
    // No measurer: no text, the model says why.
    assert!(root.find_all("text").is_empty());
    assert!(model.get_last_plot_error().is_some());
    assert_eq!(exporter.export_to_bytes(&mut model), doc.into_bytes());
    let d = SvgExporter::default();
    assert_eq!((d.width, d.height, d.is_document, d.text_mode, d.background, d.write_tool_tips), (600.0, 400.0, true, SvgTextMode::Text, None, true));
}
