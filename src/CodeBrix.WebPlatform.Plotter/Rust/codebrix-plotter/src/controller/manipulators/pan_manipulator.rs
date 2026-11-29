//! `PanManipulator`: a drag that pans the axes under its start.

use super::{deref_to_plot_manipulator, ManipulatorBase, PlotManipulator};
use crate::controller::{axis_actions, PlotView};
use crate::input::PlotterMouseEventArgs;
use crate::{CursorType, ScreenPoint};

/// Pans the axes under the start of a mouse drag, so the plot stays under the pointer (C#
/// `PanManipulator`, bound by `PlotCommands::pan_at`). Shows the `Pan` cursor while it pans.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PanManipulator {
    /// The axes and start position.
    pub manipulator: PlotManipulator,
    /// What the pan found and follows; read through the getters.
    pub computed: PanManipulatorComputed,
}

/// The state of a [`PanManipulator`] (read through its getters).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PanManipulatorComputed {
    pub(crate) previous_position: ScreenPoint,
    pub(crate) is_pan_enabled: bool,
}
deref_to_plot_manipulator!(PanManipulator);

impl PanManipulator {
    /// A pan manipulator (C# `new PanManipulator(plotView)`).
    pub fn new() -> PanManipulator {
        PanManipulator::default()
    }

    /// The position of the previous event (C# `PreviousPosition`).
    pub fn previous_position(&self) -> ScreenPoint {
        self.computed.previous_position
    }

    /// True when an axis under the start allows panning (C# `IsPanEnabled`).
    pub fn is_pan_enabled(&self) -> bool {
        self.computed.is_pan_enabled
    }
}

impl ManipulatorBase<PlotterMouseEventArgs> for PanManipulator {
    fn started(&mut self, view: &mut dyn PlotView, e: &mut PlotterMouseEventArgs) {
        let Some(model) = view.actual_model() else { return };
        {
            let m = model.borrow();
            self.manipulator.assign_axes(&m, e.position);
            self.computed.is_pan_enabled = self.manipulator.any_pan_enabled(&m);
        }
        self.computed.previous_position = e.position;
        if self.computed.is_pan_enabled {
            view.set_cursor_type(CursorType::Pan);
            e.handled = true;
        }
    }

    fn delta(&mut self, view: &mut dyn PlotView, e: &mut PlotterMouseEventArgs) {
        if !self.computed.is_pan_enabled {
            return;
        }
        let Some(model) = view.actual_model() else { return };
        axis_actions::pan_axes(&mut model.borrow_mut(), self.manipulator.x_axis(), self.manipulator.y_axis(), self.computed.previous_position, e.position);
        view.invalidate_plot(false);
        self.computed.previous_position = e.position;
        e.handled = true;
    }

    fn completed(&mut self, view: &mut dyn PlotView, e: &mut PlotterMouseEventArgs) {
        if !self.computed.is_pan_enabled {
            return;
        }
        view.set_cursor_type(CursorType::Default);
        e.handled = true;
    }
}
