//! `PlotAnimationOptions`: which plot animations are on, how long they take and on which curve.

use codebrix_webgpu_animation::animation::{Easing, EasingKind};

/// How long one kind of plot animation takes and on which easing curve (no C# counterpart).
///
/// `duration` is in SECONDS OF THE CANVAS CLOCK (a clock at half speed takes twice as long); a
/// duration of 0 or less, or one that is not a number, is no animation (the change shows at
/// once). `easing` is one of the Animation crate's curves (re-exported as
/// [`EasingKind`](super::EasingKind)); curves that overshoot (`BackOut`, `ElasticOut`, ...)
/// overshoot here too.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AnimationCurve {
    /// The duration in seconds of the canvas clock.
    pub duration: f64,
    /// The easing curve.
    pub easing: EasingKind,
}

impl AnimationCurve {
    /// A curve of `duration` seconds on `easing`.
    pub const fn new(duration: f64, easing: EasingKind) -> AnimationCurve {
        AnimationCurve { duration, easing }
    }

    /// True when the curve takes time at all (a positive, finite duration).
    pub fn takes_time(&self) -> bool {
        self.duration.is_finite() && self.duration > 0.0
    }

    /// How far an animation that started at `start` is at `time`, from 0 to 1 (linear in time;
    /// 1 from its end on and for a curve that takes no time; 0 before its start).
    pub fn progress(&self, start: f64, time: f64) -> f64 {
        if !self.takes_time() {
            return 1.0;
        }
        let p = (time - start) / self.duration;
        if p.is_nan() {
            1.0
        } else {
            p.clamp(0.0, 1.0)
        }
    }

    /// The EASED progress at `time` of an animation that started at `start`: the easing curve at
    /// [`progress`](Self::progress) - 0 at the start, exactly 1 at the end, between (or beyond,
    /// for a curve that overshoots) in between.
    pub fn eased(&self, start: f64, time: f64) -> f64 {
        let p = self.progress(start, time);
        if p >= 1.0 {
            1.0
        } else if p <= 0.0 {
            0.0
        } else {
            Easing::evaluate(self.easing, p)
        }
    }

    /// True when an animation that started at `start` has ended at `time`.
    pub fn is_finished(&self, start: f64, time: f64) -> bool {
        self.progress(start, time) >= 1.0
    }
}

impl Default for AnimationCurve {
    /// 0.3 seconds, `CubicOut`.
    fn default() -> AnimationCurve {
        AnimationCurve::new(0.3, EasingKind::CubicOut)
    }
}

/// The entrance effect's timing (no C# counterpart): see
/// [`PlotAnimationOptions::entrance`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EntranceOptions {
    /// The duration of one series' entrance, in seconds of the canvas clock (default 0.8).
    pub duration: f64,
    /// The easing curve (default `CubicOut`).
    pub easing: EasingKind,
    /// Seconds between the starts of consecutive series (series `i` starts `i x stagger` after
    /// the first); 0, the default, starts every series together.
    pub stagger: f64,
}

impl EntranceOptions {
    /// The duration and easing as a curve.
    pub fn curve(&self) -> AnimationCurve {
        AnimationCurve::new(self.duration, self.easing)
    }

    /// When series `index` starts its entrance, from the entrance's start.
    pub fn delay_of(&self, index: usize) -> f64 {
        if self.stagger.is_finite() && self.stagger > 0.0 {
            self.stagger * index as f64
        } else {
            0.0
        }
    }
}

impl Default for EntranceOptions {
    /// 0.8 seconds, `CubicOut`, no stagger.
    fn default() -> EntranceOptions {
        EntranceOptions { duration: 0.8, easing: EasingKind::CubicOut, stagger: 0.0 }
    }
}

/// The plot animations (no C# counterpart): OPT-IN, EVERYTHING OFF BY
/// DEFAULT. With the default value the library behaves exactly as without this module.
///
/// The options live ON THE MODEL ([`PlotModel::animation`](crate::PlotModel::animation)): every
/// kind of animation changes what the model shows (its axis ranges, the values its series draw),
/// and every view of one model shows the same, so one model has one set.
///
/// ```
/// use codebrix_plotter::animation::{AnimationCurve, EasingKind, PlotAnimationOptions};
/// use codebrix_plotter::PlotModel;
///
/// // Everything on, with the library's default curves:
/// let model = PlotModel { animation: PlotAnimationOptions::all(), ..Default::default() };
/// assert!(model.animation.eased_view.is_some());
/// // Only eased pan / zoom / reset, a little slower:
/// let model = PlotModel {
///     animation: PlotAnimationOptions { eased_view: Some(AnimationCurve::new(0.4, EasingKind::QuartOut)), ..Default::default() },
///     ..Default::default()
/// };
/// assert!(model.animation.data_transitions.is_none());
/// ```
///
/// - `eased_view`: a view change made by a COMMAND (wheel zoom, zoom step, zoom rectangle, reset,
///   the keyboard's pans and zooms, the double-click reset) moves each changed axis from what it
///   shows to its new range over the curve. A pointer or touch DRAG (pan, pinch) stays 1:1 under
///   the finger: it stops a running view animation where it is and acts at once.
/// - `data_transitions`: after `invalidate_plot(true)` with changed data the values a series
///   draws ease from the old data to the new, and the automatic axis ranges ease with them
///   (series that implement [`Series::animated_values`](crate::series::Series::animated_values)).
/// - `entrance`: when the model is first shown on a clock (and after
///   [`PlotModel::replay_entrance`](crate::PlotModel::replay_entrance)), lines draw on along their
///   length, bars grow from their base, pie slices sweep open, scatter markers grow, areas rise.
/// - `honour_reduced_motion` (default true): while the visitor's system asks for reduced motion
///   (`prefers-reduced-motion: reduce`, which the plot layer reads in a browser), every animation
///   is off.
///
/// TIME: everything runs on the model's animation clock, which its views move with the frame
/// times of their canvas clocks (see
/// [`PlotModel::advance_animation_clock`](crate::PlotModel::advance_animation_clock)) - nothing
/// reads a wall clock - so a paused clock holds the plot still and a seek shows what playing to
/// that time shows. A model that is never given a time (drawn without a view, a test) shows every
/// final state at once; an export always does
/// ([`PlotModel::without_animations`](crate::PlotModel::without_animations)).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PlotAnimationOptions {
    /// Eased pan, zoom and reset (default `None`: off).
    pub eased_view: Option<AnimationCurve>,
    /// Data transitions (default `None`: off).
    pub data_transitions: Option<AnimationCurve>,
    /// Entrance effects (default `None`: off).
    pub entrance: Option<EntranceOptions>,
    /// True (the default): no animation while the visitor asks for reduced motion.
    pub honour_reduced_motion: bool,
}

impl Default for PlotAnimationOptions {
    /// Everything off; reduced motion honoured.
    fn default() -> PlotAnimationOptions {
        PlotAnimationOptions { eased_view: None, data_transitions: None, entrance: None, honour_reduced_motion: true }
    }
}

impl PlotAnimationOptions {
    /// The eased view's default curve: 0.25 seconds, `CubicOut` (quick, settling softly - what a
    /// map or chart on the web does on a wheel turn).
    pub const DEFAULT_EASED_VIEW: AnimationCurve = AnimationCurve::new(0.25, EasingKind::CubicOut);
    /// The data transitions' default curve: 0.5 seconds, `CubicInOut`.
    pub const DEFAULT_DATA_TRANSITIONS: AnimationCurve = AnimationCurve::new(0.5, EasingKind::CubicInOut);
    /// The entrance's default: 0.8 seconds, `CubicOut`, no stagger.
    pub const DEFAULT_ENTRANCE: EntranceOptions = EntranceOptions { duration: 0.8, easing: EasingKind::CubicOut, stagger: 0.0 };

    /// Everything off (the default).
    pub fn none() -> PlotAnimationOptions {
        PlotAnimationOptions::default()
    }

    /// Every kind on, with the default curves.
    pub fn all() -> PlotAnimationOptions {
        PlotAnimationOptions {
            eased_view: Some(Self::DEFAULT_EASED_VIEW),
            data_transitions: Some(Self::DEFAULT_DATA_TRANSITIONS),
            entrance: Some(Self::DEFAULT_ENTRANCE),
            honour_reduced_motion: true,
        }
    }

    /// True when no kind is on.
    pub fn is_off(&self) -> bool {
        self.eased_view.is_none() && self.data_transitions.is_none() && self.entrance.is_none()
    }

    /// The options in force for a visitor who does (`true`) or does not ask for reduced motion:
    /// everything off when they do and `honour_reduced_motion` is set, else these.
    pub fn effective(&self, prefers_reduced_motion: bool) -> PlotAnimationOptions {
        if prefers_reduced_motion && self.honour_reduced_motion {
            PlotAnimationOptions { honour_reduced_motion: self.honour_reduced_motion, ..PlotAnimationOptions::default() }
        } else {
            *self
        }
    }
}
