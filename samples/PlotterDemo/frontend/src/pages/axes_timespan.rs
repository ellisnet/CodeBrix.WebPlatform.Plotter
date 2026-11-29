//! Catalogue group `axes-timespan`: time span axes. A span's data value is `TimeSpanAxis::to_double(span)` (total
//! seconds).

use codebrix_plotter::axes::{AxisPosition, LinearAxis, TimeSpanAxis};
use codebrix_plotter::series::LineSeries;
use codebrix_plotter::{DataPoint, LineStyle, PlotModel};
use time::Duration;

use super::{as_in_the_catalogue, GalleryPage, PlotEntry};

/// The page.
pub const PAGE: GalleryPage = GalleryPage {
    slug: "axes-timespan",
    title: "Time span axes",
    description: "Time span axes: an explicit string format and the default one.",
    plots: &[
        PlotEntry { id: "timespan-format", description: "Two hours of elapsed time in seconds; string format \"h:mm\".", build: timespan_format },
        PlotEntry { id: "timespan-default", description: "90 seconds of data with the time span axis' default string format.", build: timespan_default },
    ],
};

fn timespan_format() -> PlotModel {
    let mut m = PlotModel { title: "Time span axis".into(), subtitle: "StringFormat h:mm".into(), ..Default::default() };
    let mut x = TimeSpanAxis::new(AxisPosition::Bottom);
    x.title = "Elapsed".into();
    x.string_format = "h:mm".into();
    x.major_gridline_style = LineStyle::Solid;
    m.axes.push(x);
    m.axes.push(LinearAxis::new(AxisPosition::Left));
    m.series.push(LineSeries::from_points((0..=120).map(|i| DataPoint::new(TimeSpanAxis::to_double(Duration::minutes(i)), (i as f64 / 10.0).sin()))));
    as_in_the_catalogue(m)
}

fn timespan_default() -> PlotModel {
    let mut m = PlotModel { title: "Time span axis (default format)".into(), ..Default::default() };
    m.axes.push(TimeSpanAxis::new(AxisPosition::Bottom));
    m.axes.push(LinearAxis::new(AxisPosition::Left));
    m.series.push(LineSeries::from_points((0..=90).map(|i| DataPoint::new(TimeSpanAxis::to_double(Duration::seconds(i)), (-(i as f64) / 40.0).exp() * (i as f64 / 4.0).cos()))));
    as_in_the_catalogue(m)
}
