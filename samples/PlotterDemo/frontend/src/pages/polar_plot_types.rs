//! Catalogue group `polar-and-plot-types`: polar plots (angle and magnitude axes, their full-plot-area variants) and
//! the plot types XY and Cartesian. A polar point is `DataPoint(x = magnitude, y = angle)`; the magnitude axis is
//! the series' x axis.

use std::f64::consts::PI;

use codebrix_plotter::axes::{AngleAxis, AngleAxisFullPlotArea, AxisPosition, LinearAxis, MagnitudeAxis, MagnitudeAxisFullPlotArea};
use codebrix_plotter::series::{FunctionSeries, LineSeries, ScatterPoint, ScatterSeries};
use codebrix_plotter::{DataPoint, LineStyle, MarkerType, PlotModel, PlotType, PlotterThickness};

use super::{as_in_the_catalogue, GalleryPage, Lcg, PlotEntry};

/// The page.
pub const PAGE: GalleryPage = GalleryPage {
    slug: "polar-and-plot-types",
    title: "Polar plots, plot types",
    description: "Polar plots (whole circle, half circle, radians with fractions of pi, the full-plot-area axes, a shifted centre) and the plot types Cartesian and XY.",
    plots: &[
        PlotEntry { id: "polar-basic", description: "Polar plot: angle axis 0..360 degrees, magnitude axis, a spiral and a four-leaf rose.", build: polar_basic },
        PlotEntry { id: "polar-half", description: "Polar plot over half a circle: StartAngle=0, EndAngle=180, angle range 0..180, scatter points.", build: polar_half },
        PlotEntry { id: "polar-radians", description: "Polar plot in radians with labels as fractions of pi (FormatAsFractions) and an Archimedean spiral.", build: polar_radians },
        PlotEntry { id: "polar-fullplotarea", description: "AngleAxisFullPlotArea + MagnitudeAxisFullPlotArea: the polar plot fills the whole plot area.", build: polar_fullplotarea },
        PlotEntry { id: "polar-fullplotarea-shifted", description: "As polar-fullplotarea with the centre shifted: MidshiftH=-0.6, MidshiftV=0.6.", build: polar_fullplotarea_shifted },
        PlotEntry { id: "plottype-cartesian", description: "PlotType=Cartesian: equal scales on both axes, so the circle stays round.", build: plottype_cartesian },
        PlotEntry { id: "plottype-xy", description: "The same circle and square with the default PlotType=XY (the circle stretches).", build: plottype_xy },
    ],
};

/// A polar model with a title and a plot-area border thickness.
fn polar(title: &str, border: f64) -> PlotModel {
    PlotModel { title: title.into(), plot_type: PlotType::Polar, plot_area_border_thickness: PlotterThickness::uniform(border), ..Default::default() }
}

/// `r = amplitude * |cos(k * theta)|` for theta = 0..=360 degrees.
fn rose(amplitude: f64, k: f64) -> LineSeries {
    let mut s = LineSeries::from_points((0..=360).map(|i| DataPoint::new(amplitude * (k * i as f64 * PI / 180.0).cos().abs(), i as f64)));
    s.title = "rose".into();
    s
}

fn polar_basic() -> PlotModel {
    let mut m = polar("Polar", 0.0);
    let mut a = AngleAxis::with_range(0.0, 360.0, 0.0, 360.0, 30.0);
    a.minor_step = 10.0;
    a.major_gridline_style = LineStyle::Solid;
    a.minor_gridline_style = LineStyle::Dot;
    m.axes.push(a);
    let mut r = MagnitudeAxis::with_range(0.0, f64::NAN);
    r.major_gridline_style = LineStyle::Solid;
    r.minor_gridline_style = LineStyle::Dot;
    m.axes.push(r);
    let mut spiral = LineSeries::from_points((0..=360).map(|i| DataPoint::new(i as f64 / 90.0, i as f64)));
    spiral.title = "spiral".into();
    m.series.push(spiral);
    m.series.push(rose(3.0, 2.0));
    as_in_the_catalogue(m)
}

fn polar_half() -> PlotModel {
    let mut m = polar("Half polar", 0.0);
    let mut a = AngleAxis::with_range(0.0, 180.0, 0.0, 180.0, 30.0);
    a.minor_step = 10.0;
    a.major_gridline_style = LineStyle::Solid;
    m.axes.push(a);
    let mut r = MagnitudeAxis::with_range(0.0, 10.0);
    r.major_gridline_style = LineStyle::Solid;
    m.axes.push(r);
    let mut rng = Lcg(81);
    let mut s = ScatterSeries::from_points((0..40).map(|_| {
        let r = 10.0 * rng.u();
        let theta = 180.0 * rng.u();
        ScatterPoint::new(r, theta)
    }));
    s.marker_type = MarkerType::Circle;
    s.marker_size = 4.0;
    m.series.push(s);
    as_in_the_catalogue(m)
}

fn polar_radians() -> PlotModel {
    let mut m = polar("Polar, radians", 0.0);
    let mut a = AngleAxis::with_range(0.0, 2.0 * PI, 0.0, 360.0, PI / 4.0);
    a.minor_step = PI / 16.0;
    a.major_gridline_style = LineStyle::Solid;
    a.minor_gridline_style = LineStyle::Dot;
    a.format_as_fractions = true;
    a.fraction_unit = PI;
    a.fraction_unit_symbol = "π".into();
    m.axes.push(a);
    let mut r = MagnitudeAxis::new();
    r.major_gridline_style = LineStyle::Solid;
    r.minor_gridline_style = LineStyle::Dot;
    m.axes.push(r);
    // FunctionSeries(fx = t -> t, fy = t -> t, t0 = 0, t1 = 6*pi, dt = 0.01): r = t, angle = t (no title).
    m.series.push(FunctionSeries::parametric(|t| t, |t| t, 0.0, 6.0 * PI, 0.01, ""));
    as_in_the_catalogue(m)
}

fn full(title: &str, shifted: bool) -> PlotModel {
    let mut m = polar(title, 1.0);
    let mut a = AngleAxisFullPlotArea::with_range(0.0, 360.0, 0.0, 360.0, 45.0);
    a.minor_step = 15.0;
    a.major_gridline_style = LineStyle::Solid;
    a.minor_gridline_style = LineStyle::Dot;
    m.axes.push(a);
    let mut r = MagnitudeAxisFullPlotArea::with_range(0.0, 5.0);
    r.major_gridline_style = LineStyle::Solid;
    if shifted {
        r.midshift_h = -0.6;
        r.midshift_v = 0.6;
    }
    m.axes.push(r);
    m.series.push(rose(5.0, 3.0));
    as_in_the_catalogue(m)
}

fn polar_fullplotarea() -> PlotModel {
    full("Polar, full plot area", false)
}

fn polar_fullplotarea_shifted() -> PlotModel {
    full("Polar, full plot area, shifted centre", true)
}

/// A circle and a square over two linear axes with dotted gridlines, in a plot of the given type.
fn shapes(title: &str, plot_type: PlotType) -> PlotModel {
    let mut m = PlotModel { title: title.into(), plot_type, ..Default::default() };
    for position in [AxisPosition::Bottom, AxisPosition::Left] {
        let mut a = LinearAxis::new(position);
        a.major_gridline_style = LineStyle::Dot;
        m.axes.push(a);
    }
    let mut circle = LineSeries::from_points((0..=100).map(|i| {
        let a = 2.0 * PI * i as f64 / 100.0;
        DataPoint::new(a.cos(), a.sin())
    }));
    circle.title = "circle".into();
    m.series.push(circle);
    let mut square = LineSeries::from_points(super::pts([(-0.5, -0.5), (0.5, -0.5), (0.5, 0.5), (-0.5, 0.5), (-0.5, -0.5)]));
    square.title = "square".into();
    m.series.push(square);
    as_in_the_catalogue(m)
}

fn plottype_cartesian() -> PlotModel {
    shapes("Cartesian (equal scales)", PlotType::Cartesian)
}

fn plottype_xy() -> PlotModel {
    shapes("XY (independent scales)", PlotType::XY)
}
