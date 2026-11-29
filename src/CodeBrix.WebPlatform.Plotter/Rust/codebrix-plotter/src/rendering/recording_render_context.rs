//! `RecordingRenderContext`: a render context that LISTS the draw calls (for tests, and for any
//! code that wants to see what a plot draws), with a simple deterministic text measurer.

use super::RenderContext;
use crate::{EdgeRenderingMode, HorizontalAlignment, LineJoin, PlotterColor, PlotterImage, PlotterRect, PlotterSize, ScreenPoint, VerticalAlignment};

/// A deterministic text measurer that needs no font (for tests): every character is
/// `char_width_factor * size` wide, every line `line_height_factor * size` high; the widest line
/// gives the width, the number of `\n`-separated lines the height. The defaults (0.6 and 1.2) are
/// the ones the observation program gave the .NET library, so the observed .NET
/// layouts apply to this crate's tests unchanged.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SimpleTextMeasurer {
    /// A character's width as a multiple of the font size (default 0.6).
    pub char_width_factor: f64,
    /// A line's height as a multiple of the font size (default 1.2).
    pub line_height_factor: f64,
}

impl Default for SimpleTextMeasurer {
    fn default() -> SimpleTextMeasurer {
        SimpleTextMeasurer { char_width_factor: 0.6, line_height_factor: 1.2 }
    }
}

impl SimpleTextMeasurer {
    /// The size of `text` at `font_size` (empty text is 0 by 0).
    pub fn measure(&self, text: &str, font_size: f64) -> PlotterSize {
        if text.is_empty() {
            return PlotterSize::EMPTY;
        }
        let mut lines = 0usize;
        let mut widest = 0usize;
        for line in text.split('\n') {
            lines += 1;
            widest = widest.max(line.chars().count());
        }
        PlotterSize::new(widest as f64 * font_size * self.char_width_factor, lines as f64 * font_size * self.line_height_factor)
    }
}

/// One recorded call of a [`RecordingRenderContext`], with its arguments (owned copies).
#[derive(Clone, Debug, PartialEq)]
pub enum DrawCall {
    /// `draw_line`.
    Line {
        /// The points.
        points: Vec<ScreenPoint>,
        /// The stroke colour.
        stroke: PlotterColor,
        /// The thickness.
        thickness: f64,
        /// The edge rendering mode.
        edge_rendering_mode: EdgeRenderingMode,
        /// The dash array (None: solid).
        dash_array: Option<Vec<f64>>,
        /// The join.
        line_join: LineJoin,
    },
    /// `draw_line_segments`.
    LineSegments {
        /// The points, two per segment.
        points: Vec<ScreenPoint>,
        /// The stroke colour.
        stroke: PlotterColor,
        /// The thickness.
        thickness: f64,
        /// The edge rendering mode.
        edge_rendering_mode: EdgeRenderingMode,
        /// The dash array (None: solid).
        dash_array: Option<Vec<f64>>,
        /// The join.
        line_join: LineJoin,
    },
    /// `draw_polygon` (and each polygon of `draw_polygons`, which is recorded as `Polygons`).
    Polygon {
        /// The points.
        points: Vec<ScreenPoint>,
        /// The fill colour.
        fill: PlotterColor,
        /// The stroke colour.
        stroke: PlotterColor,
        /// The thickness.
        thickness: f64,
        /// The edge rendering mode.
        edge_rendering_mode: EdgeRenderingMode,
        /// The dash array (None: solid).
        dash_array: Option<Vec<f64>>,
        /// The join.
        line_join: LineJoin,
    },
    /// `draw_polygons`.
    Polygons {
        /// The polygons.
        polygons: Vec<Vec<ScreenPoint>>,
        /// The fill colour.
        fill: PlotterColor,
        /// The stroke colour.
        stroke: PlotterColor,
        /// The thickness.
        thickness: f64,
        /// The edge rendering mode.
        edge_rendering_mode: EdgeRenderingMode,
    },
    /// `draw_rectangle`.
    Rectangle {
        /// The rectangle.
        rectangle: PlotterRect,
        /// The fill colour.
        fill: PlotterColor,
        /// The stroke colour.
        stroke: PlotterColor,
        /// The thickness.
        thickness: f64,
        /// The edge rendering mode.
        edge_rendering_mode: EdgeRenderingMode,
    },
    /// `draw_rectangles`.
    Rectangles {
        /// The rectangles.
        rectangles: Vec<PlotterRect>,
        /// The fill colour.
        fill: PlotterColor,
        /// The stroke colour.
        stroke: PlotterColor,
        /// The thickness.
        thickness: f64,
        /// The edge rendering mode.
        edge_rendering_mode: EdgeRenderingMode,
    },
    /// `draw_ellipse`.
    Ellipse {
        /// The bounding rectangle.
        extents: PlotterRect,
        /// The fill colour.
        fill: PlotterColor,
        /// The stroke colour.
        stroke: PlotterColor,
        /// The thickness.
        thickness: f64,
        /// The edge rendering mode.
        edge_rendering_mode: EdgeRenderingMode,
    },
    /// `draw_ellipses`.
    Ellipses {
        /// The bounding rectangles.
        extents: Vec<PlotterRect>,
        /// The fill colour.
        fill: PlotterColor,
        /// The stroke colour.
        stroke: PlotterColor,
        /// The thickness.
        thickness: f64,
        /// The edge rendering mode.
        edge_rendering_mode: EdgeRenderingMode,
    },
    /// `draw_text`.
    Text {
        /// The anchor.
        position: ScreenPoint,
        /// The text.
        text: String,
        /// The colour.
        fill: PlotterColor,
        /// The font family (None: the default font).
        font_family: Option<String>,
        /// The font size.
        font_size: f64,
        /// The font weight.
        font_weight: f64,
        /// The rotation in degrees.
        rotation: f64,
        /// The horizontal alignment.
        horizontal_alignment: HorizontalAlignment,
        /// The vertical alignment.
        vertical_alignment: VerticalAlignment,
        /// The clipping size, if any.
        max_size: Option<PlotterSize>,
    },
    /// `draw_image`.
    Image {
        /// The image's size in pixels.
        image_size: (u32, u32),
        /// The source rectangle (x, y, width, height) in image pixels.
        source: [f64; 4],
        /// The destination rectangle (x, y, width, height) in screen units.
        destination: [f64; 4],
        /// The opacity.
        opacity: f64,
        /// Whether to interpolate.
        interpolate: bool,
    },
    /// `push_clip`.
    PushClip(PlotterRect),
    /// `pop_clip`.
    PopClip,
    /// `set_tool_tip` (recorded only when `record_tool_tips` is on).
    ToolTip(String),
    /// `clean_up`.
    CleanUp,
}

/// A render context that records every call into [`calls`](Self::calls) and measures text with a
/// [`SimpleTextMeasurer`] - the tool for host tests of everything that draws. Measurements are
/// recorded separately in [`measured`](Self::measured).
#[derive(Clone, Debug, Default)]
pub struct RecordingRenderContext {
    /// The recorded draw calls, in order.
    pub calls: Vec<DrawCall>,
    /// Every `measure_text` call: the text, the size and the answer.
    pub measured: Vec<(String, f64, PlotterSize)>,
    /// The text measurer.
    pub measurer: SimpleTextMeasurer,
    /// True to record `set_tool_tip` calls too (default false: they are noise in most tests).
    pub record_tool_tips: bool,
    clip_depth: usize,
}

impl RecordingRenderContext {
    /// An empty recording with the default measurer.
    pub fn new() -> RecordingRenderContext {
        RecordingRenderContext::default()
    }

    /// The texts drawn, in order.
    pub fn texts(&self) -> Vec<&str> {
        self.calls
            .iter()
            .filter_map(|c| match c {
                DrawCall::Text { text, .. } => Some(text.as_str()),
                _ => None,
            })
            .collect()
    }

    /// The `draw_line` calls' point lists, in order.
    pub fn lines(&self) -> Vec<&[ScreenPoint]> {
        self.calls
            .iter()
            .filter_map(|c| match c {
                DrawCall::Line { points, .. } => Some(points.as_slice()),
                _ => None,
            })
            .collect()
    }

    /// Forgets everything recorded so far.
    pub fn clear(&mut self) {
        self.calls.clear();
        self.measured.clear();
    }
}

impl RenderContext for RecordingRenderContext {
    fn draw_ellipse(&mut self, extents: PlotterRect, fill: PlotterColor, stroke: PlotterColor, thickness: f64, edge_rendering_mode: EdgeRenderingMode) {
        self.calls.push(DrawCall::Ellipse { extents, fill, stroke, thickness, edge_rendering_mode });
    }

    fn draw_ellipses(&mut self, extents: &[PlotterRect], fill: PlotterColor, stroke: PlotterColor, thickness: f64, edge_rendering_mode: EdgeRenderingMode) {
        self.calls.push(DrawCall::Ellipses { extents: extents.to_vec(), fill, stroke, thickness, edge_rendering_mode });
    }

    fn draw_line(&mut self, points: &[ScreenPoint], stroke: PlotterColor, thickness: f64, edge_rendering_mode: EdgeRenderingMode, dash_array: Option<&[f64]>, line_join: LineJoin) {
        self.calls.push(DrawCall::Line { points: points.to_vec(), stroke, thickness, edge_rendering_mode, dash_array: dash_array.map(|d| d.to_vec()), line_join });
    }

    fn draw_line_segments(&mut self, points: &[ScreenPoint], stroke: PlotterColor, thickness: f64, edge_rendering_mode: EdgeRenderingMode, dash_array: Option<&[f64]>, line_join: LineJoin) {
        self.calls.push(DrawCall::LineSegments { points: points.to_vec(), stroke, thickness, edge_rendering_mode, dash_array: dash_array.map(|d| d.to_vec()), line_join });
    }

    fn draw_polygon(&mut self, points: &[ScreenPoint], fill: PlotterColor, stroke: PlotterColor, thickness: f64, edge_rendering_mode: EdgeRenderingMode, dash_array: Option<&[f64]>, line_join: LineJoin) {
        self.calls.push(DrawCall::Polygon { points: points.to_vec(), fill, stroke, thickness, edge_rendering_mode, dash_array: dash_array.map(|d| d.to_vec()), line_join });
    }

    fn draw_polygons(&mut self, polygons: &[&[ScreenPoint]], fill: PlotterColor, stroke: PlotterColor, thickness: f64, edge_rendering_mode: EdgeRenderingMode, _dash_array: Option<&[f64]>, _line_join: LineJoin) {
        self.calls.push(DrawCall::Polygons { polygons: polygons.iter().map(|p| p.to_vec()).collect(), fill, stroke, thickness, edge_rendering_mode });
    }

    fn draw_rectangle(&mut self, rectangle: PlotterRect, fill: PlotterColor, stroke: PlotterColor, thickness: f64, edge_rendering_mode: EdgeRenderingMode) {
        self.calls.push(DrawCall::Rectangle { rectangle, fill, stroke, thickness, edge_rendering_mode });
    }

    fn draw_rectangles(&mut self, rectangles: &[PlotterRect], fill: PlotterColor, stroke: PlotterColor, thickness: f64, edge_rendering_mode: EdgeRenderingMode) {
        self.calls.push(DrawCall::Rectangles { rectangles: rectangles.to_vec(), fill, stroke, thickness, edge_rendering_mode });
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
        self.calls.push(DrawCall::Text {
            position: p,
            text: text.to_string(),
            fill,
            font_family: font_family.map(|f| f.to_string()),
            font_size,
            font_weight,
            rotation,
            horizontal_alignment,
            vertical_alignment,
            max_size,
        });
    }

    fn measure_text(&mut self, text: &str, _font_family: Option<&str>, font_size: f64, _font_weight: f64) -> PlotterSize {
        let size = self.measurer.measure(text, font_size);
        self.measured.push((text.to_string(), font_size, size));
        size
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
        self.calls.push(DrawCall::Image {
            image_size: (source.width(), source.height()),
            source: [src_x, src_y, src_width, src_height],
            destination: [dest_x, dest_y, dest_width, dest_height],
            opacity,
            interpolate,
        });
    }

    fn set_tool_tip(&mut self, text: &str) {
        if self.record_tool_tips {
            self.calls.push(DrawCall::ToolTip(text.to_string()));
        }
    }

    fn push_clip(&mut self, clipping_rectangle: PlotterRect) {
        self.clip_depth += 1;
        self.calls.push(DrawCall::PushClip(clipping_rectangle));
    }

    fn pop_clip(&mut self) {
        self.clip_depth = self.clip_depth.saturating_sub(1);
        self.calls.push(DrawCall::PopClip);
    }

    fn clip_count(&self) -> usize {
        self.clip_depth
    }

    fn clean_up(&mut self) {
        self.calls.push(DrawCall::CleanUp);
    }
}
