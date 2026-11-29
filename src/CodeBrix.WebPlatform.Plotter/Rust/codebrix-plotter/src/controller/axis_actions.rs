//! Every change the controller makes to axis ranges goes through the functions here: pan, zoom
//! at a point, zoom to a range, reset.
//!
//! THE EASED VIEW (`crate::animation`): a COMMAND's change (the wheel, a zoom step, the
//! zoom rectangle, a reset, the keyboard's pans and zooms) goes through
//! `PlotModel::ease_view_change`, which makes the change exactly as without animation and, when
//! `model.animation.eased_view` is on, lets the axes it moved ease to their new ranges on the
//! canvas clock. A DRAG (`pan_axes`, `pinch_axes_at`: a mouse pan, a touch pan or pinch) stays 1:1
//! under the pointer: it stops a running animation of its axes where it is and acts at once. With
//! the animations off every function does what it did before they existed.

use crate::{DataPoint, PlotModel, ScreenPoint};

/// Pans the given axes by the move from `previous` to `current` (screen units) - a DRAG: never
/// eased.
pub(crate) fn pan_axes(model: &mut PlotModel, x_axis: Option<usize>, y_axis: Option<usize>, previous: ScreenPoint, current: ScreenPoint) {
    model.stop_view_animations([x_axis, y_axis]);
    for i in [x_axis, y_axis].into_iter().flatten() {
        if let Some(a) = model.axes.get_mut(i) {
            a.pan_points(previous, current);
        }
    }
}

/// Zooms the given axes by a factor each (above 1 zooms in) about a data point - a STEP (the
/// wheel, ZoomInAt / ZoomOutAt): eased when the eased view is on.
pub(crate) fn zoom_axes_at(model: &mut PlotModel, x_axis: Option<usize>, y_axis: Option<usize>, factor_x: f64, factor_y: f64, at: DataPoint) {
    model.ease_view_change(|model| zoom_at(model, x_axis, y_axis, factor_x, factor_y, at));
}

/// Zooms the given axes about a data point as part of a PINCH (a drag: never eased).
pub(crate) fn pinch_axes_at(model: &mut PlotModel, x_axis: Option<usize>, y_axis: Option<usize>, factor_x: f64, factor_y: f64, at: DataPoint) {
    model.stop_view_animations([x_axis, y_axis]);
    zoom_at(model, x_axis, y_axis, factor_x, factor_y, at);
}

fn zoom_at(model: &mut PlotModel, x_axis: Option<usize>, y_axis: Option<usize>, factor_x: f64, factor_y: f64, at: DataPoint) {
    if let Some(a) = x_axis.and_then(|i| model.axes.get_mut(i)) {
        a.zoom_at(factor_x, at.x);
    }
    if let Some(a) = y_axis.and_then(|i| model.axes.get_mut(i)) {
        a.zoom_at(factor_y, at.y);
    }
}

/// Zooms the given axes to the ranges between two data points (the zoom rectangle): eased when
/// the eased view is on.
pub(crate) fn zoom_axes_to(model: &mut PlotModel, x_axis: Option<usize>, y_axis: Option<usize>, p0: DataPoint, p1: DataPoint) {
    model.ease_view_change(|model| {
        if let Some(a) = x_axis.and_then(|i| model.axes.get_mut(i)) {
            a.zoom_range(p0.x, p1.x);
        }
        if let Some(a) = y_axis.and_then(|i| model.axes.get_mut(i)) {
            a.zoom_range(p0.y, p1.y);
        }
    });
}

/// Pans every axis (C# `PanAllAxes(dx, dy)`; the keyboard): eased when the eased view is on.
pub(crate) fn pan_all(model: &mut PlotModel, dx: f64, dy: f64) {
    model.ease_view_change(|model| model.pan_all_axes(dx, dy));
}

/// Zooms every axis about its middle (C# `ZoomAllAxes(factor)`; the keyboard): eased when the
/// eased view is on.
pub(crate) fn zoom_all(model: &mut PlotModel, factor: f64) {
    model.ease_view_change(|model| model.zoom_all_axes(factor));
}

/// Resets every axis (C# `ResetAllAxes()`; the reset key, the double-click): eased to the reset
/// range when the eased view is on.
pub(crate) fn reset_all(model: &mut PlotModel) {
    model.ease_view_change(|model| model.reset_all_axes());
}
