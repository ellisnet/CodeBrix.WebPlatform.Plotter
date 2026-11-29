//! `SvgRenderContext`: the [`RenderContext`] that writes what a plot draws as an SVG document
//! (C# `SvgRenderContext`, the twin of the .NET library's dependency-free SVG writer).
//! Browser-free: it builds a string, so it runs (and is tested) on the host.

use std::collections::HashSet;

use codebrix_webgpu_animation::kurbo::{Affine, Rect};

use super::svg_writer::{attribute, escape_text, number, number_attribute, paint, write_base64, write_number};
use crate::rendering::png::encode_png;
use crate::rendering::webgpu_geometry::{is_axis_aligned, is_dashed, segments_axis_aligned, COORDINATE_LIMIT};
use crate::rendering::webgpu_text::TextCache;
use crate::rendering::{FontTextMeasurer, RenderContext};
use crate::foundation::is_positive;
use crate::{EdgeRenderingMode, HorizontalAlignment, LineJoin, PlotterColor, PlotterError, PlotterImage, PlotterRect, PlotterSize, ScreenPoint, VerticalAlignment};

/// How an [`SvgRenderContext`] writes text (no C# counterpart: the .NET writer has text only).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SvgTextMode {
    /// SVG `<text>` elements naming the font family, size and weight (the default): small files
    /// whose text stays text (selectable, searchable), placed exactly where the live plot puts it,
    /// but drawn by the VIEWER in the font of that family it has (an SVG names fonts, it does not
    /// carry them), so the viewer needs the family the model names.
    #[default]
    Text,
    /// Every text as the filled glyph OUTLINES of the font it is measured with (`<path>`
    /// elements): exactly the shapes the live plot draws, in every viewer, with no font needed -
    /// larger files, and the text is no longer text.
    Outlines,
}

/// A group the context has open: a clip (`push_clip`) or a tool tip (`set_tool_tip`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Group {
    Clip,
    ToolTip,
}

/// The render context writing SVG (C# `SvgRenderContext`): everything a plot draws becomes SVG
/// elements, in CSS pixels (the plot's screen units: one unit is one SVG user unit), top-left
/// origin, y down.
///
/// - LINES: `<polyline>` (broken where a point is not finite), separate segments as one `<path>`,
///   polygons as `<polygon>`; the stroke's width, join (`stroke-linejoin`), butt caps (SVG's
///   default) and the line style's dash array (given in multiples of the thickness, as everywhere
///   in the library, written in user units).
/// - COLOURS: straight-alpha sRGB, `#rrggbb` with `fill-opacity` / `stroke-opacity` for a
///   see-through colour; an invisible colour is `none` (nothing drawn).
/// - EDGES: a call the WebGPU context would snap to device pixels (`PreferSharpness`,
///   `PreferSpeed`, and `Adaptive` for straight horizontal and vertical edges) is written with
///   `shape-rendering="crispEdges"`; the coordinates themselves are never rounded (the output has
///   no device pixels).
/// - TEXT: measured with the context's [`FontTextMeasurer`] (so the layout of the document is the
///   layout of the live plot) and written as [`SvgTextMode`] says, placed by both alignments and
///   rotated about the anchor as on screen. No font registered, or a family the registry lacks:
///   the text is NOT written and the error is handed over in
///   [`take_error`](RenderContext::take_error) (the model reports it as its last plot error);
///   characters the font lacks are reported once per font and character.
/// - PICTURES: embedded as PNG data (`data:image/png;base64,...`), each picture encoded once.
/// - CLIPS: `<clipPath>` rectangles with a `<g clip-path="...">` group per clip, nested; a clip
///   left open is closed when the document is finished.
/// - TOOL TIPS ([`set_write_tool_tips`](Self::set_write_tool_tips), on by default): what is drawn
///   after `set_tool_tip(text)`, up to the next `set_tool_tip`, is grouped under a `<title>` with
///   that text (a viewer shows it on hover) - also inside and after a clip pushed meanwhile.
///
/// USE: [`new`](Self::new), `model.render(&mut context, rect)`, then [`finish`](Self::finish)
/// for the document - or let [`SvgExporter`](super::SvgExporter) do all of it.
pub struct SvgRenderContext {
    width: f64,
    height: f64,
    body: String,
    measurer: FontTextMeasurer,
    text_mode: SvgTextMode,
    id_prefix: String,
    next_id: usize,
    groups: Vec<Group>,
    clip_depth: usize,
    write_tool_tips: bool,
    /// The tool tip in force (set by `set_tool_tip`; its group is opened before the next element).
    tool_tip: String,
    error: Option<PlotterError>,
    reported_missing: HashSet<(String, char)>,
    texts: TextCache,
    images: Vec<(PlotterImage, String)>,
}

impl std::fmt::Debug for SvgRenderContext {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SvgRenderContext").field("width", &self.width).field("height", &self.height).field("text_mode", &self.text_mode).field("clip_depth", &self.clip_depth).field("bytes", &self.body.len()).finish_non_exhaustive()
    }
}

impl SvgRenderContext {
    /// A context for a document of `width` x `height` user units (CSS pixels) whose text is
    /// measured - and, as outlines, shaped - with `text_measurer` (C# `TextMeasurer`; the same
    /// measurer as the live plot's gives the live plot's layout).
    pub fn new(width: f64, height: f64, text_measurer: FontTextMeasurer) -> SvgRenderContext {
        SvgRenderContext {
            width: if width.is_finite() && width > 0.0 { width } else { 0.0 },
            height: if height.is_finite() && height > 0.0 { height } else { 0.0 },
            body: String::new(),
            measurer: text_measurer,
            text_mode: SvgTextMode::Text,
            id_prefix: "plot".to_string(),
            next_id: 0,
            groups: Vec::new(),
            clip_depth: 0,
            write_tool_tips: true,
            tool_tip: String::new(),
            error: None,
            reported_missing: HashSet::new(),
            texts: TextCache::default(),
            images: Vec::new(),
        }
    }

    /// How text is written (default [`SvgTextMode::Text`]).
    pub fn set_text_mode(&mut self, mode: SvgTextMode) {
        self.text_mode = mode;
    }

    /// How text is written.
    pub fn text_mode(&self) -> SvgTextMode {
        self.text_mode
    }

    /// The start of every id the document defines (default `"plot"`: `plot-clip-1`, ...). Give
    /// each of several SVG documents shown inline in ONE HTML page a prefix of its own, or their
    /// clip ids would collide. Characters other than ASCII letters, digits, `-` and `_` are left
    /// out (an empty prefix stays `"plot"`).
    pub fn set_id_prefix(&mut self, prefix: &str) {
        let cleaned: String = prefix.chars().filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_').collect();
        self.id_prefix = if cleaned.is_empty() || cleaned.starts_with(|c: char| c.is_ascii_digit() || c == '-') { format!("plot{cleaned}") } else { cleaned };
    }

    /// True (the default) to write tool tips as `<title>` elements.
    pub fn set_write_tool_tips(&mut self, write: bool) {
        self.write_tool_tips = write;
    }

    /// The measurer text is measured with.
    pub fn measurer(&self) -> &FontTextMeasurer {
        &self.measurer
    }

    /// The document's size in user units.
    pub fn size(&self) -> PlotterSize {
        PlotterSize::new(self.width, self.height)
    }

    /// The elements written so far (the document's body, groups still open left open).
    pub fn body(&self) -> &str {
        &self.body
    }

    /// The finished document: the groups still open are closed, the elements wrapped in the
    /// `<svg>` element (with `width`, `height` and a `viewBox` of the context's size). With
    /// `is_document` (C# `IsDocument`) an XML declaration comes first (a file of its own);
    /// without it the result is the `<svg>` element alone (to put inline into an HTML page).
    pub fn finish(mut self, is_document: bool) -> String {
        for _ in 0..self.groups.len() {
            self.body.push_str("</g>\n");
        }
        self.groups.clear();
        let mut out = String::with_capacity(self.body.len() + 256);
        if is_document {
            out.push_str("<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"no\"?>\n");
        }
        out.push_str("<svg xmlns=\"http://www.w3.org/2000/svg\" xmlns:xlink=\"http://www.w3.org/1999/xlink\" version=\"1.1\"");
        number_attribute(&mut out, "width", self.width);
        number_attribute(&mut out, "height", self.height);
        let view_box = format!("0 0 {} {}", number(self.width), number(self.height));
        attribute(&mut out, "viewBox", &view_box);
        out.push_str(">\n");
        out.push_str(&self.body);
        out.push_str("</svg>\n");
        out
    }

    /// Opens the group of the tool tip in force, when it is not open yet: called before every
    /// element is written.
    fn begin_element(&mut self) {
        if self.tool_tip.is_empty() || self.groups.last() == Some(&Group::ToolTip) {
            return;
        }
        self.body.push_str("<g><title>");
        escape_text(&mut self.body, &self.tool_tip);
        self.body.push_str("</title>\n");
        self.groups.push(Group::ToolTip);
    }

    /// Closes the tool tip's group when it is open (it is always the innermost group).
    fn close_tool_tip(&mut self) {
        if self.groups.last() == Some(&Group::ToolTip) {
            self.groups.pop();
            self.body.push_str("</g>\n");
        }
    }

    fn fail(&mut self, error: PlotterError) {
        if self.error.is_none() {
            self.error = Some(error);
        }
    }

    fn new_id(&mut self, kind: &str) -> String {
        self.next_id += 1;
        format!("{}-{kind}-{}", self.id_prefix, self.next_id)
    }

    /// ` shape-rendering="crispEdges"` where the WebGPU context would snap to device pixels.
    fn edges(&mut self, mode: EdgeRenderingMode, axis_aligned: bool) {
        let sharp = match mode {
            EdgeRenderingMode::PreferSharpness | EdgeRenderingMode::PreferSpeed => true,
            EdgeRenderingMode::Adaptive => axis_aligned,
            EdgeRenderingMode::Automatic | EdgeRenderingMode::PreferGeometricAccuracy => false,
        };
        if sharp {
            self.body.push_str(" shape-rendering=\"crispEdges\"");
        }
    }

    /// The stroke's attributes (`stroke="none"` when it draws nothing).
    fn stroke(&mut self, color: PlotterColor, thickness: f64, dash_array: Option<&[f64]>, join: LineJoin) {
        if color.is_invisible() || !is_positive(thickness) || !thickness.is_finite() {
            self.body.push_str(" stroke=\"none\"");
            return;
        }
        paint(&mut self.body, "stroke", color);
        number_attribute(&mut self.body, "stroke-width", thickness);
        match join {
            LineJoin::Miter => {}
            LineJoin::Round => self.body.push_str(" stroke-linejoin=\"round\""),
            LineJoin::Bevel => self.body.push_str(" stroke-linejoin=\"bevel\""),
        }
        if let Some(d) = dash_array.filter(|d| is_dashed(Some(d))) {
            let list: Vec<String> = d.iter().map(|v| number(v * thickness)).collect();
            attribute(&mut self.body, "stroke-dasharray", &list.join(" "));
        }
    }

    /// Writes ` points="x,y x,y ..."` of finite points.
    fn points(&mut self, points: &[ScreenPoint]) {
        self.body.push_str(" points=\"");
        for (i, p) in points.iter().enumerate() {
            if i > 0 {
                self.body.push(' ');
            }
            write_number(&mut self.body, p.x);
            self.body.push(',');
            write_number(&mut self.body, p.y);
        }
        self.body.push('"');
    }

    fn polyline(&mut self, run: &[ScreenPoint], stroke: PlotterColor, thickness: f64, edge_rendering_mode: EdgeRenderingMode, dash_array: Option<&[f64]>, line_join: LineJoin) {
        self.begin_element();
        self.body.push_str("<polyline fill=\"none\"");
        self.stroke(stroke, thickness, dash_array, line_join);
        self.edges(edge_rendering_mode, is_axis_aligned(run));
        self.points(run);
        self.body.push_str("/>\n");
    }

    /// The `data:` address of a picture, encoded once per pixel buffer.
    fn image_address(&mut self, image: &PlotterImage) -> Option<String> {
        if let Some((_, address)) = self.images.iter().find(|(known, _)| known.shares_pixels_with(image)) {
            return Some(address.clone());
        }
        match encode_png(image.width(), image.height(), image.pixels(), None) {
            Ok(bytes) => {
                let mut address = String::from("data:image/png;base64,");
                write_base64(&mut address, &bytes);
                self.images.push((image.clone(), address.clone()));
                Some(address)
            }
            Err(e) => {
                self.fail(PlotterError::new(format!("cannot write a picture into the SVG document: {e}")));
                None
            }
        }
    }

    /// Reports the characters a font lacks, once per font and character.
    fn report_missing(&mut self, family: &str, missing: &[char], text: &str) {
        let new_missing: Vec<char> = missing.iter().copied().filter(|c| self.reported_missing.insert((family.to_string(), *c))).collect();
        if !new_missing.is_empty() {
            let list: String = new_missing.iter().map(|c| format!("'{c}' (U+{:04X})", *c as u32)).collect::<Vec<_>>().join(", ");
            self.fail(PlotterError::new(format!(
                "the font \"{family}\" has no glyph for {list} in \"{text}\": written as the font's missing-glyph box; register a font that has them (reported once per font and character)"
            )));
        }
    }

    /// Opens the group of a placed text block: `translate(anchor) rotate(r) translate(alignment)`,
    /// and, when the text is larger than `max_size`, a clip of that size in the block's own space.
    /// Returns how many groups to close.
    fn open_text_block(&mut self, p: ScreenPoint, size: PlotterSize, rotation: f64, horizontal_alignment: HorizontalAlignment, vertical_alignment: VerticalAlignment, max_size: Option<PlotterSize>) -> usize {
        // Alignment before rotation, about the anchor (C#'s rule), with the MEASURED size.
        let dx = -size.width * (horizontal_alignment as i32 as f64 + 1.0) / 2.0;
        let dy = -size.height * (vertical_alignment as i32 as f64 + 1.0) / 2.0;
        self.begin_element();
        let rotation = if rotation.is_finite() { rotation } else { 0.0 };
        let mut transform = format!("translate({},{})", number(p.x), number(p.y));
        if rotation != 0.0 {
            transform.push_str(&format!(" rotate({})", number(rotation)));
        }
        if dx != 0.0 || dy != 0.0 {
            transform.push_str(&format!(" translate({},{})", number(dx), number(dy)));
        }
        self.body.push_str("<g");
        attribute(&mut self.body, "transform", &transform);
        self.body.push_str(">\n");
        // Never an absurd or non-finite size (the title's f64::MAX height): render_helpers::text_clip_box.
        if let Some((x0, y0, x1, y1)) = crate::rendering::render_helpers::text_clip_box(size, max_size) {
            let id = self.new_id("clip");
            self.body.push_str("<clipPath");
            attribute(&mut self.body, "id", &id);
            self.body.push_str("><rect");
            number_attribute(&mut self.body, "x", x0);
            number_attribute(&mut self.body, "y", y0);
            number_attribute(&mut self.body, "width", x1 - x0);
            number_attribute(&mut self.body, "height", y1 - y0);
            self.body.push_str("/></clipPath>\n<g");
            attribute(&mut self.body, "clip-path", &format!("url(#{id})"));
            self.body.push_str(">\n");
            return 2;
        }
        1
    }

    /// Text as glyph outlines (the shapes the WebGPU context fills).
    #[allow(clippy::too_many_arguments)]
    fn text_as_outlines(&mut self, p: ScreenPoint, text: &str, fill: PlotterColor, font_family: Option<&str>, font_size: f64, font_weight: f64, rotation: f64, horizontal_alignment: HorizontalAlignment, vertical_alignment: VerticalAlignment, max_size: Option<PlotterSize>) {
        let laid_out = match self.texts.get(&self.measurer, text, font_family, font_size, font_weight, horizontal_alignment) {
            Ok(t) => t,
            Err(e) => {
                self.fail(e);
                return;
            }
        };
        let family = laid_out.family.clone();
        self.report_missing(&family, &laid_out.missing, text);
        if laid_out.outline.elements().is_empty() {
            return;
        }
        let groups = self.open_text_block(p, laid_out.size, rotation, horizontal_alignment, vertical_alignment, max_size);
        self.body.push_str("<path");
        paint(&mut self.body, "fill", fill);
        self.body.push_str(" d=\"");
        super::svg_writer::write_path_data(&mut self.body, &laid_out.outline, Affine::IDENTITY);
        self.body.push_str("\"/>\n");
        for _ in 0..groups {
            self.body.push_str("</g>\n");
        }
    }

    /// Text as `<text>` elements, one per line, at the lines' baselines as the text engine lays
    /// them out.
    #[allow(clippy::too_many_arguments)]
    fn text_as_text(&mut self, p: ScreenPoint, text: &str, fill: PlotterColor, font_family: Option<&str>, font_size: f64, font_weight: f64, rotation: f64, horizontal_alignment: HorizontalAlignment, vertical_alignment: VerticalAlignment, max_size: Option<PlotterSize>) {
        use codebrix_webgpu_animation::text::{TextAlign, TextLayoutEngine, TextLayoutOptions};
        let size = match self.measurer.measure_text(text, font_family, font_size, font_weight) {
            Ok(s) => s,
            Err(e) => {
                self.fail(e);
                return;
            }
        };
        let resolved = self.measurer.resolve_family(font_family, font_weight);
        let options = TextLayoutOptions {
            align: match horizontal_alignment {
                HorizontalAlignment::Left => TextAlign::Left,
                HorizontalAlignment::Center => TextAlign::Center,
                HorizontalAlignment::Right => TextAlign::Right,
            },
            ..Default::default()
        };
        let layout = match TextLayoutEngine::layout(self.measurer.fonts(), text, font_size as f32, resolved.as_deref(), Some(&options)) {
            Ok(l) => l,
            Err(e) => {
                self.fail(PlotterError::new(format!("cannot write text: {e}")));
                return;
            }
        };
        let first_registered = self.measurer.fonts().get_registered_family_names().into_iter().next().unwrap_or_default();
        let mut missing: Vec<char> = layout.missing_characters().iter().map(|m| m.character).collect();
        missing.dedup();
        self.report_missing(resolved.as_deref().unwrap_or(&first_registered), &missing, text);
        // The family the MODEL names (the viewer's fonts are looked up by it), the registry's
        // first family when it names none.
        let family = font_family.filter(|f| !f.is_empty()).map(str::to_string).unwrap_or(first_registered);
        let groups = self.open_text_block(p, size, rotation, horizontal_alignment, vertical_alignment, max_size);
        self.body.push_str("<g xml:space=\"preserve\"");
        if !family.is_empty() {
            attribute(&mut self.body, "font-family", &super::svg_writer::css_family(&family));
        }
        number_attribute(&mut self.body, "font-size", font_size);
        if font_weight.is_finite() && font_weight > 0.0 && font_weight != 400.0 {
            number_attribute(&mut self.body, "font-weight", font_weight.round().clamp(1.0, 1000.0));
        }
        paint(&mut self.body, "fill", fill);
        self.body.push_str(">\n");
        let (anchor, x) = match horizontal_alignment {
            HorizontalAlignment::Left => (None, 0.0),
            HorizontalAlignment::Center => (Some("middle"), size.width / 2.0),
            HorizontalAlignment::Right => (Some("end"), size.width),
        };
        for line in layout.lines() {
            let start = line.text_index().min(text.len());
            let end = (line.text_index() + line.text_length()).min(text.len());
            let Some(content) = text.get(start..end) else { continue };
            let content = content.trim_end_matches(['\n', '\r']);
            if content.is_empty() {
                continue;
            }
            self.body.push_str("<text");
            number_attribute(&mut self.body, "x", x);
            number_attribute(&mut self.body, "y", line.baseline() as f64);
            if let Some(a) = anchor {
                attribute(&mut self.body, "text-anchor", a);
            }
            self.body.push('>');
            escape_text(&mut self.body, content);
            self.body.push_str("</text>\n");
        }
        self.body.push_str("</g>\n");
        for _ in 0..groups {
            self.body.push_str("</g>\n");
        }
    }
}

/// A rectangle with its edges clamped to ±1e7 CSS pixels: an infinite side (an infinite left or
/// width, as `PlotterRect::EVERYTHING` has) reaches the limit instead of making a NaN edge; `None`
/// for a NaN edge.
fn clamped_rect(r: PlotterRect) -> Option<Rect> {
    let clamp = |v: f64| v.clamp(-COORDINATE_LIMIT, COORDINATE_LIMIT);
    let far = |start: f64, size: f64| if size == f64::INFINITY { COORDINATE_LIMIT } else { clamp(start + size) };
    let (x0, y0, x1, y1) = (clamp(r.left), clamp(r.top), far(r.left, r.width), far(r.top, r.height));
    if [x0, y0, x1, y1].iter().any(|v| v.is_nan()) {
        return None;
    }
    Some(Rect::new(x0, y0, x1, y1))
}

/// True for a point that can be written.
fn finite(p: &ScreenPoint) -> bool {
    p.x.is_finite() && p.y.is_finite()
}

impl RenderContext for SvgRenderContext {
    fn renders_to_screen(&self) -> bool {
        false
    }

    fn draw_ellipse(&mut self, extents: PlotterRect, fill: PlotterColor, stroke: PlotterColor, thickness: f64, edge_rendering_mode: EdgeRenderingMode) {
        if fill.is_invisible() && (stroke.is_invisible() || !is_positive(thickness)) {
            return;
        }
        let Some(r) = clamped_rect(extents) else { return };
        if !(r.width() > 0.0 && r.height() > 0.0) {
            return;
        }
        self.begin_element();
        self.body.push_str("<ellipse");
        number_attribute(&mut self.body, "cx", (r.x0 + r.x1) / 2.0);
        number_attribute(&mut self.body, "cy", (r.y0 + r.y1) / 2.0);
        number_attribute(&mut self.body, "rx", r.width() / 2.0);
        number_attribute(&mut self.body, "ry", r.height() / 2.0);
        paint(&mut self.body, "fill", fill);
        self.stroke(stroke, thickness, None, LineJoin::Miter);
        self.edges(edge_rendering_mode, false);
        self.body.push_str("/>\n");
    }

    fn draw_line(&mut self, points: &[ScreenPoint], stroke: PlotterColor, thickness: f64, edge_rendering_mode: EdgeRenderingMode, dash_array: Option<&[f64]>, line_join: LineJoin) {
        if stroke.is_invisible() || !is_positive(thickness) || points.len() < 2 {
            return;
        }
        // Broken where a point is not finite; a piece of one point draws nothing.
        for run in points.split(|p| !finite(p)) {
            if run.len() >= 2 {
                self.polyline(run, stroke, thickness, edge_rendering_mode, dash_array, line_join);
            }
        }
    }

    fn draw_line_segments(&mut self, points: &[ScreenPoint], stroke: PlotterColor, thickness: f64, edge_rendering_mode: EdgeRenderingMode, dash_array: Option<&[f64]>, line_join: LineJoin) {
        if stroke.is_invisible() || !is_positive(thickness) {
            return;
        }
        let pairs: Vec<&[ScreenPoint; 2]> = points.as_chunks::<2>().0.iter().filter(|w| finite(&w[0]) && finite(&w[1])).collect();
        if pairs.is_empty() {
            return;
        }
        let mut d = String::new();
        for (i, w) in pairs.iter().enumerate() {
            if i > 0 {
                d.push(' ');
            }
            d.push('M');
            write_number(&mut d, w[0].x);
            d.push(',');
            write_number(&mut d, w[0].y);
            d.push_str(" L");
            write_number(&mut d, w[1].x);
            d.push(',');
            write_number(&mut d, w[1].y);
        }
        self.begin_element();
        self.body.push_str("<path fill=\"none\"");
        self.stroke(stroke, thickness, dash_array, line_join);
        self.edges(edge_rendering_mode, segments_axis_aligned(points));
        self.body.push_str(" d=\"");
        self.body.push_str(&d);
        self.body.push_str("\"/>\n");
    }

    fn draw_polygon(&mut self, points: &[ScreenPoint], fill: PlotterColor, stroke: PlotterColor, thickness: f64, edge_rendering_mode: EdgeRenderingMode, dash_array: Option<&[f64]>, line_join: LineJoin) {
        if fill.is_invisible() && (stroke.is_invisible() || !is_positive(thickness)) {
            return;
        }
        let kept: Vec<ScreenPoint> = points.iter().copied().filter(finite).collect();
        if kept.len() < 2 {
            return;
        }
        self.begin_element();
        self.body.push_str("<polygon");
        paint(&mut self.body, "fill", fill);
        self.stroke(stroke, thickness, dash_array, line_join);
        self.edges(edge_rendering_mode, is_axis_aligned(&kept));
        self.points(&kept);
        self.body.push_str("/>\n");
    }

    fn draw_rectangle(&mut self, rectangle: PlotterRect, fill: PlotterColor, stroke: PlotterColor, thickness: f64, edge_rendering_mode: EdgeRenderingMode) {
        if fill.is_invisible() && (stroke.is_invisible() || !is_positive(thickness)) {
            return;
        }
        let Some(r) = clamped_rect(rectangle) else { return };
        if !(r.width() >= 0.0 && r.height() >= 0.0) {
            return;
        }
        self.begin_element();
        self.body.push_str("<rect");
        number_attribute(&mut self.body, "x", r.x0);
        number_attribute(&mut self.body, "y", r.y0);
        number_attribute(&mut self.body, "width", r.width());
        number_attribute(&mut self.body, "height", r.height());
        paint(&mut self.body, "fill", fill);
        self.stroke(stroke, thickness, None, LineJoin::Miter);
        self.edges(edge_rendering_mode, true);
        self.body.push_str("/>\n");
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
        if text.is_empty() || fill.is_invisible() || !is_positive(font_size) || !font_size.is_finite() || !finite(&p) {
            return;
        }
        match self.text_mode {
            SvgTextMode::Text => self.text_as_text(p, text, fill, font_family, font_size, font_weight, rotation, horizontal_alignment, vertical_alignment, max_size),
            SvgTextMode::Outlines => self.text_as_outlines(p, text, fill, font_family, font_size, font_weight, rotation, horizontal_alignment, vertical_alignment, max_size),
        }
    }

    fn measure_text(&mut self, text: &str, font_family: Option<&str>, font_size: f64, font_weight: f64) -> PlotterSize {
        match self.measurer.measure_text(text, font_family, font_size, font_weight) {
            Ok(size) => size,
            Err(e) => {
                self.fail(e);
                PlotterSize::EMPTY
            }
        }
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
        let values = [src_x, src_y, src_width, src_height, dest_x, dest_y, dest_width, dest_height];
        if values.iter().any(|v| !v.is_finite()) || ![src_width, src_height, dest_width, dest_height, opacity].into_iter().all(|v| v > 0.0) {
            return;
        }
        let Some(address) = self.image_address(source) else { return };
        self.begin_element();
        // A viewport at the destination showing the source rectangle of the whole picture,
        // stretched (a nested <svg> clips to its viewport).
        self.body.push_str("<svg");
        number_attribute(&mut self.body, "x", dest_x);
        number_attribute(&mut self.body, "y", dest_y);
        number_attribute(&mut self.body, "width", dest_width);
        number_attribute(&mut self.body, "height", dest_height);
        let view_box = format!("{} {} {} {}", number(src_x), number(src_y), number(src_width), number(src_height));
        attribute(&mut self.body, "viewBox", &view_box);
        self.body.push_str(" preserveAspectRatio=\"none\" overflow=\"hidden\"><image x=\"0\" y=\"0\"");
        number_attribute(&mut self.body, "width", source.width() as f64);
        number_attribute(&mut self.body, "height", source.height() as f64);
        self.body.push_str(" preserveAspectRatio=\"none\"");
        if opacity < 1.0 {
            number_attribute(&mut self.body, "opacity", opacity);
        }
        if !interpolate {
            self.body.push_str(" image-rendering=\"optimizeSpeed\"");
        }
        self.body.push_str(" xlink:href=\"");
        self.body.push_str(&address);
        self.body.push_str("\"/></svg>\n");
    }

    /// The tool tip in force for everything drawn after it, until the next one (an empty text
    /// ends it) - across clips: a tool tip set before a clip covers what is drawn inside it, one
    /// set inside a clip goes on after it. Its `<title>` group is opened before the next element
    /// is written and closed before a clip opens or closes (and reopened inside / after it), so
    /// a tool tip never stays open around elements drawn after the next `set_tool_tip`.
    fn set_tool_tip(&mut self, text: &str) {
        if !self.write_tool_tips || text == self.tool_tip {
            return;
        }
        self.close_tool_tip();
        self.tool_tip.clear();
        self.tool_tip.push_str(text);
    }

    fn push_clip(&mut self, clipping_rectangle: PlotterRect) {
        self.close_tool_tip();
        let r = clamped_rect(clipping_rectangle).unwrap_or_default();
        let id = self.new_id("clip");
        self.body.push_str("<clipPath");
        attribute(&mut self.body, "id", &id);
        self.body.push_str("><rect");
        number_attribute(&mut self.body, "x", r.x0);
        number_attribute(&mut self.body, "y", r.y0);
        number_attribute(&mut self.body, "width", r.width().max(0.0));
        number_attribute(&mut self.body, "height", r.height().max(0.0));
        self.body.push_str("/></clipPath>\n<g");
        attribute(&mut self.body, "clip-path", &format!("url(#{id})"));
        self.body.push_str(">\n");
        self.groups.push(Group::Clip);
        self.clip_depth += 1;
    }

    fn pop_clip(&mut self) {
        if self.clip_depth == 0 {
            return;
        }
        // The tool tip's group closes before the clip (and opens again for what follows).
        self.close_tool_tip();
        while let Some(group) = self.groups.pop() {
            self.body.push_str("</g>\n");
            if group == Group::Clip {
                break;
            }
        }
        self.clip_depth -= 1;
    }

    fn clip_count(&self) -> usize {
        self.clip_depth
    }

    fn clean_up(&mut self) {
        // A plot that left a clip (or a tool tip) open would leave the groups unbalanced.
        for _ in 0..self.groups.len() {
            self.body.push_str("</g>\n");
        }
        self.groups.clear();
        self.clip_depth = 0;
        self.tool_tip.clear();
    }

    fn take_error(&mut self) -> Option<PlotterError> {
        self.error.take()
    }
}
