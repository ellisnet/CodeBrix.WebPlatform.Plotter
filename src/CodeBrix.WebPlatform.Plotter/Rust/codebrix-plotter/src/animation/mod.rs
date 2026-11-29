//! Plot animations beyond the .NET library (no C# counterpart): EASED PAN,
//! ZOOM AND RESET, DATA TRANSITIONS and ENTRANCE EFFECTS - opt-in, everything OFF by default
//! ([`PlotAnimationOptions`] on [`PlotModel::animation`](crate::PlotModel::animation)). With the
//! options off the library behaves exactly as without this module.
//!
//! THE RULES OF TIME. Everything runs on the model's ANIMATION CLOCK, which the views move with
//! the frame times of their canvas clocks before each frame; nothing drawn reads a wall clock.
//! Every animation is a function of that clock and of the state it started from.
//! - ONE VIEW (the usual case): the model's clock IS the view's clock - a paused clock holds the
//!   plot still, and a seek shows exactly what playing to that time shows (while the animation is
//!   kept: one that reached its end and was drawn there is dropped, so a seek back before it shows
//!   the final state).
//! - SEVERAL VIEWS of one model, each on its own clock: each view hands its own frame times
//!   ([`PlotModel::advance_animation_clock`](crate::PlotModel::advance_animation_clock), with its
//!   [`AnimationViewId`]); ONE view at a time - the driving view - moves the model's clock by the
//!   change of its own frame time, and every view draws the model's state at that clock. The
//!   driving view is the first view that hands a time, then a view whose input STARTED an
//!   animation, or a view that keeps drawing while the driving view has stopped (the full rule:
//!   the `advance_animation_clock` documentation). The plot layer does all of this.
//! - A view of an application's own that is the model's only view may hand absolute times with
//!   [`PlotModel::set_animation_time`](crate::PlotModel::set_animation_time).
//!
//! While an animation runs ([`PlotModel::is_animating`](crate::PlotModel::is_animating)) the views
//! keep frames coming - `PlotCanvas` runs its own clock then and pauses it again when the last
//! animation ends, so a still plot costs no frame.
//!
//! EXPORTS and snapshots draw the FINAL state and leave every running animation as it is
//! ([`PlotModel::without_animations`](crate::PlotModel::without_animations); the SVG and PNG
//! exporters use it). A model never given a time animates nothing.
//!
//! IDENTITY: animations stay with their series and axes by identity, wherever they move in their
//! collections (index only for elements built anew at every update; see `identity`), and a
//! logarithmic axis never eases through a range at or below zero.
//!
//! WHAT IS DRAWN BETWEEN FRAMES: an animated axis holds the range it shows (its view and
//! [`PlotModel::axis_animation_target`](crate::PlotModel::axis_animation_target) are the target);
//! a transitioning series holds its own values, and the trackers answer for what is drawn
//! ([`PlotModel::with_drawn_values`](crate::PlotModel::with_drawn_values)).
//!
//! THE STATE MACHINE is the model's (browser-free, host-tested with explicit times):
//! - an axis animation eases an axis' range from what it showed to its target, linearly (in log
//!   space on a logarithmic axis: a zoom keeps the point under the pointer where it is on screen
//!   all the way); the axis' own members (its view, its target) are what the same command gives
//!   without animation, so the end is identical; only the range SHOWN is the eased one;
//! - a series transition eases the values a series draws (its [`AnimatedValues`]) from the old to
//!   the new; the model hands them to the series for the time of one drawing and gives it its
//!   own values back right after.
//!
//! WHICH SERIES TAKE PART: those that implement the `Series` animation hook
//! ([`Series::animated_values`](crate::series::Series::animated_values),
//! [`set_animated_values`](crate::series::Series::set_animated_values) and, for an entrance of
//! their own, [`entrance_values`](crate::series::Series::entrance_values)). A series without it
//! (the trait's default) simply shows its new data at once.

mod animator;
mod clock;
mod drawn;
mod identity;
mod model_hooks;
mod options;
pub mod series_hooks;
mod values;
mod view_easing;

pub use animator::{interpolate_range, PlotAnimator};
pub use clock::AnimationViewId;
pub use codebrix_webgpu_animation::animation::EasingKind;
pub use options::{AnimationCurve, EntranceOptions, PlotAnimationOptions};
pub use values::{AnimatedList, AnimatedValues};

#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_data;
#[cfg(test)]
mod tests_rules;
#[cfg(test)]
mod tests_view;
