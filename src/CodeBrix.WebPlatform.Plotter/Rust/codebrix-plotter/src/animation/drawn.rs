//! The values a transitioning series DRAWS: handed to it for the time of a drawing (and of a
//! tracker query or a hit test, which answer for what is on the screen), its own values given back
//! right after.
//!
//! COST PER FRAME of a transition: each transitioning series' own values are copied into ONE
//! buffer the animator keeps for it (`Series::animated_values_into`), the interpolated values are
//! written into one buffer shared by every series, and the series' `update_max_min` (and the bar
//! layout step, for bar series) runs ONCE, for the interpolated values. Giving the own values
//! back does not run it again: between drawings a transitioning series' computed state (data
//! extent, bar placements) is that of what it DREW - which is what a tracker or a hit test, run
//! with the drawn values ([`PlotModel::with_drawn_values`]), works on. It is made for the series'
//! own values again when the transition ends (and by every `update(true)`).

use super::values::reveal_paths;
use super::animator::SeriesMotion;
use crate::PlotModel;

impl PlotModel {
    /// Runs `f` while every transitioning series holds the values it was DRAWN with at the
    /// model's current animation time (no C# counterpart): a tracker, a hit test or
    /// `get_series_from_point` run inside it answer for what a user pointing at the screen sees
    /// (the half-moved line, the half-grown bar, the part of a line drawn on so far). The
    /// controller's trackers run through it. Outside it the series hold their own (target) values,
    /// which is what the application reads and changes. Without a running transition `f` simply
    /// runs.
    ///
    /// ```
    /// # use codebrix_plotter::{PlotModel, ScreenPoint};
    /// # let mut model = PlotModel::default();
    /// let nearest = model.with_drawn_values(|m| m.get_series_from_point(ScreenPoint::new(120.0, 80.0), 20.0));
    /// # let _ = nearest;
    /// ```
    pub fn with_drawn_values<R>(&mut self, f: impl FnOnce(&PlotModel) -> R) -> R {
        let swapped = self.begin_drawn_values();
        let r = f(self);
        if swapped {
            self.end_drawn_values();
        }
        r
    }

    /// The first half of [`with_drawn_values`](Self::with_drawn_values) (for a caller that must
    /// let the model go in between): true when a series now holds drawn values - then call
    /// [`end_drawn_values`](Self::end_drawn_values).
    pub(crate) fn begin_drawn_values(&mut self) -> bool {
        let an = &self.computed.animation;
        if an.suspended > 0 || an.now.is_none() || !an.has_series_transitions() {
            return false;
        }
        self.sync_series_tracks();
        self.apply_drawn_values()
    }

    /// The second half: every series gets its own values back.
    pub(crate) fn end_drawn_values(&mut self) {
        self.restore_own_values(false);
    }

    /// Hands every transitioning series the values it shows at the current time (its own values
    /// kept in its buffer). True when one now holds them. The slots must be in step with the
    /// series (`sync_series_tracks`).
    pub(crate) fn apply_drawn_values(&mut self) -> bool {
        let an = &self.computed.animation;
        let Some(now) = an.now else { return false };
        if !an.has_series_transitions() {
            return false;
        }
        let opts = self.effective_animation();
        let mut bars = false;
        let mut any = false;
        let an = &mut self.computed.animation;
        for i in 0..self.series.len().min(an.series.len()) {
            let track = &mut an.series[i];
            let Some(t) = track.transition.as_ref() else { continue };
            let Some(s) = self.series.get_mut(i) else { continue };
            let on = match t.motion {
                SeriesMotion::Data => opts.data_transitions.is_some(),
                SeriesMotion::Entrance => opts.entrance.is_some(),
            };
            // The series' own values, into its buffer (not again while it holds drawn ones).
            let fits = on && (track.swapped || (s.animated_values_into(&mut track.own) && track.own.same_shape(&t.to)));
            if !fits {
                // Changed behind the model's back (no update since), or that kind of animation was turned off.
                track.transition = None;
                if std::mem::take(&mut track.swapped) {
                    s.set_animated_values(&track.own);
                }
                if std::mem::take(&mut track.computed_drawn) {
                    s.update_max_min();
                    bars |= s.as_bar_layout_participant().is_some();
                }
                continue;
            }
            t.values_at(now, &mut an.scratch);
            if t.draw_on {
                let fraction = t.curve.eased(t.start, now);
                let c = s.common();
                if let (Some(x), Some(y)) = (c.x_axis_index().and_then(|i| self.axes.get(i)), c.y_axis_index().and_then(|i| self.axes.get(i))) {
                    let to_screen = |px: f64, py: f64| if x.is_valid_value(px) && y.is_valid_value(py) { Some(x.transform_xy(px, py, y)) } else { None };
                    let from_screen = |p: crate::ScreenPoint| Some(x.inverse_transform_xy(p.x, p.y, y));
                    reveal_paths(&mut an.scratch, fraction, &to_screen, &from_screen, &mut an.screen);
                }
            }
            s.set_animated_values(&an.scratch);
            s.update_max_min();
            track.swapped = true;
            track.computed_drawn = true;
            bars |= s.as_bar_layout_participant().is_some();
            any = true;
        }
        if bars {
            let _ = crate::series::update_bar_layouts(&mut self.axes, &mut self.series);
        }
        any
    }

    /// Every series that holds drawn values gets its own back. With `drop_finished` (the end of a
    /// drawing) the transitions that reached their end are dropped and those series' computed
    /// state is made for their own values again.
    pub(crate) fn restore_own_values(&mut self, drop_finished: bool) {
        let an = &mut self.computed.animation;
        if !an.series.iter().any(|t| t.swapped) {
            return;
        }
        let now = an.now;
        let mut bars = false;
        for (i, track) in an.series.iter_mut().enumerate() {
            if !std::mem::take(&mut track.swapped) {
                continue;
            }
            let Some(s) = self.series.get_mut(i) else { continue };
            s.set_animated_values(&track.own);
            let finished = drop_finished && now.is_some_and(|now| track.transition.as_ref().is_some_and(|t| t.is_finished(now)));
            if finished {
                track.transition = None;
                track.computed_drawn = false;
                s.update_max_min();
                bars |= s.as_bar_layout_participant().is_some();
            }
        }
        if bars {
            let _ = crate::series::update_bar_layouts(&mut self.axes, &mut self.series);
        }
    }
}
