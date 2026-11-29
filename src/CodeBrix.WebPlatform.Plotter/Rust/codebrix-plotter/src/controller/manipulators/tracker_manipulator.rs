//! `TrackerManipulator` and `TouchTrackerManipulator`: the tracker following the pointer or a
//! finger.

use super::{ManipulatorBase, PlotManipulator};
use crate::controller::PlotView;
use crate::input::{PlotterMouseEventArgs, PlotterTouchEventArgs};
use crate::{PlotModel, ScreenPoint, SharedPlotModel, TrackerHitResult};

/// The tracker settings shared by the mouse and touch trackers, and their search.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct TrackerSettings {
    pub(crate) points_only: bool,
    pub(crate) snap: bool,
    pub(crate) lock_to_initial_series: bool,
    pub(crate) fires_distance: f64,
    pub(crate) check_distance_between_points: bool,
}

impl Default for TrackerSettings {
    fn default() -> TrackerSettings {
        TrackerSettings { points_only: false, snap: true, lock_to_initial_series: true, fires_distance: 20.0, check_distance_between_points: false }
    }
}

/// What a tracker does at a position.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum TrackerOutcome {
    /// Show this hit.
    Show(TrackerHitResult),
    /// Hide the tracker (no series near and not locked to one).
    Hide,
    /// Leave the tracker as it is.
    Keep,
}

/// The tracker's search at a position (the rules observed from the .NET package, with the
/// differences marked):
/// 0. (difference) a tracker NOT locked to its first series - the hover trackers - HIDES when the
///    position is outside the plot area (.NET leaves it where it was);
/// 1. while no series is tracked, or the tracker is not locked to its first series, the series
///    is the nearest within `fires_distance` (`get_series_from_point`, which also finds a series
///    that has no point between its data points - a scatter series); none: HIDE when not
///    locked, else leave the tracker as it is;
/// 2. a position outside the plot area changes nothing;
/// 3. `snap` or `points_only`: the nearest DATA point, when it is within `fires_distance`;
/// 4. otherwise (not `points_only`): the nearest point ON the series (interpolated), however far;
///    (difference) a series that has no point between its data points (a scatter series, a line
///    with `can_tracker_interpolate_points` false) answers with its nearest data point instead;
/// 5. nothing found: the tracker stays as it is.
///
/// `check_distance_between_points` is kept as a setting; no observed case changed with it.
pub(crate) fn find_tracker_hit(model: &PlotModel, settings: &TrackerSettings, current_series: &mut Option<usize>, position: ScreenPoint) -> TrackerOutcome {
    let inside = model.plot_area().contains_point(position);
    if !inside && !settings.lock_to_initial_series {
        return TrackerOutcome::Hide;
    }
    if current_series.is_none() || !settings.lock_to_initial_series {
        *current_series = model.get_series_from_point(position, settings.fires_distance);
    }
    let Some(index) = *current_series else {
        return if settings.lock_to_initial_series { TrackerOutcome::Keep } else { TrackerOutcome::Hide };
    };
    if !inside {
        return TrackerOutcome::Keep;
    }
    let Some(series) = model.series.get(index) else { return TrackerOutcome::Keep };
    let ctx = model.context();
    let mut result = None;
    if settings.snap || settings.points_only {
        result = series.get_nearest_point(&ctx, position, false).filter(|hit| hit.position.distance_to(position) <= settings.fires_distance);
    }
    if result.is_none() && !settings.points_only {
        result = series.get_nearest_point(&ctx, position, true).or_else(|| series.get_nearest_point(&ctx, position, false));
    }
    match result {
        Some(mut r) => {
            r.series = Some(index);
            TrackerOutcome::Show(r)
        }
        None => TrackerOutcome::Keep,
    }
}

/// [`find_tracker_hit`] on a shared model while its transitioning series hold the values they
/// are DRAWN with (plot animations: `PlotModel::with_drawn_values`), so that the tracker answers
/// for what is on the screen during a data transition or an entrance. The model is borrowed
/// immutably for the search itself (as before), mutably only to hand the drawn values over and
/// back.
pub(crate) fn find_drawn_tracker_hit(model: &SharedPlotModel, settings: &TrackerSettings, current_series: &mut Option<usize>, position: ScreenPoint) -> TrackerOutcome {
    let swapped = model.try_update(|m| m.begin_drawn_values()).unwrap_or(false);
    let outcome = find_tracker_hit(&model.borrow(), settings, current_series, position);
    if swapped {
        let _ = model.try_update(|m| m.end_drawn_values());
    }
    outcome
}

/// Shows or hides the tracker for an outcome.
pub(crate) fn apply_outcome(view: &mut dyn PlotView, outcome: TrackerOutcome) {
    match outcome {
        TrackerOutcome::Show(h) => view.show_tracker(h),
        TrackerOutcome::Hide => view.hide_tracker(),
        TrackerOutcome::Keep => {}
    }
}

/// The state of a [`TrackerManipulator`] or [`TouchTrackerManipulator`] (read through
/// `current_series()`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TrackerManipulatorComputed {
    pub(crate) current_series: Option<usize>,
}

/// Shows the tracker under the pointer while the button is held, or while the pointer hovers
/// (C# `TrackerManipulator`, bound by `PlotCommands::track`, `snap_track`, `points_only_track`
/// and the hover variants, which are not locked to their first series). Hides it when the
/// gesture completes (button up, pointer leaves). Every event it receives is handled.
///
/// The search (observed): the series is the nearest within `fires_distance`; with `snap` or
/// `points_only` the nearest data point within `fires_distance`, else (not `points_only`) the
/// nearest point on the series; outside the plot area, or with nothing found, the tracker stays
/// as it is; a tracker not locked to its series hides when no series is near.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TrackerManipulator {
    /// The axes and start position.
    pub manipulator: PlotManipulator,
    /// Only data points, never a point between them (C# `PointsOnly`, default false).
    pub points_only: bool,
    /// Snap to the nearest data point when it is within `fires_distance` (C# `Snap`, default
    /// true).
    pub snap: bool,
    /// Keep tracking the series found at the start (C# `LockToInitialSeries`, default true).
    pub lock_to_initial_series: bool,
    /// How near a data point must be to snap to it, in screen units (C# `FiresDistance`,
    /// default 20).
    pub fires_distance: f64,
    /// Also check the distance between the points (C# `CheckDistanceBetweenPoints`, default
    /// false).
    pub check_distance_between_points: bool,
    /// The series tracked; read through the getters.
    pub computed: TrackerManipulatorComputed,
}

impl Default for TrackerManipulator {
    fn default() -> TrackerManipulator {
        let s = TrackerSettings::default();
        TrackerManipulator {
            manipulator: PlotManipulator::default(),
            points_only: s.points_only,
            snap: s.snap,
            lock_to_initial_series: s.lock_to_initial_series,
            fires_distance: s.fires_distance,
            check_distance_between_points: s.check_distance_between_points,
            computed: TrackerManipulatorComputed::default(),
        }
    }
}
super::deref_to_plot_manipulator!(TrackerManipulator);

impl TrackerManipulator {
    /// A tracker manipulator with the C# defaults (C# `new TrackerManipulator(plotView)`).
    pub fn new() -> TrackerManipulator {
        TrackerManipulator::default()
    }

    /// The series tracked (an index into the model's series), once found.
    pub fn current_series(&self) -> Option<usize> {
        self.computed.current_series
    }

    fn settings(&self) -> TrackerSettings {
        TrackerSettings {
            points_only: self.points_only,
            snap: self.snap,
            lock_to_initial_series: self.lock_to_initial_series,
            fires_distance: self.fires_distance,
            check_distance_between_points: self.check_distance_between_points,
        }
    }

    fn update(&mut self, view: &mut dyn PlotView, position: ScreenPoint) {
        let Some(model) = view.actual_model() else { return };
        let settings = self.settings();
        let outcome = find_drawn_tracker_hit(&model, &settings, &mut self.computed.current_series, position);
        apply_outcome(view, outcome);
    }
}

impl ManipulatorBase<PlotterMouseEventArgs> for TrackerManipulator {
    fn started(&mut self, view: &mut dyn PlotView, e: &mut PlotterMouseEventArgs) {
        if let Some(model) = view.actual_model() {
            self.manipulator.assign_axes(&model.borrow(), e.position);
        }
        self.computed.current_series = None;
        self.update(view, e.position);
        e.handled = true;
    }

    fn delta(&mut self, view: &mut dyn PlotView, e: &mut PlotterMouseEventArgs) {
        self.update(view, e.position);
        e.handled = true;
    }

    fn completed(&mut self, view: &mut dyn PlotView, e: &mut PlotterMouseEventArgs) {
        view.hide_tracker();
        e.handled = true;
    }

    fn cancelled(&mut self, view: &mut dyn PlotView, e: &mut PlotterMouseEventArgs) {
        view.hide_tracker();
        e.handled = true;
    }

    /// Looks again at the last position (the plot changed under the tracker).
    fn refresh(&mut self, view: &mut dyn PlotView, e: &mut PlotterMouseEventArgs) {
        self.update(view, e.position);
    }
}

/// The tracker under a finger: shown while the touch lasts and following it, hidden when it
/// ends (C# `TouchTrackerManipulator`, bound by `PlotCommands::snap_track_touch` and
/// `points_only_track_touch`; not locked to its first series). It does not pan or zoom.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TouchTrackerManipulator {
    /// The axes and start position.
    pub manipulator: PlotManipulator,
    /// Only data points (C# `PointsOnly`, default false).
    pub points_only: bool,
    /// Snap to the nearest data point (C# `Snap`, default true).
    pub snap: bool,
    /// Keep tracking the series found at the start (C# `LockToInitialSeries`, default true).
    pub lock_to_initial_series: bool,
    /// How near a data point must be to snap to it (C# `FiresDistance`, default 20).
    pub fires_distance: f64,
    /// Also check the distance between the points (C# `CheckDistanceBetweenPoints`, default
    /// false).
    pub check_distance_between_points: bool,
    /// The series tracked; read through the getters.
    pub computed: TrackerManipulatorComputed,
}

impl Default for TouchTrackerManipulator {
    fn default() -> TouchTrackerManipulator {
        let m = TrackerManipulator::default();
        TouchTrackerManipulator {
            manipulator: PlotManipulator::default(),
            points_only: m.points_only,
            snap: m.snap,
            lock_to_initial_series: m.lock_to_initial_series,
            fires_distance: m.fires_distance,
            check_distance_between_points: m.check_distance_between_points,
            computed: TrackerManipulatorComputed::default(),
        }
    }
}
super::deref_to_plot_manipulator!(TouchTrackerManipulator);

impl TouchTrackerManipulator {
    /// A touch tracker with the C# defaults (C# `new TouchTrackerManipulator(plotView)`).
    pub fn new() -> TouchTrackerManipulator {
        TouchTrackerManipulator::default()
    }

    fn update(&mut self, view: &mut dyn PlotView, position: ScreenPoint) {
        let Some(model) = view.actual_model() else { return };
        let settings = TrackerSettings {
            points_only: self.points_only,
            snap: self.snap,
            lock_to_initial_series: self.lock_to_initial_series,
            fires_distance: self.fires_distance,
            check_distance_between_points: self.check_distance_between_points,
        };
        let outcome = find_drawn_tracker_hit(&model, &settings, &mut self.computed.current_series, position);
        apply_outcome(view, outcome);
    }
}

/// As observed in .NET, the touch tracker leaves the events UNHANDLED (it neither pans nor
/// zooms). DELIBERATE DIFFERENCE: the published .NET package hides the tracker at the first move
/// of the finger and never shows it again for that touch; here it FOLLOWS the finger, which is
/// what its name and a touch user expect (a tap still shows it, a release hides it).
impl ManipulatorBase<PlotterTouchEventArgs> for TouchTrackerManipulator {
    fn started(&mut self, view: &mut dyn PlotView, e: &mut PlotterTouchEventArgs) {
        if let Some(model) = view.actual_model() {
            self.manipulator.assign_axes(&model.borrow(), e.position);
        }
        self.computed.current_series = None;
        self.update(view, e.position);
    }

    fn delta(&mut self, view: &mut dyn PlotView, e: &mut PlotterTouchEventArgs) {
        self.update(view, e.position);
    }

    fn completed(&mut self, view: &mut dyn PlotView, _e: &mut PlotterTouchEventArgs) {
        view.hide_tracker();
    }

    fn cancelled(&mut self, view: &mut dyn PlotView, _e: &mut PlotterTouchEventArgs) {
        view.hide_tracker();
    }

    /// Looks again at the finger's last position (the plot changed under the tracker).
    fn refresh(&mut self, view: &mut dyn PlotView, e: &mut PlotterTouchEventArgs) {
        self.update(view, e.position);
    }
}
