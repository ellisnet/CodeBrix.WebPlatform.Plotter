//! Pie series tests: the observed .NET draw records (`out_pie3draw.txt`,
//! `out_bar3extra.txt`) reproduced call for call, the tracker (`out_pie3track.txt`), a model with
//! only a pie, and the reference catalogue's group `series-pie` built with this API.

use super::bar::tests_observed::{compare, title_size};
use super::tests_observed_pie_draws::OBSERVED_PIE_DRAWS;
use super::*;
use crate::axes::{AxisPosition, LinearAxis};
use crate::legends::Legend;
use crate::rendering::{DrawCall, RecordingRenderContext};
use crate::{DataPoint, HitTestArguments, PlotModel, PlotterColors, PlotterRect, ScreenPoint};

fn continents(f: impl FnOnce(&mut PieSeries)) -> PieSeries {
    let mut p = PieSeries::from_slices([("Africa", 1030.0), ("Americas", 929.0), ("Asia", 4157.0), ("Europe", 739.0), ("Oceania", 35.0)]);
    f(&mut p);
    p
}

fn alone(p: PieSeries) -> PlotModel {
    let mut m = PlotModel::new();
    m.series.push(p);
    m
}

fn pie_model_named(name: &str) -> Option<PlotModel> {
    Some(match name {
        "pie plain" => alone(continents(|_| {})),
        "pie title" => {
            let mut m = alone(continents(|_| {}));
            m.title = "Pie".into();
            m
        }
        "pie exploded" => alone(continents(|p| {
            p.start_angle = 0.0;
            p.exploded_distance = 0.15;
            p.stroke = PlotterColors::WHITE;
            p.stroke_thickness = 2.0;
            p.slices[2].is_exploded = true;
            p.slices[4].is_exploded = true;
        })),
        "pie labels" => alone(continents(|p| {
            p.inside_label_format = "{1}".into();
            p.outside_label_format = "{2:0.0} %".into();
            p.are_inside_labels_angled = true;
            p.inside_label_position = 0.6;
            p.inside_label_color = PlotterColors::WHITE;
            p.tick_horizontal_length = 20.0;
            p.tick_radial_length = 10.0;
            p.diameter = 0.8;
        })),
        "pie formats 0 1 2" => alone(continents(|p| {
            p.inside_label_format = "{0}|{1}|{2}".into();
            p.outside_label_format = "{0}|{1}|{2}".into();
            p.tick_distance = 5.0;
            p.tick_label_distance = 10.0;
        })),
        "pie donut" => alone(continents(|p| {
            p.inner_diameter = 0.5;
            p.stroke = PlotterColors::WHITE;
            p.stroke_thickness = 2.0;
            p.inside_label_position = 0.75;
            for (s, f) in p.slices.iter_mut().zip([PlotterColors::STEEL_BLUE, PlotterColors::DARK_ORANGE, PlotterColors::SEA_GREEN, PlotterColors::INDIAN_RED, PlotterColors::MEDIUM_PURPLE]) {
                s.fill = f;
            }
        })),
        "pie half" => alone(continents(|p| {
            p.start_angle = 180.0;
            p.angle_span = 180.0;
            p.inner_diameter = 0.4;
        })),
        "pie increment 10 no labels" => alone(continents(|p| {
            p.angle_increment = 10.0;
            p.inside_label_format = String::new();
            p.outside_label_format = String::new();
        })),
        "pie zero and tiny slices" => alone(PieSeries::from_slices([("a", 5.0), ("z", 0.0), ("b", 3.0)])),
        "pie all zero" => alone(PieSeries::from_slices([("a", 0.0), ("b", 0.0)])),
        "pie one slice" => alone(PieSeries::from_slices([("all", 7.0)])),
        "pie no slices" => alone(PieSeries::default()),
        "pie start 90 span -360? no: span 270" => alone(continents(|p| {
            p.start_angle = 90.0;
            p.angle_span = 270.0;
            p.font_size = 10.0;
            p.text_color = PlotterColors::BLUE;
        })),
        "pie tall" => alone(continents(|_| {})),
        "pie with explicit axes" => {
            let mut m = alone(continents(|_| {}));
            m.axes.push(LinearAxis::new(AxisPosition::Bottom));
            m.axes.push(LinearAxis::new(AxisPosition::Left));
            m
        }
        "pie and line" => {
            let mut m = PlotModel::new();
            m.series.push(LineSeries::from_points([DataPoint::new(0.0, 0.0), DataPoint::new(1.0, 1.0)]));
            m.series.push(continents(|_| {}));
            m
        }
        "pie stroke thick dark" => alone(continents(|p| {
            p.stroke = PlotterColors::BLACK;
            p.stroke_thickness = 3.0;
            p.exploded_distance = 0.1;
            p.slices[0].is_exploded = true;
        })),
        "pie invisible" => alone(continents(|p| p.is_visible = false)),
        "pie plot area border" => {
            let mut m = alone(continents(|_| {}));
            m.plot_area_border_thickness = crate::PlotterThickness::uniform(2.0);
            m.plot_area_background = PlotterColors::LIGHT_GRAY;
            m
        }
        "E11 exploded donut" => alone(continents(|p| {
            p.inner_diameter = 0.5;
            p.exploded_distance = 0.2;
            p.slices[0].is_exploded = true;
            p.angle_increment = 30.0;
        })),
        "E12 exploded distance no exploded slice" => alone(continents(|p| {
            p.exploded_distance = 0.2;
            p.angle_increment = 30.0;
        })),
        "E13 pie negative slice" => alone(PieSeries { angle_increment: 30.0, ..PieSeries::from_slices([("a", 5.0), ("n", -2.0), ("b", 3.0)]) }),
        "E26 track exploded" => alone(continents(|p| {
            p.exploded_distance = 0.3;
            p.slices[2].is_exploded = true;
        })),
        "E27 track half" => alone(continents(|p| {
            p.start_angle = 180.0;
            p.angle_span = 180.0;
        })),
        _ => return None,
    })
}

/// Entries not compared call for call, with the reason.
const NOT_COMPARED: &[(&str, &str)] = &[("pie empty labels", "DIFFERENCE: an empty label format is C#'s null here, so no label and no tick line (tests: an_empty_label_format_draws_no_label)")];

#[test]
fn the_pie_draw_records_are_the_dotnet_libraries() {
    let mut failures = Vec::new();
    let mut compared = 0;
    for (title, lines) in OBSERVED_PIE_DRAWS {
        let (name, _, _) = title_size(title);
        if NOT_COMPARED.iter().any(|(n, _)| *n == name) {
            continue;
        }
        let Some(mut model) = pie_model_named(&name) else {
            failures.push(format!("{title}: no model builder"));
            continue;
        };
        model.update(true);
        if let Err(e) = compare(title, lines, &mut model, |_| {}) {
            failures.push(e);
        }
        compared += 1;
    }
    assert!(failures.is_empty(), "{} of {compared} pie models differ:\n{}", failures.len(), failures.join("\n"));
    assert!(compared >= 24, "only {compared} pie models compared");
}

#[test]
fn a_new_pie_series_has_the_dotnet_defaults() {
    let p = PieSeries::default();
    assert!(!p.is_xy_series());
    assert_eq!((p.start_angle, p.angle_span, p.angle_increment, p.diameter, p.inner_diameter, p.exploded_distance), (0.0, 360.0, 1.0, 1.0, 0.0, 0.0));
    assert_eq!((p.stroke, p.stroke_thickness), (PlotterColors::WHITE, 1.0));
    assert!(p.inside_label_color.is_automatic());
    assert_eq!((p.inside_label_format.as_str(), p.outside_label_format.as_str(), p.legend_format.as_str()), ("{1}", "{2:0} %", ""));
    assert_eq!((p.inside_label_position, p.are_inside_labels_angled), (0.5, false));
    assert_eq!((p.tick_distance, p.tick_radial_length, p.tick_horizontal_length, p.tick_label_distance), (0.0, 6.0, 8.0, 4.0));
    assert_eq!(p.font_size, 12.0);
    assert_eq!(p.tracker_format_string, "{1}: {2:0.###} ({3:P1})");
    let s = PieSlice::new("a", 1.0);
    assert!(s.fill.is_automatic() && !s.is_exploded && s.actual_fill_color().is_undefined());
}

#[test]
fn a_model_with_only_a_pie_has_no_axes_and_no_plot_area_frame() {
    let mut m = alone(continents(|_| {}));
    m.update(true);
    assert!(m.axes.is_empty());
    assert!(m.get_last_plot_error().is_none());
    let mut rc = RecordingRenderContext::new();
    m.render(&mut rc, PlotterRect::new(0.0, 0.0, 600.0, 400.0));
    assert_eq!(m.plot_area(), PlotterRect::new(8.0, 8.0, 584.0, 384.0));
    assert!(!rc.calls.iter().any(|c| matches!(c, DrawCall::Rectangle { .. })), "no plot-area border");
    assert_eq!(rc.calls.iter().filter(|c| matches!(c, DrawCall::PushClip(_))).count(), 1, "the pie is not clipped");
    let fills: Vec<_> = m.series.get_as::<PieSeries>(0).expect("pie").slices.iter().map(|s| s.actual_fill_color()).collect();
    assert_eq!(fills, crate::DEFAULT_COLORS[..5]);
}

#[test]
fn an_empty_label_format_draws_no_label() {
    let mut m = alone(continents(|p| {
        p.inside_label_format = String::new();
        p.outside_label_format = String::new();
    }));
    m.update(true);
    let mut rc = RecordingRenderContext::new();
    m.render(&mut rc, PlotterRect::new(0.0, 0.0, 600.0, 400.0));
    assert!(rc.texts().is_empty());
    assert!(rc.lines().is_empty());
    assert_eq!(rc.calls.iter().filter(|c| matches!(c, DrawCall::Polygon { .. })).count(), 5);
}

#[test]
fn the_tracker_hits_the_slice_under_the_point() {
    let mut m = alone(continents(|p| p.title = "World".into()));
    m.update(true);
    m.render(&mut RecordingRenderContext::new(), PlotterRect::new(0.0, 0.0, 600.0, 400.0));
    let ctx = m.context();
    let pie = m.series.get(0).expect("pie");
    // (angle, fraction of the radius, slice hit) observed; centre (300, 200), radius 192.
    type Case<'a> = (f64, f64, Option<(usize, &'a str)>);
    let cases: [Case; 12] = [
        (5.0, 0.05, Some((0, "Africa: 1030 (14.9 %)"))),
        (45.0, 0.95, Some((0, "Africa: 1030 (14.9 %)"))),
        (5.0, 1.05, None),
        (100.0, 0.5, Some((1, "Americas: 929 (13.5 %)"))),
        (170.0, 0.95, Some((2, "Asia: 4157 (60.3 %)"))),
        (200.0, 0.5, Some((2, "Asia: 4157 (60.3 %)"))),
        (300.0, 0.95, Some((2, "Asia: 4157 (60.3 %)"))),
        (300.0, 1.05, None),
        (359.0, 0.5, Some((4, "Oceania: 35 (0.5 %)"))),
        (359.0, 0.95, Some((4, "Oceania: 35 (0.5 %)"))),
        (170.0, 1.5, None),
        (0.0, 0.0, Some((0, "Africa: 1030 (14.9 %)"))),
    ];
    for (a, f, want) in cases {
        let p = ScreenPoint::new(300.0 + 192.0 * f * a.to_radians().cos(), 200.0 + 192.0 * f * a.to_radians().sin());
        let hit = pie.get_nearest_point(&ctx, p, false);
        assert_eq!(hit.as_ref().map(|h| (h.index as usize, h.text.as_str())), want, "angle {a} at {f}");
        if let Some(h) = hit {
            assert_eq!((h.position, h.data_point, h.item, h.x_axis, h.y_axis), (p, DataPoint::new(0.0, 0.0), Some(h.index as usize), None, None));
        }
    }
    let hits = m.hit_test(&HitTestArguments::new(ScreenPoint::new(300.0, 210.0), 5.0));
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].index, 1.0);
}

#[test]
fn the_tracker_of_a_donut_and_of_exploded_slices_follows_the_drawn_shape() {
    let mut m = alone(continents(|p| {
        p.start_angle = 90.0;
        p.inner_diameter = 0.5;
        p.exploded_distance = 0.2;
        p.slices[0].is_exploded = true;
        p.tracker_format_string = "{0}|{1}|{2}|{3}".into();
    }));
    m.update(true);
    m.render(&mut RecordingRenderContext::new(), PlotterRect::new(0.0, 0.0, 600.0, 400.0));
    let ctx = m.context();
    let pie = m.series.get(0).expect("pie");
    let at = |a: f64, f: f64| ScreenPoint::new(300.0 + 192.0 * f * a.to_radians().cos(), 200.0 + 192.0 * f * a.to_radians().sin());
    // Observed (out_pie3track.txt, "pie track donut").
    assert_eq!(pie.get_nearest_point(&ctx, at(100.0, 0.9), false).map(|h| h.text), Some("|Africa|1030|0.14949201741654572".to_string()));
    assert_eq!(pie.get_nearest_point(&ctx, at(200.0, 0.6), false).map(|h| h.index), Some(2.0));
    for (a, f) in [(100.0, 0.2), (100.0, 0.3), (100.0, 0.6), (200.0, 0.3), (200.0, 0.9), (300.0, 0.9), (300.0, 1.1)] {
        assert!(pie.get_nearest_point(&ctx, at(a, f), false).is_none(), "angle {a} at {f}");
    }
    // "E26 track exploded": Asia moved out by 0.3 of the radius.
    let mut m = pie_model_named("E26 track exploded").expect("model");
    m.update(true);
    m.render(&mut RecordingRenderContext::new(), PlotterRect::new(0.0, 0.0, 600.0, 400.0));
    let ctx = m.context();
    let pie = m.series.get(0).expect("pie");
    for (f, want) in [(0.1, None), (0.25, None), (0.5, Some(2.0)), (0.75, Some(2.0)), (0.95, Some(2.0))] {
        assert_eq!(pie.get_nearest_point(&ctx, at(211.0, f), false).map(|h| h.index), want, "{f}");
    }
    assert_eq!(pie.get_nearest_point(&ctx, at(27.0, 0.6), false).map(|h| h.index), Some(0.0));
    assert!(pie.get_nearest_point(&ctx, at(27.0, 0.75), false).is_none());
    // "E27 track half": only the upper half.
    let mut m = pie_model_named("E27 track half").expect("model");
    m.update(true);
    m.render(&mut RecordingRenderContext::new(), PlotterRect::new(0.0, 0.0, 600.0, 400.0));
    let ctx = m.context();
    let pie = m.series.get(0).expect("pie");
    let got: Vec<Option<f64>> = [90.0, 190.0, 350.0, 10.0].iter().map(|&a| pie.get_nearest_point(&ctx, at(a, 0.5), false).map(|h| h.index)).collect();
    assert_eq!(got, [None, Some(0.0), Some(3.0), None]);
}

#[test]
fn a_pie_draws_no_legend_symbol() {
    let mut m = alone(continents(|p| p.title = "World".into()));
    m.update(true);
    let mut rc = RecordingRenderContext::new();
    let ctx = m.context();
    m.series.get(0).expect("pie").render_legend(&mut rc, PlotterRect::new(10.0, 20.0, 30.0, 15.0), &ctx);
    assert!(rc.calls.is_empty());
}

// ----- the reference catalogue (CATALOGUE.md), group series-pie -----

#[test]
fn the_catalogue_pie_models_build_and_render() {
    let models: [(&str, &str, PieSeries); 5] = [
        ("pie-plain", "Pie", continents(|_| {})),
        (
            "pie-exploded",
            "Exploded slices",
            continents(|p| {
                p.start_angle = 0.0;
                p.exploded_distance = 0.15;
                p.stroke = PlotterColors::WHITE;
                p.stroke_thickness = 2.0;
                p.slices[2].is_exploded = true;
                p.slices[4].is_exploded = true;
            }),
        ),
        (
            "pie-labels",
            "Pie labels",
            continents(|p| {
                p.inside_label_format = "{1}".into();
                p.outside_label_format = "{2:0.0} %".into();
                p.are_inside_labels_angled = true;
                p.inside_label_position = 0.6;
                p.inside_label_color = PlotterColors::WHITE;
                p.tick_horizontal_length = 20.0;
                p.tick_radial_length = 10.0;
                p.diameter = 0.8;
            }),
        ),
        (
            "pie-donut",
            "Donut",
            continents(|p| {
                p.inner_diameter = 0.5;
                p.stroke = PlotterColors::WHITE;
                p.stroke_thickness = 2.0;
                p.inside_label_position = 0.75;
                for (s, f) in p.slices.iter_mut().zip([PlotterColors::STEEL_BLUE, PlotterColors::DARK_ORANGE, PlotterColors::SEA_GREEN, PlotterColors::INDIAN_RED, PlotterColors::MEDIUM_PURPLE]) {
                    s.fill = f;
                }
            }),
        ),
        (
            "pie-half",
            "Half pie",
            continents(|p| {
                p.start_angle = 180.0;
                p.angle_span = 180.0;
                p.inner_diameter = 0.4;
            }),
        ),
    ];
    for (id, title, pie) in models {
        let mut m = PlotModel { title: title.into(), background: PlotterColors::WHITE, ..Default::default() };
        m.series.push(pie);
        m.legends.push(Legend::default());
        m.update(true);
        let mut rc = RecordingRenderContext::new();
        m.render(&mut rc, PlotterRect::new(0.0, 0.0, 800.0, 500.0));
        assert!(m.get_last_plot_error().is_none(), "{id}: {:?}", m.get_last_plot_error());
        assert_eq!(rc.calls.iter().filter(|c| matches!(c, DrawCall::Polygon { .. })).count(), 5, "{id}");
    }
}
