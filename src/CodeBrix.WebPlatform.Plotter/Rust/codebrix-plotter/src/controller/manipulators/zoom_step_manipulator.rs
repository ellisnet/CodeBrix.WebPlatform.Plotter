//! `ZoomStepManipulator`: one zoom step about a point (the wheel, ZoomInAt / ZoomOutAt).

use super::{deref_to_plot_manipulator, ManipulatorBase, PlotManipulator};
use crate::controller::{axis_actions, PlotView};
use crate::input::PlotterMouseEventArgs;

/// Zooms the axes under a point by one step about that point (C# `ZoomStepManipulator`, run by
/// `PlotCommands::zoom_wheel`, `zoom_wheel_fine`, `zoom_in_at`, `zoom_out_at`). With `s` the step
/// (three times the step with `fine_control`), the factor is `1 + s` for a positive step and
/// `1 / (1 - s)` for a negative one, so a step out undoes the same step in (observed: a wheel
/// notch of 120 zooms by 1.12 and back by 1 / 1.12).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ZoomStepManipulator {
    /// The axes and start position.
    pub manipulator: PlotManipulator,
    /// Finer steps (C# `FineControl`, default false).
    pub fine_control: bool,
    /// The step: positive zooms in (C# `Step`, default 0).
    pub step: f64,
}
deref_to_plot_manipulator!(ZoomStepManipulator);

impl ZoomStepManipulator {
    /// A zoom-step manipulator (C# `new ZoomStepManipulator(plotView)`).
    pub fn new(step: f64, fine_control: bool) -> ZoomStepManipulator {
        ZoomStepManipulator { step, fine_control, ..Default::default() }
    }
}

impl ManipulatorBase<PlotterMouseEventArgs> for ZoomStepManipulator {
    fn started(&mut self, view: &mut dyn PlotView, e: &mut PlotterMouseEventArgs) {
        let Some(model) = view.actual_model() else { return };
        {
            let mut m = model.borrow_mut();
            self.manipulator.assign_axes(&m, e.position);
            if !self.manipulator.any_zoom_enabled(&m) {
                return;
            }
            let current = self.manipulator.inverse_transform(&m, e.position.x, e.position.y);
            let mut scale = self.step;
            if self.fine_control {
                scale *= 3.0;
            }
            let scale = if scale >= 0.0 { 1.0 + scale } else { 1.0 / (1.0 - scale) };
            axis_actions::zoom_axes_at(&mut m, self.manipulator.x_axis(), self.manipulator.y_axis(), scale, scale, current);
        }
        view.invalidate_plot(false);
        e.handled = true;
    }
}
