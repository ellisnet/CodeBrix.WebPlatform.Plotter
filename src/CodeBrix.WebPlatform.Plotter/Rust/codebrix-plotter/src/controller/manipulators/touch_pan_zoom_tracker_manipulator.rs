//! `TouchPanZoomTrackerManipulator`: the default touch binding.

use super::tracker_manipulator::{find_drawn_tracker_hit, TrackerOutcome, TrackerSettings};
use super::touch_manipulator::apply_touch_delta;
use super::{deref_to_plot_manipulator, ManipulatorBase, PlotManipulator};
use crate::controller::{axis_actions, PlotView};
use crate::input::PlotterTouchEventArgs;
use crate::ScreenPoint;

/// The default touch behaviour (C# `TouchPanZoomTrackerManipulator`, bound by
/// `PlotCommands::pan_zoom_track_by_touch`):
///
/// - a one-finger drag PANS (the plot stays under the finger);
/// - a two-finger pinch ZOOMS about the centre of the pinch (moving the pinch also pans);
/// - a tap, or a touch-and-hold that does not move further than `touch_slop` (10 units), shows
///   the snapping TRACKER; releasing hides it;
/// - once a touch moves beyond `touch_slop`, or a second finger goes down, it is a pan / pinch:
///   the tracker is hidden and not shown again for that touch.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TouchPanZoomTrackerManipulator {
    /// The axes and start position.
    pub manipulator: PlotManipulator,
    /// How far a touch may move and still be a tap or hold, in screen units (C# `TouchSlop`,
    /// default 10).
    pub touch_slop: f64,
    /// The tracker snaps to data points (C# `Snap`, default true).
    pub snap: bool,
    /// The tracker shows data points only (C# `PointsOnly`, default false).
    pub points_only: bool,
    /// The touch's state; read through the getters.
    pub computed: TouchPanZoomTrackerManipulatorComputed,
}

/// The state of a [`TouchPanZoomTrackerManipulator`] (read through its getters).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TouchPanZoomTrackerManipulatorComputed {
    pub(crate) tracking: bool,
    pub(crate) panning: bool,
    pub(crate) current_series: Option<usize>,
    pub(crate) start: ScreenPoint,
}

impl Default for TouchPanZoomTrackerManipulator {
    fn default() -> TouchPanZoomTrackerManipulator {
        TouchPanZoomTrackerManipulator {
            manipulator: PlotManipulator::default(),
            touch_slop: 10.0,
            snap: true,
            points_only: false,
            computed: TouchPanZoomTrackerManipulatorComputed::default(),
        }
    }
}
deref_to_plot_manipulator!(TouchPanZoomTrackerManipulator);

impl TouchPanZoomTrackerManipulator {
    /// The manipulator with the C# defaults (C# `new TouchPanZoomTrackerManipulator(plotView)`).
    pub fn new() -> TouchPanZoomTrackerManipulator {
        TouchPanZoomTrackerManipulator::default()
    }

    /// True while the tracker is shown for this touch.
    pub fn is_tracking(&self) -> bool {
        self.computed.tracking
    }

    /// True once the touch became a pan or pinch.
    pub fn is_panning(&self) -> bool {
        self.computed.panning
    }

    fn settings(&self) -> TrackerSettings {
        TrackerSettings { points_only: self.points_only, snap: self.snap, ..TrackerSettings::default() }
    }

    fn show_tracker(&mut self, view: &mut dyn PlotView, position: ScreenPoint) {
        let Some(model) = view.actual_model() else { return };
        let settings = self.settings();
        let outcome = find_drawn_tracker_hit(&model, &settings, &mut self.computed.current_series, position);
        if let TrackerOutcome::Show(h) = outcome {
            view.show_tracker(h);
            self.computed.tracking = true;
        }
    }
}

impl ManipulatorBase<PlotterTouchEventArgs> for TouchPanZoomTrackerManipulator {
    fn started(&mut self, view: &mut dyn PlotView, e: &mut PlotterTouchEventArgs) {
        let Some(model) = view.actual_model() else { return };
        self.manipulator.assign_axes(&model.borrow(), e.position);
        self.computed = TouchPanZoomTrackerManipulatorComputed { start: e.position, ..Default::default() };
        self.show_tracker(view, e.position);
        e.handled = true;
    }

    /// While the touch is still a tap or hold, a move within `touch_slop` changes nothing and is
    /// NOT handled. A move beyond it hides the tracker and pans by the whole move since the touch
    /// started (the plot catches up with the finger); a second finger hides the
    /// tracker, and the pinch acts from the next move on. From then on every move pans / zooms
    /// and is handled (all as observed in .NET).
    fn delta(&mut self, view: &mut dyn PlotView, e: &mut PlotterTouchEventArgs) {
        if !self.computed.panning {
            let fingers = e.current_touches.as_ref().map_or(1, |t| t.len());
            if fingers > 1 {
                self.computed.panning = true;
                self.computed.tracking = false;
                view.hide_tracker();
                return;
            }
            if e.position.distance_to(self.computed.start) <= self.touch_slop {
                return;
            }
            self.computed.panning = true;
            self.computed.tracking = false;
            view.hide_tracker();
            // The first pan catches up with the finger: the move since the touch started.
            let Some(model) = view.actual_model() else { return };
            let (x, y) = (self.manipulator.x_axis(), self.manipulator.y_axis());
            axis_actions::pan_axes(&mut model.borrow_mut(), x, y, self.computed.start, e.position);
            view.invalidate_plot(false);
            e.handled = true;
            return;
        }
        let Some(model) = view.actual_model() else { return };
        apply_touch_delta(&mut model.borrow_mut(), &self.manipulator, e);
        view.invalidate_plot(false);
        e.handled = true;
    }

    /// Hides the tracker unless the touch became a pan (then it is hidden already).
    fn completed(&mut self, view: &mut dyn PlotView, e: &mut PlotterTouchEventArgs) {
        if !self.computed.panning {
            view.hide_tracker();
            self.computed.tracking = false;
        }
        e.handled = true;
    }

    /// A cancelled touch hides its tracker; what it panned or zoomed stays.
    fn cancelled(&mut self, view: &mut dyn PlotView, _e: &mut PlotterTouchEventArgs) {
        if self.computed.tracking {
            view.hide_tracker();
            self.computed.tracking = false;
        }
    }

    /// While the touch shows the tracker (a tap or hold), it looks again at the finger's last
    /// position; a tracker that finds nothing there now hides.
    fn refresh(&mut self, view: &mut dyn PlotView, e: &mut PlotterTouchEventArgs) {
        if !self.computed.tracking || self.computed.panning {
            return;
        }
        self.computed.tracking = false;
        self.show_tracker(view, e.position);
        if !self.computed.tracking {
            view.hide_tracker();
        }
    }
}
