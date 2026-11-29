//! Smoothing of lines by interpolation (C# `IInterpolationAlgorithm`, `CanonicalSpline`,
//! `CatmullRomSpline`, `InterpolationAlgorithms`), written from the mathematical definitions:
//!
//! - the CANONICAL (cardinal) spline: on each segment `P1 -> P2` the cubic Hermite curve whose
//!   tangents are `tension * (P2 - P0)` and `tension * (P3 - P1)` (an end point stands in for
//!   its missing neighbour); a segment is sampled at `t = j / (n - 1)`, `n` = the segment's
//!   `(|dx| + |dy|) / tolerance`;
//! - the CATMULL-ROM spline with parameter `alpha` (0 uniform, 0.5 centripetal, 1 chordal): the
//!   Barry-Goldman pyramid over the knots `t[i+1] = t[i] + |P[i+1] - P[i]|^alpha`; an open curve's
//!   missing end neighbours are the end points moved out by 1/10000 of the end segment; a
//!   segment is sampled at `n = (|dx| + |dy|) / tolerance` (at most `max_segments`) equal steps
//!   of its knot interval.
//!
//! Both reproduce the .NET library's points (observed, `out_smooth.txt`;
//! the tests compare them to 1e-9) with ONE DELIBERATE DIFFERENCE: every curve here starts at the
//! first point and ends at the last one. The .NET canonical spline leaves out the first point,
//! and the .NET Catmull-Rom splines end where their step loop stops, which can be a step short
//! of the last point.

use std::fmt;
use std::rc::Rc;

use crate::rendering::clipping::{for_each_cubic_piece, CubicPiece};
use crate::{DataPoint, PlotterRect, ScreenPoint};

/// A smoothing algorithm for a line (C# `IInterpolationAlgorithm`): it turns the points of a
/// line into the points of a smooth curve through them. A line series smooths its SCREEN points
/// (tolerance 0.25 screen units) before drawing; the data-point form is for an application's own
/// use. Implement it for an algorithm of your own.
pub trait InterpolationAlgorithm: fmt::Debug {
    /// The curve through screen points (C# `CreateSpline(IList<ScreenPoint>, isClosed,
    /// tolerance)`), written into `output` (cleared first): `tolerance` is the step size in
    /// screen units the curve is sampled at; `is_closed` joins the last point back to the first.
    fn create_spline_screen(&self, points: &[ScreenPoint], is_closed: bool, tolerance: f64, output: &mut Vec<ScreenPoint>);

    /// The curve through screen points where only the part inside `visible` matters (no C#
    /// counterpart): what a series calls while drawing, with its clip rectangle grown by
    /// [`crate::rendering::clipping::inflated_clip`]. An implementation may stand in for parts of
    /// the curve outside `visible` by points whose connecting segments stay outside it too, so
    /// that the work is proportional to what can be seen however far the points reach; inside
    /// `visible` the curve must be the same as [`create_spline_screen`](Self::create_spline_screen)'s.
    /// By default it is `create_spline_screen` (the canonical spline overrides it; the Catmull-Rom
    /// splines need not, as they sample each segment at most `max_segments` times).
    fn create_spline_screen_in(&self, points: &[ScreenPoint], is_closed: bool, tolerance: f64, _visible: PlotterRect, output: &mut Vec<ScreenPoint>) {
        self.create_spline_screen(points, is_closed, tolerance, output);
    }

    /// The curve through data points (C# `CreateSpline(List<DataPoint>, isClosed, tolerance)`).
    fn create_spline(&self, points: &[DataPoint], is_closed: bool, tolerance: f64) -> Vec<DataPoint> {
        let screen: Vec<ScreenPoint> = points.iter().map(|p| ScreenPoint::new(p.x, p.y)).collect();
        let mut out = Vec::new();
        self.create_spline_screen(&screen, is_closed, tolerance, &mut out);
        out.into_iter().map(|p| DataPoint::new(p.x, p.y)).collect()
    }
}

/// A shared interpolation algorithm, as a series holds one (C# `IInterpolationAlgorithm`
/// property).
pub type InterpolationAlgorithmRef = Rc<dyn InterpolationAlgorithm>;

/// The canonical (cardinal) spline (C# `CanonicalSpline`): see the module documentation.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CanonicalSpline {
    /// The tension: 0 draws straight segments, 0.5 is the usual curve (C# `Tension`).
    pub tension: f64,
}

impl CanonicalSpline {
    /// A canonical spline with a tension (C# `new CanonicalSpline(tension)`).
    pub fn new(tension: f64) -> CanonicalSpline {
        CanonicalSpline { tension }
    }
}

/// The Catmull-Rom spline (C# `CatmullRomSpline`): see the module documentation.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CatmullRomSpline {
    /// The knot parameter: 0 uniform, 0.5 centripetal, 1 chordal (C# `Alpha`).
    pub alpha: f64,
    /// The most steps one segment is sampled in (C# `MaxSegments`, 100).
    pub max_segments: usize,
}

impl CatmullRomSpline {
    /// A Catmull-Rom spline with a knot parameter (C# `new CatmullRomSpline(alpha)`).
    pub fn new(alpha: f64) -> CatmullRomSpline {
        CatmullRomSpline { alpha, max_segments: 100 }
    }
}

/// The ready-made algorithms (C# static class `InterpolationAlgorithms`).
pub struct InterpolationAlgorithms;

impl InterpolationAlgorithms {
    /// The canonical spline with tension 0.5 (C# `CanonicalSpline`).
    pub fn canonical_spline() -> InterpolationAlgorithmRef {
        Rc::new(CanonicalSpline::new(0.5))
    }

    /// The centripetal Catmull-Rom spline, alpha 0.5 (C# `CatmullRomSpline`).
    pub fn catmull_rom_spline() -> InterpolationAlgorithmRef {
        Rc::new(CatmullRomSpline::new(0.5))
    }

    /// The uniform Catmull-Rom spline, alpha 0 (C# `UniformCatmullRomSpline`).
    pub fn uniform_catmull_rom_spline() -> InterpolationAlgorithmRef {
        Rc::new(CatmullRomSpline::new(0.0))
    }

    /// The chordal Catmull-Rom spline, alpha 1 (C# `ChordalCatmullRomSpline`).
    pub fn chordal_catmull_rom_spline() -> InterpolationAlgorithmRef {
        Rc::new(CatmullRomSpline::new(1.0))
    }
}

/// The neighbours of segment `i -> i + 1`: (previous, start, end, next).
fn neighbours(points: &[ScreenPoint], i: usize, closed: bool) -> (ScreenPoint, ScreenPoint, ScreenPoint, ScreenPoint) {
    let n = points.len();
    let p1 = points[i];
    let p2 = points[(i + 1) % n];
    let p0 = if i > 0 {
        points[i - 1]
    } else if closed {
        points[n - 1]
    } else {
        p1
    };
    let p3 = if i + 2 < n {
        points[i + 2]
    } else if closed {
        points[(i + 2) % n]
    } else {
        p2
    };
    (p0, p1, p2, p3)
}

fn segment_steps(p1: ScreenPoint, p2: ScreenPoint, tolerance: f64) -> f64 {
    let n = ((p2.x - p1.x).abs() + (p2.y - p1.y).abs()) / tolerance;
    if n.is_finite() {
        n.floor()
    } else {
        0.0
    }
}

/// The largest first knot a Catmull-Rom segment counts its knots from 0 with (see its loop).
const KNOT_SHIFT_LIMIT: f64 = 1.0e6;

/// The most points one VISIBLE piece of a canonical-spline segment is sampled at, per screen unit
/// of the visible rectangle's half perimeter (the cap is never reached by ordinary curves).
const CANONICAL_PIECE_SAMPLES_PER_UNIT: f64 = 16.0;

impl CanonicalSpline {
    /// The canonical spline through `points`, sampled everywhere (`visible` None) or only where
    /// the curve may be inside `visible`.
    fn spline(&self, points: &[ScreenPoint], is_closed: bool, tolerance: f64, visible: Option<PlotterRect>, output: &mut Vec<ScreenPoint>) {
        output.clear();
        let n = points.len();
        if n == 0 {
            return;
        }
        output.push(points[0]);
        if n < 2 || !crate::foundation::is_positive(tolerance) {
            output.extend_from_slice(&points[1..]);
            return;
        }
        let segments = if is_closed { n } else { n - 1 };
        let t = self.tension;
        let cap = visible.map(|r| ((r.width + r.height) * CANONICAL_PIECE_SAMPLES_PER_UNIT / tolerance).max(64.0)).unwrap_or(f64::INFINITY);
        for i in 0..segments {
            let (p0, p1, p2, p3) = neighbours(points, i, is_closed);
            let (sx1, sy1) = (t * (p2.x - p0.x), t * (p2.y - p0.y));
            let (sx2, sy2) = (t * (p3.x - p1.x), t * (p3.y - p1.y));
            let num = segment_steps(p1, p2, tolerance);
            if num >= 2.0 {
                let div = num - 1.0;
                let at = |s: f64| {
                    let (s2, s3) = (s * s, s * s * s);
                    let h00 = 2.0 * s3 - 3.0 * s2 + 1.0;
                    let h01 = -2.0 * s3 + 3.0 * s2;
                    let h10 = s3 - 2.0 * s2 + s;
                    let h11 = s3 - s2;
                    ScreenPoint::new(h00 * p1.x + h01 * p2.x + h10 * sx1 + h11 * sx2, h00 * p1.y + h01 * p2.y + h10 * sy1 + h11 * sy2)
                };
                // The Bezier control points of the segment (its curve lies in their hull).
                let bezier = [p1, ScreenPoint::new(p1.x + sx1 / 3.0, p1.y + sy1 / 3.0), ScreenPoint::new(p2.x - sx2 / 3.0, p2.y - sy2 / 3.0), p2];
                let whole = match visible {
                    None => true,
                    Some(r) => bezier.iter().all(|p| r.contains_point(*p)),
                };
                if whole {
                    // Sampled everywhere (the curve as the .NET library samples it).
                    let count = num as usize;
                    for j in 1..count {
                        output.push(at(j as f64 / div));
                    }
                    // The last step lands on p2 (s = 1) already.
                } else if let Some(r) = visible {
                    // Only the pieces that may be seen are sampled - at the same parameters as
                    // above, so the visible curve is the same; an invisible piece is stood in for
                    // by its end point (the chord to it stays outside `r`), the end of a visible
                    // piece before an invisible one is added so that no chord cuts across.
                    let mut pending: Option<ScreenPoint> = None;
                    let mut piece = |c: CubicPiece| {
                        if c.visible {
                            let first = ((c.s0 * div).floor() + 1.0).max(1.0);
                            let last = (c.s1 * div).floor().min(div);
                            if last >= first {
                                let stride = ((last - first + 1.0) / cap).ceil().max(1.0);
                                let mut k = first;
                                while k <= last {
                                    output.push(at(k / div));
                                    k += stride;
                                }
                                if k - stride < last {
                                    output.push(at(last / div));
                                }
                            }
                            pending = (last < c.s1 * div).then_some(c.end);
                        } else {
                            if let Some(p) = pending.take() {
                                output.push(p);
                            }
                            output.push(c.end);
                        }
                    };
                    for_each_cubic_piece(bezier, r, &mut piece);
                    if let Some(p) = pending {
                        if output.last() != Some(&p) {
                            output.push(p);
                        }
                    }
                }
            } else if output.last() != Some(&p2) {
                // A segment shorter than the tolerance: its end point only (.NET draws nothing
                // for it, which can lose the curve's last point).
                output.push(p2);
            }
        }
    }
}

impl InterpolationAlgorithm for CanonicalSpline {
    fn create_spline_screen(&self, points: &[ScreenPoint], is_closed: bool, tolerance: f64, output: &mut Vec<ScreenPoint>) {
        self.spline(points, is_closed, tolerance, None, output);
    }

    /// Samples only the segments' pieces that may lie inside `visible` (see the trait): a segment
    /// whose control polygon lies inside is sampled exactly as by `create_spline_screen`.
    fn create_spline_screen_in(&self, points: &[ScreenPoint], is_closed: bool, tolerance: f64, visible: PlotterRect, output: &mut Vec<ScreenPoint>) {
        self.spline(points, is_closed, tolerance, Some(visible), output);
    }
}

impl InterpolationAlgorithm for CatmullRomSpline {
    fn create_spline_screen(&self, points: &[ScreenPoint], is_closed: bool, tolerance: f64, output: &mut Vec<ScreenPoint>) {
        output.clear();
        let n = points.len();
        if n < 2 || !crate::foundation::is_positive(tolerance) {
            output.extend_from_slice(points);
            return;
        }
        if !is_closed && points.windows(2).any(|w| w[0] == w[1]) {
            // A repeated point splits the curve: each piece is a spline of its own (observed:
            // the .NET pieces are the pieces' own splines).
            let mut piece_out = Vec::new();
            let mut start = 0;
            for i in 1..=n {
                if i == n || points[i] == points[i - 1] {
                    self.create_spline_screen(&points[start..i], false, tolerance, &mut piece_out);
                    output.extend_from_slice(&piece_out);
                    start = i;
                }
            }
            return;
        }
        const DELTA: f64 = 1e-4;
        let first_phantom = ScreenPoint::new(points[0].x + (points[0].x - points[1].x) * DELTA, points[0].y + (points[0].y - points[1].y) * DELTA);
        let last_phantom = ScreenPoint::new(points[n - 1].x + (points[n - 1].x - points[n - 2].x) * DELTA, points[n - 1].y + (points[n - 1].y - points[n - 2].y) * DELTA);
        let segments = if is_closed { n } else { n - 1 };
        let alpha = self.alpha;
        let knot = |a: ScreenPoint, b: ScreenPoint| a.distance_to(b).powf(alpha);
        for i in 0..segments {
            let (mut p0, p1, p2, mut p3) = neighbours(points, i, is_closed);
            if !is_closed {
                if i == 0 {
                    p0 = first_phantom;
                }
                if i + 2 >= n {
                    p3 = last_phantom;
                }
            }
            let k01 = knot(p0, p1);
            // Knots as the .NET library accumulates them from 0 - unless the first one is so
            // large that the segment's own interval would drown in its rounding (a neighbour far
            // off screen): then the same knots are counted from the segment's start (t1 = 0), the
            // same curve without the loss of precision.
            let (t0, t1) = if k01 <= KNOT_SHIFT_LIMIT { (0.0, k01) } else { (-k01, 0.0) };
            let t2 = knot(p1, p2) + t1;
            let t3 = knot(p2, p3) + t2;
            let steps = segment_steps(p1, p2, tolerance).min(self.max_segments as f64);
            let step = (t2 - t1) / steps;
            // The loop below steps an accumulating parameter (the .NET points come out of one);
            // it is also bounded by the step count, so it ends whatever the rounding does.
            let mut remaining = steps.max(0.0) as usize + 1;
            let lerp = |a: ScreenPoint, b: ScreenPoint, ta: f64, tb: f64, t: f64| {
                if tb == ta {
                    a
                } else {
                    ScreenPoint::new(((tb - t) * a.x + (t - ta) * b.x) / (tb - ta), ((tb - t) * a.y + (t - ta) * b.y) / (tb - ta))
                }
            };
            let mut t = t1;
            // The step is accumulated as a loop variable, as the .NET points come out of one.
            while t < t2 && remaining > 0 {
                remaining -= 1;
                let a1 = lerp(p0, p1, t0, t1, t);
                let a2 = lerp(p1, p2, t1, t2, t);
                let a3 = lerp(p2, p3, t2, t3, t);
                let b1 = lerp(a1, a2, t0, t2, t);
                let b2 = lerp(a2, a3, t1, t3, t);
                output.push(lerp(b1, b2, t1, t2, t));
                t += step;
                if !step.is_finite() || step <= 0.0 {
                    break;
                }
            }
        }
        let end = if is_closed { points[0] } else { points[n - 1] };
        match output.last() {
            Some(last) if last.distance_to_squared(end) < 1e-18 => {}
            _ => output.push(end),
        }
    }
}
