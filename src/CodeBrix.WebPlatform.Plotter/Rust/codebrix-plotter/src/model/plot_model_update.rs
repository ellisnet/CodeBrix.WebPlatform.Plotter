//! `PlotModel::update`: data, axis resolution, axis ranges and default values (C#
//! `IPlotModel.Update(updateData)`).

use super::{PlotModel, PlotterError};
use crate::axes::{AxisPosition, CategoryAxis, LinearAxis};
use crate::series::{AxisRangeSink, DefaultValueCycle};
use crate::PlotType;

impl PlotModel {
    /// Updates the model (C# `IPlotModel.Update(updateData)`): `true` when the data changed (the
    /// series re-read their data and the axes recompute their data ranges), `false` when only
    /// something else changed (the axes re-resolve their ranges from what they have). Errors are
    /// captured for [`get_last_plot_error`](Self::get_last_plot_error), never panicked; the
    /// render then draws the error instead of the plot.
    ///
    /// THE SEQUENCE:
    /// 1. (`update_data`) every series' `update_data`;
    /// 2. default axes are created when an XY series needs them and there are none (a linear
    ///    Bottom and Left axis, added to `axes`, as C# does);
    /// 3. the default x and y axes are found (the first horizontal and the first vertical XY
    ///    axis) and every XY series' and annotation's `x_axis_key` / `y_axis_key` resolved to
    ///    indices - a key that names no axis is an error, and that element is not drawn;
    /// 4. (`update_data`) every series' `update_max_min`; the BAR LAYOUT STEP (every category
    ///    axis' category count, every visible bar series' placements and stacks - also with
    ///    `update(false)`); every axis' `reset_data_max_min`, every visible series with resolved
    ///    axes' `update_axis_max_min` (into the axes);
    /// 5. every axis' `update_actual_max_min`;
    /// 6. the colour cycle starts afresh and every series' `set_default_values` takes from it.
    pub fn update(&mut self, update_data: bool) {
        self.computed.update_error = None;
        self.computed.updated = true;
        if update_data {
            for s in self.series.iter_mut() {
                s.update_data();
            }
        }
        self.ensure_default_axes();
        self.resolve_axes();
        if update_data {
            for s in self.series.iter_mut() {
                s.update_max_min();
            }
            self.update_category_layouts();
            for a in self.axes.iter_mut() {
                a.reset_data_max_min();
            }
            let mut sink = AxisRangeSink::new(&mut self.axes);
            for s in self.series.iter() {
                let c = s.common();
                if c.is_visible && (!s.is_xy_series() || (c.computed.x_axis.is_some() && c.computed.y_axis.is_some())) {
                    s.update_axis_max_min(&mut sink);
                }
            }
        } else {
            self.update_category_layouts();
        }
        for a in self.axes.iter_mut() {
            a.update_actual_max_min();
        }
        self.check_axis_formats();
        let mut cycle = DefaultValueCycle::new(&self.default_colors);
        for s in self.series.iter_mut() {
            if !s.uses_default_values() || (!s.common().is_visible && !self.assign_colors_to_invisible_series) {
                continue;
            }
            s.set_default_values(&mut cycle);
        }
        self.computed.color_index = cycle.taken();
        // Plot animations (crate::animation; nothing happens while they are off): data transitions start, running
        // animations move on to the new targets.
        self.animation_after_update(update_data);
    }

    /// Adds a linear Bottom and Left axis when an XY series needs axes and the model has no
    /// horizontal (vertical) XY axis (C# `EnsureDefaultAxes`). A polar plot gets a magnitude and
    /// an angle axis instead (as in .NET).
    fn ensure_default_axes(&mut self) {
        let needs = self.series.iter().any(|s| s.is_xy_series());
        if !needs {
            return;
        }
        if self.plot_type == PlotType::Polar {
            // Observed: a magnitude axis then an angle axis are added for what is missing (an
            // XY axis of that orientation counts as the missing one, as in .NET).
            self.ensure_polar_default_axes();
            return;
        }
        // Polar axes in a plot of another type still serve as its x / y axes (observed).
        let has_h = self.axes.iter().any(|a| (a.is_xy_axis() && a.common().is_horizontal()) || a.polar_axis_kind() == Some(crate::axes::PolarAxisKind::Magnitude));
        let has_v = self.axes.iter().any(|a| (a.is_xy_axis() && a.common().is_vertical()) || a.polar_axis_kind() == Some(crate::axes::PolarAxisKind::Angle));
        // A bar series stands on a category axis as its y axis (observed: C# then creates a
        // CategoryAxis on the Left); a default LINEAR axis made beside a category axis has no
        // minimum padding (observed: its range starts at the data minimum).
        let bars = !has_v && self.series.iter().any(|s| s.is_xy_series() && s.as_bar_layout_participant().is_some());
        let with_categories = bars || self.axes.iter().any(|a| a.is_xy_axis() && a.as_category_axis().is_some());
        let default_linear = |position: AxisPosition| {
            let mut a = LinearAxis::new(position);
            if with_categories {
                a.minimum_padding = 0.0;
            }
            a
        };
        if !has_h {
            self.axes.push(default_linear(AxisPosition::Bottom));
        }
        if !has_v {
            if bars {
                self.axes.push(CategoryAxis::new(AxisPosition::Left));
            } else {
                self.axes.push(default_linear(AxisPosition::Left));
            }
        }
    }

    /// The bar layout step (step 4b; MAINTAINER-README.txt, THE CRATE'S LAYOUT
    /// section 12): every category axis' category count, and the layout and stacks of every bar
    /// series on it, between the series' `update_max_min` and `update_axis_max_min` (both kinds
    /// of update; with `update(false)` it re-lays out the unchanged data).
    fn update_category_layouts(&mut self) {
        if let Some(e) = crate::series::update_bar_layouts(&mut self.axes, &mut self.series) {
            self.set_update_error(e);
        }
    }

    /// Finds the default axes and resolves every element's axis keys to indices.
    fn resolve_axes(&mut self) {
        let default_x = self.axes.iter().position(|a| a.is_xy_axis() && a.common().is_horizontal()).or_else(|| self.default_magnitude_axis_index());
        let default_y = self.axes.iter().position(|a| a.is_xy_axis() && a.common().is_vertical()).or_else(|| self.default_angle_axis_index());
        self.computed.default_x_axis = default_x;
        self.computed.default_y_axis = default_y;
        let mut first_error: Option<PlotterError> = None;
        for (i, s) in self.series.iter_mut().enumerate() {
            if !s.is_xy_series() {
                s.common_mut().set_axes(None, None);
                continue;
            }
            let c = s.common();
            let x = resolve(&self.axes, &c.x_axis_key, default_x, "series", i, "x_axis_key");
            let y = resolve(&self.axes, &c.y_axis_key, default_y, "series", i, "y_axis_key");
            let (x, y) = match (x, y) {
                (Ok(x), Ok(y)) => (x, y),
                (Err(e), _) | (_, Err(e)) => {
                    first_error.get_or_insert(e);
                    (None, None)
                }
            };
            s.common_mut().set_axes(x, y);
        }
        for (i, a) in self.annotations.iter_mut().enumerate() {
            let c = a.common();
            let x = resolve(&self.axes, &c.x_axis_key, default_x, "annotation", i, "x_axis_key");
            let y = resolve(&self.axes, &c.y_axis_key, default_y, "annotation", i, "y_axis_key");
            let (x, y) = match (x, y) {
                (Ok(x), Ok(y)) => (x, y),
                (Err(e), _) | (_, Err(e)) => {
                    first_error.get_or_insert(e);
                    (None, None)
                }
            };
            a.common_mut().set_axes(x, y);
        }
        if let Some(e) = first_error {
            self.set_update_error(e);
        }
    }

    /// Reports a label format string the axis cannot translate (the plot is still drawn, the
    /// labels in the axis' default form). Each axis checks its own kind of format
    /// (`Axis::check_string_format`: numbers, dates, time spans).
    fn check_axis_formats(&mut self) {
        let mut error = None;
        for a in self.axes.iter() {
            if let Err(e) = a.check_string_format() {
                error.get_or_insert(PlotterError::new(format!("axis \"{}\": {e}", a.common().key)));
            }
        }
        self.computed.format_error = error;
    }

    fn set_update_error(&mut self, e: PlotterError) {
        if self.computed.update_error.is_none() {
            self.computed.update_error = Some(e);
        }
    }
}

/// The axis an element's key names, or the default when the key is empty.
fn resolve(axes: &super::ElementCollection<dyn crate::axes::Axis>, key: &str, default: Option<usize>, kind: &str, index: usize, member: &str) -> Result<Option<usize>, PlotterError> {
    if key.is_empty() {
        return Ok(default);
    }
    match axes.iter().position(|a| a.common().key == key) {
        Some(i) => Ok(Some(i)),
        None => Err(PlotterError::new(format!("cannot find an axis with key \"{key}\" ({kind} {index}, {member}): add an axis with that key, or clear the key to use the default axis"))),
    }
}
