//! `PointProjector`: data points to screen points for a series that draws many of them
//! (large data). On two base linear axes ([`Axis::linear_transform`]) it checks and
//! transforms a point with plain arithmetic; on any other pair it asks the axes, exactly as
//! `is_valid_value` + `transform_xy` do. Both give the same screen point to the last bit.

use crate::axes::{Axis, AxisCommon};
use crate::{DataPoint, ScreenPoint};

/// Checks and transforms data points on an x and a y axis (see the module's text).
#[derive(Clone, Copy)]
pub(crate) enum PointProjector<'a> {
    /// Two base linear axes: their filters (for the validity) and their transforms.
    Linear {
        /// The x axis' members (its filter range and function).
        x: &'a AxisCommon,
        /// The y axis' members.
        y: &'a AxisCommon,
        /// x scale and offset.
        sx: f64,
        ox: f64,
        /// y scale and offset.
        sy: f64,
        oy: f64,
        /// True when the x axis is vertical (a transposed plot: screen x comes from the y value).
        transposed: bool,
    },
    /// Any other pair: through the axes' own (virtual) members.
    General { x: &'a dyn Axis, y: &'a dyn Axis },
}

impl<'a> PointProjector<'a> {
    /// The projector of an x and a y axis.
    pub(crate) fn new(x: &'a dyn Axis, y: &'a dyn Axis) -> PointProjector<'a> {
        match (x.linear_transform(), y.linear_transform()) {
            (Some((sx, ox)), Some((sy, oy))) => PointProjector::Linear { x: x.common(), y: y.common(), sx, ox, sy, oy, transposed: x.common().is_vertical() },
            _ => PointProjector::General { x, y },
        }
    }

    /// True when both values can be shown (the axes' `is_valid_value`).
    #[inline]
    pub(crate) fn is_valid(&self, px: f64, py: f64) -> bool {
        match self {
            PointProjector::Linear { x, y, .. } => x.is_valid_value_default(px) && y.is_valid_value_default(py),
            PointProjector::General { x, y } => x.is_valid_value(px) && y.is_valid_value(py),
        }
    }

    /// The filter ranges `((x_min, x_max), (y_min, y_max))` when the projector is linear and neither
    /// axis has a filter function: a value is then valid exactly when it is finite and strictly
    /// inside its axis' range (`AxisCommon::is_valid_value_default`).
    pub(crate) fn plain_filter_ranges(&self) -> Option<((f64, f64), (f64, f64))> {
        match self {
            PointProjector::Linear { x, y, .. } if x.filter_function.is_none() && y.filter_function.is_none() => Some(((x.filter_min_value, x.filter_max_value), (y.filter_min_value, y.filter_max_value))),
            _ => None,
        }
    }

    /// The screen point of a data point (the axes' `transform_xy`), whether or not it is valid.
    #[inline]
    pub(crate) fn transform(&self, p: DataPoint) -> ScreenPoint {
        match *self {
            PointProjector::Linear { sx, ox, sy, oy, transposed, .. } => {
                let (a, b) = ((p.x - ox) * sx, (p.y - oy) * sy);
                if transposed {
                    ScreenPoint::new(b, a)
                } else {
                    ScreenPoint::new(a, b)
                }
            }
            PointProjector::General { x, y } => x.transform_xy(p.x, p.y, y),
        }
    }

    /// The screen point of a data point both axes can show, else `None`.
    #[inline]
    pub(crate) fn project(&self, p: DataPoint) -> Option<ScreenPoint> {
        self.is_valid(p.x, p.y).then(|| self.transform(p))
    }

    /// Calls `f` with the screen point of every data point in order (`None` for a point the axes
    /// cannot show: [`project`](Self::project) of each). On linear axes without a filter function
    /// the loop is plain arithmetic, decided once for the whole slice.
    #[inline]
    pub(crate) fn for_each(&self, points: &[DataPoint], mut f: impl FnMut(Option<ScreenPoint>)) {
        if let (Some(((x0, x1), (y0, y1))), PointProjector::Linear { sx, ox, sy, oy, transposed, .. }) = (self.plain_filter_ranges(), *self) {
            for p in points {
                let (px, py) = (p.x, p.y);
                if px.is_finite() && px > x0 && px < x1 && py.is_finite() && py > y0 && py < y1 {
                    let (a, b) = ((px - ox) * sx, (py - oy) * sy);
                    f(Some(if transposed { ScreenPoint::new(b, a) } else { ScreenPoint::new(a, b) }));
                } else {
                    f(None);
                }
            }
        } else {
            for p in points {
                f(self.project(*p));
            }
        }
    }

    /// True when the projector takes the arithmetic path (tests).
    #[cfg(test)]
    pub(crate) fn is_linear(&self) -> bool {
        matches!(self, PointProjector::Linear { .. })
    }
}
