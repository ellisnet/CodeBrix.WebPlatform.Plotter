//! The live page's frame loop, as two small layers of the canvas host around the plotter's `PlotLayer`
//! (`[Driver, PlotLayer, Stamp]`, bottom first - every layer gets the same frame, in order):
//!
//! - [`Driver`] appends the samples up to the FRAME'S TIME (`frame.info.time`, the canvas clock - nothing reads a
//!   clock of its own, so a paused clock appends nothing and a resumed one goes on from where it stood), sets the
//!   axes' explicit limits, then - timed one by one - updates the model (`update_if_invalidated`) and builds the
//!   plot's scene (`PlotLayer::build_scenes`, the render to a scene).
//! - the `PlotLayer` then draws its kept scene (its renderer's CPU work: flattening, stroking, encoding).
//! - [`Stamp`] reads the clock (`performance.now()`) once more: the plot layer's drawing took the time since the
//!   build; and the browser's animation-frame timestamps give the frame interval.
//!
//! Every number is kept in [`LiveEngine`] (shared with the page's read-out and the self-test).

use std::cell::RefCell;
use std::collections::VecDeque;
use std::rc::Rc;

use codebrix_plotter::browser::PlotLayer;
use codebrix_plotter::SharedPlotModel;
use codebrix_webgpu::{CanvasFrame, CanvasRenderer};

use super::signals::{LiveSettings, LiveState};
use crate::web;

/// The frames the read-out's averages are taken over.
pub const FRAMES_KEPT: usize = 120;

/// What one streamed frame cost, in milliseconds (`performance.now()`, which browsers coarsen to about 0.1 ms).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FrameCost {
    /// The browser's animation-frame timestamp minus the previous frame's (0 for the first frame after a pause).
    pub interval: f64,
    /// Making and appending the samples, moving the axes.
    pub append: f64,
    /// `update(true)` of the model.
    pub update: f64,
    /// The plot's scene built (the model rendered into the WebGPU render context).
    pub build: f64,
    /// The plot layer's drawing of the scene (the Animation renderer's CPU work: geometry, upload, encoding).
    pub render: f64,
    /// The whole CPU time of the frame in these three layers.
    pub work: f64,
}

/// The page's state between frames (one per live page; the self-test reads it through the page's handles).
pub struct LiveEngine {
    /// The plot's model.
    pub model: SharedPlotModel,
    /// The streaming state beside it.
    pub state: LiveState,
    /// The plot layer (set when the canvas is made).
    pub layer: Option<PlotLayer>,
    /// Settings the page asked for, applied at the next frame.
    pub pending: Option<LiveSettings>,
    /// Frames the canvas drew (the stamp layer counts them).
    pub frames: u64,
    /// Frames in which samples were appended.
    pub frames_streamed: u64,
    /// The last [`FRAMES_KEPT`] streamed frames' costs.
    pub costs: VecDeque<FrameCost>,
    /// The points the plot's scene recorded at its last build (lines, segments, polygons - after culling and
    /// decimation; the WebGPU context's `points`).
    pub points_drawn: usize,
    /// The model's last plot error, if any.
    pub last_error: Option<String>,
    last_timestamp: Option<f64>,
    current: Option<FrameCost>,
    frame_start: f64,
    after_build: f64,
}

impl LiveEngine {
    /// An engine for a model and its state.
    pub fn new(model: SharedPlotModel, state: LiveState) -> LiveEngine {
        LiveEngine { model, state, layer: None, pending: None, frames: 0, frames_streamed: 0, costs: VecDeque::with_capacity(FRAMES_KEPT), points_drawn: 0, last_error: None, last_timestamp: None, current: None, frame_start: 0.0, after_build: 0.0 }
    }

    /// The mean and the worst of one cost over the kept frames.
    pub fn mean_and_worst(&self, of: impl Fn(&FrameCost) -> f64) -> (f64, f64) {
        let values: Vec<f64> = self.costs.iter().map(&of).filter(|v| *v > 0.0).collect();
        if values.is_empty() {
            return (0.0, 0.0);
        }
        (values.iter().sum::<f64>() / values.len() as f64, values.iter().copied().fold(0.0, f64::max))
    }

    /// Frames per second over the kept frames (from the frame intervals).
    pub fn frames_per_second(&self) -> f64 {
        let (mean, _) = self.mean_and_worst(|c| c.interval);
        if mean > 0.0 {
            1000.0 / mean
        } else {
            0.0
        }
    }
}

/// The first layer: appends, moves the axes, updates and builds (see the module's text).
pub struct Driver(pub Rc<RefCell<LiveEngine>>);

impl CanvasRenderer for Driver {
    fn render(&mut self, frame: &mut CanvasFrame<'_>) {
        let info = frame.info;
        let Ok(mut e) = self.0.try_borrow_mut() else { return };
        let start = web::now_ms();
        e.frame_start = start;
        let t = info.time;
        let model = e.model.clone();
        let mut changed = false;
        if let Some(settings) = e.pending.take() {
            let restart = settings.sample_rate != e.state.settings.sample_rate || settings.window_seconds != e.state.settings.window_seconds || settings.traces != e.state.settings.traces;
            let state = &mut e.state;
            model.update(|m| {
                if restart {
                    state.restart(m, settings, t);
                } else {
                    state.settings = settings;
                    state.apply_looks(m);
                    state.set_axes(m);
                }
            });
            changed = true;
        }
        let state = &mut e.state;
        let appended = model.update(|m| {
            let n = state.advance_to(m, t);
            if n > 0 {
                state.set_axes(m);
            }
            n
        });
        if appended == 0 && !changed {
            e.current = None;
            return;
        }
        model.invalidate_plot(true);
        let after_append = web::now_ms();
        model.update_if_invalidated();
        let after_update = web::now_ms();
        let layer = e.layer.clone();
        drop(e);
        // The scene, built here so that its time is its own (the plot layer then finds nothing to build).
        if let Some(layer) = &layer {
            layer.invalidate();
            layer.build_scenes(info.css_width, info.css_height, info.surface_ratio());
        }
        let after_build = web::now_ms();
        let Ok(mut e) = self.0.try_borrow_mut() else { return };
        e.after_build = after_build;
        if appended > 0 {
            e.frames_streamed += 1;
        }
        e.current = (appended > 0).then_some(FrameCost { append: after_append - start, update: after_update - after_append, build: after_build - after_update, ..FrameCost::default() });
    }
}

/// The last layer: the frame's interval and the plot layer's drawing time (see the module's text).
pub struct Stamp(pub Rc<RefCell<LiveEngine>>);

impl CanvasRenderer for Stamp {
    fn render(&mut self, frame: &mut CanvasFrame<'_>) {
        let now = web::now_ms();
        let Ok(mut e) = self.0.try_borrow_mut() else { return };
        e.frames += 1;
        // A delta of 0 is the first frame, the frame after a resume or a seek: no interval to count.
        let interval = match e.last_timestamp {
            Some(last) if frame.info.delta > 0.0 => frame.info.timestamp_ms - last,
            _ => 0.0,
        };
        e.last_timestamp = Some(frame.info.timestamp_ms);
        if let Some(mut cost) = e.current.take() {
            cost.interval = interval;
            cost.render = now - e.after_build;
            cost.work = now - e.frame_start;
            if e.costs.len() == FRAMES_KEPT {
                e.costs.pop_front();
            }
            e.costs.push_back(cost);
        }
        if let Some(layer) = e.layer.clone() {
            e.points_drawn = layer.scene_stats().0.points;
            e.last_error = layer.last_plot_error();
        }
    }
}
