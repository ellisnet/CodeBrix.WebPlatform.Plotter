//! Catalogue group `series-area`: area series.

use codebrix_plotter::axes::{AxisCommon, AxisPosition, LinearAxis};
use codebrix_plotter::legends::{Legend, LegendPlacement, LegendPosition};
use codebrix_plotter::series::{AreaSeries, SeriesCommon};
use codebrix_plotter::{MarkerType, PlotModel, PlotterColor, PlotterColors};

use super::{as_in_the_catalogue, pts, GalleryPage, PlotEntry};

/// The page.
pub const PAGE: GalleryPage = GalleryPage {
    slug: "series-area",
    title: "Area series",
    description: "Area series: over a constant baseline, between two lines, stacked, with markers.",
    plots: &[
        PlotEntry { id: "area-plain", description: "An area series over a constant baseline (constant_y2 default) with the automatic fill.", build: area_plain },
        PlotEntry { id: "area-between", description: "An area between two lines (points and points2) with explicit colours and a translucent fill.", build: area_between },
        PlotEntry { id: "area-stacked", description: "A stacked look: three area series, each filled between the previous cumulative total and its own.", build: area_stacked },
        PlotEntry { id: "area-markers", description: "An area series with circle markers, a thick outline and a translucent fill.", build: area_markers },
    ],
};

const A: [f64; 8] = [2.0, 3.0, 4.0, 3.0, 5.0, 6.0, 5.0, 7.0];
const B: [f64; 8] = [1.0, 2.0, 2.0, 3.0, 2.0, 3.0, 4.0, 3.0];
const C: [f64; 8] = [3.0, 2.0, 3.0, 4.0, 4.0, 3.0, 2.0, 3.0];

fn xy(title: &str) -> PlotModel {
    let mut m = PlotModel { title: title.into(), ..Default::default() };
    m.axes.push(LinearAxis::new(AxisPosition::Bottom));
    m.axes.push(LinearAxis::new(AxisPosition::Left));
    m
}

fn titled(title: &str) -> SeriesCommon {
    SeriesCommon { title: title.into(), ..Default::default() }
}

fn column(f: impl Fn(usize) -> f64) -> Vec<codebrix_plotter::DataPoint> {
    pts((0..8).map(|i| (i as f64, f(i))))
}

fn area_plain() -> PlotModel {
    let mut m = xy("Area series");
    m.series.push(AreaSeries { series: titled("area"), points: column(|i| A[i]), ..Default::default() });
    as_in_the_catalogue(m)
}

fn area_between() -> PlotModel {
    let mut m = xy("Area between two lines");
    let x = |i: i32| 0.25 * i as f64;
    m.series.push(AreaSeries {
        series: titled("band"),
        color: PlotterColors::STEEL_BLUE,
        color2: PlotterColors::DARK_ORANGE,
        fill: PlotterColor::from_argb(80, 70, 130, 180),
        points: pts((0..=40).map(|i| (x(i), x(i).sin() + 1.5))),
        points2: pts((0..=40).map(|i| (x(i), x(i).sin() - 0.5 + 0.1 * x(i)))),
        ..Default::default()
    });
    as_in_the_catalogue(m)
}

fn area_stacked() -> PlotModel {
    let mut m = PlotModel { title: "Stacked areas".into(), ..Default::default() };
    m.axes.push(LinearAxis::new(AxisPosition::Bottom));
    m.axes.push(LinearAxis { axis: AxisCommon { position: AxisPosition::Left, minimum_padding: 0.0, ..Default::default() }, ..Default::default() });
    m.series.push(AreaSeries { series: titled("A"), points: column(|i| A[i]), points2: column(|_| 0.0), ..Default::default() });
    m.series.push(AreaSeries { series: titled("A+B"), points: column(|i| A[i] + B[i]), points2: column(|i| A[i]), ..Default::default() });
    m.series.push(AreaSeries { series: titled("A+B+C"), points: column(|i| A[i] + B[i] + C[i]), points2: column(|i| A[i] + B[i]), ..Default::default() });
    m.legends.push(Legend::new(LegendPosition::TopLeft, LegendPlacement::Inside));
    as_in_the_catalogue(m)
}

fn area_markers() -> PlotModel {
    let mut m = xy("Area with markers");
    m.series.push(AreaSeries {
        marker_type: MarkerType::Circle,
        marker_size: 4.0,
        stroke_thickness: 2.0,
        color: PlotterColors::STEEL_BLUE,
        fill: PlotterColor::from_argb(64, 70, 130, 180),
        points: column(|i| C[i]),
        ..Default::default()
    });
    as_in_the_catalogue(m)
}
