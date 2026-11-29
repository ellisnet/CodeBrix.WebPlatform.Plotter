//! The plot layer's part in the plot animations (`crate::animation`): the frame time it hands
//! the model, the clock it runs while an animation runs, and the visitor's reduced-motion setting.

use codebrix_webgpu::CanvasClock;

use crate::animation::AnimationViewId;

/// What the layer keeps for the animations.
#[derive(Default)]
pub(crate) struct LayerMotion {
    /// The layer's identity as a view of its model's animation clock (several views of one model:
    /// `PlotModel::advance_animation_clock`).
    pub(crate) view_id: AnimationViewId,
    /// The model's animation clock when the layer last built its scene for an animation (a new
    /// clock time builds it again - also when another view moved the clock).
    pub(crate) built_at: Option<f64>,
    /// The clock the layer runs while the model animates and pauses when it stops (the plot
    /// canvas's own clock); `None`: the application's clock, which the layer never touches.
    pub(crate) driven_clock: Option<CanvasClock>,
    /// True while the driven clock runs because the layer resumed it.
    pub(crate) running_for_plot: bool,
    /// The last frame time of the layer's own clock handed to the model.
    pub(crate) last_time: Option<f64>,
    /// The application's own answer to "does the visitor ask for reduced motion" (`None`: the
    /// browser's `prefers-reduced-motion`).
    pub(crate) reduced_motion_override: Option<bool>,
    #[cfg(target_arch = "wasm32")]
    query: Option<Option<web_sys::MediaQueryList>>,
}

impl LayerMotion {
    /// True when the visitor asks for reduced motion: the application's override, else (in a
    /// browser) the `(prefers-reduced-motion: reduce)` media query - asked once, read each time.
    pub(crate) fn prefers_reduced_motion(&mut self) -> bool {
        if let Some(answer) = self.reduced_motion_override {
            return answer;
        }
        self.browser_prefers_reduced_motion()
    }

    #[cfg(target_arch = "wasm32")]
    fn browser_prefers_reduced_motion(&mut self) -> bool {
        let query = self.query.get_or_insert_with(|| web_sys::window().and_then(|w| w.match_media("(prefers-reduced-motion: reduce)").ok().flatten()));
        query.as_ref().is_some_and(|q| q.matches())
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn browser_prefers_reduced_motion(&mut self) -> bool {
        false
    }

    /// Runs the driven clock while `animating`, and pauses it again when the animations the
    /// layer ran it for have ended (a still plot then costs no frame).
    pub(crate) fn drive_clock(&mut self, animating: bool) {
        let Some(clock) = &self.driven_clock else { return };
        if animating {
            if clock.is_paused() {
                clock.resume();
                self.running_for_plot = true;
            }
        } else if self.running_for_plot {
            self.running_for_plot = false;
            if !clock.is_paused() {
                clock.pause();
            }
        }
    }
}
