//! Catalogue group `axes-linear`: linear axes.

use codebrix_plotter::axes::{AxisCommon, AxisPosition, LinearAxis};
use codebrix_plotter::series::LineSeries;
use codebrix_plotter::{DataPoint, LineStyle, MarkerType, PlotModel, PlotterColor, PlotterColors, PlotterThickness, TitleHorizontalAlignment};

use super::{as_in_the_catalogue, GalleryPage, PlotEntry};

/// The page.
pub const PAGE: GalleryPage = GalleryPage {
    slug: "axes-linear",
    title: "Linear axes",
    description: "Positions, gridlines, reversal, explicit steps, start and end positions, tiers, titles, padding, margins and units.",
    plots: &[
        PlotEntry { id: "linear-basic", description: "Two linear axes with titles and one line y = sin(x); all other settings default.", build: linear_basic },
        PlotEntry { id: "linear-positions", description: "Axes on the Top and the Right only.", build: linear_positions },
        PlotEntry { id: "linear-gridlines", description: "Major and minor gridlines: default colours on x; dashed coloured major and faint solid minor on y.", build: linear_gridlines },
        PlotEntry { id: "linear-reversed", description: "A reversed x axis made with start_position = 1, end_position = 0 (is_reversed is read-only).", build: linear_reversed },
        PlotEntry { id: "linear-explicit-steps", description: "Explicit minimum, maximum, major and minor steps on both axes.", build: linear_explicit_steps },
        PlotEntry { id: "linear-stacked-startend", description: "Two stacked sub-plots: two left axes with start and end positions, one series on each.", build: linear_stacked_startend },
        PlotEntry { id: "linear-tiers", description: "position_tier: two bottom axes (metres, feet) stacked on the same side.", build: linear_tiers },
        PlotEntry { id: "linear-title-subtitle", description: "Title and subtitle centred within the view, with colours and sizes.", build: linear_title_subtitle },
        PlotEntry { id: "linear-padding", description: "Model padding, plot-area border and background, and axis padding fractions.", build: linear_padding },
        PlotEntry { id: "linear-plot-margins", description: "Fixed plot margins instead of automatic margins.", build: linear_plot_margins },
        PlotEntry { id: "linear-units", description: "Axis titles with units (the default title format).", build: linear_units },
    ],
};

fn axis(position: AxisPosition, common: AxisCommon) -> LinearAxis {
    LinearAxis { axis: AxisCommon { position, ..common }, ..Default::default() }
}

fn titled(position: AxisPosition, title: &str) -> LinearAxis {
    axis(position, AxisCommon { title: title.into(), ..Default::default() })
}

fn points(range: std::ops::RangeInclusive<i32>, f: impl Fn(i32) -> (f64, f64)) -> Vec<DataPoint> {
    range.map(|i| {
        let (x, y) = f(i);
        DataPoint::new(x, y)
    }).collect()
}

/// The model linear-basic.
pub fn linear_basic() -> PlotModel {
    let mut m = PlotModel { title: "Linear axes".into(), ..Default::default() };
    m.axes.push(titled(AxisPosition::Bottom, "x"));
    m.axes.push(titled(AxisPosition::Left, "y"));
    let mut s = LineSeries::from_points(points(0..=100, |i| (0.1 * i as f64, (0.1 * i as f64).sin())));
    s.title = "sin(x)".into();
    m.series.push(s);
    as_in_the_catalogue(m)
}

fn linear_positions() -> PlotModel {
    let mut m = PlotModel { title: "Axes on top and right".into(), ..Default::default() };
    m.axes.push(titled(AxisPosition::Top, "Top axis"));
    m.axes.push(titled(AxisPosition::Right, "Right axis"));
    m.series.push(LineSeries::from_points(points(0..=100, |i| {
        let x = -5.0 + 0.1 * i as f64;
        (x, x.cos())
    })));
    as_in_the_catalogue(m)
}

fn linear_gridlines() -> PlotModel {
    let mut m = PlotModel { title: "Gridlines".into(), ..Default::default() };
    m.axes.push(axis(AxisPosition::Bottom, AxisCommon { major_gridline_style: LineStyle::Solid, minor_gridline_style: LineStyle::Dot, ..Default::default() }));
    m.axes.push(axis(
        AxisPosition::Left,
        AxisCommon {
            major_gridline_style: LineStyle::Dash,
            major_gridline_color: PlotterColors::STEEL_BLUE,
            major_gridline_thickness: 1.5,
            minor_gridline_style: LineStyle::Solid,
            minor_gridline_color: PlotterColor::from_argb(40, 0, 0, 0),
            ..Default::default()
        },
    ));
    m.series.push(LineSeries::from_points(points(0..=40, |i| {
        let x = 0.25 * i as f64;
        (x, x * x / 10.0)
    })));
    as_in_the_catalogue(m)
}

fn linear_reversed() -> PlotModel {
    let mut m = PlotModel { title: "Reversed x axis".into(), subtitle: "StartPosition=1, EndPosition=0".into(), ..Default::default() };
    m.axes.push(axis(AxisPosition::Bottom, AxisCommon { start_position: 1.0, end_position: 0.0, title: "x (reversed)".into(), major_gridline_style: LineStyle::Solid, ..Default::default() }));
    m.axes.push(axis(AxisPosition::Left, AxisCommon { major_gridline_style: LineStyle::Solid, ..Default::default() }));
    let mut s = LineSeries::from_points(points(0..=20, |i| {
        let x = 0.5 * i as f64;
        (x, (-0.3 * x).exp())
    }));
    s.marker_type = MarkerType::Circle;
    m.series.push(s);
    as_in_the_catalogue(m)
}

fn linear_explicit_steps() -> PlotModel {
    let mut m = PlotModel { title: "Explicit range and steps".into(), ..Default::default() };
    m.axes.push(axis(
        AxisPosition::Bottom,
        AxisCommon { minimum: 0.0, maximum: 10.0, major_step: 2.0, minor_step: 0.5, major_gridline_style: LineStyle::Solid, minor_gridline_style: LineStyle::Dot, ..Default::default() },
    ));
    m.axes.push(axis(AxisPosition::Left, AxisCommon { minimum: -1.5, maximum: 1.5, major_step: 0.5, minor_step: 0.1, major_gridline_style: LineStyle::Solid, ..Default::default() }));
    m.series.push(LineSeries::from_points(points(0..=200, |i| {
        let x = 0.05 * i as f64;
        (x, x.sin())
    })));
    as_in_the_catalogue(m)
}

fn linear_stacked_startend() -> PlotModel {
    let mut m = PlotModel { title: "Stacked sub-plots".into(), subtitle: "StartPosition / EndPosition".into(), ..Default::default() };
    m.axes.push(axis(AxisPosition::Bottom, AxisCommon { key: "x".into(), title: "x".into(), ..Default::default() }));
    m.axes.push(axis(AxisPosition::Left, AxisCommon { key: "upper".into(), start_position: 0.55, end_position: 1.0, title: "Upper".into(), major_gridline_style: LineStyle::Solid, ..Default::default() }));
    m.axes.push(axis(AxisPosition::Left, AxisCommon { key: "lower".into(), start_position: 0.0, end_position: 0.45, title: "Lower".into(), major_gridline_style: LineStyle::Solid, ..Default::default() }));
    for (title, key, f) in [("sin", "upper", f64::sin as fn(f64) -> f64), ("cos", "lower", f64::cos)] {
        let mut s = LineSeries::from_points(points(0..=100, |i| (0.1 * i as f64, f(0.1 * i as f64))));
        s.title = title.into();
        s.x_axis_key = "x".into();
        s.y_axis_key = key.into();
        m.series.push(s);
    }
    as_in_the_catalogue(m)
}

fn linear_tiers() -> PlotModel {
    let mut m = PlotModel { title: "Axis tiers".into(), ..Default::default() };
    m.axes.push(axis(AxisPosition::Bottom, AxisCommon { key: "m".into(), position_tier: 0, minimum: 0.0, maximum: 10.0, title: "Distance".into(), unit: "m".into(), ..Default::default() }));
    m.axes.push(axis(AxisPosition::Bottom, AxisCommon { key: "ft".into(), position_tier: 1, minimum: 0.0, maximum: 32.808398950131235, title: "Distance".into(), unit: "ft".into(), ..Default::default() }));
    m.axes.push(axis(AxisPosition::Left, AxisCommon { key: "h".into(), title: "Height".into(), unit: "m".into(), ..Default::default() }));
    let mut s = LineSeries::from_points(points(0..=50, |i| {
        let x = 0.2 * i as f64;
        (x, x * (10.0 - x) / 2.0)
    }));
    s.x_axis_key = "m".into();
    s.y_axis_key = "h".into();
    m.series.push(s);
    as_in_the_catalogue(m)
}

fn linear_title_subtitle() -> PlotModel {
    let mut m = PlotModel {
        title: "A title centred within the view".into(),
        subtitle: "and a grey subtitle".into(),
        title_horizontal_alignment: TitleHorizontalAlignment::CenteredWithinView,
        title_color: PlotterColors::DARK_BLUE,
        title_font_size: 20.0,
        subtitle_color: PlotterColors::GRAY,
        subtitle_font_size: 14.0,
        ..Default::default()
    };
    m.axes.push(LinearAxis::new(AxisPosition::Bottom));
    m.axes.push(titled(AxisPosition::Left, "A long left axis title"));
    m.series.push(LineSeries::from_points([(0.0, 1.0), (1.0, 4.0), (2.0, 2.0), (3.0, 5.0), (4.0, 3.0)].map(|(x, y)| DataPoint::new(x, y))));
    as_in_the_catalogue(m)
}

fn linear_padding() -> PlotModel {
    let mut m = PlotModel {
        title: "Padding and plot area".into(),
        padding: PlotterThickness::new(40.0, 20.0, 40.0, 20.0),
        plot_area_border_thickness: PlotterThickness::uniform(2.0),
        plot_area_border_color: PlotterColors::DARK_GRAY,
        plot_area_background: PlotterColor::from_rgb(250, 245, 230),
        ..Default::default()
    };
    m.axes.push(axis(AxisPosition::Bottom, AxisCommon { minimum_padding: 0.1, maximum_padding: 0.1, ..Default::default() }));
    m.axes.push(axis(AxisPosition::Left, AxisCommon { minimum_padding: 0.1, maximum_padding: 0.1, ..Default::default() }));
    let mut s = LineSeries::from_points([(0.0, 0.0), (1.0, 2.0), (2.0, 1.0), (3.0, 3.0), (4.0, 2.0), (5.0, 4.0)].map(|(x, y)| DataPoint::new(x, y)));
    s.marker_type = MarkerType::Square;
    m.series.push(s);
    as_in_the_catalogue(m)
}

fn linear_plot_margins() -> PlotModel {
    let mut m = PlotModel { title: "Fixed plot margins".into(), plot_margins: PlotterThickness::new(100.0, 40.0, 60.0, 80.0), ..Default::default() };
    m.axes.push(titled(AxisPosition::Bottom, "x"));
    m.axes.push(titled(AxisPosition::Left, "y"));
    m.series.push(LineSeries::from_points(points(0..=100, |i| {
        let x = 0.1 * i as f64;
        (x, 0.5 * x + (2.0 * x).sin())
    })));
    as_in_the_catalogue(m)
}

fn linear_units() -> PlotModel {
    let mut m = PlotModel { title: "Axis units".into(), ..Default::default() };
    m.axes.push(axis(AxisPosition::Bottom, AxisCommon { title: "Time".into(), unit: "s".into(), ..Default::default() }));
    m.axes.push(axis(AxisPosition::Left, AxisCommon { title: "Speed".into(), unit: "m/s".into(), ..Default::default() }));
    m.series.push(LineSeries::from_points(points(0..=60, |i| (i as f64, 30.0 * (1.0 - (-(i as f64) / 15.0).exp())))));
    as_in_the_catalogue(m)
}
