//! The controller (C#: `PlotController`, `PlotCommands`, the command and binding types, the
//! manipulators, the view interfaces, all in the root `CodeBrix.Plotter` namespace), and the
//! [`SharedPlotModel`] handle a view and an application both hold. Browser-free: a view (the
//! package's `PlotCanvas`, or one of a developer's own) turns its events into
//! [`crate::input`] values and calls the controller's `handle_*` methods with itself as the
//! [`PlotView`]. Everything here is re-exported at the crate root; the manipulators also stay
//! reachable as `codebrix_plotter::manipulators`.

pub(crate) mod axis_actions;
mod commands;
mod default_bindings;
pub mod manipulators;
mod plot_commands;
mod plot_controller;
mod plot_view;
mod shared_plot_model;

pub use commands::{DelegatePlotCommand, InputCommandBinding, IntoViewCommand, PlotCommandHandler, ViewCommand};
pub use manipulators::{
    AxisPreference, ManipulatorBase, PanManipulator, PanManipulatorComputed, PlotManipulator, PlotManipulatorComputed, ResetManipulator, TouchManipulator, TouchPanZoomTrackerManipulator, TouchTrackerManipulator,
    TouchManipulatorComputed, TouchPanZoomTrackerManipulatorComputed, TrackerManipulator, TrackerManipulatorComputed, ZoomRectangleManipulator,
    ZoomRectangleManipulatorComputed, ZoomStepManipulator,
};
pub use plot_commands::PlotCommands;
pub use plot_controller::{MouseManipulatorBox, PlotController, PlotterInputEvent, TouchManipulatorBox};
pub use plot_view::PlotView;
pub use shared_plot_model::{RedrawRequest, RedrawToken, SharedPlotModel};

#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_bindings;
#[cfg(test)]
mod tests_mouse;
#[cfg(test)]
mod tests_robustness;
#[cfg(test)]
mod tests_support;
#[cfg(test)]
mod tests_touch;
#[cfg(test)]
mod tests_tracker;
