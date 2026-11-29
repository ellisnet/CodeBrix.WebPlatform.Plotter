//! The geometry side of the WebGPU render context: screen points to kurbo paths, the
//! `EdgeRenderingMode` rules (snapping to device pixels, whole-pixel widths) and kurbo strokes
//! with the plot's dash patterns and joins.

use codebrix_webgpu_animation::kurbo::{BezPath, Cap, Join, PathEl, Rect, Stroke};

use crate::{EdgeRenderingMode, LineJoin, PlotterRect, ScreenPoint};

/// The largest coordinate a clip or a shape is given (CSS pixels): `PlotterRect::EVERYTHING` and
/// other infinite rectangles are clamped to it, so no infinity reaches the renderer.
pub(crate) const COORDINATE_LIMIT: f64 = 1.0e7;

/// How one drawing call is placed on the device's pixels, resolved from its `EdgeRenderingMode`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Placement {
    /// True: positions snap to device pixels and the stroke is a whole number of device pixels
    /// wide, drawn as a fixed-width stroke (one crisp pixel for a hairline on any screen).
    pub(crate) sharp: bool,
    /// Device pixels per CSS pixel.
    pub(crate) ratio: f64,
}

impl Placement {
    /// The placement of a call: `PreferSharpness` and `PreferSpeed` are sharp; `Adaptive` is
    /// sharp when every segment is horizontal or vertical (`axis_aligned`); `Automatic` and
    /// `PreferGeometricAccuracy` draw the exact, anti-aliased geometry.
    pub(crate) fn resolve(mode: EdgeRenderingMode, ratio: f64, axis_aligned: bool) -> Placement {
        let sharp = match mode {
            EdgeRenderingMode::PreferSharpness | EdgeRenderingMode::PreferSpeed => true,
            EdgeRenderingMode::Adaptive => axis_aligned,
            EdgeRenderingMode::Automatic | EdgeRenderingMode::PreferGeometricAccuracy => false,
        };
        Placement { sharp, ratio }
    }

    /// The stroke width in DEVICE pixels of a sharp stroke: the thickness rounded to whole device
    /// pixels, at least one.
    pub(crate) fn device_width(&self, thickness: f64) -> f64 {
        (thickness * self.ratio).round().max(1.0)
    }

    /// A coordinate of a stroked shape: on a sharp placement, moved so that a line of
    /// `device_width` device pixels covers whole pixels (an odd width centred on a pixel's
    /// middle, an even width on a pixel edge); unchanged otherwise.
    pub(crate) fn stroke_coordinate(&self, v: f64, device_width: f64) -> f64 {
        if !self.sharp || !v.is_finite() {
            return v;
        }
        let d = v * self.ratio;
        let snapped = if (device_width as i64) % 2 == 1 { d.floor() + 0.5 } else { d.round() };
        snapped / self.ratio
    }

    /// A coordinate of a filled edge: on a sharp placement, rounded to a device-pixel edge.
    pub(crate) fn fill_coordinate(&self, v: f64) -> f64 {
        if !self.sharp || !v.is_finite() {
            return v;
        }
        (v * self.ratio).round() / self.ratio
    }

    /// The two edges of a filled span (x0..x1 or y0..y1, CSS pixels): rounded to device-pixel
    /// edges on a sharp placement, but a span with a size keeps at least ONE device pixel (a 0.3
    /// unit bar does not round to nothing); unchanged otherwise.
    pub(crate) fn fill_span(&self, a: f64, b: f64) -> (f64, f64) {
        let (fa, fb) = (self.fill_coordinate(a), self.fill_coordinate(b));
        if !self.sharp || b.partial_cmp(&a) != Some(std::cmp::Ordering::Greater) || fb > fa || !fa.is_finite() {
            return (fa, fb);
        }
        // Rounded to nothing: one device pixel, on the pixel the span's middle falls in.
        let mid = (a + b) * 0.5 * self.ratio;
        let start = mid.floor();
        (start / self.ratio, (start + 1.0) / self.ratio)
    }

    /// A point of a stroked shape (see `stroke_coordinate`).
    pub(crate) fn stroke_point(&self, p: ScreenPoint, device_width: f64) -> (f64, f64) {
        (self.stroke_coordinate(p.x, device_width), self.stroke_coordinate(p.y, device_width))
    }
}

/// True when every consecutive pair of points is a horizontal or a vertical segment.
pub(crate) fn is_axis_aligned(points: &[ScreenPoint]) -> bool {
    points.windows(2).all(|w| w[0].x == w[1].x || w[0].y == w[1].y)
}

/// True when every pair (0-1, 2-3, ...) is a horizontal or a vertical segment.
pub(crate) fn segments_axis_aligned(points: &[ScreenPoint]) -> bool {
    points.as_chunks::<2>().0.iter().all(|w| w[0].x == w[1].x || w[0].y == w[1].y)
}

/// A finite point (NaN or infinite points break a line: the path starts again after them).
fn is_drawable(p: &ScreenPoint) -> bool {
    p.x.is_finite() && p.y.is_finite()
}

/// A polyline through the points, broken where a point is not finite; `map` places each point.
/// None when nothing can be drawn (fewer than two drawable points in every piece).
pub(crate) fn polyline_path(points: &[ScreenPoint], closed: bool, map: impl FnMut(ScreenPoint) -> (f64, f64)) -> Option<BezPath> {
    polyline_path_in(Vec::new(), points, closed, map)
}

/// [`polyline_path`] built in `storage` (emptied first, grown to the points' count once): a context
/// hands the path's elements back afterwards (`BezPath::into_elements`), so that a long series line
/// costs no allocation per frame.
pub(crate) fn polyline_path_in(mut storage: Vec<PathEl>, points: &[ScreenPoint], closed: bool, mut map: impl FnMut(ScreenPoint) -> (f64, f64)) -> Option<BezPath> {
    storage.clear();
    storage.reserve(points.len() + 1);
    let mut path = BezPath::from_vec(storage);
    let mut in_piece = 0usize;
    let mut drawable = false;
    for p in points {
        if !is_drawable(p) {
            if closed && in_piece > 1 {
                path.close_path();
            }
            in_piece = 0;
            continue;
        }
        let (x, y) = map(*p);
        if in_piece == 0 {
            path.move_to((x, y));
        } else {
            path.line_to((x, y));
            drawable = true;
        }
        in_piece += 1;
    }
    if closed && in_piece > 1 {
        path.close_path();
    }
    drawable.then_some(path)
}

/// Separate segments, one per pair of points (an odd last point and pairs with a point that is
/// not finite are left out); None when no segment remains.
pub(crate) fn segments_path(points: &[ScreenPoint], mut map: impl FnMut(ScreenPoint) -> (f64, f64)) -> Option<BezPath> {
    let mut path = BezPath::new();
    let mut any = false;
    for pair in points.as_chunks::<2>().0 {
        if !is_drawable(&pair[0]) || !is_drawable(&pair[1]) {
            continue;
        }
        path.move_to(map(pair[0]));
        path.line_to(map(pair[1]));
        any = true;
    }
    any.then_some(path)
}

/// The length of a polyline (closed: with the edge back to the start), CSS pixels; pieces next
/// to a point that is not finite count nothing.
pub(crate) fn path_length(points: &[ScreenPoint], closed: bool) -> f64 {
    let mut length: f64 = points.windows(2).filter(|w| is_drawable(&w[0]) && is_drawable(&w[1])).map(|w| w[0].distance_to(w[1])).sum();
    if closed && points.len() > 2 {
        let (a, b) = (points[points.len() - 1], points[0]);
        if is_drawable(&a) && is_drawable(&b) {
            length += a.distance_to(b);
        }
    }
    length
}

/// The summed length of separate segments (pairs of points), CSS pixels.
pub(crate) fn segments_length(points: &[ScreenPoint]) -> f64 {
    points.as_chunks::<2>().0.iter().filter(|w| is_drawable(&w[0]) && is_drawable(&w[1])).map(|w| w[0].distance_to(w[1])).sum()
}

/// True when the finite points' bounding box, grown by `reach`, misses `bound` (nothing drawn
/// from them can show inside it). False when there is no finite point to judge by - the caller
/// then draws nothing anyway - or the bound is not a usable rectangle.
pub(crate) fn wholly_outside(points: &[ScreenPoint], bound: PlotterRect, reach: f64) -> bool {
    let (mut l, mut t, mut r, mut b) = (f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY);
    for p in points.iter().filter(|p| is_drawable(p)) {
        l = l.min(p.x);
        r = r.max(p.x);
        t = t.min(p.y);
        b = b.max(p.y);
    }
    let (bl, bt, br, bb) = (bound.left, bound.top, bound.left + bound.width, bound.top + bound.height);
    if l > r || [bl, bt, br, bb].iter().any(|v| v.is_nan()) {
        return false;
    }
    r + reach < bl || l - reach > br || b + reach < bt || t - reach > bb
}

/// A rectangle with its edges clamped to [`COORDINATE_LIMIT`] (an infinite clip such as
/// `PlotterRect::EVERYTHING` becomes the ±1e7 square); `None` for a NaN edge.
pub(crate) fn limited_rect(r: PlotterRect) -> Option<PlotterRect> {
    let k = clamped_rect(r)?;
    Some(PlotterRect::new(k.x0, k.y0, k.x1 - k.x0, k.y1 - k.y0))
}

/// True when a dash array draws dashes (not solid): some entry positive, all finite and >= 0.
pub(crate) fn is_dashed(dash_array: Option<&[f64]>) -> bool {
    matches!(dash_array, Some(d) if !d.is_empty() && d.iter().all(|v| v.is_finite() && *v >= 0.0) && d.iter().any(|v| *v > 0.0))
}

/// The dash array a stroke of `length` CSS pixels, `thickness` wide, is drawn with: the given one
/// when its dashes (length / period, the period being the array's sum times the thickness, at least
/// one CSS pixel) stay within `max_dashes`, else `None` (solid).
pub(crate) fn bounded_dash_array(dash_array: Option<&[f64]>, thickness: f64, length: f64, max_dashes: f64) -> Option<&[f64]> {
    if !is_dashed(dash_array) {
        return dash_array;
    }
    let d = dash_array?;
    let unit = if thickness.is_finite() && thickness > 0.0 { thickness } else { 1.0 };
    let period = (d.iter().sum::<f64>() * unit).max(1.0);
    if !length.is_finite() || length / period > max_dashes {
        return None;
    }
    dash_array
}

/// A rectangle as a kurbo rectangle, its edges clamped to [`COORDINATE_LIMIT`].
pub(crate) fn clamped_rect(r: PlotterRect) -> Option<Rect> {
    let clamp = |v: f64| v.clamp(-COORDINATE_LIMIT, COORDINATE_LIMIT);
    // An infinite size reaches the far limit whatever the near edge is (`PlotterRect::EVERYTHING`
    // has -inf + inf = NaN as its far edge otherwise, and clipped everything away).
    let far = |near: f64, size: f64| if size == f64::INFINITY { COORDINATE_LIMIT } else { clamp(near + size) };
    let (x0, y0) = (clamp(r.left), clamp(r.top));
    let (x1, y1) = (far(r.left, r.width), far(r.top, r.height));
    if x0.is_nan() || y0.is_nan() || x1.is_nan() || y1.is_nan() {
        return None;
    }
    Some(Rect::new(x0, y0, x1, y1))
}

/// The kurbo stroke of a plot line: `width` in the units the stroke is expanded in, the line
/// join, butt caps (the .NET library's Skia context draws butt caps), the default miter limit and
/// the dash array - given in MULTIPLES OF THE THICKNESS - scaled by `dash_unit` (the line's width
/// in the same units). A dash array whose entries are all 0 or not finite draws a solid line.
pub(crate) fn plot_stroke(width: f64, join: LineJoin, dash_array: Option<&[f64]>, dash_unit: f64) -> Stroke {
    let join = match join {
        LineJoin::Miter => Join::Miter,
        LineJoin::Round => Join::Round,
        LineJoin::Bevel => Join::Bevel,
    };
    let stroke = Stroke::new(width).with_join(join).with_caps(Cap::Butt);
    match dash_array {
        Some(d) if !d.is_empty() && d.iter().all(|v| v.is_finite() && *v >= 0.0) && d.iter().any(|v| *v > 0.0) => {
            stroke.with_dashes(0.0, d.iter().map(|v| v * dash_unit))
        }
        _ => stroke,
    }
}
