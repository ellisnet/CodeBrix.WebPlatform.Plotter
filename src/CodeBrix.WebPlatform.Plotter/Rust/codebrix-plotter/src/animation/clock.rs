//! The model's ANIMATION CLOCK and the views that drive it: several views of one model, each on
//! a clock of its own (two plot canvases, each with its own clock; an application's clock that is
//! paused and sought).
//!
//! THE RULE. The model keeps ONE animation clock; every animation starts and ends on it. Each view
//! hands the model the frame time of ITS OWN clock before it draws
//! ([`PlotModel::advance_animation_clock`](crate::PlotModel::advance_animation_clock)), and ONE
//! view at a time - the DRIVING view - moves the model's clock, by the change of its own frame
//! time since its previous frame (forwards when its clock plays, not at all while it is paused,
//! backwards when it is sought back). The other views draw the model's state as it is. Which view
//! drives:
//! 1. the first view that hands a time (the model's clock then starts at that view's time, so for
//!    a model shown in one view the animation clock IS that view's clock);
//! 2. a view that STARTS an animation (a command on it: the plot layer calls
//!    [`take_animation_clock`](crate::PlotModel::take_animation_clock) when its input started
//!    one), so that the animation runs on the clock of the view the user acted on;
//! 3. a view that draws a frame when the driving view has handed no frame since that view's
//!    previous one (the driving view stopped drawing: its canvas was hidden or idles), so that a
//!    view that keeps drawing always shows the animations move;
//! 4. after the driving view lets go ([`release_animation_clock`](crate::PlotModel::release_animation_clock):
//!    the plot layer does when it is detached or shows another model), the next view that hands
//!    a time (rule 1; the model's clock goes on from where it was).
//!
//! So for ONE view on an application's clock: a paused clock holds the plot still, and a seek
//! shows exactly what playing to that time shows (the model's clock is the view's clock).

use std::sync::atomic::{AtomicU64, Ordering};

/// The identity of a view that hands a model its frame times (no C# counterpart): every plot
/// layer has one; a view of an application's own takes one with [`AnimationViewId::new`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct AnimationViewId(u64);

static NEXT_VIEW_ID: AtomicU64 = AtomicU64::new(1);

impl AnimationViewId {
    /// A new identity, different from every other one in the program.
    pub fn new() -> AnimationViewId {
        AnimationViewId(NEXT_VIEW_ID.fetch_add(1, Ordering::Relaxed))
    }
}

impl Default for AnimationViewId {
    /// A new identity ([`AnimationViewId::new`]).
    fn default() -> AnimationViewId {
        AnimationViewId::new()
    }
}

/// The model's clock `now` moved by a view's frame-time change from `last` to `time`: written as the
/// view's time plus the clock's offset from the view (not `now + (time - last)`), so that a clock in
/// step with its view (offset zero: the single-view case) takes the view's time EXACTLY - a seek
/// back to a played time then gives the same time to the last bit, never one rounding away.
fn moved(now: f64, last: f64, time: f64) -> f64 {
    time + (now - last)
}

/// One view's last frame.
#[derive(Clone, Copy, Debug)]
struct ViewFrame {
    view: AnimationViewId,
    /// The view's own frame time at its last frame.
    last: f64,
    /// The driving view's frame count when this view handed its last frame.
    driver_frames_seen: u64,
}

/// The most views a model remembers the last frame of (the oldest is forgotten first; a
/// forgotten view simply starts again with rule 1 or 3).
const MAX_VIEWS: usize = 32;

/// Which view drives the model's animation clock, and each view's last frame (see the module).
#[derive(Clone, Debug, Default)]
pub(crate) struct AnimationClock {
    driver: Option<AnimationViewId>,
    /// Frames the driving view handed (any driver).
    driver_frames: u64,
    views: Vec<ViewFrame>,
}

impl AnimationClock {
    /// `view` hands its frame time `time`: moves `now` by the rules of the module.
    pub(crate) fn advance(&mut self, view: AnimationViewId, time: f64, now: &mut Option<f64>) {
        if !time.is_finite() {
            return;
        }
        let known = self.views.iter().position(|v| v.view == view);
        let previous = known.map(|i| self.views[i]);
        match self.driver {
            Some(d) if d == view => {
                if let (Some(p), Some(n)) = (previous, now.as_mut()) {
                    *n = moved(*n, p.last, time);
                } else if now.is_none() {
                    *now = Some(time);
                }
                self.driver_frames += 1;
            }
            Some(_) => {
                // Rule 3: the driving view handed nothing since this view's previous frame.
                if let Some(p) = previous.filter(|p| p.driver_frames_seen == self.driver_frames) {
                    self.driver = Some(view);
                    match now.as_mut() {
                        Some(n) => *n = moved(*n, p.last, time),
                        None => *now = Some(time),
                    }
                    self.driver_frames += 1;
                }
            }
            None => {
                // Rules 1 and 4.
                self.driver = Some(view);
                if now.is_none() {
                    *now = Some(time);
                }
                self.driver_frames += 1;
            }
        }
        self.remember(known, view, time);
    }

    /// `view` (whose last frame time is `time`) drives from now on (rule 2); `now` is unchanged.
    pub(crate) fn take(&mut self, view: AnimationViewId, time: f64, now: &mut Option<f64>) {
        if !time.is_finite() {
            return;
        }
        if now.is_none() {
            *now = Some(time);
        }
        self.driver = Some(view);
        self.driver_frames += 1;
        let known = self.views.iter().position(|v| v.view == view);
        self.remember(known, view, time);
    }

    /// `view` lets go: it no longer drives, and its last frame is forgotten.
    pub(crate) fn release(&mut self, view: AnimationViewId) {
        if self.driver == Some(view) {
            self.driver = None;
        }
        self.views.retain(|v| v.view != view);
    }

    /// The driving view, if any.
    pub(crate) fn driver(&self) -> Option<AnimationViewId> {
        self.driver
    }

    fn remember(&mut self, known: Option<usize>, view: AnimationViewId, time: f64) {
        let frame = ViewFrame { view, last: time, driver_frames_seen: self.driver_frames };
        match known {
            Some(i) => self.views[i] = frame,
            None => {
                if self.views.len() >= MAX_VIEWS {
                    let driver = self.driver;
                    if let Some(i) = self.views.iter().position(|v| Some(v.view) != driver) {
                        self.views.remove(i);
                    }
                }
                self.views.push(frame);
            }
        }
    }
}
