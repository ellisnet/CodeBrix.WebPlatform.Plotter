//! The model's side of the animations: its public animation members and the hooks `update` and
//! `render` call. With every option off and no animation kept, every hook returns at once and
//! changes nothing.

use super::animator::{AxisAnimation, AxisMotion, SeriesMotion, SeriesTransition};
use super::clock::AnimationViewId;
use super::values::{conform, AnimatedValues};
use super::PlotAnimationOptions;
use crate::axes::Axis;
use crate::{PlotModel, PlotterRect};

impl PlotModel {
    /// Sets the model's ANIMATION CLOCK to `time` (seconds; no C# counterpart) - for a model shown
    /// in ONE view of an application's own, which calls it with its clock's frame time before
    /// every frame it draws. Every animation is a function of this clock: the same time shows the
    /// same state, a time that stands still holds the plot still, and a seek shows what playing
    /// to that time shows - while the animation is kept: an animation that reached its end and
    /// was drawn there is dropped, so a seek back to before it shows the final state (the plot as
    /// the command or the data left it). A time that is not a number is ignored. Returns
    /// [`is_animating`](Self::is_animating).
    ///
    /// SEVERAL VIEWS of one model (two plot canvases, each on its own clock) hand their frame
    /// times through [`advance_animation_clock`](Self::advance_animation_clock) instead (the plot
    /// layer does): the rule that decides which view moves the clock is in
    /// `crate::animation::clock`'s documentation (re-stated on `advance_animation_clock`).
    ///
    /// A model that has never been given a time animates nothing: commands, new data and its
    /// first drawing show their final state at once (an export, a test, a view without a clock).
    pub fn set_animation_time(&mut self, time: f64) -> bool {
        if time.is_finite() {
            self.computed.animation.now = Some(time);
        }
        self.is_animating()
    }

    /// View `view` hands the model the frame time of ITS OWN clock before it draws a frame (no C#
    /// counterpart; the plot layer calls it at every frame). The model keeps ONE animation clock,
    /// moved by ONE view at a time - the DRIVING view - by the change of that view's frame time
    /// since its previous frame (so a paused driving clock holds every view still and a seek of
    /// it shows what playing shows). The driving view is: the first view that hands a time (the
    /// model's clock then starts at that time: with a single view the animation clock IS its
    /// clock); a view that started an animation ([`take_animation_clock`](Self::take_animation_clock));
    /// or a view that draws while the driving view has drawn nothing since that view's previous
    /// frame (the driving view stopped drawing). The other views draw the model's state as it is.
    /// A time that is not a number is ignored. Returns [`is_animating`](Self::is_animating).
    pub fn advance_animation_clock(&mut self, view: AnimationViewId, frame_time: f64) -> bool {
        let an = &mut self.computed.animation;
        an.clock.advance(view, frame_time, &mut an.now);
        self.is_animating()
    }

    /// Makes `view`, whose last frame time was `frame_time`, the view that drives the animation
    /// clock from now on (the model's clock itself does not move): what the plot layer does when
    /// its input started an animation (see [`animation_generation`](Self::animation_generation)),
    /// so that the animation runs on the clock of the view the user acted on.
    pub fn take_animation_clock(&mut self, view: AnimationViewId, frame_time: f64) {
        let an = &mut self.computed.animation;
        an.clock.take(view, frame_time, &mut an.now);
    }

    /// `view` no longer hands the model its frame times (it was detached or shows another
    /// model): it stops driving the clock and is forgotten; the next view that hands a time drives,
    /// and the clock goes on from where it is.
    pub fn release_animation_clock(&mut self, view: AnimationViewId) {
        self.computed.animation.clock.release(view);
    }

    /// The view that drives the animation clock, if any.
    pub fn animation_clock_driver(&self) -> Option<AnimationViewId> {
        self.computed.animation.clock.driver()
    }

    /// A count raised whenever an animation starts (an eased command, a data transition, an
    /// entrance): a view compares it before and after handling its input to know whether the input
    /// started one (and then takes the clock).
    pub fn animation_generation(&self) -> u64 {
        self.computed.animation.generation
    }

    /// The model's animation clock: the last time given or moved to (see
    /// [`set_animation_time`](Self::set_animation_time),
    /// [`advance_animation_clock`](Self::advance_animation_clock)), if any.
    pub fn animation_time(&self) -> Option<f64> {
        self.computed.animation.now
    }

    /// True while an animation still moves at the current time (an axis range, a data transition,
    /// an entrance - or an entrance that starts at the next drawing): a view keeps frames coming
    /// (and runs its clock) while this is true, and may idle when it turns false.
    pub fn is_animating(&self) -> bool {
        self.computed.animation.is_animating()
    }

    /// True while the model keeps any animation, also one that has reached its end but has not
    /// been drawn at it yet: a view builds its picture again at every new time while this is
    /// true.
    pub fn has_animations(&self) -> bool {
        self.computed.animation.has_animations()
    }

    /// The options in force: [`animation`](Self::animation), or everything off while the visitor
    /// asks for reduced motion and the options honour that.
    pub fn effective_animation(&self) -> PlotAnimationOptions {
        self.animation.effective(self.computed.animation.reduced_motion)
    }

    /// Tells the model whether the visitor asks for reduced motion (`prefers-reduced-motion:
    /// reduce`; the plot layer reads it in a browser). While it does and
    /// `animation.honour_reduced_motion` is set, every animation is off, and the running ones end
    /// at once.
    pub fn set_prefers_reduced_motion(&mut self, reduced: bool) {
        if self.computed.animation.reduced_motion == reduced {
            return;
        }
        self.computed.animation.reduced_motion = reduced;
        if reduced && self.animation.honour_reduced_motion {
            self.finish_animations();
        }
    }

    /// Whether the model was told that the visitor asks for reduced motion.
    pub fn prefers_reduced_motion(&self) -> bool {
        self.computed.animation.reduced_motion
    }

    /// Plays the entrance again at the next drawing (when `animation.entrance` is on; nothing
    /// otherwise). Invalidate the plot after it (`invalidate_plot(false)`) so that a view draws.
    pub fn replay_entrance(&mut self) {
        if self.effective_animation().entrance.is_some() {
            self.computed.animation.entrance_requested = true;
            self.computed.animation.generation += 1;
        }
    }

    /// Ends every animation at once: each axis shows its target range, each series its own values.
    pub fn finish_animations(&mut self) {
        self.finish_axis_animations();
        self.drop_series_transitions();
        self.computed.animation.entrance_requested = false;
    }

    /// Runs `f` with the animations STANDING ASIDE (no C# counterpart): inside it `update` and
    /// `render` show every FINAL state (the axes their target ranges, the series their own
    /// values) and leave the animation state exactly as it was (a running animation is neither
    /// restarted nor finished; data changed meanwhile still eases in the live view at its next
    /// update). The exporters draw through it (`SvgExporter`, `PngExporter`); use it for a
    /// snapshot of your own:
    ///
    /// ```
    /// # use codebrix_plotter::{PlotModel, PlotterRect};
    /// # use codebrix_plotter::rendering::RecordingRenderContext;
    /// # let mut model = PlotModel::default();
    /// let mut rc = RecordingRenderContext::new();
    /// model.without_animations(|m| {
    ///     m.update(true);
    ///     m.render(&mut rc, PlotterRect::new(0.0, 0.0, 600.0, 400.0));
    /// });
    /// ```
    ///
    /// Afterwards the model is laid out for that drawing: a live view of it builds its picture
    /// again (`invalidate_plot(false)` on its shared model; the plot layer's export functions do).
    pub fn without_animations<R>(&mut self, f: impl FnOnce(&mut PlotModel) -> R) -> R {
        self.computed.animation.suspended += 1;
        let r = f(self);
        self.computed.animation.suspended -= 1;
        r
    }

    /// The range axis `axis_index` shows at `time` (on the model's animation clock) while it is
    /// animated (eased view, data transition), else `None` - the state machine's answer for any
    /// time, for a page that shows where a seek would land and for tests.
    pub fn animated_axis_range(&self, axis_index: usize, time: f64) -> Option<(f64, f64)> {
        self.computed.animation.axis(axis_index).map(|a| a.range_at(time))
    }

    /// The range an animated axis is moving to, else `None`.
    pub fn axis_animation_target(&self, axis_index: usize) -> Option<(f64, f64)> {
        self.computed.animation.axis(axis_index).map(|a| a.to)
    }

    /// Every axis animation ends at its target (actual range and transform at the target).
    pub(crate) fn finish_axis_animations(&mut self) {
        if self.computed.animation.axes.iter().all(|a| a.animation.is_none()) {
            return;
        }
        self.sync_axis_tracks();
        let pa = self.computed.plot_area;
        let an = &mut self.computed.animation;
        for (i, slot) in an.axes.iter_mut().enumerate() {
            if let Some(anim) = slot.animation.take() {
                if let Some(a) = self.axes.get_mut(i) {
                    show_range(a, anim.to, pa);
                }
            }
        }
    }

    /// Every series transition ends (each series holds its own values; its computed state is made
    /// for them again where a transition had made it for interpolated ones).
    pub(crate) fn drop_series_transitions(&mut self) {
        if !self.computed.animation.series.iter().any(|t| t.transition.is_some() || t.computed_drawn) {
            return;
        }
        self.sync_series_tracks();
        let mut bars = false;
        let an = &mut self.computed.animation;
        for (i, track) in an.series.iter_mut().enumerate() {
            track.transition = None;
            if track.computed_drawn {
                track.computed_drawn = false;
                if let Some(s) = self.series.get_mut(i) {
                    s.update_max_min();
                    bars |= s.as_bar_layout_participant().is_some();
                }
            }
        }
        if bars {
            let _ = crate::series::update_bar_layouts(&mut self.axes, &mut self.series);
        }
    }

    /// After `update`: starts the data transitions (series values, automatic axis ranges), moves a
    /// running transition or entrance on to new values, moves a running axis animation to its
    /// axis' new target, and leaves every animated axis showing its range at the current time.
    pub(crate) fn animation_after_update(&mut self, update_data: bool) {
        let an = &self.computed.animation;
        let Some(now) = an.now else { return };
        if an.suspended > 0 {
            return;
        }
        let opts = self.effective_animation();
        if opts.is_off() && !an.has_animations() && an.series.iter().all(|t| t.settled.is_none()) {
            return;
        }
        self.sync_axis_tracks();
        self.sync_series_tracks();
        let data = opts.data_transitions.filter(|c| c.takes_time());
        let an = &mut self.computed.animation;
        // The series.
        if update_data {
            for i in 0..self.series.len().min(an.series.len()) {
                let Some(s) = self.series.get(i) else { continue };
                let track = &mut an.series[i];
                // update(true) made every series' computed state for its own values.
                track.computed_drawn = false;
                let known = std::mem::replace(&mut track.known, true);
                if data.is_none() && track.transition.is_none() {
                    track.settled = None;
                    continue;
                }
                let Some(new) = s.animated_values() else {
                    track.transition = None;
                    track.settled = None;
                    continue;
                };
                let mut drop_transition = false;
                if let Some(t) = track.transition.as_mut() {
                    if !same_values(&t.to, &new) {
                        match (t.motion, data) {
                            // An entrance goes on towards the new values (a live plot still gets its entrance).
                            (SeriesMotion::Entrance, _) => {
                                t.from = if t.draw_on {
                                    new.clone()
                                } else {
                                    match s.entrance_values(&new) {
                                        Some(e) => conform(&e, &new, None),
                                        None => new.clone(),
                                    }
                                };
                                t.to = new.clone();
                            }
                            // New data during a data transition: on from what is drawn now.
                            (SeriesMotion::Data, Some(curve)) => {
                                let mut drawn = AnimatedValues::default();
                                t.values_at(now, &mut drawn);
                                let enter = s.entrance_values(&new);
                                let from = conform(&drawn, &new, enter.as_ref());
                                *t = SeriesTransition { from, to: new.clone(), start: now, curve, draw_on: false, motion: SeriesMotion::Data };
                                an.generation += 1;
                            }
                            (SeriesMotion::Data, None) => drop_transition = true,
                        }
                    }
                    // Unchanged values (an update without new data, an export's update): the transition runs on as it was.
                } else if let Some(curve) = data {
                    let from = match track.settled.as_ref() {
                        Some(old) if !same_values(old, &new) => {
                            let enter = s.entrance_values(&new);
                            Some(conform(old, &new, enter.as_ref()))
                        }
                        Some(_) => None,
                        // A series that was not there before (added after the first show) comes in from its entrance
                        // start, when it has one.
                        None if an.shown && !known => s.entrance_values(&new).map(|e| conform(&e, &new, None)),
                        None => None,
                    };
                    if let Some(from) = from {
                        track.transition = Some(SeriesTransition { from, to: new.clone(), start: now, curve, draw_on: false, motion: SeriesMotion::Data });
                        an.generation += 1;
                    }
                }
                if drop_transition {
                    track.transition = None;
                }
                track.settled = data.map(|_| new);
            }
        }
        // The axes.
        let pa = self.computed.plot_area;
        for i in 0..self.axes.len().min(an.axes.len()) {
            let Some(a) = self.axes.get_mut(i) else { continue };
            let cur = actual(a);
            let slot = &mut an.axes[i];
            match slot.animation {
                Some(anim) => {
                    if differs(cur, anim.to) {
                        let (curve, motion) = match data {
                            Some(c) if update_data => (c, AxisMotion::Data),
                            _ => (anim.curve, anim.motion),
                        };
                        slot.animation = AxisAnimation::new(anim.range_at(now), cur, a.is_logarithmic(), now, curve, motion);
                        an.generation += 1;
                    }
                }
                None => {
                    let Some(curve) = data.filter(|_| update_data && an.shown) else { continue };
                    if !(a.is_xy_axis() || a.polar_axis_kind().is_some()) {
                        continue;
                    }
                    let Some(shown) = slot.displayed else { continue };
                    if differs(cur, shown) {
                        slot.animation = AxisAnimation::new(shown, cur, a.is_logarithmic(), now, curve, AxisMotion::Data);
                        an.generation += 1;
                    }
                }
            }
            // Between drawings an animated axis holds the range it SHOWS (a tracker, a hit test and a drag act on
            // what is on the screen); its view and `axis_animation_target` are the target.
            if let Some(anim) = slot.animation {
                show_range(a, anim.range_at(now), pa);
            }
        }
    }

    /// Before the layout of a drawing: every animated axis gets the range it shows now (an axis
    /// whose kind of animation was turned off jumps to its target). While the animations stand
    /// aside (`without_animations`) every animated axis gets its target instead, and every series
    /// its computed state for its own values.
    pub(crate) fn animation_before_layout(&mut self) {
        let an = &self.computed.animation;
        if an.now.is_none() {
            return;
        }
        if an.suspended > 0 {
            self.final_state_before_layout();
            return;
        }
        if an.axes.iter().all(|a| a.animation.is_none()) {
            return;
        }
        self.sync_axis_tracks();
        let opts = self.effective_animation();
        let an = &mut self.computed.animation;
        let Some(now) = an.now else { return };
        for (i, slot) in an.axes.iter_mut().enumerate() {
            let Some(anim) = slot.animation else { continue };
            let Some(a) = self.axes.get_mut(i) else {
                slot.animation = None;
                continue;
            };
            let on = match anim.motion {
                AxisMotion::View => opts.eased_view.is_some(),
                AxisMotion::Data => opts.data_transitions.is_some(),
            };
            let r = if on { anim.range_at(now) } else { anim.to };
            if !on {
                slot.animation = None;
            }
            a.common_mut().set_actual_max_min(r.0, r.1);
        }
    }

    /// A drawing while the animations stand aside: the final state, the animation state untouched.
    fn final_state_before_layout(&mut self) {
        let an = &self.computed.animation;
        let axes = an.axes.iter().any(|a| a.animation.is_some());
        let series = an.series.iter().any(|t| t.computed_drawn);
        if axes {
            self.sync_axis_tracks();
            for (i, slot) in self.computed.animation.axes.iter().enumerate() {
                if slot.animation.is_some() {
                    if let Some(a) = self.axes.get_mut(i) {
                        // The un-animated target: the range resolved from the axis' data range and view.
                        a.update_actual_max_min();
                    }
                }
            }
        }
        if series {
            self.sync_series_tracks();
            let mut bars = false;
            for (i, track) in self.computed.animation.series.iter_mut().enumerate() {
                if std::mem::take(&mut track.computed_drawn) {
                    if let Some(s) = self.series.get_mut(i) {
                        s.update_max_min();
                        bars |= s.as_bar_layout_participant().is_some();
                    }
                }
            }
            if bars {
                let _ = crate::series::update_bar_layouts(&mut self.axes, &mut self.series);
            }
        }
    }

    /// After the layout of a drawing: records what each axis shows, drops the axis animations
    /// that reached their end, starts the entrance (first drawing on a clock, or asked for), and
    /// hands every transitioning series the values it shows now.
    pub(crate) fn animation_after_layout(&mut self) {
        let opts = self.effective_animation();
        {
            let an = &mut self.computed.animation;
            if an.now.is_none() || an.suspended > 0 {
                return;
            }
            if opts.is_off() && !an.has_animations() {
                // Nothing animates: nothing to record (the first show on a clock is over all the same).
                an.shown = true;
                for slot in an.axes.iter_mut() {
                    slot.displayed = None;
                }
                return;
            }
        }
        self.sync_axis_tracks();
        self.sync_series_tracks();
        let an = &mut self.computed.animation;
        let Some(now) = an.now else { return };
        for (i, slot) in an.axes.iter_mut().enumerate() {
            slot.displayed = self.axes.get(i).map(actual);
            if slot.animation.is_some_and(|a| a.is_finished(now)) {
                slot.animation = None;
            }
        }
        // The entrance.
        let first = !an.shown;
        an.shown = true;
        if first || an.entrance_requested {
            an.entrance_requested = false;
            if let Some(entrance) = opts.entrance.filter(|e| e.curve().takes_time()) {
                for (i, track) in an.series.iter_mut().enumerate() {
                    let Some(s) = self.series.get(i) else { continue };
                    let Some(values) = s.animated_values() else { continue };
                    let (from, draw_on) = match s.entrance_values(&values) {
                        Some(e) => (conform(&e, &values, None), false),
                        None if values.has_path() => (values.clone(), true),
                        None => continue,
                    };
                    track.settled = opts.data_transitions.map(|_| values.clone());
                    track.known = true;
                    track.transition = Some(SeriesTransition { from, to: values, start: now + entrance.delay_of(i), curve: entrance.curve(), draw_on, motion: SeriesMotion::Entrance });
                    an.generation += 1;
                }
            }
        }
        let data_on = opts.data_transitions.is_some_and(|c| c.takes_time());
        for (i, track) in an.series.iter_mut().enumerate() {
            track.known = true;
            // What a series drew when it was last updated without a clock (its first drawing): the start of its
            // first data transition (taken once; every update(true) on a clock takes it afresh).
            if data_on && track.settled.is_none() && track.transition.is_none() {
                track.settled = self.series.get(i).and_then(|s| s.animated_values());
            }
        }
        // The series' values for this drawing.
        self.apply_drawn_values();
    }

    /// After a drawing: every series gets its own values back, and the transitions that reached
    /// their end are dropped.
    pub(crate) fn animation_after_render(&mut self) {
        self.restore_own_values(true);
    }
}

/// An axis' actual range.
pub(crate) fn actual(a: &dyn Axis) -> (f64, f64) {
    (a.common().actual_minimum(), a.common().actual_maximum())
}

/// Gives an axis a range to show: its actual range and, when the model was laid out, its
/// transform for it.
pub(crate) fn show_range(a: &mut dyn Axis, r: (f64, f64), plot_area: PlotterRect) {
    a.common_mut().set_actual_max_min(r.0, r.1);
    if plot_area.width > 0.0 && plot_area.height > 0.0 {
        a.update_transform(plot_area);
    }
}

/// True when two ranges differ by more than rounding.
pub(crate) fn differs(a: (f64, f64), b: (f64, f64)) -> bool {
    let tolerance = 1e-9 * (b.1 - b.0).abs().max(a.1 - a.0).max(f64::MIN_POSITIVE);
    !((a.0 - b.0).abs() <= tolerance && (a.1 - b.1).abs() <= tolerance)
}

/// True when two values are equal, NaN equal to NaN.
pub(crate) fn same_values(a: &AnimatedValues, b: &AnimatedValues) -> bool {
    let eq = |x: &f64, y: &f64| x == y || (x.is_nan() && y.is_nan());
    a.scalars.len() == b.scalars.len()
        && a.scalars.iter().zip(&b.scalars).all(|(x, y)| eq(x, y))
        && a.lists.len() == b.lists.len()
        && a.lists.iter().zip(&b.lists).all(|(l, m)| l.stride == m.stride && l.values.len() == m.values.len() && l.values.iter().zip(&m.values).all(|(x, y)| eq(x, y)))
}
