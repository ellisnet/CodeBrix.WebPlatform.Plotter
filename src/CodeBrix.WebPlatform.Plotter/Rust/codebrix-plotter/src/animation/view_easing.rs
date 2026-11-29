//! The eased view: what the controller's axis actions (`controller/axis_actions.rs`) call around
//! a command's change of the axes, and what a drag calls before it moves them.

use super::animator::{AxisAnimation, AxisMotion};
use super::model_hooks::{actual, show_range};
use crate::PlotModel;

impl PlotModel {
    /// Makes a change of the axes (`change`) as a COMMAND makes it (no C# counterpart): with the
    /// eased view on ([`animation.eased_view`](crate::animation::PlotAnimationOptions::eased_view))
    /// and a clock, every axis the change moves eases from the range it shows now to its new range;
    /// otherwise the change is made at once, exactly as without animation (a running axis animation
    /// first ends at its target). Every command of the controller goes through it; an application
    /// uses it for a programmatic view change that should ease like one (then
    /// `invalidate_plot(false)`):
    ///
    /// ```
    /// # use codebrix_plotter::PlotModel;
    /// # let mut model = PlotModel::default();
    /// model.ease_view_change(|m| m.reset_all_axes());
    /// model.ease_view_change(|m| m.zoom_all_axes(2.0));
    /// ```
    ///
    /// A change made while axes are still moving ACTS ON THEIR TARGETS (so wheel notches add up on
    /// the target, as a web user expects, and the end is the one the same commands give without
    /// animation) and the axes then ease on from where they are shown.
    ///
    /// ON A PAUSED CLOCK (an application's clock it paused to step through the animations) the
    /// eased change starts and stays at its start until the clock moves - stepping the clock then
    /// shows it frame by frame - while a DRAG acts at once (it is 1:1, never eased). A page that
    /// pauses its clock and still wants commands to act at once turns `eased_view` off meanwhile.
    pub fn ease_view_change(&mut self, change: impl FnOnce(&mut PlotModel)) {
        let opts = self.effective_animation();
        let curve = opts.eased_view.filter(|c| c.takes_time());
        let (Some(curve), Some(now)) = (curve, self.computed.animation.now) else {
            self.finish_axis_animations();
            change(self);
            return;
        };
        self.sync_axis_tracks();
        let pa = self.computed.plot_area;
        let n = self.axes.len();
        // What each axis shows now, and every moving axis put at its target.
        let mut shown = Vec::with_capacity(n);
        {
            let an = &self.computed.animation;
            for (a, slot) in self.axes.iter_mut().zip(an.axes.iter()) {
                match slot.animation {
                    Some(anim) => {
                        shown.push(anim.range_at(now));
                        show_range(a, anim.to, pa);
                    }
                    None => shown.push(slot.displayed.unwrap_or_else(|| actual(a))),
                }
            }
        }
        let before: Vec<(f64, f64)> = self.axes.iter().map(actual).collect();
        change(self);
        // The change may have added or removed axes (unusual for a command): match again by identity.
        self.sync_axis_tracks();
        let an = &mut self.computed.animation;
        for i in 0..n.min(self.axes.len()).min(an.axes.len()) {
            let Some(a) = self.axes.get_mut(i) else { continue };
            let after = actual(a);
            let slot = &mut an.axes[i];
            if after != before[i] {
                slot.animation = if after != shown[i] { AxisAnimation::new(shown[i], after, a.is_logarithmic(), now, curve, AxisMotion::View) } else { None };
                if slot.animation.is_some() {
                    an.generation += 1;
                }
            }
            // Between drawings the axis keeps what it shows (a tracker, a hit test and the next drag see that).
            if let Some(anim) = slot.animation {
                show_range(a, anim.range_at(now), pa);
            }
        }
    }

    /// Before a DRAG moves axes (a pan, a pinch: 1:1 under the pointer): the axes it moves stop
    /// where they are shown now - that range becomes their view - and their animation ends.
    pub(crate) fn stop_view_animations(&mut self, axes: [Option<usize>; 2]) {
        let Some(now) = self.computed.animation.now else { return };
        if self.computed.animation.axes.iter().all(|a| a.animation.is_none()) {
            return;
        }
        self.sync_axis_tracks();
        let pa = self.computed.plot_area;
        for i in axes.into_iter().flatten() {
            let Some(anim) = self.computed.animation.axes.get_mut(i).and_then(|slot| slot.animation.take()) else { continue };
            let Some(a) = self.axes.get_mut(i) else { continue };
            let r = anim.range_at(now);
            let c = a.common_mut();
            c.computed.view_minimum = r.0;
            c.computed.view_maximum = r.1;
            show_range(a, r, pa);
        }
    }
}
