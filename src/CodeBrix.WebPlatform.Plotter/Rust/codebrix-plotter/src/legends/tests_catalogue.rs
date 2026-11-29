//! Host tests of the reference catalogue's models of the groups `legends`, `annotations-text`
//! and `annotations-line` (`CATALOGUE.md`), built with this
//! crate's API exactly as the catalogue defines them, rendered at 800 x 500 without error.

use super::*;
use crate::annotations::{AnnotationTextOrientation, LineAnnotation, LineAnnotationType, TextAnnotation};
use crate::axes::{AxisPosition, LinearAxis};
use crate::rendering::{DrawCall, RecordingRenderContext};
use crate::series::{LineSeries, ScatterPoint, ScatterSeries};
use crate::{DataPoint, HorizontalAlignment, LineStyle, MarkerType, PlotModel, PlotterColor, PlotterColors, PlotterRect, PlotterThickness, ScreenVector, VerticalAlignment};

const T: [&str; 4] = ["Alpha", "Beta", "Gamma", "Delta"];

fn model(title: &str) -> PlotModel {
    let mut m = PlotModel { title: title.into(), default_font: "Roboto".into(), background: PlotterColors::WHITE, ..Default::default() };
    m.axes.push(LinearAxis::new(AxisPosition::Bottom));
    m.axes.push(LinearAxis::new(AxisPosition::Left));
    m
}

fn legend_series(m: &mut PlotModel, k: usize, title: &str) {
    let mut s = LineSeries::from_points((0..=10).map(|i| DataPoint::new(i as f64, (k as f64 + 1.0) * (i as f64).sqrt() + (i as f64).sin())));
    s.title = title.into();
    s.marker_type = MarkerType::Circle;
    s.marker_size = 3.0;
    m.series.push(s);
}

fn legend_model(title: &str, n: usize, l: Legend) -> PlotModel {
    let mut m = model(title);
    for (k, t) in T.iter().enumerate().take(n) {
        legend_series(&mut m, k, t);
    }
    for k in 4..n {
        legend_series(&mut m, k, &format!("Series {}", k + 1));
    }
    m.legends.push(l);
    m
}

fn at(position: LegendPosition, placement: LegendPlacement) -> Legend {
    Legend::new(position, placement)
}

fn axis_0(m: &mut PlotModel, max: f64, gridlines: bool) {
    for i in 0..2 {
        let a = m.axes.get_as_mut::<LinearAxis>(i).unwrap();
        a.minimum = 0.0;
        a.maximum = max;
        if gridlines {
            a.major_gridline_style = LineStyle::Dot;
        }
    }
}

/// The catalogue's models of the three groups, by id.
fn catalogue() -> Vec<(&'static str, PlotModel)> {
    use LegendPlacement::{Inside, Outside};
    use LegendPosition::*;
    let mut v: Vec<(&'static str, PlotModel)> = Vec::new();
    v.push(("legend-inside-topright", legend_model("Legend inside, TopRight", 4, at(TopRight, Inside))));
    let mut l = at(RightTop, Outside);
    l.legend_orientation = LegendOrientation::Vertical;
    l.legend_title = "Series".into();
    v.push(("legend-outside-right-title", legend_model("Legend outside, RightTop, with title", 4, l)));
    let mut l = at(BottomCenter, Outside);
    l.legend_orientation = LegendOrientation::Horizontal;
    v.push(("legend-bottom-horizontal", legend_model("Legend outside, BottomCenter, horizontal", 4, l)));
    v.push(("legend-left-middle", legend_model("Legend outside, LeftMiddle", 4, at(LeftMiddle, Outside))));
    let mut l = at(TopCenter, Inside);
    l.legend_orientation = LegendOrientation::Horizontal;
    v.push(("legend-topcenter-inside-horizontal", legend_model("Legend inside, TopCenter, horizontal", 4, l)));
    let mut l = at(BottomRight, Inside);
    l.legend_background = PlotterColor::from_argb(220, 255, 255, 240);
    l.legend_border = PlotterColors::BLACK;
    l.legend_border_thickness = 1.0;
    l.legend_symbol_placement = LegendSymbolPlacement::Right;
    l.legend_item_order = LegendItemOrder::Reverse;
    l.legend_item_alignment = HorizontalAlignment::Right;
    l.legend_title = "Reversed".into();
    l.legend_font_size = 14.0;
    l.legend_symbol_length = 24.0;
    v.push(("legend-styled", legend_model("Styled legend", 4, l)));
    let mut m = legend_model("Legend groups", 4, at(RightTop, Outside));
    for i in 0..4 {
        m.series.get_as_mut::<LineSeries>(i).unwrap().series_group_name = if i < 2 { "Group one".into() } else { "Group two".into() };
    }
    v.push(("legend-groups", m));
    let mut m = legend_model("Two legends", 4, Legend { legend: LegendBaseCommon { key: "a".into(), legend_position: TopLeft, legend_title: "Legend a".into(), ..Default::default() }, ..Default::default() });
    m.legends.push(Legend { legend: LegendBaseCommon { key: "b".into(), legend_position: BottomRight, legend_title: "Legend b".into(), ..Default::default() }, ..Default::default() });
    for i in 0..4 {
        m.series.get_as_mut::<LineSeries>(i).unwrap().legend_key = if i < 2 { "a".into() } else { "b".into() };
    }
    v.push(("legend-two-keyed", m));
    let mut l = at(TopCenter, Outside);
    l.legend_orientation = LegendOrientation::Horizontal;
    l.legend_max_width = 320.0;
    v.push(("legend-wrapped-columns", legend_model("Legend max width", 8, l)));

    // annotations-text
    let mut m = model("Text annotation alignments");
    axis_0(&mut m, 4.0, true);
    let mut s = ScatterSeries::from_points((0..3).flat_map(|vi| (0..3).map(move |h| ScatterPoint::new(1.0 + h as f64, 3.0 - vi as f64))));
    s.marker_type = MarkerType::Cross;
    s.marker_size = 6.0;
    s.marker_stroke = PlotterColors::RED;
    s.marker_stroke_thickness = 1.0;
    m.series.push(s);
    for (vi, va) in [VerticalAlignment::Top, VerticalAlignment::Middle, VerticalAlignment::Bottom].into_iter().enumerate() {
        for (h, ha) in [HorizontalAlignment::Left, HorizontalAlignment::Center, HorizontalAlignment::Right].into_iter().enumerate() {
            let mut a = TextAnnotation::new(format!("{ha:?}/{va:?}"), DataPoint::new(1.0 + h as f64, 3.0 - vi as f64));
            a.text_horizontal_alignment = ha;
            a.text_vertical_alignment = va;
            a.background = PlotterColor::from_argb(60, 255, 215, 0);
            m.annotations.push(a);
        }
    }
    v.push(("text-alignments", m));
    let mut m = model("Styled text annotations");
    axis_0(&mut m, 10.0, false);
    let mut a = TextAnnotation::new("Rotated 30", DataPoint::new(2.0, 8.0));
    a.text_rotation = 30.0;
    m.annotations.push(a);
    let mut a = TextAnnotation::new("Rotated -90", DataPoint::new(9.0, 5.0));
    a.text_rotation = -90.0;
    a.font_size = 16.0;
    m.annotations.push(a);
    let mut a = TextAnnotation::new("Boxed with padding", DataPoint::new(5.0, 5.0));
    a.stroke = PlotterColors::BLACK;
    a.stroke_thickness = 1.0;
    a.background = PlotterColors::LIGHT_YELLOW;
    a.padding = PlotterThickness::new(8.0, 4.0, 8.0, 4.0);
    m.annotations.push(a);
    let mut a = TextAnnotation::new("Bold red 18", DataPoint::new(3.0, 2.0));
    a.text_color = PlotterColors::RED;
    a.font_size = 18.0;
    a.font_weight = 700.0;
    m.annotations.push(a);
    let mut a = TextAnnotation::new("Offset (20,-20)", DataPoint::new(6.0, 2.0));
    a.offset = ScreenVector::new(20.0, -20.0);
    a.text_horizontal_alignment = HorizontalAlignment::Left;
    a.text_vertical_alignment = VerticalAlignment::Bottom;
    m.annotations.push(a);
    let mut a = TextAnnotation::new("Two\nlines", DataPoint::new(8.0, 8.0));
    a.background = PlotterColors::LAVENDER;
    m.annotations.push(a);
    v.push(("text-styled", m));

    // annotations-line
    let mut m = model("Horizontal and vertical line annotations");
    m.series.push(LineSeries::from_points((0..=100).map(|i| DataPoint::new(0.1 * i as f64, (0.1 * i as f64).sin()))));
    let mut a = LineAnnotation::horizontal(0.5);
    a.color = PlotterColors::RED;
    a.line_style = LineStyle::Dash;
    a.text = "y = 0.5".into();
    m.annotations.push(a);
    let mut a = LineAnnotation::vertical(4.0);
    a.color = PlotterColors::BLUE;
    a.stroke_thickness = 2.0;
    a.text = "x = 4".into();
    m.annotations.push(a);
    v.push(("lineannot-horizontal-vertical", m));
    let mut m = model("Sloped line annotations");
    axis_0(&mut m, 10.0, false);
    let mut a = LineAnnotation::linear(0.5, 1.0);
    a.color = PlotterColors::DARK_GREEN;
    a.text = "y = 0.5x + 1 (along line)".into();
    a.text_orientation = AnnotationTextOrientation::AlongLine;
    m.annotations.push(a);
    let mut a = LineAnnotation::linear(-1.0, 9.0);
    a.color = PlotterColors::PURPLE;
    a.line_style = LineStyle::DashDot;
    a.text = "y = -x + 9".into();
    a.text_orientation = AnnotationTextOrientation::Horizontal;
    a.text_line_position = 0.3;
    m.annotations.push(a);
    v.push(("lineannot-sloped", m));
    let mut m = model("Limited line annotations");
    axis_0(&mut m, 10.0, false);
    let mut a = LineAnnotation { annotation_type: LineAnnotationType::Horizontal, y: 7.0, ..Default::default() };
    a.minimum_x = 2.0;
    a.maximum_x = 8.0;
    a.color = PlotterColors::BLACK;
    a.stroke_thickness = 3.0;
    a.text = "limited 2..8".into();
    a.text_horizontal_alignment = HorizontalAlignment::Center;
    m.annotations.push(a);
    let mut a = LineAnnotation::vertical(5.0);
    a.minimum_y = 1.0;
    a.maximum_y = 6.0;
    a.color = PlotterColors::TEAL;
    a.text = "vertical text".into();
    a.text_orientation = AnnotationTextOrientation::Vertical;
    m.annotations.push(a);
    let mut a = LineAnnotation::horizontal(2.0);
    a.color = PlotterColors::ORANGE_RED;
    a.text = "bordered".into();
    a.text_horizontal_alignment = HorizontalAlignment::Left;
    a.border_background = PlotterColors::WHITE;
    a.border_stroke = PlotterColors::ORANGE_RED;
    a.border_stroke_thickness = 1.0;
    a.border_padding = PlotterThickness::new(4.0, 2.0, 4.0, 2.0);
    m.annotations.push(a);
    v.push(("lineannot-limits-text", m));
    v
}

#[test]
fn every_catalogue_model_of_the_legend_and_annotation_groups_renders() {
    let models = catalogue();
    assert_eq!(models.len(), 14, "9 legends + 2 text + 3 line annotation models");
    for (id, mut m) in models {
        m.update(true);
        let mut rc = RecordingRenderContext::new();
        m.render(&mut rc, PlotterRect::new(0.0, 0.0, 800.0, 500.0));
        assert!(m.get_last_plot_error().is_none(), "{id}: {:?}", m.get_last_plot_error());
        let texts = rc.texts();
        if id.starts_with("legend") {
            for i in 0..m.legends.len() {
                let a = m.legends.get(i).unwrap().common().legend_area();
                assert!(a.width > 0.0 && a.height > 0.0, "{id}: legend {i} area {a:?}");
            }
            assert!(texts.contains(&"Alpha") || texts.contains(&"Delta"), "{id}: items drawn");
        } else {
            let n_text = rc.calls.iter().filter(|c| matches!(c, DrawCall::Text { .. })).count();
            assert!(n_text > m.annotations.len(), "{id}: annotation texts drawn");
        }
    }
}
