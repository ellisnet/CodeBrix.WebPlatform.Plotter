//! Manipulators (C# `ManipulatorBase<T>`, `PlotManipulator<T>`, `MouseManipulator` and the
//! concrete ones): the state of one gesture in progress - a drag that pans, a zoom rectangle
//! being drawn, a tracker following the pointer, a touch. A command creates one and hands it to
//! the controller (`add_mouse_manipulator` ...), which feeds it the following events until the
//! gesture completes.
//!
//! Manipulators hold no reference to the view: the view is passed to every call. The axes they
//! act on are INDICES into the model's axes, found when the gesture starts.

mod pan_manipulator;
mod reset_manipulator;
mod touch_manipulator;
mod touch_pan_zoom_tracker_manipulator;
mod tracker_manipulator;
mod zoom_rectangle_manipulator;
mod zoom_step_manipulator;

pub use pan_manipulator::PanManipulator;
pub use reset_manipulator::ResetManipulator;
pub use touch_manipulator::TouchManipulator;
pub use touch_pan_zoom_tracker_manipulator::TouchPanZoomTrackerManipulator;
pub use tracker_manipulator::{TouchTrackerManipulator, TrackerManipulator};
pub use zoom_rectangle_manipulator::ZoomRectangleManipulator;
pub use zoom_step_manipulator::ZoomStepManipulator;
pub use pan_manipulator::PanManipulatorComputed;
pub use touch_manipulator::TouchManipulatorComputed;
pub use touch_pan_zoom_tracker_manipulator::TouchPanZoomTrackerManipulatorComputed;
pub use tracker_manipulator::TrackerManipulatorComputed;
pub use zoom_rectangle_manipulator::ZoomRectangleManipulatorComputed;

use super::PlotView;
use crate::{DataPoint, PlotModel, ScreenPoint};

/// One gesture in progress over events of type `T` (C# `ManipulatorBase<T>`): started by the
/// command that created it, then fed every delta (move) until completed. Every method does
/// nothing by default. Implement it for a manipulator of your own and add it with
/// `PlotController::add_mouse_manipulator` (or the hover / touch twins).
pub trait ManipulatorBase<T> {
    /// The gesture starts (C# `Started(e)`).
    fn started(&mut self, view: &mut dyn PlotView, e: &mut T) {
        let _ = (view, e);
    }
    /// The gesture moves (C# `Delta(e)`).
    fn delta(&mut self, view: &mut dyn PlotView, e: &mut T) {
        let _ = (view, e);
    }
    /// The gesture ends (C# `Completed(e)`); the controller then drops the manipulator.
    fn completed(&mut self, view: &mut dyn PlotView, e: &mut T) {
        let _ = (view, e);
    }
    /// The gesture was CANCELLED (no C# counterpart: the browser took the pointer away - a touch
    /// taken over by a browser gesture, a lost pointer capture): end it WITHOUT acting (a zoom
    /// rectangle does not zoom); the controller then drops the manipulator and itself hides the
    /// zoom rectangle and resets the cursor. What a move already did (a pan) stays. By default
    /// nothing more happens.
    fn cancelled(&mut self, view: &mut dyn PlotView, e: &mut T) {
        let _ = (view, e);
    }
    /// The plot changed under a gesture in progress (no C# counterpart: the view's area, the
    /// axes or the data changed - a key pan, a programmatic zoom, new data): a manipulator that
    /// shows something for the position (a tracker) looks again at the last position, `e`. By
    /// default nothing happens; nothing here may invalidate the plot.
    fn refresh(&mut self, view: &mut dyn PlotView, e: &mut T) {
        let _ = (view, e);
    }
}

/// Which axis a manipulator prefers (C# `AxisPreference`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum AxisPreference {
    /// Both axes under the point.
    #[default]
    None,
    /// The horizontal (x) axis only.
    X,
    /// The vertical (y) axis only.
    Y,
}

/// What every plot manipulator shares (C# abstract classes `PlotManipulator<T>` and
/// `MouseManipulator`): the axes it acts on (indices into the model's axes, found under the
/// start position) and the position where the gesture started. Each manipulator holds one as
/// `manipulator` and dereferences to it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PlotManipulator {
    /// Which axis to act on (C# `AxisPreference`, default `None`: both).
    pub axis_preference: AxisPreference,
    /// What the manipulator found (the axes, the start position); read through the getters.
    pub computed: PlotManipulatorComputed,
}

/// The values a [`PlotManipulator`] finds when its gesture starts (read through its getters).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PlotManipulatorComputed {
    pub(crate) x_axis: Option<usize>,
    pub(crate) y_axis: Option<usize>,
    pub(crate) start_position: ScreenPoint,
}

impl PlotManipulator {
    /// The x axis acted on (C# `XAxis`): an index into the model's axes.
    pub fn x_axis(&self) -> Option<usize> {
        self.computed.x_axis
    }

    /// The y axis acted on (C# `YAxis`): an index into the model's axes.
    pub fn y_axis(&self) -> Option<usize> {
        self.computed.y_axis
    }

    /// Where the gesture started (C# `MouseManipulator.StartPosition`).
    pub fn start_position(&self) -> ScreenPoint {
        self.computed.start_position
    }

    /// Records the start position and finds the axes under it (C# `AssignAxes(position)` with
    /// what `MouseManipulator.Started` does), honouring `axis_preference`.
    pub fn assign_axes(&mut self, model: &PlotModel, position: ScreenPoint) {
        self.computed.start_position = position;
        let (x, y) = model.get_axes_from_point(position);
        self.computed.x_axis = if self.axis_preference == AxisPreference::Y { None } else { x };
        self.computed.y_axis = if self.axis_preference == AxisPreference::X { None } else { y };
    }

    /// Sets the axes acted on directly (a manipulator of your own may choose them).
    pub fn set_axes(&mut self, x_axis: Option<usize>, y_axis: Option<usize>) {
        self.computed.x_axis = x_axis;
        self.computed.y_axis = y_axis;
    }

    /// The data point under a screen point, on the manipulator's axes (C#
    /// `InverseTransform(x, y)`); a missing axis gives 0 for its coordinate.
    pub fn inverse_transform(&self, model: &PlotModel, sx: f64, sy: f64) -> DataPoint {
        let x = self.computed.x_axis.and_then(|i| model.axes.get(i));
        let y = self.computed.y_axis.and_then(|i| model.axes.get(i));
        match (x, y) {
            (Some(x), Some(y)) => x.inverse_transform_xy(sx, sy, y),
            (Some(x), None) => {
                let s = if x.common().is_vertical() { sy } else { sx };
                DataPoint::new(x.inverse_transform(s), 0.0)
            }
            (None, Some(y)) => {
                let s = if y.common().is_horizontal() { sx } else { sy };
                DataPoint::new(0.0, y.inverse_transform(s))
            }
            (None, None) => DataPoint::new(0.0, 0.0),
        }
    }

    /// True when either axis acted on allows panning (C# `IsPanEnabled` of the axes).
    pub(crate) fn any_pan_enabled(&self, model: &PlotModel) -> bool {
        [self.computed.x_axis, self.computed.y_axis].into_iter().flatten().filter_map(|i| model.axes.get(i)).any(|a| a.common().is_pan_enabled)
    }

    /// True when either axis acted on allows zooming (C# `IsZoomEnabled` of the axes).
    pub(crate) fn any_zoom_enabled(&self, model: &PlotModel) -> bool {
        [self.computed.x_axis, self.computed.y_axis].into_iter().flatten().filter_map(|i| model.axes.get(i)).any(|a| a.common().is_zoom_enabled)
    }

    /// True when the axis exists and allows zooming.
    pub(crate) fn zoom_enabled(model: &PlotModel, axis: Option<usize>) -> bool {
        axis.and_then(|i| model.axes.get(i)).is_some_and(|a| a.common().is_zoom_enabled)
    }
}

macro_rules! deref_to_plot_manipulator {
    ($t:ty) => {
        impl std::ops::Deref for $t {
            type Target = $crate::controller::manipulators::PlotManipulator;
            fn deref(&self) -> &$crate::controller::manipulators::PlotManipulator {
                &self.manipulator
            }
        }
        impl std::ops::DerefMut for $t {
            fn deref_mut(&mut self) -> &mut $crate::controller::manipulators::PlotManipulator {
                &mut self.manipulator
            }
        }
    };
}
pub(crate) use deref_to_plot_manipulator;
