//! `ResetManipulator`: the reset at a point.

use super::{deref_to_plot_manipulator, ManipulatorBase, PlotManipulator};
use crate::controller::{axis_actions, PlotView};
use crate::input::PlotterMouseEventArgs;

/// Resets the axes when it starts (C# `ResetManipulator`, run by `PlotCommands::reset_at`). As
/// observed in .NET, EVERY axis is reset, not only those under the point (in a model of stacked
/// sub-plots, a reset in one resets all); the axes under the point are still recorded.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ResetManipulator {
    /// The axes and start position.
    pub manipulator: PlotManipulator,
}
deref_to_plot_manipulator!(ResetManipulator);

impl ResetManipulator {
    /// A reset manipulator (C# `new ResetManipulator(plotView)`).
    pub fn new() -> ResetManipulator {
        ResetManipulator::default()
    }
}

impl ManipulatorBase<PlotterMouseEventArgs> for ResetManipulator {
    fn started(&mut self, view: &mut dyn PlotView, e: &mut PlotterMouseEventArgs) {
        let Some(model) = view.actual_model() else { return };
        {
            let mut m = model.borrow_mut();
            self.manipulator.assign_axes(&m, e.position);
            axis_actions::reset_all(&mut m);
        }
        view.invalidate_plot(false);
        e.handled = true;
    }
}
