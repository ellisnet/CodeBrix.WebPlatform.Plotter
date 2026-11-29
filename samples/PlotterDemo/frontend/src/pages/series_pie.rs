//! Catalogue group `series-pie`: pie series (a model with no axes).

use codebrix_plotter::series::PieSeries;
use codebrix_plotter::{PlotModel, PlotterColors};

use super::{as_in_the_catalogue, GalleryPage, PlotEntry};

/// The page.
pub const PAGE: GalleryPage = GalleryPage {
    slug: "series-pie",
    title: "Pie series",
    description: "Pie series: plain, exploded slices, inside and outside labels, a donut and a half pie.",
    plots: &[
        PlotEntry { id: "pie-plain", description: "A pie with five slices and default settings (no axes).", build: pie_plain },
        PlotEntry { id: "pie-exploded", description: "Two exploded slices, exploded distance 0.15, start angle 0, white strokes.", build: pie_exploded },
        PlotEntry { id: "pie-labels", description: "Inside labels angled with a custom format, outside labels with percentages and custom tick lengths.", build: pie_labels },
        PlotEntry { id: "pie-donut", description: "A donut: inner diameter 0.5 with explicit slice fills.", build: pie_donut },
        PlotEntry { id: "pie-half", description: "A half pie (gauge style): start angle 180, angle span 180, inner diameter 0.4.", build: pie_half },
    ],
};

fn pie(title: &str, set: impl FnOnce(&mut PieSeries)) -> PlotModel {
    let mut s = PieSeries::from_slices([("Africa", 1030.0), ("Americas", 929.0), ("Asia", 4157.0), ("Europe", 739.0), ("Oceania", 35.0)]);
    set(&mut s);
    let mut m = PlotModel { title: title.into(), ..Default::default() };
    m.series.push(s);
    as_in_the_catalogue(m)
}

fn pie_plain() -> PlotModel {
    pie("Pie", |_| {})
}

fn pie_exploded() -> PlotModel {
    pie("Exploded slices", |p| {
        p.start_angle = 0.0;
        p.exploded_distance = 0.15;
        p.stroke = PlotterColors::WHITE;
        p.stroke_thickness = 2.0;
        p.slices[2].is_exploded = true;
        p.slices[4].is_exploded = true;
    })
}

fn pie_labels() -> PlotModel {
    pie("Pie labels", |p| {
        p.inside_label_format = "{1}".into();
        p.outside_label_format = "{2:0.0} %".into();
        p.are_inside_labels_angled = true;
        p.inside_label_position = 0.6;
        p.inside_label_color = PlotterColors::WHITE;
        p.tick_horizontal_length = 20.0;
        p.tick_radial_length = 10.0;
        p.diameter = 0.8;
    })
}

fn pie_donut() -> PlotModel {
    pie("Donut", |p| {
        p.inner_diameter = 0.5;
        p.stroke = PlotterColors::WHITE;
        p.stroke_thickness = 2.0;
        p.inside_label_position = 0.75;
        for (slice, fill) in p.slices.iter_mut().zip([PlotterColors::STEEL_BLUE, PlotterColors::DARK_ORANGE, PlotterColors::SEA_GREEN, PlotterColors::INDIAN_RED, PlotterColors::MEDIUM_PURPLE]) {
            slice.fill = fill;
        }
    })
}

fn pie_half() -> PlotModel {
    pie("Half pie", |p| {
        p.start_angle = 180.0;
        p.angle_span = 180.0;
        p.inner_diameter = 0.4;
    })
}
