//! The polar axes (C# `AngleAxis`, `AngleAxisFullPlotArea`, `MagnitudeAxis`,
//! `MagnitudeAxisFullPlotArea`): a polar plot is a model with [`PlotType::Polar`](crate::PlotType)
//! and one angle and one magnitude axis (the model creates both when it has neither).
//!
//! THE DATA: a polar point is `DataPoint(x = magnitude, y = angle)` (as in .NET). The magnitude
//! axis is the series' x axis, the angle axis its y axis, and the magnitude axis' transform
//! answers the polar screen point, so every series that draws through
//! [`transform_xy`](crate::axes::Axis::transform_point) - lines, areas, scatter points and the
//! rest of the point family - draws in a polar plot unchanged.
//!
//! ```
//! use codebrix_plotter::axes::{AngleAxis, MagnitudeAxis};
//! use codebrix_plotter::rendering::RecordingRenderContext;
//! use codebrix_plotter::series::LineSeries;
//! use codebrix_plotter::{DataPoint, LineStyle, PlotModel, PlotType, PlotterRect};
//!
//! let mut model = PlotModel { plot_type: PlotType::Polar, ..Default::default() };
//! let mut angle = AngleAxis::new();
//! angle.minimum = 0.0;
//! angle.maximum = 360.0;
//! angle.major_step = 30.0;
//! model.axes.push(angle);
//! model.axes.push(MagnitudeAxis::new());
//! model.series.push(LineSeries::from_points((0..=360).map(|i| DataPoint::new(i as f64 / 90.0, i as f64))));
//! model.update(true);
//! let mut rc = RecordingRenderContext::new();
//! model.render(&mut rc, PlotterRect::new(0.0, 0.0, 400.0, 300.0));
//! assert!(model.get_last_plot_error().is_none());
//! assert!(rc.texts().contains(&"330")); // the angle labels round the circle
//! # let _ = LineStyle::Solid;
//! ```
//!
//! THE TRANSFORMS (observed in the .NET library): the angle axis maps its range
//! onto `start_angle..end_angle` degrees (counter-clockwise, 0 to the right): `angle = (value -
//! offset) * scale` with `scale = (end - start) / (maximum - minimum)`; the magnitude axis maps
//! its range onto `0..radius` from the centre (`radius` half the smaller side of the plot
//! area): `r = (value - minimum) * scale`. A full-plot-area magnitude axis keeps that scale,
//! moves the centre by `midshift_h` / `midshift_v` (fractions of the plot area, -0.5..0.5) and
//! draws its rings and labels out to the farthest corner of the plot area.

mod angle_axis;
mod magnitude_axis;
mod polar_render;

pub use angle_axis::{AngleAxis, AngleAxisFullPlotArea};
pub use magnitude_axis::{MagnitudeAxis, MagnitudeAxisComputed, MagnitudeAxisFullPlotArea};

use crate::{PlotterRect, ScreenPoint};

/// The part an axis plays in a polar plot (see [`crate::axes::Axis::polar_axis_kind`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PolarAxisKind {
    /// The angular axis (C# `AngleAxis`): the series' y axis.
    Angle,
    /// The radial axis (C# `MagnitudeAxis`): the series' x axis.
    Magnitude,
}

/// Where a magnitude axis put the polar plot at the last layout (see
/// [`crate::axes::Axis::polar_frame`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PolarFrame {
    /// The centre (C# `MagnitudeAxis.MidPoint`).
    pub mid_point: ScreenPoint,
    /// The screen radius of the magnitude axis' actual maximum.
    pub radius: f64,
    /// The plot area the frame was laid out in.
    pub plot_area: PlotterRect,
    /// True for a full-plot-area magnitude axis (its rings reach the plot area's corners).
    pub full_plot_area: bool,
}

#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_catalogue_polar;
#[cfg(test)]
mod tests_observed_polar;
#[cfg(test)]
mod tests_observed_polar_data;
