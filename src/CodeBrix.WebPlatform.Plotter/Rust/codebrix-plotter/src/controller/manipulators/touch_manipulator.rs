//! `TouchManipulator`: one-finger pan, two-finger pinch zoom.

use super::{deref_to_plot_manipulator, ManipulatorBase, PlotManipulator};
use crate::controller::{axis_actions, PlotView};
use crate::input::PlotterTouchEventArgs;
use crate::{PlotModel, ScreenPoint};

/// Pans with one finger (the plot stays under it) and zooms with a pinch about the pinch's
/// centre (moving the pinch also pans) (C# `TouchManipulator`, bound by
/// `PlotCommands::pan_zoom_by_touch`). Every move pans / zooms and invalidates the plot; the
/// events are handled while `set_handled_for_pan_or_zoom` (as observed in .NET).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TouchManipulator {
    /// The axes and start position.
    pub manipulator: PlotManipulator,
    /// Mark the events handled when they pan or zoom (C# `SetHandledForPanOrZoom`, default
    /// true).
    pub set_handled_for_pan_or_zoom: bool,
    /// What the manipulator found; read through the getters.
    pub computed: TouchManipulatorComputed,
}

/// The state of a [`TouchManipulator`] (read through its getters).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TouchManipulatorComputed {
    pub(crate) is_pan_enabled: bool,
    pub(crate) is_zoom_enabled: bool,
}

impl Default for TouchManipulator {
    fn default() -> TouchManipulator {
        TouchManipulator { manipulator: PlotManipulator::default(), set_handled_for_pan_or_zoom: true, computed: TouchManipulatorComputed::default() }
    }
}
deref_to_plot_manipulator!(TouchManipulator);

impl TouchManipulator {
    /// A touch manipulator (C# `new TouchManipulator(plotView)`).
    pub fn new() -> TouchManipulator {
        TouchManipulator::default()
    }

    /// True when an axis under the start allows panning (C# `IsPanEnabled`).
    pub fn is_pan_enabled(&self) -> bool {
        self.computed.is_pan_enabled
    }

    /// True when an axis under the start allows zooming (C# `IsZoomEnabled`).
    pub fn is_zoom_enabled(&self) -> bool {
        self.computed.is_zoom_enabled
    }
}

/// The pan and the pinch zoom of one touch move on a manipulator's axes.
///
/// One finger: pans by the finger's move (`delta_translation`), so the plot stays under it, as in
/// .NET. A pinch (two or more fingers, the same touches as at the previous event): pans by the
/// move of the CENTRE of the first two touches and zooms by `delta_scale` about that centre, so
/// the point under the centre of the pinch stays under it - the documented "zooms around the
/// centre of the pinch". DELIBERATE DIFFERENCE: the published .NET package was observed to pan
/// by the FIRST touch's move and zoom about the first touch (the plot stays under the first
/// finger), which a web user feels as the plot sliding towards the second finger.
pub(crate) fn apply_touch_delta(m: &mut PlotModel, manipulator: &PlotManipulator, e: &PlotterTouchEventArgs) {
    let (x, y) = (manipulator.x_axis(), manipulator.y_axis());
    let (previous, current) = match pinch_centres(e) {
        Some(c) => c,
        None => (ScreenPoint::new(e.position.x - e.delta_translation.x, e.position.y - e.delta_translation.y), e.position),
    };
    axis_actions::pan_axes(m, x, y, previous, current);
    let scale = e.delta_scale;
    let valid = scale.x.is_finite() && scale.y.is_finite() && scale.x > 0.0 && scale.y > 0.0;
    if valid && (scale.x != 1.0 || scale.y != 1.0) {
        let at = manipulator.inverse_transform(m, current.x, current.y);
        axis_actions::pinch_axes_at(m, x, y, scale.x, scale.y, at);
    }
}

/// The centre of the first two touches at the previous event and now, for a pinch (two or more
/// touches, the same number as before).
fn pinch_centres(e: &PlotterTouchEventArgs) -> Option<(ScreenPoint, ScreenPoint)> {
    let c = e.current_touches.as_ref()?;
    let p = e.previous_touches.as_ref()?;
    if c.len() < 2 || c.len() != p.len() {
        return None;
    }
    let mid = |a: ScreenPoint, b: ScreenPoint| ScreenPoint::new((a.x + b.x) / 2.0, (a.y + b.y) / 2.0);
    Some((mid(p[0], p[1]), mid(c[0], c[1])))
}

impl ManipulatorBase<PlotterTouchEventArgs> for TouchManipulator {
    fn started(&mut self, view: &mut dyn PlotView, e: &mut PlotterTouchEventArgs) {
        let Some(model) = view.actual_model() else { return };
        let m = model.borrow();
        self.manipulator.assign_axes(&m, e.position);
        self.computed.is_pan_enabled = self.manipulator.any_pan_enabled(&m);
        self.computed.is_zoom_enabled = self.manipulator.any_zoom_enabled(&m);
        if self.set_handled_for_pan_or_zoom {
            e.handled = true;
        }
    }

    fn delta(&mut self, view: &mut dyn PlotView, e: &mut PlotterTouchEventArgs) {
        let Some(model) = view.actual_model() else { return };
        apply_touch_delta(&mut model.borrow_mut(), &self.manipulator, e);
        view.invalidate_plot(false);
        if self.set_handled_for_pan_or_zoom {
            e.handled = true;
        }
    }

    fn completed(&mut self, _view: &mut dyn PlotView, e: &mut PlotterTouchEventArgs) {
        if self.set_handled_for_pan_or_zoom {
            e.handled = true;
        }
    }
}
