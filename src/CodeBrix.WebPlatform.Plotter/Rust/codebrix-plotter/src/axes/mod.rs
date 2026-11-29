//! Axes (C# namespace `CodeBrix.Plotter.Axes`): the [`Axis`] trait every axis type implements,
//! the shared [`AxisCommon`] members, [`LinearAxis`], the axis enumerations and
//! [`AxisUtilities`].
//!
//! AN AXIS OF YOUR OWN implements [`Axis`] over an [`AxisCommon`] and overrides what differs
//! (here only the label text; every other member keeps the linear behaviour):
//!
//! ```
//! use std::any::Any;
//! use codebrix_plotter::axes::{Axis, AxisCommon, AxisPosition, LinearAxis};
//! use codebrix_plotter::rendering::RecordingRenderContext;
//! use codebrix_plotter::series::LineSeries;
//! use codebrix_plotter::{DataPoint, PlotModel, PlotterRect};
//!
//! struct DegreesAxis { axis: AxisCommon }
//!
//! impl Axis for DegreesAxis {
//!     fn common(&self) -> &AxisCommon { &self.axis }
//!     fn common_mut(&mut self) -> &mut AxisCommon { &mut self.axis }
//!     fn as_any(&self) -> &dyn Any { self }
//!     fn as_any_mut(&mut self) -> &mut dyn Any { self }
//!     fn format_value(&self, x: f64) -> String { format!("{x}°") }
//! }
//!
//! let mut model = PlotModel::new();
//! model.axes.push(LinearAxis::new(AxisPosition::Bottom));
//! model.axes.push(DegreesAxis { axis: AxisCommon::at(AxisPosition::Left) });
//! model.series.push(LineSeries::from_points([DataPoint::new(0.0, 0.0), DataPoint::new(1.0, 90.0)]));
//! model.update(true);
//! let mut rc = RecordingRenderContext::new();
//! model.render(&mut rc, PlotterRect::new(0.0, 0.0, 400.0, 300.0));
//! assert!(rc.texts().contains(&"0°") && rc.texts().contains(&"80°"));
//! ```
//!
//! Every axis type is a file here implementing [`Axis`] over an `AxisCommon` (the polar axes in
//! `polar/`). The colour axes
//! [`LinearColorAxis`], [`LogarithmicColorAxis`], [`CategoryColorAxis`] and [`RangeColorAxis`]
//! implement [`ColorAxis`].

mod axis;
mod axis_common;
mod axis_enums;
mod axis_measure;
mod axis_range;
mod axis_render;
mod axis_ticks;
mod axis_transform;
mod category_axis;
pub mod defaults;
mod category_color_axis;
mod color_axis;
mod color_axis_bar;
mod date_time_axis;
mod date_time_intervals;
mod linear_axis;
mod linear_color_axis;
mod log_ticks;
mod super_exponential;
mod logarithmic_axis;
mod logarithmic_color_axis;
mod polar;
mod range_color_axis;
mod time_span_axis;

pub use axis::Axis;
pub use axis_common::{AxisCommon, AxisComputed, FilterFunction, LabelFormatter};
pub use axis_enums::{AxisChangeTypes, AxisLayer, AxisPosition, AxisRenderPass, TickStyle};
pub use axis_ticks::{AxisUtilities, MAX_TICKS};
pub use category_axis::{CategoryAxis, CategoryAxisComputed};
pub use category_color_axis::CategoryColorAxis;
pub use color_axis::{find_color_axis, ColorAxis};
pub use date_time_axis::{DateTimeAxis, DateTimeAxisComputed, DateTimeIntervalType};
pub use linear_axis::LinearAxis;
pub use linear_color_axis::{LinearColorAxis, LinearColorAxisComputed};
pub use logarithmic_axis::{LogarithmicAxis, LOWEST_VALID_ROUNDTRIP_VALUE};
pub use logarithmic_color_axis::{LogarithmicColorAxis, LogarithmicColorAxisComputed};
pub use polar::{AngleAxis, AngleAxisFullPlotArea, MagnitudeAxis, MagnitudeAxisComputed, MagnitudeAxisFullPlotArea, PolarAxisKind, PolarFrame};
pub use range_color_axis::{ColorRange, RangeColorAxis};
pub use time_span_axis::TimeSpanAxis;
pub use crate::utilities::CalendarWeekRule;

#[cfg(test)]
mod tests_catalogue_axes;
#[cfg(test)]
mod tests_catalogue_extras;
#[cfg(test)]
mod tests_color_axis;
#[cfg(test)]
mod tests_color_axes_grid;
#[cfg(test)]
mod tests_custom_axis;
#[cfg(test)]
mod tests_custom_axis_domain;
#[cfg(test)]
mod tests_date_time;
#[cfg(test)]
mod tests_extras_support;
#[cfg(test)]
mod tests_log;
#[cfg(test)]
mod tests_observed_axes;
#[cfg(test)]
mod tests_observed_extras;
#[cfg(test)]
mod tests_observed_extras_data;
#[cfg(test)]
mod tests_range;
#[cfg(test)]
mod tests_robustness;
#[cfg(test)]
mod tests_ticks;
#[cfg(test)]
mod tests_time_fast_path;
#[cfg(test)]
mod tests_time_span;
#[cfg(test)]
mod tests_transform;
