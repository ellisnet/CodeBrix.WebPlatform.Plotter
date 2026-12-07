//! Catalogue group `series-statistical`: box plots, histograms (with the binning helpers) and scatter with error bars
//! (the data from the catalogue's pseudo-random source, [`Lcg`]).

use std::rc::Rc;

use codebrix_plotter::axes::{AxisPosition, LinearAxis};
use codebrix_plotter::series::{
    BinningExtremeValueMode, BinningIntervalType, BinningOptions, BinningOutlierMode, BoxPlotItem, BoxPlotSeries, HistogramColorMapping, HistogramHelpers, HistogramItem, HistogramSeries, LabelPlacement, ScatterErrorPoint,
    ScatterErrorSeries, SeriesCommon,
};
use codebrix_plotter::{MarkerType, PlotModel, PlotterColors};

use super::{as_in_the_catalogue, GalleryPage, Lcg, PlotEntry};

/// The page.
pub const PAGE: GalleryPage = GalleryPage {
    slug: "series-statistical",
    title: "Statistical series",
    description: "Statistical series: box plots, histograms with the binning helpers and colour mapping, scatter with error bars.",
    plots: &[
        PlotEntry { id: "boxplot", description: "BoxPlotSeries with five literal boxes, outliers and default styling.", build: boxplot },
        PlotEntry { id: "boxplot-styled", description: "BoxPlotSeries with fill, median as a dot, mean shown as a dot, narrow whiskers and star outliers.", build: boxplot_styled },
        PlotEntry { id: "histogram-collect", description: "HistogramSeries from 1000 LCG samples binned by HistogramHelpers (20 uniform bins on 0..100).", build: histogram_collect },
        PlotEntry { id: "histogram-colormapping", description: "Unequal-width histogram items with ColorMapping (tall bins red) and labels.", build: histogram_colormapping },
        PlotEntry { id: "scatter-error", description: "ScatterErrorSeries with x and y errors (LCG data).", build: scatter_error },
    ],
};

/// The five boxes of the box plot models.
fn boxes() -> Vec<BoxPlotItem> {
    vec![
        BoxPlotItem::new(0.0, 2.0, 4.0, 5.0, 6.5, 8.0).with_outliers([10.0, 0.5]),
        BoxPlotItem::new(1.0, 3.0, 4.5, 5.5, 7.0, 9.0),
        BoxPlotItem::new(2.0, 1.0, 3.0, 3.5, 5.0, 7.0).with_outliers([8.5]),
        BoxPlotItem::new(3.0, 4.0, 5.0, 6.0, 7.5, 9.5).with_outliers([2.0, 11.0]),
        BoxPlotItem::new(4.0, 2.5, 3.5, 4.0, 4.5, 6.0),
    ]
}

fn box_model(title: &str) -> PlotModel {
    let mut m = PlotModel { title: title.into(), ..Default::default() };
    let mut x = LinearAxis::new(AxisPosition::Bottom);
    x.minimum = -0.5;
    x.maximum = 4.5;
    x.major_step = 1.0;
    m.axes.push(x);
    m.axes.push(LinearAxis::new(AxisPosition::Left));
    m
}

fn boxplot() -> PlotModel {
    let mut m = box_model("Box plot");
    m.series.push(BoxPlotSeries::from_items(boxes()));
    as_in_the_catalogue(m)
}

fn boxplot_styled() -> PlotModel {
    let mut m = box_model("Box plot, styled");
    let means = [5.1, 5.6, 3.9, 6.2, 4.1];
    m.series.push(BoxPlotSeries {
        fill: PlotterColors::LIGHT_STEEL_BLUE,
        stroke: PlotterColors::STEEL_BLUE,
        stroke_thickness: 1.5,
        box_width: 0.5,
        whisker_width: 0.3,
        show_median_as_dot: true,
        median_point_size: 4.0,
        show_mean_as_dot: true,
        mean_point_size: 3.0,
        outlier_type: MarkerType::Star,
        outlier_size: 5.0,
        items: boxes().into_iter().zip(means).map(|(b, mean)| b.with_mean(mean)).collect(),
        ..Default::default()
    });
    as_in_the_catalogue(m)
}

fn histogram_collect() -> PlotModel {
    let mut m = PlotModel { title: "Histogram (HistogramHelpers)".into(), ..Default::default() };
    let mut x = LinearAxis::new(AxisPosition::Bottom);
    x.title = "Value".into();
    m.axes.push(x);
    let mut y = LinearAxis::new(AxisPosition::Left);
    y.title = "Density".into();
    y.minimum_padding = 0.0;
    y.absolute_minimum = 0.0;
    m.axes.push(y);
    let mut rng = Lcg(41);
    let samples: Vec<f64> = (0..1000).map(|_| 50.0 + 15.0 * rng.n()).collect();
    let options = BinningOptions::new(BinningOutlierMode::CountOutliers, BinningIntervalType::InclusiveLowerBound, BinningExtremeValueMode::IncludeExtremeValues);
    // The helpers return a Result: a failure leaves the histogram empty and its message in the plot's subtitle.
    let items = match HistogramHelpers::create_uniform_bins(0.0, 100.0, 20).and_then(|bins| HistogramHelpers::collect(samples, bins, &options)) {
        Ok(items) => items,
        Err(error) => {
            m.subtitle = format!("The histogram could not be made: {error}");
            Vec::new()
        }
    };
    m.series.push(HistogramSeries {
        series: SeriesCommon { title: "Distribution".into(), ..HistogramSeries::default().series },
        fill_color: PlotterColors::STEEL_BLUE,
        stroke_color: PlotterColors::BLACK,
        stroke_thickness: 1.0,
        items,
        ..Default::default()
    });
    as_in_the_catalogue(m)
}

fn histogram_colormapping() -> PlotModel {
    let mut m = PlotModel { title: "Histogram, colour mapping and labels".into(), ..Default::default() };
    m.axes.push(LinearAxis::new(AxisPosition::Bottom));
    let mut y = LinearAxis::new(AxisPosition::Left);
    y.minimum_padding = 0.0;
    y.maximum_padding = 0.1;
    y.absolute_minimum = 0.0;
    m.axes.push(y);
    let mapping: HistogramColorMapping = Rc::new(|it: &HistogramItem| if it.height() > 3.0 { PlotterColors::INDIAN_RED } else { PlotterColors::STEEL_BLUE });
    m.series.push(HistogramSeries {
        stroke_color: PlotterColors::BLACK,
        stroke_thickness: 1.0,
        label_format_string: "{0:0.0}".into(),
        label_placement: LabelPlacement::Outside,
        color_mapping: Some(mapping),
        items: [(0.0, 1.0, 2.0, 2), (1.0, 3.0, 7.0, 7), (3.0, 4.0, 4.0, 4), (4.0, 7.0, 6.0, 6), (7.0, 8.0, 3.5, 3), (8.0, 10.0, 3.0, 3)].iter().map(|&(a, b, area, n)| HistogramItem::new(a, b, area, n)).collect(),
        ..Default::default()
    });
    as_in_the_catalogue(m)
}

fn scatter_error() -> PlotModel {
    let mut m = PlotModel { title: "Scatter with error bars".into(), ..Default::default() };
    for position in [AxisPosition::Bottom, AxisPosition::Left] {
        let mut a = LinearAxis::new(position);
        a.minimum_padding = 0.05;
        a.maximum_padding = 0.05;
        m.axes.push(a);
    }
    let mut rng = Lcg(61);
    let points = (0..15)
        .map(|i| {
            let x = i as f64 + 0.5 * rng.u();
            let y = 2.0 + 0.5 * i as f64 + rng.n();
            let ex = 0.1 + 0.3 * rng.u();
            let ey = 0.3 + rng.u();
            ScatterErrorPoint::new(x, y, ex, ey)
        })
        .collect();
    m.series.push(ScatterErrorSeries { marker_type: MarkerType::Circle, marker_size: 4.0, error_bar_color: PlotterColors::GRAY, error_bar_stroke_thickness: 1.0, error_bar_stop_width: 4.0, points, ..Default::default() });
    as_in_the_catalogue(m)
}
