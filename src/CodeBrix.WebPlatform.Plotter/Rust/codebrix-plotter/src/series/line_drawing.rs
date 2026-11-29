//! Drawing one run of a line (the shared pipeline of the line family): smoothing, decimation,
//! the minimum segment length, then one `draw_line` - in that order, as observed in the .NET
//! library (`out_smooth.txt`, `out_decimator.txt`). Allocation-free once the
//! buffers have grown.

use super::{DecimatorFunction, InterpolationAlgorithm};
use crate::rendering::{reduce_points, RenderContext};
use crate::{EdgeRenderingMode, LineJoin, PlotterColor, PlotterRect, ScreenPoint};

/// The screen tolerance a line series smooths its screen points with (observed spacing).
pub(crate) const SMOOTHING_TOLERANCE: f64 = 0.25;

/// How a line is drawn.
#[derive(Clone, Copy)]
pub(crate) struct LineLook<'a> {
    pub color: PlotterColor,
    pub thickness: f64,
    pub dashes: Option<&'a [f64]>,
    pub join: LineJoin,
    pub mode: EdgeRenderingMode,
    pub minimum_segment_length: f64,
    pub interpolation: Option<&'a dyn InterpolationAlgorithm>,
    pub decimator: Option<&'a DecimatorFunction>,
}

/// The buffers of the pipeline.
#[derive(Clone, Debug, Default)]
pub(crate) struct LineBuffers {
    smooth: Vec<ScreenPoint>,
    decimated: Vec<ScreenPoint>,
    pub(crate) reduced: Vec<ScreenPoint>,
    /// The rectangle (the series' clip grown by the clip margin) a smoothed run is sampled in
    /// (`InterpolationAlgorithm::create_spline_screen_in`); `None` samples everywhere. Set it with
    /// [`LineBuffers::set_visible`] before `process_run`.
    pub(crate) visible: Option<PlotterRect>,
}

impl LineBuffers {
    /// Sets the rectangle smoothing samples in: `clip` (the series' clipping rectangle, else the
    /// plot bounds) through `rendering::clipping::inflated_clip` with the plot bounds `frame`, for
    /// a line `thickness` wide (the rectangle the model's clipping context uses for that line).
    pub(crate) fn set_visible(&mut self, clip: PlotterRect, frame: PlotterRect, thickness: f64) {
        self.visible = Some(crate::rendering::clipping::inflated_clip(clip, frame, thickness));
    }}

/// Runs a run of screen points through the pipeline; the result is in `buffers.reduced`.
pub(crate) fn process_run(run: &[ScreenPoint], look: &LineLook<'_>, buffers: &mut LineBuffers) {
    let LineBuffers { smooth, decimated, reduced, visible } = buffers;
    let mut current: &[ScreenPoint] = run;
    if let Some(alg) = look.interpolation {
        if run.len() > 1 {
            match visible {
                Some(r) => alg.create_spline_screen_in(run, false, SMOOTHING_TOLERANCE, *r, smooth),
                None => alg.create_spline_screen(run, false, SMOOTHING_TOLERANCE, smooth),
            }
            current = smooth;
        }
    }
    if let Some(d) = look.decimator {
        d(current, decimated);
        current = decimated;
    }
    reduce_points(current, look.minimum_segment_length, reduced);
}

/// Draws the processed run (in `buffers.reduced`) as one polyline.
pub(crate) fn draw_processed(rc: &mut dyn RenderContext, look: &LineLook<'_>, buffers: &LineBuffers) {
    if !buffers.reduced.is_empty() {
        rc.draw_line(&buffers.reduced, look.color, look.thickness, look.mode, look.dashes, look.join);
    }
}
