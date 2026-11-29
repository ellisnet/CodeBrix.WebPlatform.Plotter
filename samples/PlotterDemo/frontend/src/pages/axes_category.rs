//! Catalogue group `axes-category`: category axes (each with one column series: a bar series whose category axis is
//! horizontal is drawn as columns).

use codebrix_plotter::axes::{AxisCommon, AxisPosition, CategoryAxis, LinearAxis};
use codebrix_plotter::series::BarSeries;
use codebrix_plotter::{LineStyle, PlotModel, PlotterColors};

use super::{as_in_the_catalogue, GalleryPage, PlotEntry};

/// The page.
pub const PAGE: GalleryPage = GalleryPage {
    slug: "axes-category",
    title: "Category axes",
    description: "Category axes: labels, angled labels, the gap width and centred ticks.",
    plots: &[
        PlotEntry { id: "category-columns", description: "Category axis at the bottom with one column series (the transposed bar form).", build: category_columns },
        PlotEntry { id: "category-angled-labels", description: "Long category labels rotated by angle = -45.", build: category_angled_labels },
        PlotEntry { id: "category-gap-tick", description: "gap_width = 0.2 and is_tick_centered = true on a category axis with gridlines.", build: category_gap_tick },
    ],
};

/// A model with a category axis "c" at the bottom and a value axis "v" on the left (minimum padding 0, maximum
/// padding 0.06), and the bar series on them - the shape the catalogue's column models share.
pub fn columns(title: &str, category: CategoryAxis, value: LinearAxis, series: Vec<BarSeries>) -> PlotModel {
    let mut m = PlotModel { title: title.into(), ..Default::default() };
    let mut category = category;
    category.key = "c".into();
    category.position = AxisPosition::Bottom;
    let mut value = value;
    value.key = "v".into();
    value.position = AxisPosition::Left;
    m.axes.push(category);
    m.axes.push(value);
    for mut s in series {
        s.x_axis_key = "v".into();
        s.y_axis_key = "c".into();
        m.series.push(s);
    }
    m
}

/// The catalogue's value axis of a column model: minimum padding 0, maximum padding 0.06.
pub fn value_axis() -> LinearAxis {
    LinearAxis { axis: AxisCommon { minimum_padding: 0.0, maximum_padding: 0.06, ..Default::default() }, ..Default::default() }
}

fn category_columns() -> PlotModel {
    let mut v = value_axis();
    v.absolute_minimum = 0.0;
    let c = CategoryAxis::with_labels(AxisPosition::Bottom, ["Jan", "Feb", "Mar", "Apr", "May", "Jun"]);
    as_in_the_catalogue(columns("Category axis", c, v, vec![BarSeries::from_values([12.0, 19.0, 7.0, 15.0, 22.0, 9.0])]))
}

fn category_angled_labels() -> PlotModel {
    let mut c = CategoryAxis::with_labels(AxisPosition::Bottom, ["Category alpha", "Category beta", "Category gamma", "Category delta", "Category epsilon"]);
    c.angle = -45.0;
    let s = BarSeries { fill_color: PlotterColors::STEEL_BLUE, ..BarSeries::from_values([5.0, 8.0, 3.0, 6.0, 9.0]) };
    as_in_the_catalogue(columns("Angled category labels", c, value_axis(), vec![s]))
}

fn category_gap_tick() -> PlotModel {
    let mut c = CategoryAxis::with_labels(AxisPosition::Bottom, ["A", "B", "C", "D"]);
    c.gap_width = 0.2;
    c.is_tick_centered = true;
    c.major_gridline_style = LineStyle::Solid;
    as_in_the_catalogue(columns("GapWidth 0.2, ticks centred", c, value_axis(), vec![BarSeries::from_values([4.0, 7.0, 5.0, 6.0])]))
}
