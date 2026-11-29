//! Every model of the reference catalogue's group `series-statistical`
//! (`CATALOGUE.md`), built with this crate's API exactly as the
//! catalogue defines it, rendered at 800 x 500 without an error. (The pictures are compared by eye
//! with the .NET reference pictures; nothing here is an image oracle.) `catalogue_model(id)` is
//! what the demo can mirror.

use std::rc::Rc;

use crate::axes::{AxisPosition, LinearAxis};
use crate::rendering::RecordingRenderContext;
use crate::series::*;
use crate::{MarkerType, PlotModel, PlotterColors, PlotterRect};

/// The ids of the group, in catalogue order.
pub(crate) const STATISTICAL_IDS: [&str; 5] = ["boxplot", "boxplot-styled", "histogram-collect", "histogram-colormapping", "scatter-error"];

/// The catalogue's pseudo-random source: a 32-bit linear congruential generator.
struct Lcg(u32);

impl Lcg {
    fn u(&mut self) -> f64 {
        self.0 = self.0.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        self.0 as f64 / 4_294_967_296.0
    }
    fn n(&mut self) -> f64 {
        (0..12).map(|_| self.u()).sum::<f64>() - 6.0
    }
}

fn model(title: &str) -> PlotModel {
    PlotModel { title: title.into(), background: PlotterColors::WHITE, default_font: "Roboto".into(), ..Default::default() }
}

/// The five boxes of the box plot models.
pub(crate) fn catalogue_boxes() -> Vec<BoxPlotItem> {
    vec![
        BoxPlotItem::new(0.0, 2.0, 4.0, 5.0, 6.5, 8.0).with_outliers([10.0, 0.5]),
        BoxPlotItem::new(1.0, 3.0, 4.5, 5.5, 7.0, 9.0),
        BoxPlotItem::new(2.0, 1.0, 3.0, 3.5, 5.0, 7.0).with_outliers([8.5]),
        BoxPlotItem::new(3.0, 4.0, 5.0, 6.0, 7.5, 9.5).with_outliers([2.0, 11.0]),
        BoxPlotItem::new(4.0, 2.5, 3.5, 4.0, 4.5, 6.0),
    ]
}

fn box_axes(m: &mut PlotModel) {
    let mut x = LinearAxis::new(AxisPosition::Bottom);
    x.minimum = -0.5;
    x.maximum = 4.5;
    x.major_step = 1.0;
    m.axes.push(x);
    m.axes.push(LinearAxis::new(AxisPosition::Left));
}

/// The models of the group, by catalogue id.
pub(crate) fn catalogue_model(id: &str) -> Option<PlotModel> {
    Some(match id {
        "boxplot" => {
            let mut m = model("Box plot");
            box_axes(&mut m);
            m.series.push(BoxPlotSeries::from_items(catalogue_boxes()));
            m
        }
        "boxplot-styled" => {
            let mut m = model("Box plot, styled");
            box_axes(&mut m);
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
                items: catalogue_boxes().into_iter().zip(means).map(|(b, mean)| b.with_mean(mean)).collect(),
                ..Default::default()
            });
            m
        }
        "histogram-collect" => {
            let mut m = model("Histogram (HistogramHelpers)");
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
            let bins = HistogramHelpers::create_uniform_bins(0.0, 100.0, 20).ok()?;
            let options = BinningOptions::new(BinningOutlierMode::CountOutliers, BinningIntervalType::InclusiveLowerBound, BinningExtremeValueMode::IncludeExtremeValues);
            let items = HistogramHelpers::collect(samples, bins, &options).ok()?;
            m.series.push(HistogramSeries {
                series: SeriesCommon { title: "Distribution".into(), ..HistogramSeries::default().series },
                fill_color: PlotterColors::STEEL_BLUE,
                stroke_color: PlotterColors::BLACK,
                stroke_thickness: 1.0,
                items,
                ..Default::default()
            });
            m
        }
        "histogram-colormapping" => {
            let mut m = model("Histogram, colour mapping and labels");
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
            m
        }
        "scatter-error" => {
            let mut m = model("Scatter with error bars");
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
            m
        }
        _ => return None,
    })
}

#[test]
fn every_catalogue_model_of_the_statistical_series_renders_without_an_error() {
    for id in STATISTICAL_IDS {
        let mut m = catalogue_model(id).unwrap_or_else(|| panic!("{id}"));
        let mut rc = RecordingRenderContext::new();
        m.render(&mut rc, PlotterRect::new(0.0, 0.0, 800.0, 500.0));
        assert!(m.get_last_plot_error().is_none(), "{id}: {:?}", m.get_last_plot_error());
        assert!(rc.calls.len() > 10, "{id}");
    }
    assert!(catalogue_model("nothing").is_none());
}
