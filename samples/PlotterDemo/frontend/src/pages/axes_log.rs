//! Catalogue group `axes-log`: logarithmic axes.

use codebrix_plotter::axes::{AxisCommon, AxisPosition, LinearAxis, LogarithmicAxis};
use codebrix_plotter::series::LineSeries;
use codebrix_plotter::{DataPoint, LineStyle, MarkerType, PlotModel};

use super::{as_in_the_catalogue, GalleryPage, PlotEntry};

/// The page.
pub const PAGE: GalleryPage = GalleryPage {
    slug: "axes-log",
    title: "Logarithmic axes",
    description: "Logarithmic axes: base 10 on one or both axes, and base 2.",
    plots: &[
        PlotEntry { id: "log-y", description: "Logarithmic y axis (base 10) over a linear x axis; y = 10^x.", build: log_y },
        PlotEntry { id: "log-log", description: "Log-log plot with two power laws.", build: log_log },
        PlotEntry { id: "log-base2", description: "Logarithmic axis with base 2; y = 2^x with circle markers.", build: log_base2 },
    ],
};

fn log_axis(position: AxisPosition, title: &str, minor: LineStyle) -> LogarithmicAxis {
    let mut a = LogarithmicAxis::new(position);
    a.title = title.into();
    a.major_gridline_style = LineStyle::Solid;
    a.minor_gridline_style = minor;
    a
}

fn log_y() -> PlotModel {
    let mut m = PlotModel { title: "Logarithmic y axis".into(), ..Default::default() };
    m.axes.push(LinearAxis { axis: AxisCommon { position: AxisPosition::Bottom, title: "x".into(), ..Default::default() }, ..Default::default() });
    m.axes.push(log_axis(AxisPosition::Left, "10^x", LineStyle::Dot));
    m.series.push(LineSeries::from_points((0..=50).map(|i| {
        let x = 0.1 * i as f64;
        DataPoint::new(x, 10f64.powf(x))
    })));
    as_in_the_catalogue(m)
}

fn log_log() -> PlotModel {
    let mut m = PlotModel { title: "Log-log".into(), ..Default::default() };
    m.axes.push(log_axis(AxisPosition::Bottom, "x", LineStyle::Dot));
    m.axes.push(log_axis(AxisPosition::Left, "y", LineStyle::Dot));
    let xs: Vec<f64> = (0..=40).map(|i| 10f64.powf(-1.0 + 0.1 * i as f64)).collect();
    let mut a = LineSeries::from_points(xs.iter().map(|&x| DataPoint::new(x, 5.0 * x.powf(-0.5))));
    a.title = "5 x^-0.5".into();
    let mut b = LineSeries::from_points(xs.iter().map(|&x| DataPoint::new(x, 0.01 * x * x)));
    b.title = "0.01 x^2".into();
    m.series.push(a);
    m.series.push(b);
    as_in_the_catalogue(m)
}

fn log_base2() -> PlotModel {
    let mut m = PlotModel { title: "Base 2".into(), ..Default::default() };
    m.axes.push(LinearAxis::new(AxisPosition::Bottom));
    let mut y = LogarithmicAxis::with_base(AxisPosition::Left, 2.0);
    y.major_gridline_style = LineStyle::Solid;
    m.axes.push(y);
    let mut s = LineSeries::from_points((0..=10).map(|i| DataPoint::new(i as f64, 2f64.powi(i))));
    s.marker_type = MarkerType::Circle;
    m.series.push(s);
    as_in_the_catalogue(m)
}
