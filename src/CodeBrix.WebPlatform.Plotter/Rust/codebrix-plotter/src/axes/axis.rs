//! The `Axis` trait: what every axis type implements (C# abstract class `Axis` and its virtual
//! members).

use std::any::Any;

use super::{axis_measure, axis_range, axis_render, axis_ticks, axis_transform, AxisCommon, AxisRenderPass};
use crate::model::{ElementDowncast, ElementHit, HitTestArguments, IntoElement, ModelDefaults, PlotContext};
use crate::rendering::RenderContext;
use crate::{DataPoint, PlotterRect, ScreenPoint};

/// An axis (C# abstract class `Axis`). Implement it for an axis type of your own: hold an
/// [`AxisCommon`] and return it from `common` / `common_mut`, return `self` from `as_any` /
/// `as_any_mut`, and override only what differs - every other member has the behaviour of a
/// LINEAR axis by default (range resolution, automatic steps, `g6` labels, the linear transform,
/// pan and zoom, measuring and drawing as a horizontal or vertical axis). A logarithmic axis, for
/// example, overrides `is_logarithmic`, `is_valid_value`, `update_actual_max_min`,
/// `update_intervals`, `get_tick_values`, `transform`, `inverse_transform`, `update_transform`,
/// the pan and zoom members and `reset`.
///
/// The model drives an axis in this order (`PlotModel::update` has the whole sequence):
/// `update(true)`: [`reset_data_max_min`](Self::reset_data_max_min), then the series'
/// [`include`](Self::include) calls, then [`update_actual_max_min`](Self::update_actual_max_min);
/// `update(false)` only the last; at layout, repeatedly
/// [`update_transform`](Self::update_transform), [`update_intervals`](Self::update_intervals),
/// [`measure`](Self::measure); at render [`render`](Self::render) once per pass.
pub trait Axis {
    /// The shared members.
    fn common(&self) -> &AxisCommon;
    /// The shared members, mutable.
    fn common_mut(&mut self) -> &mut AxisCommon;
    /// The axis as `Any`, for typed access (`model.axes.get_as::<LinearAxis>(0)`).
    fn as_any(&self) -> &dyn Any;
    /// The axis as `Any`, mutable.
    fn as_any_mut(&mut self) -> &mut dyn Any;

    /// True for an axis of an XY plot; false for the polar and colour axes (C# `IsXyAxis()`).
    /// Only XY axes become the model's default axes and are laid out round the plot area.
    fn is_xy_axis(&self) -> bool {
        true
    }

    /// True for a logarithmic axis (C# `IsLogarithmic()`).
    fn is_logarithmic(&self) -> bool {
        false
    }

    /// True when a value can be shown on the axis (C# `IsValidValue`): finite and accepted by the
    /// filter. A series breaks its line at an invalid value.
    fn is_valid_value(&self, value: f64) -> bool {
        self.common().is_valid_value_default(value)
    }

    /// Widens the data range to include a value; invalid values are ignored (C# `Include`).
    /// Series call this through the model's [`AxisRangeSink`](crate::series::AxisRangeSink).
    fn include(&mut self, value: f64) {
        if self.is_valid_value(value) {
            self.common_mut().include_in_data_range(value);
        }
    }

    /// Forgets the data range before the series include theirs (C# `ResetDataMaxMin`).
    fn reset_data_max_min(&mut self) {
        self.common_mut().reset_data_range();
    }

    /// Resolves the actual range from the view, the explicit ends, the data and the padding, then
    /// applies the limits (C# `UpdateActualMaxMin` + `CoerceActualMaxMin`).
    fn update_actual_max_min(&mut self) {
        axis_range::update_actual_max_min(self.common_mut());
    }

    /// The automatic major step for an available screen length (C# `CalculateActualInterval`).
    fn calculate_actual_interval(&self, available_size: f64, max_interval_size: f64) -> f64 {
        axis_ticks::calculate_actual_interval(self.common(), available_size, max_interval_size)
    }

    /// Sets the actual steps, label format and title for the axis' current screen length (C#
    /// `UpdateIntervals`). Called after [`update_transform`](Self::update_transform).
    fn update_intervals(&mut self, _plot_area: PlotterRect) {
        let c = self.common();
        let calculated = if c.major_step > 0.0 { c.major_step } else { self.calculate_actual_interval(c.computed.screen_length, c.interval_length) };
        axis_ticks::apply_intervals(self.common_mut(), calculated, "g6");
    }

    /// Places the axis in the plot area and computes its transform (C# `UpdateTransform`).
    fn update_transform(&mut self, plot_area: PlotterRect) {
        axis_transform::update_transform(self.common_mut(), plot_area);
    }

    /// The screen coordinate of a value along the axis (C# `Transform(x)`).
    fn transform(&self, x: f64) -> f64 {
        axis_transform::transform(self.common(), x)
    }

    /// The value at a screen coordinate along the axis (C# `InverseTransform(sx)`).
    fn inverse_transform(&self, sx: f64) -> f64 {
        axis_transform::inverse(self.common(), sx)
    }

    /// THE FAST PATH FOR LARGE DATA (no C# counterpart): `Some((scale,
    /// offset))` promises that this axis is the BASE LINEAR axis in everything a series asks of it
    /// per point - [`transform`](Self::transform) is exactly `(x - offset) * scale`,
    /// [`transform_point`](Self::transform_point) is the default, and
    /// [`is_valid_value`](Self::is_valid_value) is the default
    /// ([`AxisCommon::is_valid_value_default`]) - so that a series may transform and check
    /// hundreds of thousands of points without two virtual calls each. The result is the same to
    /// the last bit. Default `None` (every axis that overrides one of those, and every axis of an
    /// application's own unless it says otherwise); `LinearAxis` answers
    /// `Some((common().scale(), common().offset()))`.
    fn linear_transform(&self) -> Option<(f64, f64)> {
        None
    }

    /// The label text of a value (C# `FormatValue`): the label formatter's, else the number in
    /// the actual string format (super-exponential with `use_super_exponential_format`: see
    /// [`AxisCommon::format_number_label`]). An untranslatable format string gives the shortest number text
    /// here; the model reports the format's error ([`crate::PlotModel::get_last_plot_error`]).
    fn format_value(&self, x: f64) -> String {
        let c = self.common();
        if let Some(f) = &c.label_formatter {
            return f(x);
        }
        c.format_number_label(x)
    }

    /// Checks the axis' `string_format` before it is used (the model reports an error through
    /// [`crate::PlotModel::get_last_plot_error`] and still draws the plot). The default checks a
    /// NUMBER format; the date and time-span axes check theirs as date and time-span formats. An
    /// empty format, or one a label formatter replaces, is always fine.
    fn check_string_format(&self) -> Result<(), crate::PlotterError> {
        let c = self.common();
        if c.string_format.is_empty() || c.label_formatter.is_some() {
            return Ok(());
        }
        crate::utilities::format_number(1.0, &c.string_format).map(|_| ())
    }

    /// The values of the major labels, the major ticks and the minor ticks, inside the axis' clip
    /// range, into the caller's buffers (C# `GetTickValues`).
    fn get_tick_values(&self, major_labels: &mut Vec<f64>, major_ticks: &mut Vec<f64>, minor_ticks: &mut Vec<f64>) {
        axis_ticks::linear_tick_values(self.common(), major_labels, major_ticks, minor_ticks);
    }

    /// Measures the labels and title and sets the desired margin (C# `Measure`).
    fn measure(&mut self, rc: &mut dyn RenderContext, defaults: &ModelDefaults<'_>) {
        let margin = axis_measure::measure(self, rc, defaults);
        self.common_mut().set_desired_margin(margin);
    }

    /// Draws the axis' part of a pass (C# `Render(rc, pass)`): gridlines, ticks, labels, title.
    fn render(&self, rc: &mut dyn RenderContext, ctx: &PlotContext<'_>, pass: AxisRenderPass) {
        axis_render::render(self, rc, ctx, pass);
    }

    /// Pans by a screen distance along the axis (C# `Pan(delta)`).
    ///
    /// The default bodies of `pan`, `pan_points`, `zoom`, `zoom_range`, `zoom_at`, `zoom_at_center`
    /// and `reset` use the linear arithmetic when the axis' `transform` / `inverse_transform` are
    /// the default linear ones, and otherwise go through the axis' OWN transform (the new ends are
    /// the values at the moved / scaled screen ends; the axis is placed again at once with its own
    /// `update_transform` in the plot area it was last placed in) - so an axis of your own that
    /// overrides only `transform`, `inverse_transform` and `update_transform` pans and zooms right.
    fn pan(&mut self, delta: f64) {
        if axis_transform::transforms_linearly(self) {
            axis_transform::pan(self.common_mut(), delta);
        } else {
            axis_transform::pan_through(self, delta);
        }
    }

    /// Pans by the move between two screen points (C# `Pan(ppt, cpt)`).
    fn pan_points(&mut self, previous: ScreenPoint, current: ScreenPoint) {
        if axis_transform::transforms_linearly(self) {
            axis_transform::pan_points(self.common_mut(), previous, current);
        } else {
            axis_transform::pan_points_through(self, previous, current);
        }
    }

    /// Zooms to a scale, keeping the middle (C# `Zoom(newScale)`).
    fn zoom(&mut self, new_scale: f64) {
        if axis_transform::transforms_linearly(self) {
            axis_transform::zoom(self.common_mut(), new_scale);
        } else {
            axis_transform::zoom_through(self, new_scale);
        }
    }

    /// Zooms to the range between two values (C# `Zoom(x0, x1)`).
    fn zoom_range(&mut self, x0: f64, x1: f64) {
        if axis_transform::transforms_linearly(self) {
            axis_transform::zoom_range(self.common_mut(), x0, x1);
        } else {
            axis_transform::zoom_range_through(self, x0, x1);
        }
    }

    /// Zooms by a factor about a data value (C# `ZoomAt(factor, x)`; above 1 zooms in).
    fn zoom_at(&mut self, factor: f64, x: f64) {
        if axis_transform::transforms_linearly(self) {
            axis_transform::zoom_at(self.common_mut(), factor, x);
        } else {
            axis_transform::zoom_at_through(self, factor, x);
        }
    }

    /// Zooms by a factor about the middle (C# `ZoomAtCenter(factor)`).
    fn zoom_at_center(&mut self, factor: f64) {
        if axis_transform::transforms_linearly(self) {
            axis_transform::zoom_at_center(self.common_mut(), factor);
        } else {
            axis_transform::zoom_at_center_through(self, factor);
        }
    }

    /// Forgets the pan / zoom view (C# `Reset()`); the axis shows its own range again at once.
    fn reset(&mut self) {
        if axis_transform::transforms_linearly(self) {
            axis_transform::reset(self.common_mut());
        } else {
            axis_transform::reset_through(self);
        }
    }

    /// The axis as a colour axis (C# `IColorAxis`), if it maps values to colours: the
    /// colour-axis seam (see [`ColorAxis`](super::ColorAxis)). `None` by default. A colour axis
    /// answers `false` to [`is_xy_axis`](Self::is_xy_axis) and is still laid out and drawn
    /// beside the plot area.
    fn as_color_axis(&self) -> Option<&dyn super::ColorAxis> {
        None
    }

    /// A value of the axis as the tracker writes it into its text (C# `Axis.GetValue(x)`, an
    /// `object` there): the number by default; a date axis answers its date, so that a tracker
    /// format such as `"{2:yyyy-MM-dd}"` formats a date.
    fn get_value(&self, x: f64) -> Box<dyn crate::utilities::FormatArgument> {
        Box::new(x)
    }

    /// Hit-tests the axis (C# `Element.HitTest`). Axes answer no hit (as in .NET, where
    /// the controller finds axes with `get_axes_from_point`); the default answers no hit.
    fn hit_test(&self, _ctx: &PlotContext<'_>, _args: &HitTestArguments) -> Option<ElementHit> {
        None
    }

    /// This axis as a category axis (C#: `axis is CategoryAxis`), for the model's bar layout
    /// step and the bar series; `None` by default. An axis type of your own that IS a category
    /// axis (a colour axis over categories, say) holds a [`CategoryAxis`](super::CategoryAxis)
    /// and returns it here, and the bar series on it are laid out as on a category axis.
    fn as_category_axis(&self) -> Option<&super::CategoryAxis> {
        None
    }

    /// This axis as a category axis, mutable (the bar layout step writes the category count).
    fn as_category_axis_mut(&mut self) -> Option<&mut super::CategoryAxis> {
        None
    }

    /// The screen point of a data point on this axis (as the series' x axis) and another one
    /// (C# virtual `Transform(x, y, yaxis)`): what `transform_xy`
    /// calls. By default the two linear transforms, swapped when this axis is vertical (a
    /// transposed series); a magnitude axis answers the polar point (`x` the magnitude, `y`
    /// the angle) - so every series that draws through `transform_xy` draws in a polar plot.
    fn transform_point(&self, x: f64, y: f64, y_axis: &dyn Axis) -> ScreenPoint {
        if self.common().is_vertical() {
            ScreenPoint::new(y_axis.transform(y), self.transform(x))
        } else {
            ScreenPoint::new(self.transform(x), y_axis.transform(y))
        }
    }

    /// The data point at a screen point on this axis and another one (C# virtual
    /// `InverseTransform(x, y, yaxis)`): what `inverse_transform_xy`
    /// calls. The twin of [`transform_point`](Self::transform_point).
    fn inverse_transform_point(&self, sx: f64, sy: f64, y_axis: &dyn Axis) -> DataPoint {
        if self.common().is_vertical() {
            DataPoint::new(self.inverse_transform(sy), y_axis.inverse_transform(sx))
        } else {
            DataPoint::new(self.inverse_transform(sx), y_axis.inverse_transform(sy))
        }
    }

    /// The axis' part in a polar plot (C#: `axis is AngleAxis` / `axis is MagnitudeAxis`):
    /// `None` by default. The model makes the first magnitude axis the default x axis and the
    /// first angle axis the default y axis when no horizontal (vertical) XY axis is there, and
    /// creates them for a [`PlotType::Polar`](crate::PlotType) plot that has none; the angle
    /// axis' margins are taken all round the plot area.
    fn polar_axis_kind(&self) -> Option<super::PolarAxisKind> {
        None
    }

    /// Where a magnitude axis put the polar plot at the last layout (its centre, its radius,
    /// the plot area): `None` for every other axis. The angle axis draws its spokes and labels
    /// round the frame of the model's first magnitude axis.
    fn polar_frame(&self) -> Option<super::PolarFrame> {
        None
    }
}

impl<'a> dyn Axis + 'a {
    /// The screen point of a data point on this axis and a perpendicular one (C# `Transform(x,
    /// y, yaxis)`); the two are swapped when this axis is vertical. A magnitude axis answers
    /// the polar point (see [`Axis::transform_point`]).
    pub fn transform_xy(&self, x: f64, y: f64, y_axis: &dyn Axis) -> ScreenPoint {
        self.transform_point(x, y, y_axis)
    }

    /// The data point at a screen point on this axis and a perpendicular one (C#
    /// `InverseTransform(x, y, yaxis)`; see [`Axis::inverse_transform_point`]).
    pub fn inverse_transform_xy(&self, sx: f64, sy: f64, y_axis: &dyn Axis) -> DataPoint {
        self.inverse_transform_point(sx, sy, y_axis)
    }

    /// The axis as its concrete type.
    pub fn downcast_ref<T: Axis + 'static>(&self) -> Option<&T> {
        self.as_any().downcast_ref::<T>()
    }

    /// The axis as its concrete type, mutable.
    pub fn downcast_mut<T: Axis + 'static>(&mut self) -> Option<&mut T> {
        self.as_any_mut().downcast_mut::<T>()
    }
}

impl ElementDowncast for dyn Axis {
    fn element_as_any(&self) -> &dyn Any {
        self.as_any()
    }
    fn element_as_any_mut(&mut self) -> &mut dyn Any {
        self.as_any_mut()
    }
}

impl<A: Axis + 'static> IntoElement<dyn Axis> for A {
    fn into_element(self) -> Box<dyn Axis> {
        Box::new(self)
    }
}

impl IntoElement<dyn Axis> for Box<dyn Axis> {
    fn into_element(self) -> Box<dyn Axis> {
        self
    }
}
