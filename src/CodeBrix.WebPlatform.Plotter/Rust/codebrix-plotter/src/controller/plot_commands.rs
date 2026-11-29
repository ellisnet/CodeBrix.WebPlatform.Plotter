//! `PlotCommands`: the ready-made commands (C# static class `PlotCommands`).

use super::manipulators::{
    PanManipulator, ResetManipulator, TouchManipulator, TouchPanZoomTrackerManipulator, TouchTrackerManipulator, TrackerManipulator, ZoomRectangleManipulator,
    ZoomStepManipulator,
};
use super::{axis_actions, DelegatePlotCommand, ManipulatorBase, PlotController, PlotView};
use crate::input::{PlotterKeyEventArgs, PlotterMouseDownEventArgs, PlotterMouseEventArgs, PlotterMouseWheelEventArgs, PlotterTouchEventArgs};

/// The ready-made commands (C# static class `PlotCommands`; its properties are functions here,
/// each returning the command - clones of one command compare equal). Names are the C# ones
/// (`DelegatePlotCommand::name`). `CopyCode` does not exist: this library emits no source code.
///
/// The argument kind of each is C#'s: `reset` and the key steps are KEY commands; `reset_at`,
/// `zoom_in_at` and `zoom_out_at` are MOUSE commands (bindable to a press); the trackers and
/// `pan_at` / `zoom_rectangle` are PRESS commands; the hover trackers are MOUSE commands for the
/// mouse-enter gesture; the wheel and touch commands take their own arguments.
#[derive(Clone, Copy, Debug)]
pub struct PlotCommands;

/// The keyboard pan step, as a fraction of the plot area (C#'s PanLeft ... = 0.1; Fine = 0.01).
const PAN_STEP: f64 = 0.1;
const PAN_STEP_FINE: f64 = 0.01;
/// The keyboard zoom factor about the middle: 1 + 0.12 per step (Fine: 1 + 0.012).
const ZOOM_STEP: f64 = 0.12;
/// The wheel step per unit of delta (120 per notch: 0.12 per notch); Fine is a tenth.
const WHEEL_STEP: f64 = 0.001;
/// The ZoomInAt / ZoomOutAt step.
const ZOOM_AT_STEP: f64 = 0.05;

fn key_pan(name: &'static str, id: u64, dx: f64, dy: f64) -> DelegatePlotCommand<PlotterKeyEventArgs> {
    DelegatePlotCommand::built_in(id, name, move |view: &mut dyn PlotView, _c: &mut PlotController, e: &mut PlotterKeyEventArgs| {
        let Some(model) = view.actual_model() else { return };
        {
            let mut m = model.borrow_mut();
            let pa = m.plot_area();
            axis_actions::pan_all(&mut m, dx * pa.width, dy * pa.height);
        }
        view.invalidate_plot(false);
        e.handled = true;
    })
}

fn key_zoom(name: &'static str, id: u64, factor: f64) -> DelegatePlotCommand<PlotterKeyEventArgs> {
    DelegatePlotCommand::built_in(id, name, move |view: &mut dyn PlotView, _c: &mut PlotController, e: &mut PlotterKeyEventArgs| {
        let Some(model) = view.actual_model() else { return };
        axis_actions::zoom_all(&mut model.borrow_mut(), 1.0 + factor * ZOOM_STEP);
        view.invalidate_plot(false);
        e.handled = true;
    })
}

fn wheel_zoom(name: &'static str, id: u64, fine: bool) -> DelegatePlotCommand<PlotterMouseWheelEventArgs> {
    DelegatePlotCommand::built_in(id, name, move |view: &mut dyn PlotView, _c: &mut PlotController, e: &mut PlotterMouseWheelEventArgs| {
        let factor = if fine { 0.1 } else { 1.0 };
        let mut m = ZoomStepManipulator::new(e.delta as f64 * WHEEL_STEP * factor, fine);
        m.started(view, &mut e.mouse);
    })
}

fn zoom_at(name: &'static str, id: u64, step: f64) -> DelegatePlotCommand<PlotterMouseEventArgs> {
    DelegatePlotCommand::built_in(id, name, move |view: &mut dyn PlotView, _c: &mut PlotController, e: &mut PlotterMouseEventArgs| {
        let mut m = ZoomStepManipulator::new(step, false);
        m.started(view, e);
    })
}

fn press_tracker(name: &'static str, id: u64, snap: bool, points_only: bool) -> DelegatePlotCommand<PlotterMouseDownEventArgs> {
    DelegatePlotCommand::built_in(id, name, move |view: &mut dyn PlotView, c: &mut PlotController, e: &mut PlotterMouseDownEventArgs| {
        let m = TrackerManipulator { snap, points_only, ..TrackerManipulator::new() };
        c.add_mouse_manipulator(view, Box::new(m), e);
    })
}

fn hover_tracker(name: &'static str, id: u64, snap: bool, points_only: bool) -> DelegatePlotCommand<PlotterMouseEventArgs> {
    DelegatePlotCommand::built_in(id, name, move |view: &mut dyn PlotView, c: &mut PlotController, e: &mut PlotterMouseEventArgs| {
        let m = TrackerManipulator { snap, points_only, lock_to_initial_series: false, ..TrackerManipulator::new() };
        c.add_hover_manipulator(view, Box::new(m), e);
    })
}

fn touch_tracker(name: &'static str, id: u64, snap: bool, points_only: bool) -> DelegatePlotCommand<PlotterTouchEventArgs> {
    DelegatePlotCommand::built_in(id, name, move |view: &mut dyn PlotView, c: &mut PlotController, e: &mut PlotterTouchEventArgs| {
        let m = TouchTrackerManipulator { snap, points_only, lock_to_initial_series: false, ..TouchTrackerManipulator::new() };
        c.add_touch_manipulator(view, Box::new(m), e);
    })
}

impl PlotCommands {
    /// Resets every axis (C# `Reset`; default keys A and Home).
    pub fn reset() -> DelegatePlotCommand<PlotterKeyEventArgs> {
        DelegatePlotCommand::built_in(1, "Reset", |view: &mut dyn PlotView, _c: &mut PlotController, e: &mut PlotterKeyEventArgs| {
            let Some(model) = view.actual_model() else { return };
            axis_actions::reset_all(&mut model.borrow_mut());
            view.invalidate_plot(false);
            e.handled = true;
        })
    }

    /// Resets the axes under the pointer (C# `ResetAt`; web default: left double-click).
    pub fn reset_at() -> DelegatePlotCommand<PlotterMouseEventArgs> {
        DelegatePlotCommand::built_in(2, "ResetAt", |view: &mut dyn PlotView, _c: &mut PlotController, e: &mut PlotterMouseEventArgs| {
            ResetManipulator::new().started(view, e);
        })
    }

    /// Pans the axes under the pointer while it is dragged (C# `PanAt`; web default: left drag).
    pub fn pan_at() -> DelegatePlotCommand<PlotterMouseDownEventArgs> {
        DelegatePlotCommand::built_in(3, "PanAt", |view: &mut dyn PlotView, c: &mut PlotController, e: &mut PlotterMouseDownEventArgs| {
            c.add_mouse_manipulator(view, Box::new(PanManipulator::new()), e);
        })
    }

    /// Pans left by a tenth of the plot area (C# `PanLeft`; the Left arrow).
    pub fn pan_left() -> DelegatePlotCommand<PlotterKeyEventArgs> {
        key_pan("PanLeft", 4, -PAN_STEP, 0.0)
    }

    /// Pans right by a tenth of the plot area (C# `PanRight`; the Right arrow).
    pub fn pan_right() -> DelegatePlotCommand<PlotterKeyEventArgs> {
        key_pan("PanRight", 5, PAN_STEP, 0.0)
    }

    /// Pans up by a tenth of the plot area (C# `PanUp`; the Up arrow).
    pub fn pan_up() -> DelegatePlotCommand<PlotterKeyEventArgs> {
        key_pan("PanUp", 6, 0.0, -PAN_STEP)
    }

    /// Pans down by a tenth of the plot area (C# `PanDown`; the Down arrow).
    pub fn pan_down() -> DelegatePlotCommand<PlotterKeyEventArgs> {
        key_pan("PanDown", 7, 0.0, PAN_STEP)
    }

    /// Pans left by a hundredth of the plot area (C# `PanLeftFine`; Ctrl + Left).
    pub fn pan_left_fine() -> DelegatePlotCommand<PlotterKeyEventArgs> {
        key_pan("PanLeftFine", 8, -PAN_STEP_FINE, 0.0)
    }

    /// Pans right by a hundredth of the plot area (C# `PanRightFine`; Ctrl + Right).
    pub fn pan_right_fine() -> DelegatePlotCommand<PlotterKeyEventArgs> {
        key_pan("PanRightFine", 9, PAN_STEP_FINE, 0.0)
    }

    /// Pans up by a hundredth of the plot area (C# `PanUpFine`; Ctrl + Up).
    pub fn pan_up_fine() -> DelegatePlotCommand<PlotterKeyEventArgs> {
        key_pan("PanUpFine", 10, 0.0, -PAN_STEP_FINE)
    }

    /// Pans down by a hundredth of the plot area (C# `PanDownFine`; Ctrl + Down).
    pub fn pan_down_fine() -> DelegatePlotCommand<PlotterKeyEventArgs> {
        key_pan("PanDownFine", 11, 0.0, PAN_STEP_FINE)
    }

    /// Draws a zoom rectangle while the pointer is dragged and zooms to it (C# `ZoomRectangle`;
    /// web default: Shift + left drag).
    pub fn zoom_rectangle() -> DelegatePlotCommand<PlotterMouseDownEventArgs> {
        DelegatePlotCommand::built_in(12, "ZoomRectangle", |view: &mut dyn PlotView, c: &mut PlotController, e: &mut PlotterMouseDownEventArgs| {
            c.add_mouse_manipulator(view, Box::new(ZoomRectangleManipulator::new()), e);
        })
    }

    /// Zooms about the pointer by the wheel's turn (C# `ZoomWheel`; the wheel).
    pub fn zoom_wheel() -> DelegatePlotCommand<PlotterMouseWheelEventArgs> {
        wheel_zoom("ZoomWheel", 13, false)
    }

    /// Zooms about the pointer by the wheel's turn, in finer steps (C# `ZoomWheelFine`; Ctrl +
    /// wheel).
    pub fn zoom_wheel_fine() -> DelegatePlotCommand<PlotterMouseWheelEventArgs> {
        wheel_zoom("ZoomWheelFine", 14, true)
    }

    /// Zooms in one step about the pointer (C# `ZoomInAt`; desktop preset: XButton1).
    pub fn zoom_in_at() -> DelegatePlotCommand<PlotterMouseEventArgs> {
        zoom_at("ZoomInAt", 15, ZOOM_AT_STEP)
    }

    /// Zooms out one step about the pointer (C# `ZoomOutAt`; desktop preset: XButton2).
    pub fn zoom_out_at() -> DelegatePlotCommand<PlotterMouseEventArgs> {
        zoom_at("ZoomOutAt", 16, -ZOOM_AT_STEP)
    }

    /// Zooms in about the middle (C# `ZoomIn`; the Add key).
    pub fn zoom_in() -> DelegatePlotCommand<PlotterKeyEventArgs> {
        key_zoom("ZoomIn", 17, 1.0)
    }

    /// Zooms out about the middle (C# `ZoomOut`; the Subtract key).
    pub fn zoom_out() -> DelegatePlotCommand<PlotterKeyEventArgs> {
        key_zoom("ZoomOut", 18, -1.0)
    }

    /// Zooms in about the middle in a finer step (C# `ZoomInFine`; Ctrl + Add).
    pub fn zoom_in_fine() -> DelegatePlotCommand<PlotterKeyEventArgs> {
        key_zoom("ZoomInFine", 19, 0.1)
    }

    /// Zooms out about the middle in a finer step (C# `ZoomOutFine`; Ctrl + Subtract).
    pub fn zoom_out_fine() -> DelegatePlotCommand<PlotterKeyEventArgs> {
        key_zoom("ZoomOutFine", 20, -0.1)
    }

    /// Shows the tracker, between data points too, while the button is held (C# `Track`;
    /// desktop preset: Ctrl + left).
    pub fn track() -> DelegatePlotCommand<PlotterMouseDownEventArgs> {
        press_tracker("Track", 21, false, false)
    }

    /// Shows the tracker snapping to the nearest data point while the button is held (C#
    /// `SnapTrack`; desktop preset: left).
    pub fn snap_track() -> DelegatePlotCommand<PlotterMouseDownEventArgs> {
        press_tracker("SnapTrack", 22, true, false)
    }

    /// Shows the tracker on data points only while the button is held (C# `PointsOnlyTrack`;
    /// desktop preset: Shift + left).
    pub fn points_only_track() -> DelegatePlotCommand<PlotterMouseDownEventArgs> {
        press_tracker("PointsOnlyTrack", 23, false, true)
    }

    /// Shows the tracker, between data points too, while the pointer hovers (C# `HoverTrack`).
    pub fn hover_track() -> DelegatePlotCommand<PlotterMouseEventArgs> {
        hover_tracker("HoverTrack", 24, false, false)
    }

    /// Shows the snapping tracker while the pointer hovers (C# `HoverSnapTrack`; web default).
    pub fn hover_snap_track() -> DelegatePlotCommand<PlotterMouseEventArgs> {
        hover_tracker("HoverSnapTrack", 25, true, false)
    }

    /// Shows the tracker on data points only while the pointer hovers (C#
    /// `HoverPointsOnlyTrack`).
    pub fn hover_points_only_track() -> DelegatePlotCommand<PlotterMouseEventArgs> {
        hover_tracker("HoverPointsOnlyTrack", 26, false, true)
    }

    /// One finger pans, a pinch zooms; no tracker (C# `PanZoomByTouch`).
    pub fn pan_zoom_by_touch() -> DelegatePlotCommand<PlotterTouchEventArgs> {
        DelegatePlotCommand::built_in(27, "PanZoomByTouch", |view: &mut dyn PlotView, c: &mut PlotController, e: &mut PlotterTouchEventArgs| {
            c.add_touch_manipulator(view, Box::new(TouchManipulator::new()), e);
        })
    }

    /// The snapping tracker under a finger; no pan (C# `SnapTrackTouch`).
    pub fn snap_track_touch() -> DelegatePlotCommand<PlotterTouchEventArgs> {
        touch_tracker("SnapTrackTouch", 28, true, false)
    }

    /// The tracker on data points only under a finger; no pan (C# `PointsOnlyTrackTouch`).
    pub fn points_only_track_touch() -> DelegatePlotCommand<PlotterTouchEventArgs> {
        touch_tracker("PointsOnlyTrackTouch", 29, false, true)
    }

    /// The default touch behaviour: one finger pans, a pinch zooms about its centre, a tap or
    /// hold shows the snapping tracker (C# `PanZoomTrackByTouch`; see
    /// [`TouchPanZoomTrackerManipulator`]).
    pub fn pan_zoom_track_by_touch() -> DelegatePlotCommand<PlotterTouchEventArgs> {
        DelegatePlotCommand::built_in(30, "PanZoomTrackByTouch", |view: &mut dyn PlotView, c: &mut PlotController, e: &mut PlotterTouchEventArgs| {
            c.add_touch_manipulator(view, Box::new(TouchPanZoomTrackerManipulator::new()), e);
        })
    }
}
