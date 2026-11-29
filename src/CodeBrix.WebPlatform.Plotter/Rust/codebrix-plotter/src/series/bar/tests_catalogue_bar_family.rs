//! Every model of the reference catalogue's group `series-bar-family`
//! (`CATALOGUE.md`), built with this crate's API exactly as the
//! catalogue defines it, rendered at 800 x 500 without an error. (The pictures are compared by eye
//! with the .NET reference pictures; nothing here is an image oracle.) `catalogue_model(id)` is
//! what the demo can mirror.

use crate::axes::{AxisPosition, CategoryAxis, LinearAxis};
use crate::legends::{Legend, LegendPlacement, LegendPosition};
use crate::rendering::RecordingRenderContext;
use crate::series::*;
use crate::{LineStyle, PlotModel, PlotterColors, PlotterRect};

/// The ids of the group, in catalogue order.
pub(crate) const BAR_FAMILY_IDS: [&str; 5] = ["errorbar", "intervalbar", "tornado", "rectanglebar", "bar-stackgroups"];

fn model(title: &str) -> PlotModel {
    PlotModel { title: title.into(), background: PlotterColors::WHITE, default_font: "Roboto".into(), ..Default::default() }
}

/// The models of the group, by catalogue id.
pub(crate) fn catalogue_model(id: &str) -> Option<PlotModel> {
    Some(match id {
        "errorbar" => {
            let mut m = model("Error bars");
            let mut c = CategoryAxis::with_labels(AxisPosition::Bottom, ["A", "B", "C", "D", "E"]);
            c.key = "c".into();
            m.axes.push(c);
            let mut v = LinearAxis::new(AxisPosition::Left);
            v.key = "v".into();
            v.minimum_padding = 0.0;
            v.maximum_padding = 0.06;
            v.absolute_minimum = 0.0;
            m.axes.push(v);
            m.series.push(ErrorBarSeries {
                series: SeriesCommon { x_axis_key: "v".into(), y_axis_key: "c".into(), ..ErrorBarSeries::default().series },
                items: [(12.0, 2.0), (17.0, 3.0), (9.0, 1.5), (15.0, 4.0), (11.0, 1.0)].iter().map(|&(v, e)| ErrorBarItem::new(v, e)).collect(),
                fill_color: PlotterColors::LIGHT_STEEL_BLUE,
                stroke_color: PlotterColors::STEEL_BLUE,
                stroke_thickness: 1.0,
                error_width: 0.4,
                error_stroke_thickness: 1.5,
                ..Default::default()
            });
            m
        }
        "intervalbar" => {
            let mut m = model("Interval bars");
            let mut c = CategoryAxis::with_labels(AxisPosition::Left, ["Design", "Build", "Test", "Release"]);
            c.is_tick_centered = false;
            m.axes.push(c);
            let mut v = LinearAxis::new(AxisPosition::Bottom);
            v.minimum = 0.0;
            v.maximum = 20.0;
            v.major_gridline_style = LineStyle::Dot;
            v.title = "Week".into();
            m.axes.push(v);
            let series = |title: &str, fill, items: [(f64, f64); 4]| IntervalBarSeries {
                series: SeriesCommon { title: title.into(), ..IntervalBarSeries::default().series },
                fill_color: fill,
                label_format_string: "{0}-{1}".into(),
                items: items.iter().map(|&(a, b)| IntervalBarItem::new(a, b)).collect(),
                ..Default::default()
            };
            m.series.push(series("Plan", PlotterColors::STEEL_BLUE, [(0.0, 4.0), (3.0, 12.0), (10.0, 16.0), (16.0, 18.0)]));
            m.series.push(series("Actual", PlotterColors::DARK_ORANGE, [(0.0, 5.0), (5.0, 14.0), (12.0, 18.0), (18.0, 19.0)]));
            m.legends.push(Legend::new(LegendPosition::BottomRight, LegendPlacement::Inside));
            m
        }
        "tornado" => {
            let mut m = model("Tornado");
            m.axes.push(CategoryAxis::with_labels(AxisPosition::Left, ["Price", "Volume", "Cost", "Rate", "Tax"]));
            let mut v = LinearAxis::new(AxisPosition::Bottom);
            v.extra_gridlines = vec![7.5];
            m.axes.push(v);
            m.series.push(TornadoBarSeries {
                base_value: 7.5,
                minimum_fill_color: PlotterColors::INDIAN_RED,
                maximum_fill_color: PlotterColors::SEA_GREEN,
                minimum_label_format_string: "{0:0.0}".into(),
                maximum_label_format_string: "{0:0.0}".into(),
                items: [(3.0, 12.0), (4.5, 10.0), (5.5, 9.5), (6.0, 9.0), (7.0, 8.2)].iter().map(|&(a, b)| TornadoBarItem::with_base(a, b, 7.5)).collect(),
                ..Default::default()
            });
            m
        }
        "rectanglebar" => {
            let mut m = model("Rectangle bars");
            m.axes.push(LinearAxis::new(AxisPosition::Bottom));
            m.axes.push(LinearAxis::new(AxisPosition::Left));
            m.series.push(RectangleBarSeries {
                stroke_color: PlotterColors::BLACK,
                stroke_thickness: 1.0,
                label_format_string: "{4}".into(),
                items: vec![
                    RectangleBarItem::new(0.0, 0.0, 2.0, 3.0).with_title("one").with_color(PlotterColors::STEEL_BLUE),
                    RectangleBarItem::new(2.5, 1.0, 4.0, 5.0).with_title("two").with_color(PlotterColors::DARK_ORANGE),
                    RectangleBarItem::new(4.5, 0.0, 8.0, 2.0).with_title("three").with_color(PlotterColors::SEA_GREEN),
                    RectangleBarItem::new(1.0, 4.0, 3.0, 6.0).with_title("four"),
                ],
                ..Default::default()
            });
            m
        }
        "bar-stackgroups" => {
            let mut m = model("Two stack groups");
            let mut c = CategoryAxis::with_labels(AxisPosition::Bottom, ["2023", "2024", "2025"]);
            c.key = "c".into();
            m.axes.push(c);
            let mut v = LinearAxis::new(AxisPosition::Left);
            v.key = "v".into();
            v.minimum_padding = 0.0;
            v.maximum_padding = 0.06;
            m.axes.push(v);
            for (title, group, values) in [("a1", "a", [3.0, 4.0, 5.0]), ("a2", "a", [2.0, 3.0, 2.0]), ("b1", "b", [4.0, 2.0, 6.0]), ("b2", "b", [1.0, 3.0, 1.0])] {
                m.series.push(BarSeries {
                    series: SeriesCommon { title: title.into(), x_axis_key: "v".into(), y_axis_key: "c".into(), ..BarSeries::default().series },
                    is_stacked: true,
                    stack_group: group.into(),
                    ..BarSeries::from_values(values)
                });
            }
            m.legends.push(Legend::new(LegendPosition::RightTop, LegendPlacement::Outside));
            m
        }
        _ => return None,
    })
}

#[test]
fn every_catalogue_model_of_the_bar_family_renders_without_an_error() {
    for id in BAR_FAMILY_IDS {
        let mut m = catalogue_model(id).unwrap_or_else(|| panic!("{id}"));
        let mut rc = RecordingRenderContext::new();
        m.render(&mut rc, PlotterRect::new(0.0, 0.0, 800.0, 500.0));
        assert!(m.get_last_plot_error().is_none(), "{id}: {:?}", m.get_last_plot_error());
        assert!(rc.calls.len() > 10, "{id}");
    }
    assert!(catalogue_model("nothing").is_none());
}

#[test]
fn the_catalogue_stack_groups_sit_side_by_side_and_stack() {
    let mut m = catalogue_model("bar-stackgroups").unwrap();
    m.update(true);
    let a2 = m.series.get_as::<BarSeries>(1).unwrap();
    let b1 = m.series.get_as::<BarSeries>(2).unwrap();
    // a2 stacks on a1 (3 + 2), b1 starts at 0 in the other slot.
    assert_eq!(a2.layout().placement(0).unwrap().stack_base, 3.0);
    assert_eq!(b1.layout().placement(0).unwrap().stack_base, 0.0);
    assert!(a2.layout().placement(0).unwrap().position < b1.layout().placement(0).unwrap().position);
}
