//! Catalogue group `showcases`: three complete plots - a year of temperatures, a Bode plot and monthly sales.

use std::f64::consts::PI;

use codebrix_plotter::annotations::{ArrowAnnotation, LineAnnotation};
use codebrix_plotter::axes::{AxisPosition, CategoryAxis, DateTimeAxis, DateTimeIntervalType, LinearAxis, LogarithmicAxis};
use codebrix_plotter::legends::{Legend, LegendOrientation, LegendPlacement, LegendPosition};
use codebrix_plotter::series::{AreaSeries, BarSeries, LabelPlacement, LineSeries, SeriesCommon};
use codebrix_plotter::{DataPoint, HorizontalAlignment, LineStyle, MarkerType, PlotModel, PlotterColor, PlotterColors};
use time::{Date, Duration, Month, PrimitiveDateTime, Time};

use super::{as_in_the_catalogue, GalleryPage, Lcg, PlotEntry};

/// The page.
pub const PAGE: GalleryPage = GalleryPage {
    slug: "showcases",
    title: "Showcases",
    description: "Three complete plots: daily temperatures over a year, a Bode plot in two panes, and monthly sales.",
    plots: &[
        PlotEntry { id: "showcase-temperature", description: "A year of daily temperatures: min/max band (area), mean line, freezing line annotation, month axis.", build: showcase_temperature },
        PlotEntry { id: "showcase-bode", description: "A Bode plot of a first-order low-pass (fc = 1 kHz): log frequency, magnitude and phase panes, annotations.", build: showcase_bode },
        PlotEntry { id: "showcase-sales", description: "Monthly sales columns with labels, a target line on the category axis, an arrow and a legend below.", build: showcase_sales },
    ],
};

fn showcase_temperature() -> PlotModel {
    let mut m = PlotModel { title: "Daily temperature 2025".into(), subtitle: "synthetic data".into(), ..Default::default() };
    let mut x = DateTimeAxis::with_interval(AxisPosition::Bottom, DateTimeIntervalType::Months, "MMM");
    x.major_gridline_style = LineStyle::Dot;
    m.axes.push(x);
    let mut y = LinearAxis::new(AxisPosition::Left);
    y.title = "Temperature".into();
    y.unit = "°C".into();
    y.major_gridline_style = LineStyle::Dot;
    m.axes.push(y);
    let first = PrimitiveDateTime::new(Date::from_calendar_date(2025, Month::January, 1).unwrap_or(Date::MIN), Time::MIDNIGHT);
    let mut rng = Lcg(91);
    let mut band = AreaSeries { series: SeriesCommon { title: "min / max".into(), ..Default::default() }, ..Default::default() };
    band.color = PlotterColors::DARK_ORANGE;
    band.color2 = PlotterColors::DARK_ORANGE;
    band.stroke_thickness = 0.5;
    band.fill = PlotterColor::from_argb(60, 255, 140, 0);
    let mut mean = LineSeries { series: SeriesCommon { title: "mean".into(), ..Default::default() }, ..Default::default() };
    mean.color = PlotterColors::DARK_RED;
    mean.stroke_thickness = 2.0;
    for d in 0..365 {
        let t = DateTimeAxis::to_double(first + Duration::days(d));
        let mu = 10.0 - 8.0 * (2.0 * PI * (d as f64 - 15.0) / 365.0).cos();
        // lo is drawn before hi.
        let lo = mu - 4.0 - 1.5 * rng.u();
        let hi = mu + 4.0 + 1.5 * rng.u();
        band.points.push(DataPoint::new(t, hi));
        band.points2.push(DataPoint::new(t, lo));
        mean.points.push(DataPoint::new(t, mu));
    }
    m.series.push(band);
    m.series.push(mean);
    let mut freezing = LineAnnotation::horizontal(0.0);
    freezing.color = PlotterColors::BLUE;
    freezing.line_style = LineStyle::Dash;
    freezing.text = "freezing".into();
    m.annotations.push(freezing);
    m.legends.push(Legend::new(LegendPosition::TopLeft, LegendPlacement::Inside));
    as_in_the_catalogue(m)
}

fn showcase_bode() -> PlotModel {
    let mut m = PlotModel { title: "Bode plot".into(), subtitle: "first-order low-pass, fc = 1 kHz".into(), ..Default::default() };
    let mut f = LogarithmicAxis::new(AxisPosition::Bottom);
    f.key = "f".into();
    f.title = "Frequency".into();
    f.unit = "Hz".into();
    f.major_gridline_style = LineStyle::Solid;
    f.minor_gridline_style = LineStyle::Dot;
    m.axes.push(f);
    let mut mag = LinearAxis::new(AxisPosition::Left);
    mag.key = "mag".into();
    mag.start_position = 0.52;
    mag.end_position = 1.0;
    mag.title = "Magnitude".into();
    mag.unit = "dB".into();
    mag.major_gridline_style = LineStyle::Solid;
    m.axes.push(mag);
    let mut phase = LinearAxis::new(AxisPosition::Left);
    phase.key = "phase".into();
    phase.start_position = 0.0;
    phase.end_position = 0.48;
    phase.title = "Phase".into();
    phase.unit = "°".into();
    phase.major_gridline_style = LineStyle::Solid;
    phase.minimum = -90.0;
    phase.maximum = 0.0;
    phase.major_step = 30.0;
    m.axes.push(phase);
    let series = |title: &str, y: &str, color: PlotterColor| {
        let mut s = LineSeries { series: SeriesCommon { title: title.into(), x_axis_key: "f".into(), y_axis_key: y.into(), ..Default::default() }, ..Default::default() };
        s.color = color;
        s.stroke_thickness = 2.0;
        s
    };
    let mut magnitude = series("magnitude", "mag", PlotterColors::STEEL_BLUE);
    let mut angle = series("phase", "phase", PlotterColors::INDIAN_RED);
    for i in 0..=200 {
        let f = 10f64.powf(5.0 * i as f64 / 200.0);
        let r = f / 1000.0;
        magnitude.points.push(DataPoint::new(f, -10.0 * (1.0 + r * r).log10()));
        angle.points.push(DataPoint::new(f, -r.atan() * 180.0 / PI));
    }
    m.series.push(magnitude);
    m.series.push(angle);
    let keyed = |mut a: LineAnnotation, y: &str, text: &str| {
        a.x_axis_key = "f".into();
        a.y_axis_key = y.into();
        a.color = PlotterColors::GRAY;
        a.line_style = LineStyle::Dash;
        a.text = text.into();
        a
    };
    m.annotations.push(keyed(LineAnnotation::horizontal(-3.0), "mag", "-3 dB"));
    m.annotations.push(keyed(LineAnnotation::vertical(1000.0), "mag", "fc"));
    m.annotations.push(keyed(LineAnnotation::vertical(1000.0), "phase", ""));
    as_in_the_catalogue(m)
}

fn showcase_sales() -> PlotModel {
    let mut m = PlotModel { title: "Sales 2025".into(), ..Default::default() };
    let mut months = CategoryAxis::with_labels(AxisPosition::Bottom, ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"]);
    months.key = "m".into();
    m.axes.push(months);
    let mut v = LinearAxis::new(AxisPosition::Left);
    v.key = "v".into();
    v.minimum = 0.0;
    v.maximum = 100.0;
    v.major_gridline_style = LineStyle::Dot;
    v.title = "Units".into();
    v.unit = "k".into();
    m.axes.push(v);
    m.series.push(BarSeries {
        series: SeriesCommon { title: "sales".into(), x_axis_key: "v".into(), y_axis_key: "m".into(), ..BarSeries::default().series },
        fill_color: PlotterColors::STEEL_BLUE,
        label_format_string: "{0}".into(),
        label_placement: LabelPlacement::Inside,
        label_color: PlotterColors::WHITE,
        ..BarSeries::from_values([42.0, 38.0, 51.0, 47.0, 55.0, 61.0, 58.0, 64.0, 59.0, 66.0, 72.0, 80.0])
    });
    let mut target = LineSeries::from_points((0..12).map(|i| DataPoint::new(i as f64, 45.0 + 3.0 * i as f64)));
    target.title = "target".into();
    target.x_axis_key = "m".into();
    target.y_axis_key = "v".into();
    target.color = PlotterColors::DARK_ORANGE;
    target.stroke_thickness = 2.0;
    target.line_style = LineStyle::Dash;
    target.marker_type = MarkerType::Diamond;
    target.marker_size = 4.0;
    target.marker_fill = PlotterColors::DARK_ORANGE;
    m.series.push(target);
    let mut arrow = ArrowAnnotation::new(DataPoint::new(8.2, 93.0), DataPoint::new(10.7, 82.0));
    arrow.x_axis_key = "m".into();
    arrow.y_axis_key = "v".into();
    arrow.color = PlotterColors::BLACK;
    arrow.text = "best month".into();
    arrow.text_position = DataPoint::new(8.2, 93.0);
    arrow.text_horizontal_alignment = HorizontalAlignment::Right;
    m.annotations.push(arrow);
    let mut legend = Legend::new(LegendPosition::BottomCenter, LegendPlacement::Outside);
    legend.legend_orientation = LegendOrientation::Horizontal;
    m.legends.push(legend);
    as_in_the_catalogue(m)
}
