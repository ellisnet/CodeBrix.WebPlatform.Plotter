//! Geometric clipping of polylines and polygons against a rectangle (no C# counterpart: the .NET
//! library hands every coordinate to its context and lets the context's clip hide it).
//!
//! WHY: the WebGPU context strokes, dashes and fills on the CPU (Animation's renderer flattens
//! and expands strokes before they reach the GPU), so a line to an outlier a billion pixels away
//! costs work in proportion to its WHOLE length - a dashed one becomes hundreds of millions of
//! dashes - although only a few hundred pixels of it can be seen. Clipping each polyline and
//! polygon to (a margin around) the clip rectangle before it reaches the context bounds every
//! coordinate the context sees and keeps the stroke work proportional to what is visible.
//!
//! THE RULE: geometry whose every point lies inside the INFLATED clip rectangle
//! ([`inflated_clip`]: the clip rectangle grown on every side by twice the larger side of the
//! plot's whole rectangle plus [`clip_margin`] of the stroke) is handed on UNCHANGED - the same
//! slice, byte for byte, in one call - so in-view drawing, and the ordinary geometry that runs a
//! little past the clip (a line to the first point beyond the visible window, a line drawn into a
//! thin band, a marker on the edge), is exactly what it would be without clipping. Only a polyline
//! or polygon with a FINITE point outside is clipped (NaN points alone do not count, so geometry
//! with an undefined point is handed on as before):
//! - a polyline ([`ClipBuffers::clip_polyline`]) is cut into the RUNS that lie inside (each
//!   segment clipped by Cohen-Sutherland, the moved end computed from the segment's other end so
//!   that a far-away point does not cost precision); each run is drawn as its own polyline, so a
//!   dash pattern restarts where a run enters the margin;
//! - segments ([`ClipBuffers::clip_segments`]) are clipped pair by pair, invisible ones dropped;
//! - a polygon ([`ClipBuffers::clip_polygon`], Sutherland-Hodgman) is cut to the rectangle; the
//!   edges it gains run along the inflated rectangle, outside the visible clip by more than the
//!   stroke reaches, so a filled AND stroked polygon looks the same inside the clip;
//! - in what is clipped, a NaN point is never drawn: a segment touching one is dropped (a
//!   polyline breaks there), a polygon leaves such a vertex out (as the WebGPU context does with
//!   a NaN in geometry it draws whole); an INFINITE coordinate stands for the rectangle's edge on
//!   its side (a line to an infinitely far point runs off that edge - parallel to the axis when
//!   only one coordinate is infinite: from `(100, 100)` towards `(+inf, 200)` it leaves at y = 100);
//! - a dashed polyline's runs keep their dash phase ([`ClipBuffers::clip_polyline_dashed`]): a
//!   run that enters the rectangle starts a whole number of dash periods from the line's start, so
//!   the dashes stay fixed to the line (not to the screen) while it is panned;
//! - huge coordinates (near +-1e308) are cut without overflowing.
//!
//! WHERE IT IS APPLIED: [`crate::PlotModel::render`] draws everything through a
//! [`ClippingRenderContext`], which keeps the stack of clips the model pushes and clips every
//! `draw_line`, `draw_line_segments`, `draw_polygon` and `draw_polygons` against the innermost
//! one - so every axis, series, annotation and legend, including a custom one, is covered without
//! doing anything. Code that GENERATES geometry (a spline, a sampled function, an arc) must also
//! keep its own work bounded: sample only what can be seen ([`for_each_cubic_piece`] splits a
//! cubic curve into the pieces that can and cannot be seen; the canonical spline uses it) and never
//! loop on an accumulating floating-point counter.
//!
//! Everything here is allocation-free once the caller's [`ClipBuffers`] have grown.

use super::RenderContext;
use crate::{EdgeRenderingMode, HorizontalAlignment, LineJoin, PlotterColor, PlotterError, PlotterImage, PlotterRect, PlotterSize, ScreenPoint, VerticalAlignment};

/// The fixed part of the clip margin, in screen units: how far beyond the clip rectangle
/// geometry is kept unchanged (before the stroke's own part, see [`clip_margin`]).
pub const CLIP_MARGIN: f64 = 16.0;

/// The margin geometry stroked `thickness` wide is clipped at, beyond the clip rectangle:
/// [`CLIP_MARGIN`] plus eight thicknesses (room for a mitred join's spike). A thickness that is not
/// a positive finite number counts as 0.
pub fn clip_margin(thickness: f64) -> f64 {
    let t = if thickness.is_finite() && thickness > 0.0 { thickness } else { 0.0 };
    CLIP_MARGIN + 8.0 * t
}

/// The rectangle geometry is clipped against: `clip` grown on every side by twice the larger
/// side of `frame` (the plot's whole rectangle - the model's `plot_bounds`) plus [`clip_margin`]
/// of the stroke. So what reaches the context lies within about five plots of the clip however far
/// the data reaches, while ordinary geometry near the clip is never touched. A `frame` of infinite
/// size gives an infinite rectangle (nothing is clipped).
pub fn inflated_clip(clip: PlotterRect, frame: PlotterRect, thickness: f64) -> PlotterRect {
    let m = 2.0 * frame.width.max(frame.height) + clip_margin(thickness);
    clip.inflate(m, m)
}

/// A rectangle by its edges (an infinite rectangle works; a NaN edge makes it unusable).
#[derive(Clone, Copy, Debug)]
struct Bounds {
    l: f64,
    t: f64,
    r: f64,
    b: f64,
}

impl Bounds {
    fn of(rect: PlotterRect) -> Option<Bounds> {
        let b = Bounds { l: rect.left, t: rect.top, r: rect.left + rect.width, b: rect.top + rect.height };
        (!b.l.is_nan() && !b.t.is_nan() && !b.r.is_nan() && !b.b.is_nan()).then_some(b)
    }

    #[inline]
    fn contains(&self, p: ScreenPoint) -> bool {
        p.x >= self.l && p.x <= self.r && p.y >= self.t && p.y <= self.b
    }

    /// The Cohen-Sutherland outcode: 1 left, 2 right, 4 above, 8 below; 0 inside.
    #[inline]
    fn code(&self, p: ScreenPoint) -> u8 {
        let mut c = 0;
        if p.x < self.l {
            c |= 1;
        } else if p.x > self.r {
            c |= 2;
        }
        if p.y < self.t {
            c |= 4;
        } else if p.y > self.b {
            c |= 8;
        }
        c
    }

    /// True when every point is inside or has a NaN coordinate (an undefined point is the
    /// context's business, as it was before clipping).
    fn all_inside(&self, points: &[ScreenPoint]) -> bool {
        points.iter().all(|&p| self.contains(p) || p.x.is_nan() || p.y.is_nan())
    }
}

#[inline]
fn finite(p: ScreenPoint) -> bool {
    p.x.is_finite() && p.y.is_finite()
}

/// A point with an infinite coordinate put on the rectangle's edge on that side (a line to an
/// infinitely far point leaves the rectangle there), and whether it was moved. A
/// point with a NaN coordinate is returned unchanged.
#[inline]
fn bounded(bounds: &Bounds, p: ScreenPoint) -> (ScreenPoint, bool) {
    if finite(p) || p.x.is_nan() || p.y.is_nan() {
        return (p, false);
    }
    let x = if p.x == f64::INFINITY { bounds.r } else if p.x == f64::NEG_INFINITY { bounds.l } else { p.x };
    let y = if p.y == f64::INFINITY { bounds.b } else if p.y == f64::NEG_INFINITY { bounds.t } else { p.y };
    (ScreenPoint::new(x, y), true)
}

/// `p` bounded for a segment whose other end is `other` ([`bounded`]), except that a point
/// infinitely far in ONE direction (one coordinate infinite, the other finite) seen from a finite
/// `other` lies in that direction from `other`: the line to it is parallel to that axis, so it
/// keeps `other`'s coordinate on the finite axis (`(100, 100)` to `(+inf, 200)` runs
/// off the right edge at y = 100, not towards y = 200).
#[inline]
fn bounded_towards(bounds: &Bounds, p: ScreenPoint, other: ScreenPoint) -> (ScreenPoint, bool) {
    let (q, moved) = bounded(bounds, p);
    if moved && finite(other) && (p.x.is_finite() != p.y.is_finite()) {
        let q = if p.x.is_finite() { ScreenPoint::new(other.x, q.y) } else { ScreenPoint::new(q.x, other.y) };
        return (q, true);
    }
    (q, moved)
}

/// `other_a + (out_a - other_a) * (edge - other_b) / (out_b - other_b)`: the coordinate along one
/// direction where the segment from `other` to `out` meets the edge line `edge` of the other
/// direction. Ordinary coordinates take exactly that expression (so in-view results are what
/// they always were); when a difference or the product overflows (ends near +-1e308), the halved
/// coordinates are used (exact) and, if the product still overflows, the quotient first.
#[inline]
fn cut(other_a: f64, out_a: f64, edge: f64, other_b: f64, out_b: f64) -> f64 {
    let (d, f) = (out_a - other_a, out_b - other_b);
    let r = d * (edge - other_b) / f;
    if r.is_finite() && d.is_finite() && f.is_finite() {
        return other_a + r;
    }
    let (hd, he, hf) = (out_a * 0.5 - other_a * 0.5, edge * 0.5 - other_b * 0.5, out_b * 0.5 - other_b * 0.5);
    let mut r = hd * he / hf;
    if !r.is_finite() {
        r = hd * (he / hf);
    }
    other_a + 2.0 * r
}

/// Clips one segment; `None` when nothing of it is inside. The flags say whether each end moved.
fn clip_segment_flags(bounds: &Bounds, a: ScreenPoint, b: ScreenPoint) -> Option<(ScreenPoint, ScreenPoint, bool, bool)> {
    let ((a, moved_a), (b, moved_b)) = (bounded_towards(bounds, a, b), bounded_towards(bounds, b, a));
    if !finite(a) || !finite(b) {
        return None;
    }
    let (mut p, mut q) = (a, b);
    let (mut cp, mut cq) = (bounds.code(p), bounds.code(q));
    let (mut moved_p, mut moved_q) = (moved_a, moved_b);
    // At most four moves: each one puts an end on one of the four edge lines.
    for _ in 0..8 {
        if cp | cq == 0 {
            return Some((p, q, moved_p, moved_q));
        }
        if cp & cq != 0 {
            return None;
        }
        // Move the end that is outside, computed FROM THE OTHER END (whose coordinates are the
        // nearer ones), so a far end costs no precision.
        let move_p = cp != 0;
        let (out, other, code) = if move_p { (p, q, cp) } else { (q, p, cq) };
        let moved = if code & 4 != 0 {
            ScreenPoint::new(cut(other.x, out.x, bounds.t, other.y, out.y), bounds.t)
        } else if code & 8 != 0 {
            ScreenPoint::new(cut(other.x, out.x, bounds.b, other.y, out.y), bounds.b)
        } else if code & 1 != 0 {
            ScreenPoint::new(bounds.l, cut(other.y, out.y, bounds.l, other.x, out.x))
        } else {
            ScreenPoint::new(bounds.r, cut(other.y, out.y, bounds.r, other.x, out.x))
        };
        if !finite(moved) {
            return None;
        }
        if move_p {
            p = moved;
            cp = bounds.code(p);
            moved_p = true;
        } else {
            q = moved;
            cq = bounds.code(q);
            moved_q = true;
        }
    }
    None
}

/// The part of the segment `a`-`b` inside `rect` (Cohen-Sutherland), `None` when nothing of it
/// is (or an end is NaN). An end inside is returned unchanged; an infinite coordinate stands for
/// the rectangle's edge on its side.
pub fn clip_segment(a: ScreenPoint, b: ScreenPoint, rect: PlotterRect) -> Option<(ScreenPoint, ScreenPoint)> {
    let bounds = Bounds::of(rect)?;
    clip_segment_flags(&bounds, a, b).map(|(p, q, _, _)| (p, q))
}

/// The length one repetition of a dash pattern covers on the screen, for a line `thickness`
/// wide (the dash array is in multiples of the thickness, as [`RenderContext::draw_line`] takes
/// it; an odd number of entries repeats twice before it starts again, as a stroker alternates on
/// and off through it); `None` for a solid line (no array, or no positive finite entry).
pub fn dash_period(dash_array: Option<&[f64]>, thickness: f64) -> Option<f64> {
    let d = dash_array?;
    if d.is_empty() || !d.iter().all(|v| v.is_finite() && *v >= 0.0) || !d.iter().any(|v| *v > 0.0) {
        return None;
    }
    let unit = if thickness.is_finite() && thickness > 0.0 { thickness } else { 1.0 };
    let sum: f64 = d.iter().sum::<f64>() * unit;
    let period = if d.len() % 2 == 1 { 2.0 * sum } else { sum };
    (period.is_finite() && period > 0.0).then_some(period)
}

/// Where a run that enters the rectangle at `p` (on the segment `a`-`b`, `walked` along the line
/// before `a`) starts so that its dash pattern keeps the whole line's phase: `p` moved back towards
/// `a` (or beyond it, on the segment's line - still outside the rectangle) by the line's length to
/// `p` modulo `period`.
fn phase_start(a: ScreenPoint, b: ScreenPoint, p: ScreenPoint, walked: f64, period: f64) -> ScreenPoint {
    let l = a.distance_to(b);
    let shift = (walked + a.distance_to(p)) % period;
    if !(l > 0.0 && shift.is_finite() && shift > 0.0) {
        return p;
    }
    let (ux, uy) = ((b.x - a.x) / l, (b.y - a.y) / l);
    let start = ScreenPoint::new(p.x - ux * shift, p.y - uy * shift);
    if finite(start) {
        start
    } else {
        p
    }
}

/// What a clip found: everything inside (draw the ORIGINAL points, unchanged), or a clipped
/// result in the buffers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClipResult {
    /// Every point lies inside the rectangle: use the original points.
    Inside,
    /// Something left the rectangle: the clipped geometry is in the buffers (possibly nothing).
    Clipped,
}

/// The buffers the clipping functions write into (keep one between frames: clipping then
/// allocates nothing), and the clip stack of a [`ClippingRenderContext`].
#[derive(Clone, Debug, Default)]
pub struct ClipBuffers {
    points: Vec<ScreenPoint>,
    runs: Vec<(usize, usize)>,
    scratch: Vec<ScreenPoint>,
    clips: Vec<PlotterRect>,
}

impl ClipBuffers {
    /// Empty buffers.
    pub fn new() -> ClipBuffers {
        ClipBuffers::default()
    }

    /// Clips a polyline to `rect`: [`ClipResult::Inside`] when every point is inside (or NaN;
    /// nothing is written), else the runs inside are in [`runs`](Self::runs) (each at least two points).
    pub fn clip_polyline(&mut self, points: &[ScreenPoint], rect: PlotterRect) -> ClipResult {
        self.clip_polyline_dashed(points, rect, None)
    }

    /// [`clip_polyline`](Self::clip_polyline) for a line drawn with a dash pattern `period`
    /// screen units long (see [`dash_period`]; `None` or not positive: solid): each run that
    /// ENTERS the rectangle starts a little outside it instead of on its edge - moved back along
    /// its first segment to the last point a whole number of periods from where the line (or its
    /// piece after an undefined point) starts - so its dashes fall where they fall on the whole
    /// line and stay fixed to the line, not to the screen, while it is panned. The
    /// extra length lies outside the rectangle (never in view).
    pub fn clip_polyline_dashed(&mut self, points: &[ScreenPoint], rect: PlotterRect, period: Option<f64>) -> ClipResult {
        let Some(bounds) = Bounds::of(rect) else { return ClipResult::Inside };
        if bounds.all_inside(points) {
            return ClipResult::Inside;
        }
        let period = period.filter(|p| p.is_finite() && *p > 0.0);
        self.points.clear();
        self.runs.clear();
        let mut run_start = 0;
        let mut open = false; // the current run's last point is the current segment's start
        let mut walked = 0.0; // the line's length before the current segment (since a break)
        for w in points.windows(2) {
            let (a, b) = (w[0], w[1]);
            match clip_segment_flags(&bounds, a, b) {
                None => {
                    self.end_run(&mut run_start);
                    open = false;
                }
                Some((p, q, moved_p, moved_q)) => {
                    if !open || moved_p {
                        self.end_run(&mut run_start);
                        let start = match period {
                            Some(t) if moved_p && finite(a) && finite(b) => phase_start(a, b, p, walked, t),
                            _ => p,
                        };
                        self.points.push(start);
                    }
                    self.points.push(q);
                    open = !moved_q;
                    if moved_q {
                        self.end_run(&mut run_start);
                    }
                }
            }
            // A segment touching a point that is not finite breaks the line: its dashes start
            // again after it (as the contexts start a new piece there).
            let l = if finite(a) && finite(b) { a.distance_to(b) } else { f64::NAN };
            walked = if l.is_finite() { walked + l } else { 0.0 };
        }
        self.end_run(&mut run_start);
        ClipResult::Clipped
    }

    fn end_run(&mut self, run_start: &mut usize) {
        let end = self.points.len();
        if end - *run_start >= 2 {
            self.runs.push((*run_start, end));
        } else {
            self.points.truncate(*run_start);
        }
        *run_start = self.points.len();
    }

    /// The runs of the last [`clip_polyline`](Self::clip_polyline) that returned
    /// [`ClipResult::Clipped`], in order.
    pub fn runs(&self) -> impl Iterator<Item = &[ScreenPoint]> + '_ {
        self.runs.iter().map(move |&(a, b)| &self.points[a..b])
    }

    /// Clips segments (pairs of points, as `draw_line_segments` takes them; an odd last point is
    /// ignored) to `rect`: [`ClipResult::Inside`] when every point is inside, else the visible
    /// pairs are in [`segments`](Self::segments).
    pub fn clip_segments(&mut self, points: &[ScreenPoint], rect: PlotterRect) -> ClipResult {
        let Some(bounds) = Bounds::of(rect) else { return ClipResult::Inside };
        if bounds.all_inside(points) {
            return ClipResult::Inside;
        }
        self.points.clear();
        let (pairs, _) = points.as_chunks::<2>();
        for &[a, b] in pairs {
            if let Some((p, q, _, _)) = clip_segment_flags(&bounds, a, b) {
                self.points.push(p);
                self.points.push(q);
            }
        }
        ClipResult::Clipped
    }

    /// The pairs of the last [`clip_segments`](Self::clip_segments) that returned
    /// [`ClipResult::Clipped`].
    pub fn segments(&self) -> &[ScreenPoint] {
        &self.points
    }

    /// Clips a closed polygon to `rect` (Sutherland-Hodgman; NaN vertices are left out, an
    /// infinite coordinate stands for the rectangle's edge on its side): [`ClipResult::Inside`] when every vertex is inside, else the clipped polygon is
    /// in [`polygon`](Self::polygon) (fewer than three points: nothing to draw).
    pub fn clip_polygon(&mut self, points: &[ScreenPoint], rect: PlotterRect) -> ClipResult {
        let Some(bounds) = Bounds::of(rect) else { return ClipResult::Inside };
        if bounds.all_inside(points) {
            return ClipResult::Inside;
        }
        self.points.clear();
        // A NaN vertex is left out (as the WebGPU context leaves it out of a polygon it draws
        // whole); an infinite coordinate is put on the rectangle's edge on its side.
        // A vertex infinitely far in ONE direction becomes two: where the edges from its finite
        // neighbours (parallel to that direction) meet the rectangle's edge.
        let n = points.len();
        for (k, &p) in points.iter().enumerate() {
            let (q, moved) = bounded(&bounds, p);
            if moved && (p.x.is_finite() != p.y.is_finite()) {
                let (prev, next) = (points[(k + n - 1) % n], points[(k + 1) % n]);
                for neighbour in [prev, next] {
                    if finite(neighbour) {
                        self.points.push(bounded_towards(&bounds, p, neighbour).0);
                    }
                }
                continue;
            }
            if finite(q) {
                self.points.push(q);
            }
        }
        // Four passes, one per edge: x >= l, x <= r, y >= t, y <= b.
        for edge in 0..4u8 {
            if self.points.len() < 3 {
                break;
            }
            let inside = |p: ScreenPoint| match edge {
                0 => p.x >= bounds.l,
                1 => p.x <= bounds.r,
                2 => p.y >= bounds.t,
                _ => p.y <= bounds.b,
            };
            // The crossing of the edge line, computed from the end that is inside.
            let cross = |i: ScreenPoint, o: ScreenPoint| match edge {
                0 => ScreenPoint::new(bounds.l, cut(i.y, o.y, bounds.l, i.x, o.x)),
                1 => ScreenPoint::new(bounds.r, cut(i.y, o.y, bounds.r, i.x, o.x)),
                2 => ScreenPoint::new(cut(i.x, o.x, bounds.t, i.y, o.y), bounds.t),
                _ => ScreenPoint::new(cut(i.x, o.x, bounds.b, i.y, o.y), bounds.b),
            };
            self.scratch.clear();
            let n = self.points.len();
            let mut s = self.points[n - 1];
            for k in 0..n {
                let e = self.points[k];
                match (inside(s), inside(e)) {
                    (true, true) => self.scratch.push(e),
                    (true, false) => self.scratch.push(cross(s, e)),
                    (false, true) => {
                        self.scratch.push(cross(e, s));
                        self.scratch.push(e);
                    }
                    (false, false) => {}
                }
                s = e;
            }
            std::mem::swap(&mut self.points, &mut self.scratch);
        }
        if self.points.len() < 3 {
            self.points.clear();
        }
        ClipResult::Clipped
    }

    /// The polygon of the last [`clip_polygon`](Self::clip_polygon) that returned
    /// [`ClipResult::Clipped`] (empty when nothing is left).
    pub fn polygon(&self) -> &[ScreenPoint] {
        &self.points
    }

    /// The innermost clip of a [`ClippingRenderContext`] using these buffers, if any.
    pub fn current_clip(&self) -> Option<PlotterRect> {
        self.clips.last().copied()
    }

    /// The rectangle a [`ClippingRenderContext`] clips a stroke `thickness` wide against: the
    /// innermost clip through [`inflated_clip`], with the OUTERMOST clip as the frame.
    fn clip_rect_for(&self, thickness: f64) -> Option<PlotterRect> {
        let (outer, inner) = (self.clips.first()?, self.clips.last()?);
        Some(inflated_clip(*inner, *outer, thickness))
    }
}

/// Draws a polyline clipped to `clip_to` (a rectangle from [`inflated_clip`]; `None` = not
/// clipped): one `draw_line` with the ORIGINAL points when they all lie inside, else one per run.
#[allow(clippy::too_many_arguments)]
pub fn draw_line_clipped(rc: &mut dyn RenderContext, buffers: &mut ClipBuffers, clip_to: Option<PlotterRect>, points: &[ScreenPoint], stroke: PlotterColor, thickness: f64, edge_rendering_mode: EdgeRenderingMode, dash_array: Option<&[f64]>, line_join: LineJoin) {
    let Some(rect) = clip_to else {
        rc.draw_line(points, stroke, thickness, edge_rendering_mode, dash_array, line_join);
        return;
    };
    match buffers.clip_polyline_dashed(points, rect, dash_period(dash_array, thickness)) {
        ClipResult::Inside => rc.draw_line(points, stroke, thickness, edge_rendering_mode, dash_array, line_join),
        ClipResult::Clipped => {
            for run in buffers.runs() {
                rc.draw_line(run, stroke, thickness, edge_rendering_mode, dash_array, line_join);
            }
        }
    }
}

/// Draws a polygon clipped to `clip_to` (a rectangle from [`inflated_clip`]; `None` = not
/// clipped): the ORIGINAL points when they all lie inside, else the clipped polygon (nothing when
/// nothing is left).
#[allow(clippy::too_many_arguments)]
pub fn draw_polygon_clipped(rc: &mut dyn RenderContext, buffers: &mut ClipBuffers, clip_to: Option<PlotterRect>, points: &[ScreenPoint], fill: PlotterColor, stroke: PlotterColor, thickness: f64, edge_rendering_mode: EdgeRenderingMode, dash_array: Option<&[f64]>, line_join: LineJoin) {
    let Some(rect) = clip_to else {
        rc.draw_polygon(points, fill, stroke, thickness, edge_rendering_mode, dash_array, line_join);
        return;
    };
    match buffers.clip_polygon(points, rect) {
        ClipResult::Inside => rc.draw_polygon(points, fill, stroke, thickness, edge_rendering_mode, dash_array, line_join),
        ClipResult::Clipped => {
            if buffers.polygon().len() >= 3 {
                rc.draw_polygon(buffers.polygon(), fill, stroke, thickness, edge_rendering_mode, dash_array, line_join);
            }
        }
    }
}

/// One piece of a cubic curve, as [`for_each_cubic_piece`] reports it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CubicPiece {
    /// Where the piece starts on the curve's parameter, 0..1.
    pub s0: f64,
    /// Where it ends.
    pub s1: f64,
    /// False when the piece's control polygon lies wholly outside the rectangle (so the curve
    /// piece, AND the straight chord between its ends, lie outside); true when it may be seen.
    pub visible: bool,
    /// The curve's point at `s1`.
    pub end: ScreenPoint,
}

/// The deepest split of [`for_each_cubic_piece`] (a piece at this depth spans 2^-40 of the curve).
const CUBIC_MAX_DEPTH: u32 = 40;

/// Splits the cubic Bezier curve with control points `b` into pieces, in order along the curve,
/// that are either INVISIBLE (the piece's control polygon - and so the piece and the chord between
/// its ends - lies wholly outside `rect`) or possibly VISIBLE, and calls `f` with each. A curve
/// wholly inside `rect` is one visible piece. Recursive halving (de Casteljau), at most
/// [`CUBIC_MAX_DEPTH`] deep, only where the curve crosses the rectangle's edges: a few hundred
/// pieces at most; no allocation.
///
/// What it is for: code that SAMPLES a curve samples only the visible pieces (at its usual
/// density) and stands in for an invisible piece by its end point - the chord to it cannot be
/// seen - so the work is proportional to what is visible however far the curve reaches.
pub fn for_each_cubic_piece(b: [ScreenPoint; 4], rect: PlotterRect, f: &mut dyn FnMut(CubicPiece)) {
    let Some(bounds) = Bounds::of(rect) else {
        f(CubicPiece { s0: 0.0, s1: 1.0, visible: true, end: b[3] });
        return;
    };
    cubic_pieces(&bounds, b, 0.0, 1.0, 0, f);
}

fn cubic_pieces(bounds: &Bounds, b: [ScreenPoint; 4], s0: f64, s1: f64, depth: u32, f: &mut dyn FnMut(CubicPiece)) {
    let (mut l, mut t, mut r, mut bo) = (f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY);
    for p in &b {
        l = l.min(p.x);
        r = r.max(p.x);
        t = t.min(p.y);
        bo = bo.max(p.y);
    }
    if !(l.is_finite() && r.is_finite() && t.is_finite() && bo.is_finite()) {
        // Not finite: nothing of it can be drawn.
        f(CubicPiece { s0, s1, visible: false, end: b[3] });
        return;
    }
    if r < bounds.l || l > bounds.r || bo < bounds.t || t > bounds.b {
        f(CubicPiece { s0, s1, visible: false, end: b[3] });
        return;
    }
    if (l >= bounds.l && r <= bounds.r && t >= bounds.t && bo <= bounds.b) || depth >= CUBIC_MAX_DEPTH {
        f(CubicPiece { s0, s1, visible: true, end: b[3] });
        return;
    }
    let mid = |p: ScreenPoint, q: ScreenPoint| ScreenPoint::new((p.x + q.x) * 0.5, (p.y + q.y) * 0.5);
    let (p01, p12, p23) = (mid(b[0], b[1]), mid(b[1], b[2]), mid(b[2], b[3]));
    let (p012, p123) = (mid(p01, p12), mid(p12, p23));
    let m = mid(p012, p123);
    let sm = (s0 + s1) * 0.5;
    cubic_pieces(bounds, [b[0], p01, p012, m], s0, sm, depth + 1, f);
    cubic_pieces(bounds, [m, p123, p23, b[3]], sm, s1, depth + 1, f);
}

/// A render context that clips the geometry drawn into it before handing it on (see the module
/// documentation): it keeps the stack of clips pushed through it (each inside the previous, as
/// `push_clip` says) and clips every polyline, segment list and polygon against the innermost one,
/// grown by [`inflated_clip`]. Everything else is passed straight on. With no clip
/// pushed, nothing is clipped. [`crate::PlotModel::render`] draws through one.
pub struct ClippingRenderContext<'a> {
    inner: &'a mut dyn RenderContext,
    buffers: &'a mut ClipBuffers,
}

impl<'a> ClippingRenderContext<'a> {
    /// A clipping context over `inner`, writing into `buffers` (whose clip stack starts empty).
    pub fn new(inner: &'a mut dyn RenderContext, buffers: &'a mut ClipBuffers) -> ClippingRenderContext<'a> {
        buffers.clips.clear();
        ClippingRenderContext { inner, buffers }
    }
}

impl RenderContext for ClippingRenderContext<'_> {
    fn renders_to_screen(&self) -> bool {
        self.inner.renders_to_screen()
    }

    fn draw_ellipse(&mut self, extents: PlotterRect, fill: PlotterColor, stroke: PlotterColor, thickness: f64, edge_rendering_mode: EdgeRenderingMode) {
        self.inner.draw_ellipse(extents, fill, stroke, thickness, edge_rendering_mode);
    }

    fn draw_ellipses(&mut self, extents: &[PlotterRect], fill: PlotterColor, stroke: PlotterColor, thickness: f64, edge_rendering_mode: EdgeRenderingMode) {
        self.inner.draw_ellipses(extents, fill, stroke, thickness, edge_rendering_mode);
    }

    fn draw_line(&mut self, points: &[ScreenPoint], stroke: PlotterColor, thickness: f64, edge_rendering_mode: EdgeRenderingMode, dash_array: Option<&[f64]>, line_join: LineJoin) {
        let rect = self.buffers.clip_rect_for(thickness);
        draw_line_clipped(self.inner, self.buffers, rect, points, stroke, thickness, edge_rendering_mode, dash_array, line_join);
    }

    fn draw_line_segments(&mut self, points: &[ScreenPoint], stroke: PlotterColor, thickness: f64, edge_rendering_mode: EdgeRenderingMode, dash_array: Option<&[f64]>, line_join: LineJoin) {
        let Some(rect) = self.buffers.clip_rect_for(thickness) else {
            self.inner.draw_line_segments(points, stroke, thickness, edge_rendering_mode, dash_array, line_join);
            return;
        };
        match self.buffers.clip_segments(points, rect) {
            ClipResult::Inside => self.inner.draw_line_segments(points, stroke, thickness, edge_rendering_mode, dash_array, line_join),
            ClipResult::Clipped => {
                if !self.buffers.segments().is_empty() {
                    self.inner.draw_line_segments(self.buffers.segments(), stroke, thickness, edge_rendering_mode, dash_array, line_join);
                }
            }
        }
    }

    fn draw_polygon(&mut self, points: &[ScreenPoint], fill: PlotterColor, stroke: PlotterColor, thickness: f64, edge_rendering_mode: EdgeRenderingMode, dash_array: Option<&[f64]>, line_join: LineJoin) {
        let rect = self.buffers.clip_rect_for(thickness);
        draw_polygon_clipped(self.inner, self.buffers, rect, points, fill, stroke, thickness, edge_rendering_mode, dash_array, line_join);
    }

    /// The polygons that lie inside go on as consecutive batches (one batch when all do); each one
    /// that leaves the rectangle is drawn on its own, clipped (or not at all).
    fn draw_polygons(&mut self, polygons: &[&[ScreenPoint]], fill: PlotterColor, stroke: PlotterColor, thickness: f64, edge_rendering_mode: EdgeRenderingMode, dash_array: Option<&[f64]>, line_join: LineJoin) {
        let Some(rect) = self.buffers.clip_rect_for(thickness) else {
            self.inner.draw_polygons(polygons, fill, stroke, thickness, edge_rendering_mode, dash_array, line_join);
            return;
        };
        let Some(bounds) = Bounds::of(rect) else {
            self.inner.draw_polygons(polygons, fill, stroke, thickness, edge_rendering_mode, dash_array, line_join);
            return;
        };
        let mut batch_start = 0;
        for (i, p) in polygons.iter().enumerate() {
            if bounds.all_inside(p) {
                continue;
            }
            if i > batch_start {
                self.inner.draw_polygons(&polygons[batch_start..i], fill, stroke, thickness, edge_rendering_mode, dash_array, line_join);
            }
            batch_start = i + 1;
            if self.buffers.clip_polygon(p, rect) == ClipResult::Clipped && self.buffers.polygon().len() >= 3 {
                self.inner.draw_polygon(self.buffers.polygon(), fill, stroke, thickness, edge_rendering_mode, dash_array, line_join);
            }
        }
        if batch_start < polygons.len() {
            self.inner.draw_polygons(&polygons[batch_start..], fill, stroke, thickness, edge_rendering_mode, dash_array, line_join);
        }
    }

    fn draw_rectangle(&mut self, rectangle: PlotterRect, fill: PlotterColor, stroke: PlotterColor, thickness: f64, edge_rendering_mode: EdgeRenderingMode) {
        self.inner.draw_rectangle(rectangle, fill, stroke, thickness, edge_rendering_mode);
    }

    fn draw_rectangles(&mut self, rectangles: &[PlotterRect], fill: PlotterColor, stroke: PlotterColor, thickness: f64, edge_rendering_mode: EdgeRenderingMode) {
        self.inner.draw_rectangles(rectangles, fill, stroke, thickness, edge_rendering_mode);
    }

    fn draw_text(&mut self, p: ScreenPoint, text: &str, fill: PlotterColor, font_family: Option<&str>, font_size: f64, font_weight: f64, rotation: f64, horizontal_alignment: HorizontalAlignment, vertical_alignment: VerticalAlignment, max_size: Option<PlotterSize>) {
        self.inner.draw_text(p, text, fill, font_family, font_size, font_weight, rotation, horizontal_alignment, vertical_alignment, max_size);
    }

    fn measure_text(&mut self, text: &str, font_family: Option<&str>, font_size: f64, font_weight: f64) -> PlotterSize {
        self.inner.measure_text(text, font_family, font_size, font_weight)
    }

    fn draw_image(&mut self, source: &PlotterImage, src_x: f64, src_y: f64, src_width: f64, src_height: f64, dest_x: f64, dest_y: f64, dest_width: f64, dest_height: f64, opacity: f64, interpolate: bool) {
        self.inner.draw_image(source, src_x, src_y, src_width, src_height, dest_x, dest_y, dest_width, dest_height, opacity, interpolate);
    }

    fn set_tool_tip(&mut self, text: &str) {
        self.inner.set_tool_tip(text);
    }

    fn push_clip(&mut self, clipping_rectangle: PlotterRect) {
        let effective = match self.buffers.clips.last() {
            Some(outer) => outer.intersect(clipping_rectangle),
            None => clipping_rectangle,
        };
        self.buffers.clips.push(effective);
        self.inner.push_clip(clipping_rectangle);
    }

    fn pop_clip(&mut self) {
        self.buffers.clips.pop();
        self.inner.pop_clip();
    }

    fn clip_count(&self) -> usize {
        self.inner.clip_count()
    }

    fn clean_up(&mut self) {
        self.inner.clean_up();
    }

    fn take_error(&mut self) -> Option<PlotterError> {
        self.inner.take_error()
    }
}
