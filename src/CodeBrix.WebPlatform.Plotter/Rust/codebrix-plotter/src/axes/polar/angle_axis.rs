//! `AngleAxis` and `AngleAxisFullPlotArea`: the angular axis of a polar plot (C# `AngleAxis`,
//! `AngleAxisFullPlotArea`).

use std::any::Any;
use std::ops::{Deref, DerefMut};

use super::polar_render;
use super::PolarAxisKind;
use crate::axes::{Axis, AxisCommon, AxisPosition, AxisRenderPass, TickStyle};
use crate::model::{ModelDefaults, PlotContext};
use crate::rendering::RenderContext;
use crate::{DataPoint, LineStyle, PlotterRect, ScreenPoint};

/// The members both angle axes share, with the observed C# defaults of `new AngleAxis()`:
/// position All, pan and zoom off, solid major and minor gridlines (spokes), no ticks.
fn angle_common() -> AxisCommon {
    AxisCommon {
        position: AxisPosition::All,
        is_pan_enabled: false,
        is_zoom_enabled: false,
        major_gridline_style: LineStyle::Solid,
        minor_gridline_style: LineStyle::Solid,
        tick_style: TickStyle::None,
        ..AxisCommon::default()
    }
}

macro_rules! angle_axis_type {
    ($(#[$doc:meta])* $name:ident, $full:expr) => {
        $(#[$doc])*
        #[derive(Clone, Debug)]
        pub struct $name {
            /// The members every axis has (the axis dereferences to them). Defaults as C#:
            /// position All, `is_pan_enabled` / `is_zoom_enabled` false, solid major and minor
            /// gridlines, `tick_style` None.
            pub axis: AxisCommon,
            /// The screen angle of the axis' minimum, degrees counter-clockwise from the right
            /// (C# `StartAngle`, default 0).
            pub start_angle: f64,
            /// The screen angle of the axis' maximum (C# `EndAngle`, default 360); below
            /// `start_angle` for a clockwise axis.
            pub end_angle: f64,
            /// True to write the labels as fractions of `fraction_unit` (C# `FormatAsFractions`,
            /// from `LinearAxis`), e.g. "3π/4".
            pub format_as_fractions: bool,
            /// The unit of fraction labels (C# `FractionUnit`, 1).
            pub fraction_unit: f64,
            /// The symbol written for the fraction unit, e.g. "π" (C# `FractionUnitSymbol`).
            pub fraction_unit_symbol: String,
        }

        impl Default for $name {
            fn default() -> $name {
                $name { axis: angle_common(), start_angle: 0.0, end_angle: 360.0, format_as_fractions: false, fraction_unit: 1.0, fraction_unit_symbol: String::new() }
            }
        }

        impl $name {
            /// An angle axis with the C# defaults (`new ` + the C# type name + `()`).
            pub fn new() -> $name {
                $name::default()
            }

            /// An angle axis over `minimum..maximum` drawn from `start_angle` to `end_angle`
            /// degrees, with a major step (NaN for automatic).
            pub fn with_range(minimum: f64, maximum: f64, start_angle: f64, end_angle: f64, major_step: f64) -> $name {
                let mut a = $name { start_angle, end_angle, ..$name::default() };
                a.axis.minimum = minimum;
                a.axis.maximum = maximum;
                a.axis.major_step = major_step;
                a
            }
        }

        impl Deref for $name {
            type Target = AxisCommon;
            fn deref(&self) -> &AxisCommon {
                &self.axis
            }
        }

        impl DerefMut for $name {
            fn deref_mut(&mut self) -> &mut AxisCommon {
                &mut self.axis
            }
        }

        impl Axis for $name {
            fn common(&self) -> &AxisCommon {
                &self.axis
            }
            fn common_mut(&mut self) -> &mut AxisCommon {
                &mut self.axis
            }
            fn as_any(&self) -> &dyn Any {
                self
            }
            fn as_any_mut(&mut self) -> &mut dyn Any {
                self
            }
            fn is_xy_axis(&self) -> bool {
                false
            }
            fn polar_axis_kind(&self) -> Option<PolarAxisKind> {
                Some(PolarAxisKind::Angle)
            }
            fn update_transform(&mut self, plot_area: PlotterRect) {
                let (start, end) = (self.start_angle, self.end_angle);
                polar_render::update_angle_transform(&mut self.axis, plot_area, start, end);
            }
            fn format_value(&self, x: f64) -> String {
                polar_render::format_label(&self.axis, x, self.format_as_fractions, self.fraction_unit, &self.fraction_unit_symbol)
            }
            fn measure(&mut self, rc: &mut dyn RenderContext, defaults: &ModelDefaults<'_>) {
                let margin = polar_render::measure_angle_axis(self, rc, defaults);
                self.axis.set_desired_margin(margin);
            }
            fn render(&self, rc: &mut dyn RenderContext, ctx: &PlotContext<'_>, pass: AxisRenderPass) {
                polar_render::render_angle_axis(self, rc, ctx, pass, self.start_angle, self.end_angle, $full);
            }
            /// Pans by the pointer's move DOWN the screen, whatever the direction (as observed:
            /// .NET pans a polar axis along the screen's vertical).
            fn pan_points(&mut self, previous: ScreenPoint, current: ScreenPoint) {
                crate::axes::axis_transform::pan(&mut self.axis, current.y - previous.y);
            }
            fn transform_point(&self, x: f64, y: f64, y_axis: &dyn Axis) -> ScreenPoint {
                // A series whose axes are given the other way round: the point is still
                // (magnitude, angle) - .NET throws "Angle axis should always be the y-axis".
                if y_axis.polar_axis_kind() == Some(PolarAxisKind::Magnitude) {
                    return y_axis.transform_point(x, y, self);
                }
                ScreenPoint::new(y_axis.transform(x), self.transform(y))
            }
            fn inverse_transform_point(&self, sx: f64, sy: f64, y_axis: &dyn Axis) -> DataPoint {
                if y_axis.polar_axis_kind() == Some(PolarAxisKind::Magnitude) {
                    return y_axis.inverse_transform_point(sx, sy, self);
                }
                DataPoint::new(y_axis.inverse_transform(sx), self.inverse_transform(sy))
            }
        }
    };
}

angle_axis_type!(
    /// The angular axis of a polar plot (C# `AngleAxis`): its range is laid round the circle
    /// from `start_angle` to `end_angle`; it draws the spokes (major and minor gridlines from the
    /// centre to the outer ring) and the labels just outside the circle. It needs a magnitude
    /// axis in the model (the model creates one in a polar plot).
    ///
    /// ```
    /// use codebrix_plotter::axes::AngleAxis;
    /// let half = AngleAxis::with_range(0.0, 180.0, 0.0, 180.0, 30.0);
    /// let mut clockwise_from_top = AngleAxis::new();
    /// clockwise_from_top.start_angle = 90.0;
    /// clockwise_from_top.end_angle = -270.0;
    /// # let _ = (half, clockwise_from_top);
    /// ```
    AngleAxis,
    false
);

angle_axis_type!(
    /// The angular axis of a polar plot that fills the whole plot area (C#
    /// `AngleAxisFullPlotArea`): its spokes run from the centre to the edge of the plot area and
    /// its labels sit just inside that edge. Use it with a [`MagnitudeAxisFullPlotArea`](super::MagnitudeAxisFullPlotArea).
    AngleAxisFullPlotArea,
    true
);
