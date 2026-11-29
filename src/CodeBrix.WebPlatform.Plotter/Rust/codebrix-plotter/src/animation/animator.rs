//! `PlotAnimator`: the animation STATE MACHINE a model keeps (time in, interpolated state out).
//! Browser-free: the views only hand it the frame times of their clocks.

use std::any::TypeId;
use std::sync::atomic::{AtomicU64, Ordering};

use super::clock::AnimationClock;
use super::values::{lerp_into, AnimatedValues};
use super::AnimationCurve;
use crate::ScreenPoint;

/// What moves an axis.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum AxisMotion {
    /// A command (pan, zoom, reset): the eased view.
    View,
    /// New data: a data transition's automatic range.
    Data,
}

/// One axis easing from the range it showed to its new range.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct AxisAnimation {
    pub(crate) from: (f64, f64),
    pub(crate) to: (f64, f64),
    /// Interpolate in log space (a logarithmic axis; both ranges are then positive).
    pub(crate) log: bool,
    pub(crate) start: f64,
    pub(crate) curve: AnimationCurve,
    pub(crate) motion: AxisMotion,
}

impl AxisAnimation {
    /// An animation from `from` to `to`, or `None` when there is nothing to ease: a logarithmic
    /// axis whose start or end range is not wholly positive jumps to its end (a log axis never
    /// shows a range through zero or below).
    pub(crate) fn new(from: (f64, f64), to: (f64, f64), log: bool, start: f64, curve: AnimationCurve, motion: AxisMotion) -> Option<AxisAnimation> {
        let positive = |r: (f64, f64)| r.0 > 0.0 && r.1 > 0.0;
        if log && !(positive(from) && positive(to)) {
            return None;
        }
        if !(from.0.is_finite() && from.1.is_finite()) {
            return None;
        }
        Some(AxisAnimation { from, to, log, start, curve, motion })
    }

    /// The range shown at `time`.
    pub(crate) fn range_at(&self, time: f64) -> (f64, f64) {
        interpolate_range(self.from, self.to, self.curve.eased(self.start, time), self.log)
    }

    pub(crate) fn is_finished(&self, time: f64) -> bool {
        self.curve.is_finished(self.start, time)
    }
}

/// The range between two ranges at eased progress `t` (0 = `from`, 1 = `to`): linear for a
/// linear axis, in log space for a logarithmic one (so a zoom keeps the point under the pointer
/// where it is on screen all the way), and exactly `to` at 1 or when the mix is not a range. A
/// logarithmic mix of ranges that are not wholly positive is `to` (a log axis is never handed a
/// range through zero or below).
pub fn interpolate_range(from: (f64, f64), to: (f64, f64), t: f64, log: bool) -> (f64, f64) {
    if t == 1.0 || !t.is_finite() {
        return to;
    }
    let mix = |a: f64, b: f64| a + (b - a) * t;
    let r = if log {
        if !(from.0 > 0.0 && from.1 > 0.0 && to.0 > 0.0 && to.1 > 0.0) {
            return to;
        }
        (mix(from.0.ln(), to.0.ln()).exp(), mix(from.1.ln(), to.1.ln()).exp())
    } else {
        (mix(from.0, to.0), mix(from.1, to.1))
    };
    let valid = r.0.is_finite() && r.1.is_finite() && r.1 > r.0 && (!log || r.0 > 0.0);
    if valid {
        r
    } else {
        to
    }
}

/// Is this an entrance or a data transition.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum SeriesMotion {
    Data,
    Entrance,
}

/// One series easing from the values it drew to its own.
#[derive(Clone, Debug)]
pub(crate) struct SeriesTransition {
    /// The start values, in `to`'s shape (for a draw-on entrance: `to`).
    pub(crate) from: AnimatedValues,
    /// The series' own values (its target): set when the transition started, moved on by every
    /// `update(true)` that changed them.
    pub(crate) to: AnimatedValues,
    pub(crate) start: f64,
    pub(crate) curve: AnimationCurve,
    /// Draw the paths on (an entrance of a series without entrance values of its own).
    pub(crate) draw_on: bool,
    pub(crate) motion: SeriesMotion,
}

impl SeriesTransition {
    /// The values drawn at `time` WITHOUT a draw-on (that needs the screen; see the model hooks).
    pub(crate) fn values_at(&self, time: f64, out: &mut AnimatedValues) {
        let t = if self.draw_on { 1.0 } else { self.curve.eased(self.start, time) };
        lerp_into(&self.from, &self.to, t, out);
    }

    pub(crate) fn is_finished(&self, time: f64) -> bool {
        self.curve.is_finished(self.start, time)
    }
}

/// The identity the animator gives an element (series or axis) the first time it sees it, kept
/// in the element's computed state (`SeriesComputed` / `AxisComputed`); 0 = not seen yet.
static NEXT_ELEMENT_ID: AtomicU64 = AtomicU64::new(1);

/// A new element identity (never 0).
pub(crate) fn next_element_id() -> u64 {
    NEXT_ELEMENT_ID.fetch_add(1, Ordering::Relaxed)
}

/// What the animator keeps of one series (one slot per series, in the model's series order,
/// matched to the series by its identity).
#[derive(Clone, Debug)]
pub(crate) struct SeriesTrack {
    /// The series' identity.
    pub(crate) id: u64,
    pub(crate) type_id: TypeId,
    /// False until the slot has been through an update or a drawing on a clock (a series added
    /// later comes in from its entrance start).
    pub(crate) known: bool,
    /// The series' values after the last `update(true)` (kept only while data transitions are on).
    pub(crate) settled: Option<AnimatedValues>,
    pub(crate) transition: Option<SeriesTransition>,
    /// The ONE buffer a transition reuses every frame: the series' own values while it draws the
    /// interpolated ones.
    pub(crate) own: AnimatedValues,
    /// True while the series holds interpolated values (between the layout and the end of a
    /// drawing, or during a tracker query).
    pub(crate) swapped: bool,
    /// True when the series' computed state (`update_max_min`, bar layout) was last made for
    /// interpolated values (it is made again for its own values when the transition ends).
    pub(crate) computed_drawn: bool,
}

impl SeriesTrack {
    pub(crate) fn new(id: u64, type_id: TypeId) -> SeriesTrack {
        SeriesTrack { id, type_id, known: false, settled: None, transition: None, own: AnimatedValues::default(), swapped: false, computed_drawn: false }
    }
}

/// What the animator keeps of one axis (one slot per axis, matched to the axis by its identity).
#[derive(Clone, Copy, Debug)]
pub(crate) struct AxisTrack {
    /// The axis' identity.
    pub(crate) id: u64,
    pub(crate) type_id: TypeId,
    pub(crate) animation: Option<AxisAnimation>,
    /// The range the axis showed at the last drawing (after layout).
    pub(crate) displayed: Option<(f64, f64)>,
}

/// The animation state a model keeps (no C# counterpart; in [`PlotModelComputed`](crate::PlotModelComputed)).
/// Everything here is a function of the model's ANIMATION CLOCK (see
/// [`PlotModel::advance_animation_clock`](crate::PlotModel::advance_animation_clock)) and of the
/// values the animations started from, so the same time always shows the same state.
#[derive(Clone, Debug, Default)]
pub struct PlotAnimator {
    /// The model's animation clock (seconds); `None` until a view hands it a time.
    pub(crate) now: Option<f64>,
    /// Which view drives the clock, and every view's last frame time.
    pub(crate) clock: AnimationClock,
    pub(crate) reduced_motion: bool,
    /// One per axis, in the model's axis order.
    pub(crate) axes: Vec<AxisTrack>,
    /// One per series, in the model's series order.
    pub(crate) series: Vec<SeriesTrack>,
    /// The model was drawn on a clock at least once (its first show is over).
    pub(crate) shown: bool,
    /// `replay_entrance` asked for the entrance at the next drawing.
    pub(crate) entrance_requested: bool,
    /// Above 0 while `without_animations` runs: every hook stands aside.
    pub(crate) suspended: u32,
    /// Raised whenever an animation is started (a view that started one takes the clock).
    pub(crate) generation: u64,
    /// A buffer for interpolated values (shared by every series, one at a time).
    pub(crate) scratch: AnimatedValues,
    /// A buffer for a draw-on's screen points.
    pub(crate) screen: Vec<Option<ScreenPoint>>,
}

impl PlotAnimator {
    /// True when something still moves at the current time (an axis, a series, or an entrance
    /// waiting for the next drawing).
    pub(crate) fn is_animating(&self) -> bool {
        let Some(now) = self.now else { return false };
        self.entrance_requested
            || self.axes.iter().filter_map(|a| a.animation.as_ref()).any(|a| !a.is_finished(now))
            || self.series.iter().filter_map(|t| t.transition.as_ref()).any(|t| !t.is_finished(now))
    }

    /// True when any animation is kept (running or finished but not yet drawn at its end).
    pub(crate) fn has_animations(&self) -> bool {
        self.entrance_requested || self.axes.iter().any(|a| a.animation.is_some()) || self.series.iter().any(|t| t.transition.is_some())
    }

    /// The axis animation of an axis, if any.
    pub(crate) fn axis(&self, index: usize) -> Option<&AxisAnimation> {
        self.axes.get(index).and_then(|a| a.animation.as_ref())
    }

    /// True while a series transition is kept.
    pub(crate) fn has_series_transitions(&self) -> bool {
        self.series.iter().any(|t| t.transition.is_some())
    }
}
