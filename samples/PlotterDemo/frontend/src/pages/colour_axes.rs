//! Catalogue group `colour-axes`: the linear, logarithmic, category and range colour axes, and a colour axis drawn
//! as an image.

use codebrix_plotter::axes::{AxisPosition, CategoryColorAxis, LinearColorAxis, LogarithmicColorAxis, RangeColorAxis};
use codebrix_plotter::series::{HeatMapRenderMethod, HeatMapSeries, ScatterPoint, ScatterSeries};
use codebrix_plotter::utilities::ValueGrid;
use codebrix_plotter::{MarkerType, PlotModel, PlotterColors, PlotterPalette, PlotterPalettes};

use super::series_grid::xy;
use super::{as_in_the_catalogue, GalleryPage, Lcg, PlotEntry};

/// The page.
pub const PAGE: GalleryPage = GalleryPage {
    slug: "colour-axes",
    title: "Colour axes",
    description: "Colour axes: linear (with high and low colours, and drawn as an image), logarithmic, category and range.",
    plots: &[
        PlotEntry { id: "coloraxis-linear-top", description: "LinearColorAxis at the Top with explicit Minimum/Maximum, so HighColor and LowColor show.", build: coloraxis_linear_top },
        PlotEntry { id: "coloraxis-logarithmic", description: "LogarithmicColorAxis (Inferno) over a heat map spanning four decades.", build: coloraxis_logarithmic },
        PlotEntry { id: "coloraxis-category", description: "CategoryColorAxis with four labelled categories and an explicit four-colour palette.", build: coloraxis_category },
        PlotEntry { id: "coloraxis-range", description: "RangeColorAxis: scatter points coloured by explicit value ranges, with low/high colours.", build: coloraxis_range },
        PlotEntry { id: "coloraxis-renderasimage", description: "LinearColorAxis with RenderAsImage=true and a banded Jet(12) palette.", build: coloraxis_renderasimage },
    ],
};

/// `Data[x,y] (60 x 40) = 1.2*sin(x/8)*cos(y/6)` as an interpolated heat map on 0..59 x 0..39.
fn wave_heat_map() -> HeatMapSeries {
    let data = ValueGrid::from_fn(60, 40, |x, y| 1.2 * (x as f64 / 8.0).sin() * (y as f64 / 6.0).cos());
    HeatMapSeries { interpolate: true, ..HeatMapSeries::new(0.0, 59.0, 0.0, 39.0, data) }
}

fn coloraxis_linear_top() -> PlotModel {
    let mut m = xy("Linear colour axis on top, high and low colours");
    let mut c = LinearColorAxis::new(AxisPosition::Top, PlotterPalettes::viridis(256));
    c.minimum = -1.0;
    c.maximum = 1.0;
    c.high_color = PlotterColors::MAGENTA;
    c.low_color = PlotterColors::BLACK;
    m.axes.push(c);
    m.series.push(wave_heat_map());
    as_in_the_catalogue(m)
}

fn coloraxis_logarithmic() -> PlotModel {
    let mut m = xy("Logarithmic colour axis");
    m.axes.push(LogarithmicColorAxis::new(AxisPosition::Right, PlotterPalettes::inferno(256)));
    let data = ValueGrid::from_fn(50, 40, |i, j| 10f64.powf(4.0 * i as f64 / 49.0) * (1.0 + j as f64 / 39.0));
    m.series.push(HeatMapSeries { interpolate: true, ..HeatMapSeries::new(0.0, 49.0, 0.0, 39.0, data) });
    as_in_the_catalogue(m)
}

fn coloraxis_category() -> PlotModel {
    let mut m = xy("Category colour axis");
    m.axes.push(CategoryColorAxis::new(AxisPosition::Right, ["Water", "Sand", "Grass", "Rock"], PlotterPalette::new([PlotterColors::STEEL_BLUE, PlotterColors::KHAKI, PlotterColors::FOREST_GREEN, PlotterColors::GRAY])));
    let data = ValueGrid::from_fn(40, 30, |i, j| (4.0 * ((i as f64 / 5.0).sin() * (j as f64 / 4.0).cos() + 1.0) / 2.0).floor().min(3.0));
    m.series.push(HeatMapSeries { interpolate: false, render_method: HeatMapRenderMethod::Rectangles, ..HeatMapSeries::new(0.0, 39.0, 0.0, 29.0, data) });
    as_in_the_catalogue(m)
}

fn coloraxis_range() -> PlotModel {
    let mut m = xy("Range colour axis");
    let mut r = RangeColorAxis::new(AxisPosition::Right);
    r.key = "r".into();
    r.low_color = PlotterColors::BLACK;
    r.high_color = PlotterColors::MAGENTA;
    r.add_range(-5.0, 0.0, PlotterColors::BLUE);
    r.add_range(0.0, 5.0, PlotterColors::GREEN);
    r.add_range(5.0, 10.0, PlotterColors::RED);
    m.axes.push(r);
    let mut rng = Lcg(71);
    let mut s = ScatterSeries { marker_type: MarkerType::Circle, marker_size: 5.0, color_axis_key: "r".into(), ..Default::default() };
    for _ in 0..150 {
        let x = 10.0 * rng.u();
        let y = 10.0 * rng.u();
        // ScatterPoint(x, y, size = NaN, value = x + y - 7): NaN size = the series' marker size.
        s.points.push(ScatterPoint::new(x, y).with_value(x + y - 7.0));
    }
    m.series.push(s);
    as_in_the_catalogue(m)
}

fn coloraxis_renderasimage() -> PlotModel {
    let mut m = xy("Colour axis rendered as an image");
    let mut c = LinearColorAxis::new(AxisPosition::Right, PlotterPalettes::jet(12));
    c.render_as_image = true;
    m.axes.push(c);
    m.series.push(wave_heat_map());
    as_in_the_catalogue(m)
}
