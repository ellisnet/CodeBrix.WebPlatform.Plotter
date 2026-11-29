//! `XkcdRenderingDecorator`: the HAND-DRAWN style (C# `XkcdRenderingDecorator`) - a
//! [`RenderContext`] that wraps another and draws lines, polygons, rectangles and ellipses as
//! sketched, wobbly strokes, through the model's `rendering_decorator` hook.
//!
//! WHAT IT CHANGES, as the .NET decorator does (observed, the observation program, public API
//! only): every line (`draw_line`; `draw_line_segments` as one line per pair of points) and every
//! outline (`draw_polygon`; rectangles and ellipses become polygons) is roughened, and drawn
//! `thickness_scale` times as thick; dash arrays, joins and colours are passed on; a line shorter
//! than the interpolation distance stays straight (only thicker). Text and measured text take the
//! decorator's font family when it has one. Pictures, clips, tool tips, `clean_up` and errors pass
//! straight through.
//!
//! HOW (not .NET's: only the STYLE is comparable - reference quirk 7): the Animation crate's
//! sketched paths (`PathGeometry::sketch`, CPU code that runs on the host and in the browser alike)
//! roughen the point lists the context receives, and the result is flattened back into point lists
//! for the wrapped context. Every stroke's wobble is a function of its own geometry and the
//! decorator's `seed`, never of a running random sequence: the same plot draws the same wobble on
//! every frame (a still plot does not shimmer), and hiding one series does not change the wobble
//! of anything else. Sharp corners (turns over 30 degrees) stay sharp points.
//!
//! BOUNDED WORK (no C# counterpart): sketching costs work in proportion to the
//! length of what is sketched, so the decorator never sketches more than can be seen. It keeps its
//! own stack of the clips pushed through it and CUTS every shape to the innermost clip grown by
//! [`inflated_clip`](super::clipping::inflated_clip) before sketching it - lines and polygons
//! through [`ClipBuffers`](super::clipping::ClipBuffers), rectangles by intersection, ellipses by
//! the visible pieces of their curves - so a rectangle annotation zoomed in a billion times costs
//! what the visible part costs. With no clip pushed it cuts to a square of +-1,000,000 units. And
//! it caps the sketch: at most [`MAX_SKETCH_SAMPLES_PER_SHAPE`](XkcdRenderingDecorator::MAX_SKETCH_SAMPLES_PER_SHAPE)
//! samples (wobbles plus the shape's own corners) for one shape and
//! [`MAX_SKETCH_SAMPLES_PER_FRAME`](XkcdRenderingDecorator::MAX_SKETCH_SAMPLES_PER_FRAME) between
//! two `clean_up` calls (one frame of a model), THINNING gracefully as a budget runs low: a long
//! shape gets longer, lazier wobbles; each shape may take at most a quarter of what the frame has
//! left; a shape whose own corners alone exceed what it may take (a dense zigzag of thousands of
//! points) is drawn as it is - its own points, thicker, unroughened.

use codebrix_webgpu_animation::kurbo::{self, BezPath, CubicBez, Ellipse, ParamCurve, PathEl, Point, Rect, Shape};
use codebrix_webgpu_animation::paths::{PathFillRule, PathGeometry, SketchOptions};

use super::clipping::{dash_period, for_each_cubic_piece, inflated_clip, ClipBuffers, ClipResult};
use super::{RenderContext, RenderingDecorator};
use crate::{EdgeRenderingMode, HorizontalAlignment, LineJoin, PlotModel, PlotterColor, PlotterColors, PlotterError, PlotterImage, PlotterRect, PlotterSize, ScreenPoint, VerticalAlignment};

/// How far a hand-drawn line strays, at most, per unit of `distortion_factor` (screen units):
/// the .NET decorator's default factor 7 strays about 2 units at most (observed), and so does this
/// one (7 x 0.3 = 2.1).
const ROUGHNESS_PER_DISTORTION: f64 = 0.3;

/// The distance between wobbles in interpolation distances: the .NET decorator moves a point every
/// interpolation distance but its line wanders over several of them (observed); the Animation
/// sketch moves every sample independently and smooths through them, so its samples lie further
/// apart for a like look.
const WOBBLE_PER_INTERPOLATION_DISTANCE: f64 = 2.0;

/// How finely the sketched curves are flattened back into points (screen units).
const FLATTEN_TOLERANCE: f64 = 0.1;

/// The square shapes are cut to while no clip is pushed: +- this many screen units.
const UNCLIPPED_BOUND: f64 = 1.0e6;

/// The turn, in degrees, above which a point of a shape is a corner the sketch keeps sharp.
const CORNER_ANGLE_DEGREES: f64 = 30.0;

/// The settings of the hand-drawn style (C# `XkcdRenderingDecorator`'s properties; `seed` and
/// `passes` are not in C#). Every field has the .NET default where .NET has one.
#[derive(Clone, Debug, PartialEq)]
pub struct XkcdRenderingOptions {
    /// How strongly lines wobble (C# `DistortionFactor`, default 7): a line strays at most
    /// 0.3 x this many screen units from its path. 0 (or less, or not a number) draws the lines
    /// in place, resampled and smoothed.
    pub distortion_factor: f64,
    /// The interpolation distance (C# `InterpolationDistance`, default 10, screen units): lines
    /// shorter than this stay straight, and the wobbles of longer ones lie two of these apart.
    /// 0 or less (or not a number) leaves every shape unroughened.
    pub interpolation_distance: f64,
    /// The font family every text is drawn and measured in (C# `FontFamily`, default "Humor Sans"
    /// in .NET; here `None`: fonts are LEFT AS THEY ARE). No font is bundled and none falls back: name a family
    /// the application has registered in its font registry (a hand-written face of its own choice).
    pub font_family: Option<String>,
    /// Lines and outlines are drawn this many times as thick (C# `ThicknessScale`, default 2).
    pub thickness_scale: f64,
    /// The seed of the wobble (not in C#, default 1): the same seed and plot give the same lines;
    /// another seed gives another hand.
    pub seed: u64,
    /// How many times every line is drawn over itself, each pass roughened differently (not in
    /// C#, default 1 - the .NET look; 2 or 3 give a sketchier look). 0 counts as 1.
    pub passes: u32,
}

impl Default for XkcdRenderingOptions {
    fn default() -> XkcdRenderingOptions {
        XkcdRenderingOptions { distortion_factor: 7.0, interpolation_distance: 10.0, font_family: None, thickness_scale: 2.0, seed: 1, passes: 1 }
    }
}

/// The hand-drawn style (C# `XkcdRenderingDecorator`): wraps a render context and draws through
/// it with sketched lines (see the module notes). Plug it in through the model's hook with one
/// call, [`PlotModel::use_hand_drawn_style`], or set `rendering_decorator` to
/// [`XkcdRenderingDecorator::decorator`].
pub struct XkcdRenderingDecorator<'a> {
    inner: &'a mut dyn RenderContext,
    /// The settings (C#'s properties).
    pub options: XkcdRenderingOptions,
    contours: Vec<Vec<ScreenPoint>>,
    /// The clips pushed through the decorator (each the intersection with the one before).
    clips: Vec<PlotterRect>,
    /// Sketch samples spent since the last `clean_up` (the frame's budget).
    samples_used: usize,
    clip_buffers: ClipBuffers,
    /// A shape cut to the clip (a rectangle's corners, an ellipse's outline).
    shape: Vec<ScreenPoint>,
}

impl std::fmt::Debug for XkcdRenderingDecorator<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("XkcdRenderingDecorator").field("options", &self.options).finish()
    }
}

impl<'a> XkcdRenderingDecorator<'a> {
    /// A decorator over `rc` with the default settings (C# `new XkcdRenderingDecorator(rc)`).
    pub fn new(rc: &'a mut dyn RenderContext) -> XkcdRenderingDecorator<'a> {
        XkcdRenderingDecorator::with_options(rc, XkcdRenderingOptions::default())
    }

    /// A decorator over `rc` with settings of the caller's own.
    pub fn with_options(rc: &'a mut dyn RenderContext, options: XkcdRenderingOptions) -> XkcdRenderingDecorator<'a> {
        XkcdRenderingDecorator { inner: rc, options, contours: Vec::new(), clips: Vec::new(), samples_used: 0, clip_buffers: ClipBuffers::new(), shape: Vec::new() }
    }

    /// The most sketch samples one shape is given (the wobbles along it, plus one per corner of its
    /// own and two per run): a longer shape gets longer wobbles; a shape with more corners than that
    /// is drawn as it is.
    pub const MAX_SKETCH_SAMPLES_PER_SHAPE: usize = 4_096;

    /// The most sketch samples between two `clean_up` calls (one frame of a model). Each shape may
    /// take at most a quarter of what is left, so the sketching thins out gracefully over a frame
    /// with very many long shapes; once nothing is left, shapes are drawn as they are (thicker).
    pub const MAX_SKETCH_SAMPLES_PER_FRAME: usize = 32_768;

    /// The rectangle shapes stroked `thickness` wide are cut to: the innermost clip grown by
    /// [`inflated_clip`] (the outermost clip as the frame), or the +-1,000,000 square without a
    /// clip.
    fn cut_rect(&self, thickness: f64) -> PlotterRect {
        match (self.clips.first(), self.clips.last()) {
            (Some(outer), Some(inner)) => inflated_clip(*inner, *outer, thickness),
            _ => PlotterRect::new(-UNCLIPPED_BOUND, -UNCLIPPED_BOUND, 2.0 * UNCLIPPED_BOUND, 2.0 * UNCLIPPED_BOUND),
        }
    }

    /// The hook value that draws a model in the hand-drawn style (for `model.rendering_decorator`;
    /// C# `model.RenderingDecorator = rc => new XkcdRenderingDecorator(rc)`).
    pub fn decorator(options: XkcdRenderingOptions) -> RenderingDecorator {
        std::rc::Rc::new(move |rc: &mut dyn RenderContext| Box::new(XkcdRenderingDecorator::with_options(rc, options.clone())) as Box<dyn RenderContext + '_>)
    }

    fn thickness(&self, thickness: f64) -> f64 {
        let scale = self.options.thickness_scale;
        if scale.is_finite() && scale >= 0.0 {
            thickness * scale
        } else {
            thickness
        }
    }

    /// The sketch settings for a shape whose geometry hashes to `shape_hash`; `None` when the
    /// shape is drawn as it is.
    fn sketch_options(&self, shape_hash: u64) -> Option<SketchOptions> {
        let o = &self.options;
        if !(o.interpolation_distance.is_finite() && o.interpolation_distance > 0.0) {
            return None;
        }
        let distortion = if o.distortion_factor.is_finite() { o.distortion_factor.max(0.0) } else { 0.0 };
        Some(SketchOptions {
            roughness: (distortion * ROUGHNESS_PER_DISTORTION).min(1e6) as f32,
            wobble_length: (o.interpolation_distance * WOBBLE_PER_INTERPOLATION_DISTANCE).min(1e9) as f32,
            passes: o.passes.max(1),
            seed: mix(o.seed ^ shape_hash),
            corner_angle_degrees: 30.0,
        })
    }

    /// The sketch settings for the shape `points` (closed or not), its wobble length raised so that
    /// the sketch stays within what the shape may take of the budgets (see
    /// [`MAX_SKETCH_SAMPLES_PER_SHAPE`](Self::MAX_SKETCH_SAMPLES_PER_SHAPE)), and those samples
    /// counted as spent; `None` when the shape is to be drawn as it is.
    fn planned_sketch(&mut self, points: &[ScreenPoint], closed: bool, shape_hash: u64) -> Option<SketchOptions> {
        let mut options = self.sketch_options(shape_hash)?;
        let mut length: f64 = points.windows(2).map(|w| w[0].distance_to(w[1])).sum();
        if closed && points.len() > 2 {
            length += points[points.len() - 1].distance_to(points[0]);
        }
        if !length.is_finite() {
            return None;
        }
        let passes = options.passes.max(1) as usize;
        let left = Self::MAX_SKETCH_SAMPLES_PER_FRAME.saturating_sub(self.samples_used);
        let allowance = Self::MAX_SKETCH_SAMPLES_PER_SHAPE.min(left / 4) / passes;
        // Every run between corners costs a sample at each end whatever its wobble.
        let fixed = count_corners(points, closed) + 2;
        if fixed >= allowance {
            return None;
        }
        let wobble = (options.wobble_length as f64).max(length / (allowance - fixed) as f64);
        if !(wobble.is_finite() && wobble > 0.0 && wobble < f32::MAX as f64) {
            return None;
        }
        options.wobble_length = wobble as f32;
        self.samples_used += passes * ((length / wobble).ceil() as usize + fixed);
        Some(options)
    }

    /// Sketches the point list (closed or not) into `self.contours` (one point list per contour,
    /// closed contours without their repeated first point). False when the shape is to be drawn as
    /// it is.
    fn sketch(&mut self, points: &[ScreenPoint], closed: bool, shape_hash: u64) -> bool {
        self.contours.clear();
        let Some(options) = self.planned_sketch(points, closed, shape_hash) else {
            return false;
        };
        let path = polyline(points, closed);
        let Ok(sketched) = PathGeometry::from_bez_path(path, PathFillRule::NonZero).sketch(&options) else {
            return false;
        };
        let contours = &mut self.contours;
        kurbo::flatten(sketched.bez_path().iter(), FLATTEN_TOLERANCE, |el| match el {
            PathEl::MoveTo(p) => contours.push(vec![ScreenPoint::new(p.x, p.y)]),
            PathEl::LineTo(p) => {
                if let Some(c) = contours.last_mut() {
                    c.push(ScreenPoint::new(p.x, p.y));
                }
            }
            PathEl::ClosePath => {
                if let Some(c) = contours.last_mut() {
                    if c.len() > 2 && c.first() == c.last() {
                        c.pop();
                    }
                }
            }
            _ => {}
        });
        self.contours.retain(|c| c.len() >= 2 && c.iter().all(|p| p.x.is_finite() && p.y.is_finite()));
        !self.contours.is_empty()
    }

    /// Draws one unbroken run of a line (all points finite).
    #[allow(clippy::too_many_arguments)]
    fn line_run(&mut self, points: &[ScreenPoint], stroke: PlotterColor, thickness: f64, edge_rendering_mode: EdgeRenderingMode, dash_array: Option<&[f64]>, line_join: LineJoin) {
        let length: f64 = points.windows(2).map(|w| w[0].distance_to(w[1])).sum();
        if points.len() < 2 || length < self.options.interpolation_distance || !self.sketch(points, false, hash_points(points, 1)) {
            self.inner.draw_line(points, stroke, thickness, edge_rendering_mode, dash_array, line_join);
            return;
        }
        let contours = std::mem::take(&mut self.contours);
        for c in &contours {
            self.inner.draw_line(c, stroke, thickness, EdgeRenderingMode::PreferGeometricAccuracy, dash_array, line_join);
        }
        self.contours = contours;
    }

    /// Draws a closed shape's sketched outline(s): the first pass filled and stroked, any further
    /// pass stroked only. False (nothing drawn) when the shape is to be drawn as it is.
    #[allow(clippy::too_many_arguments)]
    fn closed_shape(&mut self, points: &[ScreenPoint], shape_hash: u64, fill: PlotterColor, stroke: PlotterColor, thickness: f64, dash_array: Option<&[f64]>, line_join: LineJoin) -> bool {
        if !self.sketch(points, true, shape_hash) {
            return false;
        }
        let contours = std::mem::take(&mut self.contours);
        for (k, c) in contours.iter().enumerate() {
            let fill = if k == 0 { fill } else { PlotterColors::UNDEFINED };
            self.inner.draw_polygon(c, fill, stroke, thickness, EdgeRenderingMode::PreferGeometricAccuracy, dash_array, line_join);
        }
        self.contours = contours;
        true
    }

    /// Draws a closed polygon cut to the clip: the original points when they lie inside, else the
    /// cut polygon (nothing when nothing of it is left), a vertex that is not finite left out -
    /// sketched, or as it is when the sketch is not to be made.
    #[allow(clippy::too_many_arguments)]
    fn closed_shape_cut(&mut self, points: &[ScreenPoint], shape_hash: u64, fill: PlotterColor, stroke: PlotterColor, thickness: f64, edge_rendering_mode: EdgeRenderingMode, dash_array: Option<&[f64]>, line_join: LineJoin) {
        let rect = self.cut_rect(thickness);
        let mut buffers = std::mem::take(&mut self.clip_buffers);
        let shape: &[ScreenPoint] = match buffers.clip_polygon(points, rect) {
            ClipResult::Inside => points,
            ClipResult::Clipped => buffers.polygon(),
        };
        // A vertex that is not finite is left out (as the WebGPU context leaves it out).
        let finite: Vec<ScreenPoint>;
        let shape = if all_finite(shape) {
            shape
        } else {
            finite = shape.iter().copied().filter(|p| p.x.is_finite() && p.y.is_finite()).collect();
            &finite
        };
        if shape.len() >= 3 && !self.closed_shape(shape, shape_hash, fill, stroke, thickness, dash_array, line_join) {
            self.inner.draw_polygon(shape, fill, stroke, thickness, edge_rendering_mode, dash_array, line_join);
        }
        self.clip_buffers = buffers;
    }
}

/// The points of a shape the sketch keeps as sharp corners (turns over 30 degrees; an open
/// shape's two ends are counted by the caller).
fn count_corners(points: &[ScreenPoint], closed: bool) -> usize {
    let n = points.len();
    if n < 3 {
        return 0;
    }
    let limit = CORNER_ANGLE_DEGREES.to_radians();
    let turn = |a: ScreenPoint, b: ScreenPoint, c: ScreenPoint| {
        let (ux, uy, vx, vy) = (b.x - a.x, b.y - a.y, c.x - b.x, c.y - b.y);
        if (ux == 0.0 && uy == 0.0) || (vx == 0.0 && vy == 0.0) {
            return 0.0;
        }
        (ux * vy - uy * vx).atan2(ux * vx + uy * vy).abs()
    };
    let inner = (1..n - 1).filter(|&i| turn(points[i - 1], points[i], points[i + 1]) > limit).count();
    if closed {
        inner + [(n - 1, 0, 1), (n - 2, n - 1, 0)].iter().filter(|&&(a, b, c)| turn(points[a], points[b], points[c]) > limit).count()
    } else {
        inner
    }
}

/// The outline of the ellipse in `extents` (finite, positive size) as a closed point list cut to
/// `rect` (into `out`): the curve flattened where it can be seen, each piece wholly outside `rect`
/// stood in for by its end point (the chord to it lies outside too), then the polygon cut to
/// `rect` - so the work is proportional to what can be seen however large the ellipse is.
fn ellipse_outline_in(extents: PlotterRect, rect: PlotterRect, buffers: &mut ClipBuffers, out: &mut Vec<ScreenPoint>) {
    out.clear();
    let ellipse = Ellipse::from_rect(Rect::new(extents.left, extents.top, extents.right(), extents.bottom()));
    let inside = extents.left >= rect.left && extents.top >= rect.top && extents.right() <= rect.right() && extents.bottom() <= rect.bottom();
    let push_flat = |out: &mut Vec<ScreenPoint>, path: &BezPath, skip_first: bool| {
        let mut first = true;
        kurbo::flatten(path.iter(), FLATTEN_TOLERANCE, |el| match el {
            PathEl::MoveTo(p) => {
                if !(skip_first && first) {
                    out.push(ScreenPoint::new(p.x, p.y));
                }
                first = false;
            }
            PathEl::LineTo(p) => out.push(ScreenPoint::new(p.x, p.y)),
            _ => {}
        });
    };
    if inside {
        push_flat(out, &ellipse.to_path(FLATTEN_TOLERANCE), false);
    } else {
        let mut start = Point::ZERO;
        for el in ellipse.path_elements(FLATTEN_TOLERANCE) {
            match el {
                PathEl::MoveTo(p) => {
                    start = p;
                    out.push(ScreenPoint::new(p.x, p.y));
                }
                PathEl::CurveTo(c1, c2, p3) => {
                    let cubic = CubicBez::new(start, c1, c2, p3);
                    let control = [start, c1, c2, p3].map(|p| ScreenPoint::new(p.x, p.y));
                    for_each_cubic_piece(control, rect, &mut |piece| {
                        if piece.visible {
                            let part = cubic.subsegment(piece.s0..piece.s1);
                            let mut path = BezPath::new();
                            path.move_to(part.p0);
                            path.curve_to(part.p1, part.p2, part.p3);
                            push_flat(out, &path, true);
                        } else {
                            out.push(piece.end);
                        }
                    });
                    start = p3;
                }
                PathEl::LineTo(p) => {
                    start = p;
                    out.push(ScreenPoint::new(p.x, p.y));
                }
                _ => {}
            }
        }
        if out.len() >= 3 && buffers.clip_polygon(out, rect) == ClipResult::Clipped {
            out.clear();
            out.extend_from_slice(buffers.polygon());
        }
    }
    if out.len() > 2 && out.first() == out.last() {
        out.pop();
    }
}

/// A polyline (closed or not) as a path.
fn polyline(points: &[ScreenPoint], closed: bool) -> BezPath {
    let mut path = BezPath::new();
    for (i, p) in points.iter().enumerate() {
        if i == 0 {
            path.move_to((p.x, p.y));
        } else {
            path.line_to((p.x, p.y));
        }
    }
    if closed {
        path.close_path();
    }
    path
}

/// splitmix64: a deterministic mix of a word.
fn mix(mut z: u64) -> u64 {
    z = z.wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// A hash of a shape's points (to 1/64 unit) and its kind: the shape's own wobble seed.
fn hash_points(points: &[ScreenPoint], kind: u64) -> u64 {
    let q = |v: f64| (v * 64.0).round() as i64 as u64;
    let mut h = mix(kind ^ (points.len() as u64).rotate_left(32));
    for p in points {
        h = mix(h ^ q(p.x));
        h = mix(h ^ q(p.y).rotate_left(17));
    }
    h
}

fn all_finite(points: &[ScreenPoint]) -> bool {
    points.iter().all(|p| p.x.is_finite() && p.y.is_finite())
}

fn rect_corners(r: PlotterRect) -> [ScreenPoint; 4] {
    let (l, t, rt, b) = (r.left, r.top, r.right(), r.bottom());
    [ScreenPoint::new(l, t), ScreenPoint::new(l, b), ScreenPoint::new(rt, b), ScreenPoint::new(rt, t)]
}

impl RenderContext for XkcdRenderingDecorator<'_> {
    fn renders_to_screen(&self) -> bool {
        self.inner.renders_to_screen()
    }

    fn draw_ellipse(&mut self, extents: PlotterRect, fill: PlotterColor, stroke: PlotterColor, thickness: f64, edge_rendering_mode: EdgeRenderingMode) {
        let t = self.thickness(thickness);
        let corners = rect_corners(extents);
        let finite = all_finite(&corners) && extents.width > 0.0 && extents.height > 0.0;
        if finite && self.sketch_options(0).is_some() {
            let rect = self.cut_rect(t);
            let mut outline = std::mem::take(&mut self.shape);
            let mut buffers = std::mem::take(&mut self.clip_buffers);
            ellipse_outline_in(extents, rect, &mut buffers, &mut outline);
            self.clip_buffers = buffers;
            let drawn = outline.len() < 3 || self.closed_shape(&outline, hash_points(&corners, 3), fill, stroke, t, None, LineJoin::Round);
            if !drawn {
                // Not sketched (the budget is spent): the outline as it is, still cut to the clip.
                self.inner.draw_polygon(&outline, fill, stroke, t, edge_rendering_mode, None, LineJoin::Round);
            }
            self.shape = outline;
            return;
        }
        self.inner.draw_ellipse(extents, fill, stroke, t, edge_rendering_mode);
    }

    fn draw_line(&mut self, points: &[ScreenPoint], stroke: PlotterColor, thickness: f64, edge_rendering_mode: EdgeRenderingMode, dash_array: Option<&[f64]>, line_join: LineJoin) {
        let t = self.thickness(thickness);
        // Cut to the clip first (what the sketch costs is then what can be seen).
        let rect = self.cut_rect(t);
        let mut buffers = std::mem::take(&mut self.clip_buffers);
        if buffers.clip_polyline_dashed(points, rect, dash_period(dash_array, t)) == ClipResult::Clipped {
            for run in buffers.runs() {
                self.line_run(run, stroke, t, edge_rendering_mode, dash_array, line_join);
            }
            self.clip_buffers = buffers;
            return;
        }
        self.clip_buffers = buffers;
        if all_finite(points) {
            self.line_run(points, stroke, t, edge_rendering_mode, dash_array, line_join);
            return;
        }
        // A point that is not finite breaks the line: each finite run is sketched on its own.
        for run in points.split(|p| !(p.x.is_finite() && p.y.is_finite())) {
            if run.len() >= 2 {
                self.line_run(run, stroke, t, edge_rendering_mode, dash_array, line_join);
            }
        }
    }

    fn draw_line_segments(&mut self, points: &[ScreenPoint], stroke: PlotterColor, thickness: f64, edge_rendering_mode: EdgeRenderingMode, dash_array: Option<&[f64]>, line_join: LineJoin) {
        // One line per pair (as the .NET decorator draws them); the thickness is scaled there.
        for pair in points.as_chunks::<2>().0 {
            self.draw_line(pair, stroke, thickness, edge_rendering_mode, dash_array, line_join);
        }
    }

    fn draw_polygon(&mut self, points: &[ScreenPoint], fill: PlotterColor, stroke: PlotterColor, thickness: f64, edge_rendering_mode: EdgeRenderingMode, dash_array: Option<&[f64]>, line_join: LineJoin) {
        let t = self.thickness(thickness);
        if points.len() >= 3 {
            self.closed_shape_cut(points, hash_points(points, 2), fill, stroke, t, edge_rendering_mode, dash_array, line_join);
            return;
        }
        self.inner.draw_polygon(points, fill, stroke, t, edge_rendering_mode, dash_array, line_join);
    }

    fn draw_polygons(&mut self, polygons: &[&[ScreenPoint]], fill: PlotterColor, stroke: PlotterColor, thickness: f64, edge_rendering_mode: EdgeRenderingMode, dash_array: Option<&[f64]>, line_join: LineJoin) {
        for p in polygons {
            self.draw_polygon(p, fill, stroke, thickness, edge_rendering_mode, dash_array, line_join);
        }
    }

    fn draw_rectangle(&mut self, rectangle: PlotterRect, fill: PlotterColor, stroke: PlotterColor, thickness: f64, edge_rendering_mode: EdgeRenderingMode) {
        // A rectangle is drawn as a polygon (as the .NET decorator does), so its outline wobbles too
        // - cut to the clip first (a rectangle zoomed far in costs what can be seen of it).
        let t = self.thickness(thickness);
        let corners = rect_corners(rectangle);
        if !all_finite(&corners) {
            self.inner.draw_polygon(&corners, fill, stroke, t, edge_rendering_mode, None, LineJoin::Miter);
            return;
        }
        let cut = rectangle.intersect(self.cut_rect(t));
        if cut.width <= 0.0 && cut.height <= 0.0 && !(rectangle.width <= 0.0 && rectangle.height <= 0.0) {
            // Wholly outside: nothing of it can be seen.
            return;
        }
        let shape = if cut == rectangle { corners } else { rect_corners(cut) };
        self.closed_shape_cut(&shape, hash_points(&corners, 2), fill, stroke, t, edge_rendering_mode, None, LineJoin::Miter);
    }

    fn draw_text(
        &mut self,
        p: ScreenPoint,
        text: &str,
        fill: PlotterColor,
        font_family: Option<&str>,
        font_size: f64,
        font_weight: f64,
        rotation: f64,
        horizontal_alignment: HorizontalAlignment,
        vertical_alignment: VerticalAlignment,
        max_size: Option<PlotterSize>,
    ) {
        let font = self.options.font_family.as_deref().or(font_family);
        self.inner.draw_text(p, text, fill, font, font_size, font_weight, rotation, horizontal_alignment, vertical_alignment, max_size);
    }

    fn measure_text(&mut self, text: &str, font_family: Option<&str>, font_size: f64, font_weight: f64) -> PlotterSize {
        let font = self.options.font_family.as_deref().or(font_family);
        self.inner.measure_text(text, font, font_size, font_weight)
    }

    fn draw_image(
        &mut self,
        source: &PlotterImage,
        src_x: f64,
        src_y: f64,
        src_width: f64,
        src_height: f64,
        dest_x: f64,
        dest_y: f64,
        dest_width: f64,
        dest_height: f64,
        opacity: f64,
        interpolate: bool,
    ) {
        self.inner.draw_image(source, src_x, src_y, src_width, src_height, dest_x, dest_y, dest_width, dest_height, opacity, interpolate);
    }

    fn set_tool_tip(&mut self, text: &str) {
        self.inner.set_tool_tip(text);
    }

    fn push_clip(&mut self, clipping_rectangle: PlotterRect) {
        // The decorator's own stack (what it cuts shapes to), and the clip passed on.
        let effective = match self.clips.last() {
            Some(outer) => outer.intersect(clipping_rectangle),
            None => clipping_rectangle,
        };
        self.clips.push(effective);
        self.inner.push_clip(clipping_rectangle);
    }

    fn pop_clip(&mut self) {
        self.clips.pop();
        self.inner.pop_clip();
    }

    fn clip_count(&self) -> usize {
        self.inner.clip_count()
    }

    /// Passed on; also ends the frame: the clip stack is emptied and the sketch budget is whole
    /// again.
    fn clean_up(&mut self) {
        self.clips.clear();
        self.samples_used = 0;
        self.inner.clean_up();
    }

    fn take_error(&mut self) -> Option<PlotterError> {
        self.inner.take_error()
    }
}

impl PlotModel {
    /// Switches the model to the HAND-DRAWN style in one call: sets `rendering_decorator` to an
    /// [`XkcdRenderingDecorator`] with `options` (`XkcdRenderingOptions::default()` for the .NET
    /// defaults, fonts left as they are). Set `rendering_decorator` to `None` to switch it off.
    pub fn use_hand_drawn_style(&mut self, options: XkcdRenderingOptions) {
        self.rendering_decorator = Some(XkcdRenderingDecorator::decorator(options));
    }
}
