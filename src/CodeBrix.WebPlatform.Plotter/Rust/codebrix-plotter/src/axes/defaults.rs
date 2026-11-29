//! The default axis behaviour as free functions, for an axis type of your own (C#: the base
//! class' virtual members an override calls with `base.`): every default body of the [`Axis`]
//! trait is here, so an override can do its own part and reuse the rest - a non-linear axis
//! computes its own scale after [`update_transform`] placed it, then draws through [`render`]
//! with ITS transform, labels and title. The functions below that take an [`AxisCommon`] are the
//! LINEAR arithmetic; the trait's own default `pan` / `zoom` / `reset` bodies use it for an axis
//! whose transform is the linear default and otherwise go through the axis' own transform - an
//! axis of your own that overrides `transform`, `inverse_transform` and `update_transform` need
//! not override them. Those default pan and zoom bodies stop at the edge of what the axis can
//! show: an end never moves to a value its `is_valid_value` refuses, or that its own `transform`
//! does not place back where it was asked for (so a transform defined beyond its domain - below 0
//! for the square root below - is safe either way).
//!
//! ```
//! use std::any::Any;
//! use codebrix_plotter::axes::{defaults, Axis, AxisCommon, AxisPosition, LinearAxis};
//! use codebrix_plotter::rendering::RecordingRenderContext;
//! use codebrix_plotter::series::LineSeries;
//! use codebrix_plotter::{DataPoint, PlotModel, PlotterRect};
//!
//! /// A square-root axis: screen = (sqrt(value) - offset) * scale (a signed root, so that the
//! /// transform and its inverse are monotonic everywhere; values below 0 are not valid).
//! struct SqrtAxis { axis: AxisCommon }
//!
//! impl Axis for SqrtAxis {
//!     fn common(&self) -> &AxisCommon { &self.axis }
//!     fn common_mut(&mut self) -> &mut AxisCommon { &mut self.axis }
//!     fn as_any(&self) -> &dyn Any { self }
//!     fn as_any_mut(&mut self) -> &mut dyn Any { self }
//!     fn is_valid_value(&self, v: f64) -> bool { v >= 0.0 && self.axis.is_valid_value_default(v) }
//!     fn update_transform(&mut self, plot_area: PlotterRect) {
//!         let c = &mut self.axis;
//!         defaults::update_transform(c, plot_area); // the ends, margins, screen length
//!         let (lo, hi) = (c.actual_minimum().max(0.0).sqrt(), c.actual_maximum().max(0.0).sqrt());
//!         let (da, db) = c.data_screen_range();
//!         let scale = (db - da) / (hi - lo);
//!         c.set_scale_and_offset(scale, lo - da / scale);
//!         let (min, max) = (c.actual_minimum(), c.actual_maximum());
//!         c.set_clip_range(min, max);
//!     }
//!     fn transform(&self, x: f64) -> f64 { (x.signum() * x.abs().sqrt() - self.axis.offset()) * self.axis.scale() }
//!     fn inverse_transform(&self, sx: f64) -> f64 {
//!         let u = sx / self.axis.scale() + self.axis.offset();
//!         u * u.abs()
//!     }
//! }
//!
//! let mut model = PlotModel::new();
//! model.axes.push(LinearAxis::new(AxisPosition::Bottom));
//! let mut y = SqrtAxis { axis: AxisCommon::at(AxisPosition::Left) };
//! y.axis.title = "Root scale".into();
//! model.axes.push(y);
//! model.series.push(LineSeries::from_points((0..=10).map(|i| DataPoint::new(i as f64, (i * i) as f64))));
//! model.update(true);
//! let mut rc = RecordingRenderContext::new();
//! model.render(&mut rc, PlotterRect::new(0.0, 0.0, 400.0, 300.0));
//! assert!(rc.texts().contains(&"Root scale"));
//! // 25 lies half-way between 0 and 100 on screen (sqrt 5 of 10), not a quarter of the way.
//! let a = &model.axes[1];
//! let (y0, y25, y100) = (a.transform(0.0), a.transform(25.0), a.transform(100.0));
//! assert!(((y25 - y0) / (y100 - y0) - 0.5).abs() < 0.03);
//!
//! // Pan, zoom and reset need no code of the axis' own: the trait's default bodies go through
//! // ITS transform (and place it again at once), so the controller's drag, wheel and reset work.
//! let y = &mut model.axes[1];
//! let grabbed = y.inverse_transform(150.0);
//! y.pan_points(codebrix_plotter::ScreenPoint::new(200.0, 150.0), codebrix_plotter::ScreenPoint::new(200.0, 170.0));
//! assert!((y.transform(grabbed) - 170.0).abs() < 1e-6);
//! y.zoom_at(2.0, 49.0); // 49 stays where it is on the screen
//! // Dragging the content far up (towards values below 0) stops with the bottom end at 0.
//! for _ in 0..20 {
//!     y.pan_points(codebrix_plotter::ScreenPoint::new(200.0, 150.0), codebrix_plotter::ScreenPoint::new(200.0, 100.0));
//! }
//! assert!(y.common().actual_minimum().abs() < 1e-6);
//! y.reset();
//! assert_eq!(y.common().view_range(), None);
//! // To set a view range directly (no zoom gate): `AxisCommon::set_view_range(min, max)`.
//! ```

use super::{axis_measure, axis_range, axis_render, axis_ticks, axis_transform, Axis, AxisCommon, AxisPosition, AxisRenderPass};
use crate::model::{ModelDefaults, PlotContext};
use crate::rendering::RenderContext;
use crate::{HorizontalAlignment, PlotterRect, PlotterThickness, ScreenPoint, VerticalAlignment};

/// The default range resolution (C# `UpdateActualMaxMin` + `CoerceActualMaxMin` of a linear
/// axis): the view, the explicit ends, the data and padding, then the limits.
pub fn update_actual_max_min(c: &mut AxisCommon) {
    axis_range::update_actual_max_min(c);
}

/// The limits applied to a range (C# `CoerceActualMaxMin`): absolute limits, minimum and
/// maximum range.
pub fn coerce_actual_max_min(c: &AxisCommon, minimum: f64, maximum: f64) -> (f64, f64) {
    axis_range::coerce(c, minimum, maximum)
}

/// The default automatic major step for a screen length (C# `CalculateActualInterval`).
pub fn calculate_actual_interval(c: &AxisCommon, available_size: f64, max_interval_size: f64) -> f64 {
    axis_ticks::calculate_actual_interval(c, available_size, max_interval_size)
}

/// Sets the actual steps, label format and title from a calculated major step (the shared body
/// of C#'s `UpdateIntervals`): explicit steps win; `minimum_major_step` / `minimum_minor_step`
/// apply; `default_format` is the label format when `string_format` is empty.
pub fn apply_intervals(c: &mut AxisCommon, calculated_major_step: f64, default_format: &str) {
    axis_ticks::apply_intervals(c, calculated_major_step, default_format);
}

/// The default tick values of a linear-scaled axis inside its clip range (C# `GetTickValues`).
pub fn linear_tick_values(c: &AxisCommon, major_labels: &mut Vec<f64>, major_ticks: &mut Vec<f64>, minor_ticks: &mut Vec<f64>) {
    axis_ticks::linear_tick_values(c, major_labels, major_ticks, minor_ticks);
}

/// The default placement and LINEAR transform (C# `UpdateTransform`): the ends at the start and
/// end positions moved in by the margins, the data margins, the screen length, scale and offset,
/// the clip range. A non-linear axis calls it, then sets its own scale and offset
/// ([`AxisCommon::set_scale_and_offset`]) and clip range ([`AxisCommon::set_clip_range`]).
pub fn update_transform(c: &mut AxisCommon, plot_area: PlotterRect) {
    axis_transform::update_transform(c, plot_area);
}

/// The linear transform (C# `Transform(x)`): `(x - offset) * scale`.
pub fn transform(c: &AxisCommon, x: f64) -> f64 {
    axis_transform::transform(c, x)
}

/// The linear inverse transform (C# `InverseTransform(sx)`).
pub fn inverse_transform(c: &AxisCommon, sx: f64) -> f64 {
    axis_transform::inverse(c, sx)
}

/// The default LINEAR pan by a screen distance (C# `Pan(delta)`).
pub fn pan(c: &mut AxisCommon, delta: f64) {
    axis_transform::pan(c, delta);
}

/// The default pan between two screen points (C# `Pan(ppt, cpt)`).
pub fn pan_points(c: &mut AxisCommon, previous: ScreenPoint, current: ScreenPoint) {
    axis_transform::pan_points(c, previous, current);
}

/// The default zoom to a scale about the middle (C# `Zoom(newScale)`).
pub fn zoom(c: &mut AxisCommon, new_scale: f64) {
    axis_transform::zoom(c, new_scale);
}

/// The default zoom to a range (C# `Zoom(x0, x1)`).
pub fn zoom_range(c: &mut AxisCommon, x0: f64, x1: f64) {
    axis_transform::zoom_range(c, x0, x1);
}

/// The default zoom by a factor about a data value (C# `ZoomAt(factor, x)`).
pub fn zoom_at(c: &mut AxisCommon, factor: f64, x: f64) {
    axis_transform::zoom_at(c, factor, x);
}

/// The default zoom by a factor about the middle (C# `ZoomAtCenter(factor)`).
pub fn zoom_at_center(c: &mut AxisCommon, factor: f64) {
    axis_transform::zoom_at_center(c, factor);
}

/// The default reset of the pan / zoom view (C# `Reset()`): the LINEAR scale for the axis' own
/// range (an axis with its own transform calls its `update_transform` after it - or leaves `reset`
/// to the trait's default, which does).
pub fn reset(c: &mut AxisCommon) {
    axis_transform::reset(c);
}

/// The default desired margin of a horizontal or vertical axis (C# `Measure`), through the
/// axis' own tick values, label texts and transform.
pub fn measure<A: Axis + ?Sized>(axis: &mut A, rc: &mut dyn RenderContext, defaults: &ModelDefaults<'_>) -> PlotterThickness {
    axis_measure::measure(axis, rc, defaults)
}

/// The default drawing of one pass of a horizontal or vertical axis (C# `Render(rc, pass)`),
/// through the axis' own tick values, label texts and transform.
pub fn render<A: Axis + ?Sized>(axis: &A, rc: &mut dyn RenderContext, ctx: &PlotContext<'_>, pass: AxisRenderPass) {
    axis_render::render(axis, rc, ctx, pass);
}

/// The text alignment of the labels of an axis at a position rotated by an angle (the .NET rule;
/// see the axis rendering notes).
pub fn label_alignment(position: AxisPosition, angle: f64) -> (HorizontalAlignment, VerticalAlignment) {
    axis_render::label_alignment(position, angle)
}
