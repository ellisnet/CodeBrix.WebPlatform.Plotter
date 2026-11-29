//! AN AXIS OF THE APPLICATION'S OWN: a square-root axis (screen position proportional to the square root of the
//! value), written against the plotter's public `Axis` trait and the default behaviour it exposes in
//! `axes::defaults`. Its own code is the transform, its inverse and its placement (`update_transform`); the range,
//! the ticks, the labels, the measuring, the drawing AND pan, zoom and reset are the trait's defaults - they go
//! through THIS axis' transform (so pan and zoom move the range in square-root space) and stop at the edge of what
//! it can show (values below 0).

use std::any::Any;

use codebrix_plotter::axes::{defaults, Axis, AxisCommon, AxisPosition};
use codebrix_plotter::PlotterRect;

/// The square-root axis: `screen = (sqrt(value) - offset) * scale` (a signed root, so that the transform and its
/// inverse are monotonic everywhere). Negative values cannot be shown.
#[derive(Clone, Debug)]
pub struct SqrtAxis {
    /// The members every axis has (position, key, title, gridlines, limits ...).
    pub axis: AxisCommon,
}

impl SqrtAxis {
    /// An axis at a position; its absolute minimum is 0 (the padding never reaches below 0).
    pub fn new(position: AxisPosition) -> SqrtAxis {
        let mut axis = AxisCommon::at(position);
        axis.absolute_minimum = 0.0;
        SqrtAxis { axis }
    }

    /// The scale and offset of the square-root transform for the current actual range and screen ends.
    fn update_sqrt_transform(&mut self) {
        let c = &mut self.axis;
        let (lo, hi) = (c.actual_minimum().max(0.0).sqrt(), c.actual_maximum().max(0.0).sqrt());
        let (da, db) = c.data_screen_range();
        if hi > lo && db != da {
            let scale = (db - da) / (hi - lo);
            c.set_scale_and_offset(scale, lo - da / scale);
        }
        let (min, max) = (c.actual_minimum(), c.actual_maximum());
        c.set_clip_range(min, max);
    }
}

impl Axis for SqrtAxis {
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

    fn is_valid_value(&self, value: f64) -> bool {
        value >= 0.0 && self.axis.is_valid_value_default(value)
    }

    fn update_transform(&mut self, plot_area: PlotterRect) {
        // The ends, margins and screen length as any axis, then this axis' own scale.
        defaults::update_transform(&mut self.axis, plot_area);
        self.update_sqrt_transform();
    }

    fn transform(&self, x: f64) -> f64 {
        (x.signum() * x.abs().sqrt() - self.axis.offset()) * self.axis.scale()
    }

    fn inverse_transform(&self, sx: f64) -> f64 {
        let u = if self.axis.scale() != 0.0 { sx / self.axis.scale() + self.axis.offset() } else { self.axis.offset() };
        u * u.abs()
    }
}
