//! Catalogue group `series-grid`: grid and field series - heat maps (picture and rectangles), contours, rectangle
//! and vector series. Grids are `ValueGrid`s indexed `[i, j]` with i along x.

use codebrix_plotter::axes::{AxisCommon, AxisPosition, LinearAxis, LinearColorAxis};
use codebrix_plotter::series::{ContourSeries, HeatMapCoordinateDefinition, HeatMapRenderMethod, HeatMapSeries, RectangleItem, RectangleSeries, VectorItem, VectorSeries};
use codebrix_plotter::utilities::ValueGrid;
use codebrix_plotter::{DataPoint, DataVector, PlotModel, PlotterColor, PlotterColors, PlotterPalettes};

use super::{as_in_the_catalogue, GalleryPage, PlotEntry};

/// The page.
pub const PAGE: GalleryPage = GalleryPage {
    slug: "series-grid",
    title: "Grid and field series",
    description: "Grid and field series: heat maps (picture and rectangles), contours, rectangle and vector series.",
    plots: &[
        PlotEntry { id: "heatmap-bitmap", description: "HeatMapSeries drawn as a bitmap with interpolation; LinearColorAxis Jet(200) with high/low colours.", build: heatmap_bitmap },
        PlotEntry { id: "heatmap-rectangles", description: "A small HeatMapSeries drawn as rectangles with cell labels (LabelFontSize=0.3 of the cell).", build: heatmap_rectangles },
        PlotEntry { id: "heatmap-edge", description: "HeatMapSeries with CoordinateDefinition=Edge, no interpolation, bitmap; Hot(64) palette.", build: heatmap_edge },
        PlotEntry { id: "contour-peaks", description: "ContourSeries over the peaks surface with default levels and labels.", build: contour_peaks },
        PlotEntry { id: "contour-over-heatmap", description: "Explicit ContourLevels and ContourColors with label background, over a heat map of the same surface.", build: contour_over_heatmap },
        PlotEntry { id: "rectangle-series", description: "RectangleSeries: a 6 x 5 grid of value-coloured rectangles through a Plasma colour axis.", build: rectangle_series },
        PlotEntry { id: "vector-series", description: "VectorSeries: a rotational field of arrows coloured by length (Viridis colour axis).", build: vector_series },
    ],
};

/// A model with a title, a Bottom and a Left linear axis.
pub fn xy(title: &str) -> PlotModel {
    let mut m = PlotModel { title: title.into(), ..Default::default() };
    m.axes.push(LinearAxis::new(AxisPosition::Bottom));
    m.axes.push(LinearAxis::new(AxisPosition::Left));
    m
}

fn peaks(x: f64, y: f64) -> f64 {
    3.0 * (1.0 - x).powi(2) * (-x * x - (y + 1.0).powi(2)).exp() - 10.0 * (x / 5.0 - x.powi(3) - y.powi(5)) * (-x * x - y * y).exp() - (-(x + 1.0).powi(2) - y * y).exp() / 3.0
}

/// The peaks surface on -3..3 in steps of 0.1 (61 x 61) and its coordinates (the same for rows and columns).
fn peaks_grid() -> (ValueGrid, Vec<f64>) {
    let xs: Vec<f64> = (0..61).map(|i| -3.0 + 0.1 * i as f64).collect();
    (ValueGrid::from_fn(61, 61, |i, j| peaks(xs[i], xs[j])), xs)
}

fn heatmap_bitmap() -> PlotModel {
    let mut m = xy("Heat map (bitmap, interpolated)");
    let mut c = LinearColorAxis::new(AxisPosition::Right, PlotterPalettes::jet(200));
    c.high_color = PlotterColors::GRAY;
    c.low_color = PlotterColors::BLACK;
    c.key = "colors".into();
    m.axes.push(c);
    let data = ValueGrid::from_fn(100, 80, |x, y| (x as f64 / 10.0).sin() * (y as f64 / 8.0).cos());
    m.series.push(HeatMapSeries { interpolate: true, coordinate_definition: HeatMapCoordinateDefinition::Center, render_method: HeatMapRenderMethod::Bitmap, color_axis_key: "colors".into(), ..HeatMapSeries::new(0.0, 99.0, 0.0, 79.0, data) });
    as_in_the_catalogue(m)
}

fn heatmap_rectangles() -> PlotModel {
    let mut m = xy("Heat map (rectangles, labels)");
    m.axes.push(LinearColorAxis::new(AxisPosition::Right, PlotterPalettes::viridis(256)));
    let data = ValueGrid::from_fn(5, 4, |i, j| (i as f64 - 2.0).powi(2) + (j as f64 - 1.5).powi(2));
    m.series.push(HeatMapSeries {
        interpolate: false,
        coordinate_definition: HeatMapCoordinateDefinition::Center,
        render_method: HeatMapRenderMethod::Rectangles,
        label_format_string: "0.0".into(),
        label_font_size: 0.3,
        ..HeatMapSeries::new(0.0, 4.0, 0.0, 3.0, data)
    });
    as_in_the_catalogue(m)
}

fn heatmap_edge() -> PlotModel {
    let mut m = xy("Heat map (edge coordinates, not interpolated)");
    m.axes.push(LinearColorAxis::new(AxisPosition::Right, PlotterPalettes::hot(64)));
    let data = ValueGrid::from_fn(10, 6, |i, j| (i as f64 / 2.0).sin() * (j as f64 / 2.0).cos());
    m.series.push(HeatMapSeries { interpolate: false, coordinate_definition: HeatMapCoordinateDefinition::Edge, render_method: HeatMapRenderMethod::Bitmap, ..HeatMapSeries::new(0.0, 10.0, 0.0, 6.0, data) });
    as_in_the_catalogue(m)
}

fn contour_peaks() -> PlotModel {
    let mut m = xy("Contour (default levels)");
    let (data, xs) = peaks_grid();
    m.series.push(ContourSeries::new(data, xs.clone(), xs));
    as_in_the_catalogue(m)
}

fn contour_over_heatmap() -> PlotModel {
    let mut m = xy("Contour levels over a heat map");
    let mut c = LinearColorAxis::new(AxisPosition::Right, PlotterPalettes::blue_white_red(64));
    c.minimum = -8.0;
    c.maximum = 8.0;
    m.axes.push(c);
    let (data, xs) = peaks_grid();
    m.series.push(HeatMapSeries { interpolate: true, ..HeatMapSeries::new(-3.0, 3.0, -3.0, 3.0, data.clone()) });
    m.series.push(ContourSeries {
        contour_levels: vec![-6.0, -4.0, -2.0, 0.0, 2.0, 4.0, 6.0, 8.0],
        contour_colors: vec![PlotterColors::NAVY, PlotterColors::BLUE, PlotterColors::STEEL_BLUE, PlotterColors::BLACK, PlotterColors::DARK_ORANGE, PlotterColors::ORANGE_RED, PlotterColors::RED, PlotterColors::DARK_RED],
        stroke_thickness: 1.5,
        label_format_string: "0".into(),
        label_background: PlotterColor::from_argb(200, 255, 255, 255),
        ..ContourSeries::new(data, xs.clone(), xs)
    });
    as_in_the_catalogue(m)
}

fn rectangle_series() -> PlotModel {
    let mut m = xy("Rectangle series");
    m.axes.push(LinearColorAxis::new(AxisPosition::Right, PlotterPalettes::plasma(256)));
    let mut items = Vec::new();
    for i in 0..6 {
        for j in 0..5 {
            let (x, y) = (i as f64, j as f64);
            items.push(RectangleItem::new(x, x + 0.9, y, y + 0.9, (x / 2.0).sin() + (y / 2.0).cos()));
        }
    }
    m.series.push(RectangleSeries::from_items(items));
    as_in_the_catalogue(m)
}

fn vector_series() -> PlotModel {
    let mut m = PlotModel { title: "Vector series".into(), ..Default::default() };
    for position in [AxisPosition::Bottom, AxisPosition::Left] {
        m.axes.push(LinearAxis { axis: AxisCommon { position, minimum_padding: 0.05, maximum_padding: 0.05, ..Default::default() }, ..Default::default() });
    }
    let mut c = LinearColorAxis::new(AxisPosition::Right, PlotterPalettes::viridis(256));
    c.title = "|v|".into();
    m.axes.push(c);
    let mut items = Vec::new();
    for i in 0..9 {
        for j in 0..9 {
            let (x, y) = (i as f64 - 4.0, j as f64 - 4.0);
            items.push(VectorItem::new(DataPoint::new(x, y), DataVector::new(-0.15 * y, 0.15 * x), (x * x + y * y).sqrt()));
        }
    }
    m.series.push(VectorSeries::from_items(items));
    as_in_the_catalogue(m)
}
