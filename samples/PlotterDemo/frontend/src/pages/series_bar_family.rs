//! Catalogue group `series-bar-family`: error bars, interval bars, tornado bars, rectangle bars and stack groups.

use codebrix_plotter::axes::{AxisPosition, CategoryAxis, LinearAxis};
use codebrix_plotter::legends::{Legend, LegendPlacement, LegendPosition};
use codebrix_plotter::series::{BarSeries, ErrorBarItem, ErrorBarSeries, IntervalBarItem, IntervalBarSeries, RectangleBarItem, RectangleBarSeries, SeriesCommon, TornadoBarItem, TornadoBarSeries};
use codebrix_plotter::{LineStyle, PlotModel, PlotterColor, PlotterColors};

use super::{as_in_the_catalogue, GalleryPage, PlotEntry};

/// The page.
pub const PAGE: GalleryPage = GalleryPage {
    slug: "series-bar-family",
    title: "Bar family",
    description: "The rest of the bar family: error bars, interval bars, tornado bars, rectangle bars and stack groups.",
    plots: &[
        PlotEntry { id: "errorbar", description: "ErrorBarSeries columns with error whiskers (ErrorWidth=0.4, ErrorStrokeThickness=1.5).", build: errorbar },
        PlotEntry { id: "intervalbar", description: "IntervalBarSeries: a Gantt-like chart of task intervals on a left category axis, with labels.", build: intervalbar },
        PlotEntry { id: "tornado", description: "TornadoBarSeries: a sensitivity chart around BaseValue=7.5 with minimum and maximum colours.", build: tornado },
        PlotEntry { id: "rectanglebar", description: "RectangleBarSeries: arbitrary rectangles in data space with per-item colours and labels.", build: rectanglebar },
        PlotEntry { id: "bar-stackgroups", description: "Four stacked column series in two StackGroups (\"a\" and \"b\"), side by side per category.", build: bar_stackgroups },
    ],
};

fn titled(title: &str) -> PlotModel {
    PlotModel { title: title.into(), ..Default::default() }
}

/// A keyed category axis at the bottom and a keyed value axis on the left from 0 (no padding below).
fn keyed_columns(m: &mut PlotModel, labels: &[&str], absolute_minimum: Option<f64>) {
    let mut c = CategoryAxis::with_labels(AxisPosition::Bottom, labels.iter().copied());
    c.key = "c".into();
    m.axes.push(c);
    let mut v = LinearAxis::new(AxisPosition::Left);
    v.key = "v".into();
    v.minimum_padding = 0.0;
    v.maximum_padding = 0.06;
    if let Some(a) = absolute_minimum {
        v.absolute_minimum = a;
    }
    m.axes.push(v);
}

fn errorbar() -> PlotModel {
    let mut m = titled("Error bars");
    keyed_columns(&mut m, &["A", "B", "C", "D", "E"], Some(0.0));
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
    as_in_the_catalogue(m)
}

fn interval_series(title: &str, fill: PlotterColor, items: [(f64, f64); 4]) -> IntervalBarSeries {
    IntervalBarSeries {
        series: SeriesCommon { title: title.into(), ..IntervalBarSeries::default().series },
        fill_color: fill,
        label_format_string: "{0}-{1}".into(),
        items: items.iter().map(|&(a, b)| IntervalBarItem::new(a, b)).collect(),
        ..Default::default()
    }
}

fn intervalbar() -> PlotModel {
    let mut m = titled("Interval bars");
    let mut c = CategoryAxis::with_labels(AxisPosition::Left, ["Design", "Build", "Test", "Release"]);
    c.is_tick_centered = false;
    m.axes.push(c);
    let mut v = LinearAxis::new(AxisPosition::Bottom);
    v.minimum = 0.0;
    v.maximum = 20.0;
    v.major_gridline_style = LineStyle::Dot;
    v.title = "Week".into();
    m.axes.push(v);
    m.series.push(interval_series("Plan", PlotterColors::STEEL_BLUE, [(0.0, 4.0), (3.0, 12.0), (10.0, 16.0), (16.0, 18.0)]));
    m.series.push(interval_series("Actual", PlotterColors::DARK_ORANGE, [(0.0, 5.0), (5.0, 14.0), (12.0, 18.0), (18.0, 19.0)]));
    m.legends.push(Legend::new(LegendPosition::BottomRight, LegendPlacement::Inside));
    as_in_the_catalogue(m)
}

fn tornado() -> PlotModel {
    let mut m = titled("Tornado");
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
    as_in_the_catalogue(m)
}

fn rectanglebar() -> PlotModel {
    let mut m = titled("Rectangle bars");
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
            // Color=Automatic: the item takes the series' colour.
            RectangleBarItem::new(1.0, 4.0, 3.0, 6.0).with_title("four"),
        ],
        ..Default::default()
    });
    as_in_the_catalogue(m)
}

fn bar_stackgroups() -> PlotModel {
    let mut m = titled("Two stack groups");
    keyed_columns(&mut m, &["2023", "2024", "2025"], None);
    for (title, group, values) in [("a1", "a", [3.0, 4.0, 5.0]), ("a2", "a", [2.0, 3.0, 2.0]), ("b1", "b", [4.0, 2.0, 6.0]), ("b2", "b", [1.0, 3.0, 1.0])] {
        m.series.push(BarSeries {
            series: SeriesCommon { title: title.into(), x_axis_key: "v".into(), y_axis_key: "c".into(), ..BarSeries::default().series },
            is_stacked: true,
            stack_group: group.into(),
            ..BarSeries::from_values(values)
        });
    }
    m.legends.push(Legend::new(LegendPosition::RightTop, LegendPlacement::Outside));
    as_in_the_catalogue(m)
}
