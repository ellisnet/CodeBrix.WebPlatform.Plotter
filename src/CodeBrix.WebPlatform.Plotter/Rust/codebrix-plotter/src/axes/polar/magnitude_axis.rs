//! `MagnitudeAxis` and `MagnitudeAxisFullPlotArea`: the radial axis of a polar plot (C#
//! `MagnitudeAxis`, `MagnitudeAxisFullPlotArea`).

use std::any::Any;
use std::ops::{Deref, DerefMut};

use super::polar_render;
use super::{PolarAxisKind, PolarFrame};
use crate::axes::{Axis, AxisCommon, AxisPosition, AxisRenderPass};
use crate::model::{ModelDefaults, PlotContext};
use crate::rendering::RenderContext;
use crate::{DataPoint, LineStyle, PlotterRect, PlotterThickness, ScreenPoint};

/// What a magnitude axis computed at its last layout (read through `mid_point()`).
#[derive(Clone, Copy, Debug, Default)]
pub struct MagnitudeAxisComputed {
    pub(crate) mid_point: ScreenPoint,
    pub(crate) radius: f64,
    pub(crate) plot_area: PlotterRect,
}

/// The observed C# defaults of `new MagnitudeAxis()`: position None, pan and zoom off, solid
/// major and minor gridlines (rings).
fn magnitude_common(pan: bool) -> AxisCommon {
    AxisCommon {
        position: AxisPosition::None,
        is_pan_enabled: pan,
        is_zoom_enabled: false,
        major_gridline_style: LineStyle::Solid,
        minor_gridline_style: LineStyle::Solid,
        ..AxisCommon::default()
    }
}

/// The radial axis of a polar plot (C# `MagnitudeAxis`): its range runs from the centre of the
/// plot area (the minimum) to a circle of half the smaller side of the plot area (the maximum).
/// It draws the rings (major and minor gridlines) and its labels along the direction of the
/// angle axis' value 0 (more exactly: of the angle axis' `angle`). It is the series' x axis:
/// polar points are `DataPoint(x = magnitude, y = angle)`.
///
/// ```
/// use codebrix_plotter::axes::MagnitudeAxis;
/// use codebrix_plotter::LineStyle;
/// let mut r = MagnitudeAxis::new();
/// r.minimum = 0.0;
/// r.minor_gridline_style = LineStyle::Dot;
/// # let _ = r;
/// ```
#[derive(Clone, Debug)]
pub struct MagnitudeAxis {
    /// The members every axis has (the axis dereferences to them). Defaults as C#: position
    /// None, `is_pan_enabled` / `is_zoom_enabled` false, solid major and minor gridlines.
    pub axis: AxisCommon,
    /// True to write the labels as fractions of `fraction_unit` (C# `FormatAsFractions`).
    pub format_as_fractions: bool,
    /// The unit of fraction labels (C# `FractionUnit`, 1).
    pub fraction_unit: f64,
    /// The symbol written for the fraction unit (C# `FractionUnitSymbol`).
    pub fraction_unit_symbol: String,
    /// What the layout computed (the centre, the radius).
    pub computed: MagnitudeAxisComputed,
}

impl Default for MagnitudeAxis {
    fn default() -> MagnitudeAxis {
        MagnitudeAxis { axis: magnitude_common(false), format_as_fractions: false, fraction_unit: 1.0, fraction_unit_symbol: String::new(), computed: MagnitudeAxisComputed::default() }
    }
}

/// The radial axis of a polar plot that fills the whole plot area (C#
/// `MagnitudeAxisFullPlotArea`): the scale of a [`MagnitudeAxis`], the centre moved by
/// `midshift_h` / `midshift_v`, the rings and labels drawn out to the farthest corner of the
/// plot area and cut at its edge. Panning moves the centre (pan is on by default, zoom off);
/// zooming keeps the minimum at the centre.
#[derive(Clone, Debug)]
pub struct MagnitudeAxisFullPlotArea {
    /// The members every axis has. Defaults as C#: position None, `is_pan_enabled` TRUE,
    /// `is_zoom_enabled` false, solid major and minor gridlines.
    pub axis: AxisCommon,
    /// Moves the centre right by this fraction of the plot area's width (C# `MidshiftH`,
    /// default 0); held within -0.5..0.5.
    pub midshift_h: f64,
    /// Moves the centre DOWN by this fraction of the plot area's height (C# `MidshiftV`,
    /// default 0); held within -0.5..0.5.
    pub midshift_v: f64,
    /// True to write the labels as fractions of `fraction_unit` (C# `FormatAsFractions`).
    pub format_as_fractions: bool,
    /// The unit of fraction labels (C# `FractionUnit`, 1).
    pub fraction_unit: f64,
    /// The symbol written for the fraction unit (C# `FractionUnitSymbol`).
    pub fraction_unit_symbol: String,
    /// What the layout computed (the centre, the radius).
    pub computed: MagnitudeAxisComputed,
}

impl Default for MagnitudeAxisFullPlotArea {
    fn default() -> MagnitudeAxisFullPlotArea {
        MagnitudeAxisFullPlotArea {
            axis: magnitude_common(true),
            midshift_h: 0.0,
            midshift_v: 0.0,
            format_as_fractions: false,
            fraction_unit: 1.0,
            fraction_unit_symbol: String::new(),
            computed: MagnitudeAxisComputed::default(),
        }
    }
}

macro_rules! magnitude_common_impl {
    ($name:ident) => {
        impl $name {
            /// A magnitude axis with the C# defaults.
            pub fn new() -> $name {
                $name::default()
            }

            /// A magnitude axis over `minimum..maximum` (NaN for automatic ends).
            pub fn with_range(minimum: f64, maximum: f64) -> $name {
                let mut a = $name::default();
                a.axis.minimum = minimum;
                a.axis.maximum = maximum;
                a
            }

            /// The centre of the polar plot at the last layout (C# `MidPoint`).
            pub fn mid_point(&self) -> ScreenPoint {
                self.computed.mid_point
            }

            /// The screen radius of the actual maximum at the last layout.
            pub fn radius(&self) -> f64 {
                self.computed.radius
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
    };
}

magnitude_common_impl!(MagnitudeAxis);
magnitude_common_impl!(MagnitudeAxisFullPlotArea);

/// The members of the `Axis` impl both magnitude axes share.
macro_rules! magnitude_axis_members {
    ($full:expr) => {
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
            Some(PolarAxisKind::Magnitude)
        }
        fn polar_frame(&self) -> Option<PolarFrame> {
            Some(PolarFrame { mid_point: self.computed.mid_point, radius: self.computed.radius, plot_area: self.computed.plot_area, full_plot_area: $full })
        }
        fn format_value(&self, x: f64) -> String {
            polar_render::format_label(&self.axis, x, self.format_as_fractions, self.fraction_unit, &self.fraction_unit_symbol)
        }
        fn measure(&mut self, _rc: &mut dyn RenderContext, _defaults: &ModelDefaults<'_>) {
            // Observed: the magnitude axis takes no margin (the angle axis' labels do).
            self.axis.set_desired_margin(PlotterThickness::ZERO);
        }
        fn render(&self, rc: &mut dyn RenderContext, ctx: &PlotContext<'_>, pass: AxisRenderPass) {
            polar_render::render_magnitude_axis(self, rc, ctx, pass);
        }
        fn transform_point(&self, x: f64, y: f64, y_axis: &dyn Axis) -> ScreenPoint {
            polar_render::polar_point(&self.axis, self.computed.mid_point, x, y_axis.transform(y))
        }
        fn inverse_transform_point(&self, sx: f64, sy: f64, y_axis: &dyn Axis) -> DataPoint {
            polar_render::polar_inverse(self, self.computed.mid_point, sx, sy, y_axis)
        }
    };
}

impl Axis for MagnitudeAxis {
    magnitude_axis_members!(false);

    /// Pans the range by the pointer's move DOWN the screen, whatever the direction (as
    /// observed: .NET pans a polar axis along the screen's vertical).
    fn pan_points(&mut self, previous: ScreenPoint, current: ScreenPoint) {
        crate::axes::axis_transform::pan(&mut self.axis, current.y - previous.y);
    }

    fn update_transform(&mut self, plot_area: PlotterRect) {
        polar_render::update_magnitude_transform(&mut self.axis, &mut self.computed, plot_area, 0.0, 0.0);
    }
}

impl MagnitudeAxisFullPlotArea {
    /// Places the axis in the plot area. DIFFERENCE FROM .NET (deliberate): the clip
    /// range reaches out to the magnitude at the plot area's farthest corner (where the rings go
    /// on), so a series sorted by magnitude draws its points beyond the maximum that can be seen
    /// in the corners (.NET culls them at the first point beyond the maximum).
    fn place(&mut self, plot_area: PlotterRect) {
        let (h, v) = (self.midshift_h, self.midshift_v);
        polar_render::update_magnitude_transform(&mut self.axis, &mut self.computed, plot_area, h, v);
        let reach = polar_render::farthest_corner(self.computed.mid_point, self.computed.plot_area);
        let c = &mut self.axis.computed;
        if c.scale > 0.0 && c.scale.is_finite() {
            let top = reach / c.scale + c.offset;
            if top.is_finite() && top > c.clip_maximum {
                c.clip_maximum = top;
            }
        }
    }
}

impl Axis for MagnitudeAxisFullPlotArea {
    magnitude_axis_members!(true);

    fn update_transform(&mut self, plot_area: PlotterRect) {
        self.place(plot_area);
    }

    /// The tick values out to the farthest corner of the plot area (observed: the labels and
    /// rings go on beyond the actual maximum, as far as the plot area reaches).
    fn get_tick_values(&self, major_labels: &mut Vec<f64>, major_ticks: &mut Vec<f64>, minor_ticks: &mut Vec<f64>) {
        let reach = polar_render::farthest_corner(self.computed.mid_point, self.computed.plot_area);
        let c = &self.axis;
        let top = if c.scale() != 0.0 { reach / c.scale() + c.offset() } else { c.actual_maximum() };
        polar_render::tick_values_between(c, c.actual_minimum(), top.max(c.actual_maximum()), major_labels, major_ticks, minor_ticks);
    }

    /// Moves the centre by the pointer's move (C# `Pan(ppt, cpt)` of the full-plot-area axis,
    /// observed: `midshift_h` grows by the move across over the plot area's width,
    /// `midshift_v` by the move down over its height). Both stay within -0.5..0.5 (a pan past
    /// the edge stops there; the next pan back moves the centre at once).
    fn pan_points(&mut self, previous: ScreenPoint, current: ScreenPoint) {
        let pa = self.computed.plot_area;
        if !self.axis.is_pan_enabled || !crate::foundation::is_positive(pa.width) || !crate::foundation::is_positive(pa.height) {
            return;
        }
        let (dx, dy) = (current.x - previous.x, current.y - previous.y);
        if !dx.is_finite() || !dy.is_finite() {
            return;
        }
        // Held within -0.5..0.5 as they are stored (the transform holds them there too), so a
        // pan back after panning past the edge moves the centre at once (it used to stick).
        let held = |v: f64| if v.is_finite() { v.clamp(-0.5, 0.5) } else { 0.0 };
        self.midshift_h = held(held(self.midshift_h) + dx / pa.width);
        self.midshift_v = held(held(self.midshift_v) + dy / pa.height);
        self.place(pa);
    }

    /// Zooms by a factor keeping the MINIMUM at the centre, whatever `x` is (C# `ZoomAt` of the
    /// full-plot-area axis, observed: 0..4 zoomed by 2 is 0..2, by 0.5 is 0..8).
    fn zoom_at(&mut self, factor: f64, _x: f64) {
        if !crate::foundation::is_positive(factor) || !factor.is_finite() {
            return;
        }
        let (min, max) = (self.axis.actual_minimum(), self.axis.actual_maximum());
        self.zoom_range(min, min + (max - min) / factor);
    }

    /// As [`zoom_at`](Self::zoom_at): the minimum stays at the centre.
    fn zoom_at_center(&mut self, factor: f64) {
        self.zoom_at(factor, 0.0);
    }
}
