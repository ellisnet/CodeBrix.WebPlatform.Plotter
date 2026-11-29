//! The model's polar members (C# `PlotModel.DefaultAngleAxis`, `DefaultMagnitudeAxis`, the
//! polar part of `EnsureDefaultAxes` and `GetAxesFromPoint`).

use super::PlotModel;
use crate::axes::{AngleAxis, MagnitudeAxis, PolarAxisKind};

impl PlotModel {
    /// The first magnitude axis (C# `DefaultMagnitudeAxis`), an index into `axes`.
    pub fn default_magnitude_axis_index(&self) -> Option<usize> {
        self.axes.iter().position(|a| a.polar_axis_kind() == Some(PolarAxisKind::Magnitude))
    }

    /// The first angle axis (C# `DefaultAngleAxis`), an index into `axes`.
    pub fn default_angle_axis_index(&self) -> Option<usize> {
        self.axes.iter().position(|a| a.polar_axis_kind() == Some(PolarAxisKind::Angle))
    }

    /// The first magnitude axis (C# `DefaultMagnitudeAxis`).
    pub fn default_magnitude_axis(&self) -> Option<&dyn crate::axes::Axis> {
        self.default_magnitude_axis_index().and_then(|i| self.axes.get(i))
    }

    /// The first angle axis (C# `DefaultAngleAxis`).
    pub fn default_angle_axis(&self) -> Option<&dyn crate::axes::Axis> {
        self.default_angle_axis_index().and_then(|i| self.axes.get(i))
    }

    /// The default axes of a polar plot (observed): a [`MagnitudeAxis`] when there is neither a
    /// magnitude axis nor a horizontal XY axis, then an [`AngleAxis`] when there is neither an
    /// angle axis nor a vertical XY axis - both with the C# defaults.
    pub(crate) fn ensure_polar_default_axes(&mut self) {
        let has_x = self.axes.iter().any(|a| (a.is_xy_axis() && a.common().is_horizontal()) || a.polar_axis_kind() == Some(PolarAxisKind::Magnitude));
        let has_y = self.axes.iter().any(|a| (a.is_xy_axis() && a.common().is_vertical()) || a.polar_axis_kind() == Some(PolarAxisKind::Angle));
        if !has_x {
            self.axes.push(MagnitudeAxis::new());
        }
        if !has_y {
            self.axes.push(AngleAxis::new());
        }
    }

    /// In a polar plot (the default x axis a magnitude axis) every point belongs to the default
    /// magnitude and angle axes (observed in .NET, inside the plot area and outside it).
    pub(crate) fn polar_axes_from_point(&self) -> Option<(Option<usize>, Option<usize>)> {
        let x = self.computed.default_x_axis?;
        let polar = self.axes.get(x).is_some_and(|a| a.polar_axis_kind() == Some(PolarAxisKind::Magnitude));
        polar.then_some((Some(x), self.computed.default_y_axis))
    }
}
