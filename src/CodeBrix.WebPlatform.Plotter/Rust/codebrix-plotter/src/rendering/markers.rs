//! Markers (C# `RenderingExtensions.DrawMarker` / `DrawMarkers`): the shapes every series and
//! legend draws at its points, with the geometry observed in the .NET library
//! (`out_markers.txt`, `out_scatter.txt`):
//!
//! | Marker | Drawn as | Geometry for size `s` about the centre `(x, y)` |
//! | --- | --- | --- |
//! | Circle | one `draw_ellipses` | the square `(x - s, y - s, 2s, 2s)` |
//! | Square | one `draw_rectangles` | the same square |
//! | Diamond | one `draw_polygons` | `(x, y - k s)`, `(x + k s, y)`, `(x, y + k s)`, `(x - k s, y)`, `k = 2 / sqrt 3` |
//! | Triangle | one `draw_polygons` | `(x - s, y + s / sqrt 3)`, `(x + s, y + s / sqrt 3)`, `(x, y - 2 s / sqrt 3)` |
//! | Cross | one `draw_line_segments` | the two diagonals of the square |
//! | Plus | one `draw_line_segments` | the horizontal, then the vertical line through the centre |
//! | Star | one `draw_line_segments` | the Plus, then the Cross, per marker |
//! | Custom | one `draw_polygons` | the outline's points times `s`, about the centre (screen y downwards) |
//!
//! Polygons and segments are drawn solid with a miter join; the edge mode is the element's, with
//! `Automatic` meaning `PreferGeometricAccuracy`. The stroke-only markers (Cross, Plus, Star) use
//! only the stroke colour and thickness - see [`marker_stroke_for`] for the automatic stroke.

use super::RenderContext;
use crate::{EdgeRenderingMode, LineJoin, MarkerType, PlotterColor, PlotterRect, ScreenPoint};

/// `2 / sqrt(3)`: the diamond's half diagonal and the triangle's apex distance, per unit of size.
const K: f64 = 1.154_700_538_379_251_5;
/// `1 / sqrt(3)`: the triangle's base distance below the centre, per unit of size.
const B: f64 = 0.577_350_269_189_625_8;

/// The sizes of a batch of markers: one size for all, or one per marker.
#[derive(Clone, Copy, Debug)]
pub enum MarkerSizes<'a> {
    /// Every marker has this size (half its width, as C#'s `MarkerSize`).
    Uniform(f64),
    /// Marker `i` has size `sizes[i]` (a scatter series' per-point sizes); a missing entry uses
    /// the last one, an empty list draws nothing.
    PerMarker(&'a [f64]),
}

impl MarkerSizes<'_> {
    fn at(&self, i: usize) -> Option<f64> {
        match self {
            MarkerSizes::Uniform(s) => Some(*s),
            MarkerSizes::PerMarker(v) => v.get(i).or(v.last()).copied(),
        }
    }
}

/// How a batch of markers looks (C# `DrawMarkers` arguments).
#[derive(Clone, Copy, Debug)]
pub struct MarkerStyle<'a> {
    /// The shape; `None` draws nothing.
    pub marker_type: MarkerType,
    /// The outline of a `Custom` marker, in units of the size (C# `MarkerOutline`); a Custom
    /// marker without one draws nothing (the series report it).
    pub outline: &'a [ScreenPoint],
    /// The fill (unused by Cross, Plus and Star).
    pub fill: PlotterColor,
    /// The stroke.
    pub stroke: PlotterColor,
    /// The stroke thickness.
    pub stroke_thickness: f64,
    /// The element's edge rendering mode (`Automatic`: `PreferGeometricAccuracy`).
    pub edge_rendering_mode: EdgeRenderingMode,
}

/// The buffers a series keeps for drawing its markers, so that drawing them allocates nothing
/// per marker once the buffers have grown.
#[derive(Clone, Debug, Default)]
pub struct MarkerBuffers {
    rects: Vec<PlotterRect>,
    points: Vec<ScreenPoint>,
    ranges: Vec<(usize, usize)>,
}

/// True for the markers that are only stroked (Cross, Plus, Star).
pub fn is_stroke_only(marker_type: MarkerType) -> bool {
    matches!(marker_type, MarkerType::Cross | MarkerType::Plus | MarkerType::Star)
}

/// The stroke a marker is drawn with (a deliberate difference from .NET): an AUTOMATIC stroke of a
/// stroke-only marker (Cross, Plus, Star) is the series' own colour `series_color`, so those
/// markers are visible by default; every other stroke is used as it is (an automatic stroke of
/// a filled marker draws no outline). DIFFERENCE FROM .NET: there a stroke-only marker with the
/// automatic stroke draws nothing.
pub fn marker_stroke_for(marker_type: MarkerType, marker_stroke: PlotterColor, series_color: PlotterColor) -> PlotterColor {
    if marker_stroke.is_automatic() && is_stroke_only(marker_type) {
        series_color
    } else {
        marker_stroke
    }
}

/// Draws one marker (C# `DrawMarker`).
pub fn draw_marker(rc: &mut dyn RenderContext, p: ScreenPoint, size: f64, style: &MarkerStyle<'_>, buffers: &mut MarkerBuffers) {
    draw_markers(rc, std::slice::from_ref(&p), MarkerSizes::Uniform(size), style, buffers);
}

/// Draws markers at points in one batched call of the context (C# `DrawMarkers`): see the
/// module documentation for the shapes. Nothing for no points or `MarkerType::None`.
pub fn draw_markers(rc: &mut dyn RenderContext, points: &[ScreenPoint], sizes: MarkerSizes<'_>, style: &MarkerStyle<'_>, buffers: &mut MarkerBuffers) {
    if points.is_empty() || style.marker_type == MarkerType::None {
        return;
    }
    let mode = style.edge_rendering_mode.get_actual(EdgeRenderingMode::PreferGeometricAccuracy);
    let MarkerBuffers { rects, points: pts, ranges } = buffers;
    rects.clear();
    pts.clear();
    ranges.clear();
    let sized = points.iter().enumerate().filter_map(|(i, p)| sizes.at(i).map(|s| (*p, s)));
    match style.marker_type {
        MarkerType::None => {}
        MarkerType::Circle | MarkerType::Square => {
            rects.extend(sized.map(|(p, s)| PlotterRect::new(p.x - s, p.y - s, s * 2.0, s * 2.0)));
            if rects.is_empty() {
                return;
            }
            if style.marker_type == MarkerType::Circle {
                rc.draw_ellipses(rects, style.fill, style.stroke, style.stroke_thickness, mode);
            } else {
                rc.draw_rectangles(rects, style.fill, style.stroke, style.stroke_thickness, mode);
            }
        }
        MarkerType::Diamond | MarkerType::Triangle | MarkerType::Custom => {
            if style.marker_type == MarkerType::Custom && style.outline.is_empty() {
                return;
            }
            for (p, s) in sized {
                let start = pts.len();
                match style.marker_type {
                    MarkerType::Diamond => pts.extend_from_slice(&[
                        ScreenPoint::new(p.x, p.y - K * s),
                        ScreenPoint::new(p.x + K * s, p.y),
                        ScreenPoint::new(p.x, p.y + K * s),
                        ScreenPoint::new(p.x - K * s, p.y),
                    ]),
                    MarkerType::Triangle => pts.extend_from_slice(&[
                        ScreenPoint::new(p.x - s, p.y + B * s),
                        ScreenPoint::new(p.x + s, p.y + B * s),
                        ScreenPoint::new(p.x, p.y - K * s),
                    ]),
                    _ => pts.extend(style.outline.iter().map(|o| ScreenPoint::new(p.x + o.x * s, p.y + o.y * s))),
                }
                ranges.push((start, pts.len()));
            }
            if ranges.is_empty() {
                return;
            }
            // One small list of slices per batch (not per marker).
            let polygons: Vec<&[ScreenPoint]> = ranges.iter().map(|&(a, b)| &pts[a..b]).collect();
            rc.draw_polygons(&polygons, style.fill, style.stroke, style.stroke_thickness, mode, None, LineJoin::Miter);
        }
        MarkerType::Cross | MarkerType::Plus | MarkerType::Star => {
            for (p, s) in sized {
                if style.marker_type != MarkerType::Cross {
                    pts.extend_from_slice(&[ScreenPoint::new(p.x - s, p.y), ScreenPoint::new(p.x + s, p.y), ScreenPoint::new(p.x, p.y - s), ScreenPoint::new(p.x, p.y + s)]);
                }
                if style.marker_type != MarkerType::Plus {
                    pts.extend_from_slice(&[ScreenPoint::new(p.x - s, p.y - s), ScreenPoint::new(p.x + s, p.y + s), ScreenPoint::new(p.x - s, p.y + s), ScreenPoint::new(p.x + s, p.y - s)]);
                }
            }
            if !pts.is_empty() {
                rc.draw_line_segments(pts, style.stroke, style.stroke_thickness, mode, None, LineJoin::Miter);
            }
        }
    }
}
