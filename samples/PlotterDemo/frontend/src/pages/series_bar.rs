//! Catalogue group `series-bar`: bar series (ONE transposable series: the category axis' position decides whether
//! bars or columns are drawn).

use codebrix_plotter::axes::{AxisCommon, AxisPosition, CategoryAxis, LinearAxis};
use codebrix_plotter::legends::{Legend, LegendOrientation, LegendPlacement, LegendPosition};
use codebrix_plotter::series::{BarSeries, LabelPlacement, SeriesCommon};
use codebrix_plotter::{LineStyle, PlotModel, PlotterColors};

use super::axes_category::{columns, value_axis};
use super::{as_in_the_catalogue, GalleryPage, PlotEntry};

/// The page.
pub const PAGE: GalleryPage = GalleryPage {
    slug: "series-bar",
    title: "Bar series",
    description: "Bar series: columns and bars, grouped, stacked, negative values, labels and a base value.",
    plots: &[
        PlotEntry { id: "bar-columns", description: "Vertical columns: a category axis at the bottom, the value axis on the left, one series.", build: bar_columns },
        PlotEntry { id: "bar-horizontal", description: "Horizontal bars: the category axis on the left, the value axis at the bottom (no keys needed).", build: bar_horizontal },
        PlotEntry { id: "bar-grouped", description: "Three column series side by side per category (clustered), with a legend.", build: bar_grouped },
        PlotEntry { id: "bar-stacked", description: "Three stacked column series (is_stacked, the same stack group).", build: bar_stacked },
        PlotEntry { id: "bar-negative", description: "Positive and negative columns with a negative fill colour and a zero extra gridline.", build: bar_negative },
        PlotEntry { id: "bar-labels", description: "Horizontal bars, four series, one per label placement (Outside, Inside, Middle, Base), label format \"{0:0}\".", build: bar_labels },
        PlotEntry { id: "bar-basevalue", description: "Columns drawn from a base value of 50 (up and down from the base).", build: bar_basevalue },
    ],
};

const QUARTERS: [&str; 4] = ["Q1", "Q2", "Q3", "Q4"];
const REGIONS: [&str; 4] = ["North", "South", "East", "West"];

fn titled(title: &str, values: impl IntoIterator<Item = f64>) -> BarSeries {
    BarSeries { series: SeriesCommon { title: title.into(), ..Default::default() }, ..BarSeries::from_values(values) }
}

fn three() -> Vec<BarSeries> {
    vec![titled("Alpha", [5.0, 7.0, 6.0, 8.0]), titled("Beta", [3.0, 4.0, 6.0, 5.0]), titled("Gamma", [6.0, 5.0, 4.0, 7.0])]
}

fn bar_columns() -> PlotModel {
    let mut v = value_axis();
    v.absolute_minimum = 0.0;
    let s = BarSeries { fill_color: PlotterColors::STEEL_BLUE, ..titled("2026", [150.0, 88.0, 165.0, 102.0]) };
    as_in_the_catalogue(columns("Columns", CategoryAxis::with_labels(AxisPosition::Bottom, REGIONS), v, vec![s]))
}

fn bar_horizontal() -> PlotModel {
    let mut m = PlotModel { title: "Horizontal bars".into(), ..Default::default() };
    m.axes.push(CategoryAxis::with_labels(AxisPosition::Left, REGIONS));
    m.axes.push(LinearAxis { axis: AxisCommon { position: AxisPosition::Bottom, minimum_padding: 0.0, maximum_padding: 0.06, extra_gridlines: vec![0.0], ..Default::default() }, ..Default::default() });
    m.series.push(titled("2025", [120.0, 95.0, 140.0, 70.0]));
    m.series.push(titled("2026", [150.0, 88.0, 165.0, 102.0]));
    m.legends.push(Legend::new(LegendPosition::BottomRight, LegendPlacement::Inside));
    as_in_the_catalogue(m)
}

fn bar_grouped() -> PlotModel {
    let mut m = columns("Grouped columns", CategoryAxis::with_labels(AxisPosition::Bottom, QUARTERS), value_axis(), three());
    let mut l = Legend::new(LegendPosition::TopCenter, LegendPlacement::Outside);
    l.legend_orientation = LegendOrientation::Horizontal;
    m.legends.push(l);
    as_in_the_catalogue(m)
}

fn bar_stacked() -> PlotModel {
    let stacked = three().into_iter().map(|s| BarSeries { is_stacked: true, stack_group: "s".into(), ..s }).collect();
    let mut m = columns("Stacked columns", CategoryAxis::with_labels(AxisPosition::Bottom, QUARTERS), value_axis(), stacked);
    m.legends.push(Legend::new(LegendPosition::RightTop, LegendPlacement::Outside));
    as_in_the_catalogue(m)
}

fn bar_negative() -> PlotModel {
    // The value axis keeps its default padding here (the catalogue sets none).
    let v = LinearAxis { axis: AxisCommon { extra_gridlines: vec![0.0], major_gridline_style: LineStyle::Dot, ..Default::default() }, ..Default::default() };
    let s = BarSeries { fill_color: PlotterColors::SEA_GREEN, negative_fill_color: PlotterColors::INDIAN_RED, ..BarSeries::from_values([4.0, -2.0, 6.0, -5.0, 3.0, 1.0, -1.0, 5.0]) };
    as_in_the_catalogue(columns("Negative values", CategoryAxis::with_labels(AxisPosition::Bottom, ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug"]), v, vec![s]))
}

fn bar_labels() -> PlotModel {
    let mut m = PlotModel { title: "Bar labels".into(), ..Default::default() };
    m.axes.push(CategoryAxis::with_labels(AxisPosition::Left, ["A", "B", "C"]));
    m.axes.push(LinearAxis { axis: AxisCommon { position: AxisPosition::Bottom, minimum_padding: 0.0, maximum_padding: 0.12, ..Default::default() }, ..Default::default() });
    for (k, placement) in [LabelPlacement::Outside, LabelPlacement::Inside, LabelPlacement::Middle, LabelPlacement::Base].into_iter().enumerate() {
        let k = k as f64;
        m.series.push(BarSeries { label_placement: placement, label_format_string: "{0:0}".into(), ..titled(&format!("{placement:?}"), [20.0 + 10.0 * k, 35.0 + 5.0 * k, 50.0 - 5.0 * k]) });
    }
    m.legends.push(Legend::new(LegendPosition::RightTop, LegendPlacement::Outside));
    as_in_the_catalogue(m)
}

fn bar_basevalue() -> PlotModel {
    let v = LinearAxis { axis: AxisCommon { extra_gridlines: vec![50.0], ..Default::default() }, ..Default::default() };
    let s = BarSeries { base_value: 50.0, fill_color: PlotterColors::GOLDENROD, stroke_color: PlotterColors::BLACK, stroke_thickness: 1.0, ..BarSeries::from_values([62.0, 45.0, 71.0, 38.0, 55.0]) };
    as_in_the_catalogue(columns("BaseValue = 50", CategoryAxis::with_labels(AxisPosition::Bottom, ["A", "B", "C", "D", "E"]), v, vec![s]))
}
