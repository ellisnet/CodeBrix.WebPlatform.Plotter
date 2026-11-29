//! The grid-series and colour-axis models the .NET library was observed drawing (the observation program
//! `Program.cs`, sections heatmap, vector, rectangle, coloraxes, round2), rebuilt
//! with this crate and compared call for call with the recording context: every number to 1e-9
//! (relative), every other token exactly, pictures pixel for pixel. Deliberate differences are
//! left out of the table (listed in the series' documents) or patched here with a reason.

use super::tests_observed_data::OBSERVED_GRID_DRAWS;
use super::*;
use crate::axes::{AxisPosition, CategoryColorAxis, LinearAxis, LinearColorAxis, LogarithmicAxis, LogarithmicColorAxis, RangeColorAxis};
use crate::rendering::{DrawCall, RecordingRenderContext, RenderContext};
use crate::series::bar::tests_observed::{expected_lines, format_call, same_line, title_size};
use crate::series::{ScatterPoint, ScatterSeries};
use crate::utilities::ValueGrid;
use crate::{DataPoint, DataVector, EdgeRenderingMode, HorizontalAlignment, LineJoin, LineStyle, MarkerType, PlotModel, PlotterColor, PlotterColors, PlotterImage, PlotterPalette, PlotterPalettes, PlotterRect, PlotterSize, ScreenPoint, VerticalAlignment};

/// A recording context that also keeps the pixels of every picture drawn.
#[derive(Default)]
pub(crate) struct PixelRecorder {
    pub(crate) inner: RecordingRenderContext,
    pub(crate) images: Vec<PlotterImage>,
}

impl RenderContext for PixelRecorder {
    fn draw_ellipse(&mut self, e: PlotterRect, f: PlotterColor, s: PlotterColor, t: f64, m: EdgeRenderingMode) {
        self.inner.draw_ellipse(e, f, s, t, m)
    }
    fn draw_ellipses(&mut self, e: &[PlotterRect], f: PlotterColor, s: PlotterColor, t: f64, m: EdgeRenderingMode) {
        self.inner.draw_ellipses(e, f, s, t, m)
    }
    fn draw_line(&mut self, p: &[ScreenPoint], s: PlotterColor, t: f64, m: EdgeRenderingMode, d: Option<&[f64]>, j: LineJoin) {
        self.inner.draw_line(p, s, t, m, d, j)
    }
    fn draw_line_segments(&mut self, p: &[ScreenPoint], s: PlotterColor, t: f64, m: EdgeRenderingMode, d: Option<&[f64]>, j: LineJoin) {
        self.inner.draw_line_segments(p, s, t, m, d, j)
    }
    fn draw_polygon(&mut self, p: &[ScreenPoint], f: PlotterColor, s: PlotterColor, t: f64, m: EdgeRenderingMode, d: Option<&[f64]>, j: LineJoin) {
        self.inner.draw_polygon(p, f, s, t, m, d, j)
    }
    fn draw_polygons(&mut self, p: &[&[ScreenPoint]], f: PlotterColor, s: PlotterColor, t: f64, m: EdgeRenderingMode, d: Option<&[f64]>, j: LineJoin) {
        self.inner.draw_polygons(p, f, s, t, m, d, j)
    }
    fn draw_rectangle(&mut self, r: PlotterRect, f: PlotterColor, s: PlotterColor, t: f64, m: EdgeRenderingMode) {
        self.inner.draw_rectangle(r, f, s, t, m)
    }
    fn draw_rectangles(&mut self, r: &[PlotterRect], f: PlotterColor, s: PlotterColor, t: f64, m: EdgeRenderingMode) {
        self.inner.draw_rectangles(r, f, s, t, m)
    }
    fn draw_text(&mut self, p: ScreenPoint, text: &str, fill: PlotterColor, font: Option<&str>, size: f64, weight: f64, rotation: f64, h: HorizontalAlignment, v: VerticalAlignment, max: Option<PlotterSize>) {
        self.inner.draw_text(p, text, fill, font, size, weight, rotation, h, v, max)
    }
    fn measure_text(&mut self, text: &str, font: Option<&str>, size: f64, weight: f64) -> PlotterSize {
        self.inner.measure_text(text, font, size, weight)
    }
    fn draw_image(&mut self, source: &PlotterImage, sx: f64, sy: f64, sw: f64, sh: f64, dx: f64, dy: f64, dw: f64, dh: f64, opacity: f64, interpolate: bool) {
        self.images.push(source.clone());
        self.inner.draw_image(source, sx, sy, sw, sh, dx, dy, dw, dh, opacity, interpolate)
    }
    fn push_clip(&mut self, r: PlotterRect) {
        self.inner.push_clip(r)
    }
    fn pop_clip(&mut self) {
        self.inner.pop_clip()
    }
    fn clip_count(&self) -> usize {
        self.inner.clip_count()
    }
    fn clean_up(&mut self) {
        self.inner.clean_up()
    }
}

fn hex(c: PlotterColor) -> String {
    format!("#{:02X}{:02X}{:02X}{:02X}", c.a, c.r, c.g, c.b)
}

/// A picture as the observation program printed it: columns left to right, each top to bottom.
pub(crate) fn pixels_line(img: &PlotterImage) -> String {
    let (w, h) = (img.width() as usize, img.height() as usize);
    let p = img.pixels();
    let columns: Vec<String> = (0..w)
        .map(|x| (0..h).map(|y| {
            let k = (y * w + x) * 4;
            hex(PlotterColor::from_argb(p[k + 3], p[k], p[k + 1], p[k + 2]))
        }).collect::<Vec<_>>().join(" "))
        .collect();
    format!("Pixels [{w},{h}] {}", columns.join(" / "))
}

/// Our lines for a recording, pictures with their pixels.
pub(crate) fn lines_of(rc: &PixelRecorder) -> Vec<String> {
    let mut images = rc.images.iter();
    let mut out = Vec::new();
    for c in &rc.inner.calls {
        if let DrawCall::Image { image_size, source, destination, opacity, interpolate } = c {
            out.push(format!(
                "Image {}x{} src=({},{},{},{}) dest=({},{},{},{}) opacity={} interpolate={}",
                image_size.0, image_size.1, source[0], source[1], source[2], source[3], destination[0], destination[1], destination[2], destination[3], opacity, if *interpolate { "True" } else { "False" }
            ));
            if let Some(img) = images.next() {
                out.push(pixels_line(img));
            }
        } else if let Some(l) = format_call(c) {
            if !l.starts_with("LineSegments n=0 ") {
                out.push(l);
            }
        }
    }
    out
}

/// Compares one table entry with our drawing of `model`.
fn compare(title: &str, observed: &[&str], model: &mut PlotModel, patch: impl Fn(&mut Vec<String>)) -> Result<(), String> {
    let (_, w, h) = title_size(title);
    let mode = observed[0];
    let mut expected = expected_lines(&observed[1..]);
    patch(&mut expected);
    let mut rc = PixelRecorder::default();
    model.render(&mut rc, PlotterRect::new(0.0, 0.0, w, h));
    let all = lines_of(&rc);
    let clips: Vec<usize> = all.iter().enumerate().filter(|(_, l)| l.starts_with("PushClip")).map(|(i, _)| i).collect();
    let second = clips.get(1).copied().unwrap_or(all.len());
    let actual: Vec<String> = match mode {
        "SERIES-ONLY" => {
            let end = (second..all.len()).find(|&i| all[i] == "PopClip").unwrap_or(all.len().saturating_sub(1));
            all.get(second..=end).map(|s| s.to_vec()).unwrap_or_default()
        }
        _ => all[..second].iter().filter(|l| l.starts_with("Rectangle") || l.starts_with("Image") || l.starts_with("Pixels")).cloned().collect(),
    };
    for (i, (e, a)) in expected.iter().zip(&actual).enumerate() {
        if !same_line(e, a) {
            return Err(format!("{title} [{mode}]: line {i} differs\n  .NET: {e}\n  ours: {a}"));
        }
    }
    if expected.len() != actual.len() {
        let more = if expected.len() > actual.len() { format!(".NET has more, next: {}", expected[actual.len()]) } else { format!("ours has more, next: {}", actual[expected.len()]) };
        return Err(format!("{title} [{mode}]: {} lines observed, {} drawn; {more}", expected.len(), actual.len()));
    }
    Ok(())
}

// ----- the models (the observation program's helpers, in Rust) -----

fn xy() -> PlotModel {
    let mut m = PlotModel::new();
    m.axes.push(LinearAxis::new(AxisPosition::Bottom));
    m.axes.push(LinearAxis::new(AxisPosition::Left));
    m
}

fn jet(n: usize) -> LinearColorAxis {
    LinearColorAxis::new(AxisPosition::Right, PlotterPalettes::jet(n))
}

fn grid(w: usize, h: usize, f: impl Fn(usize, usize) -> f64) -> ValueGrid {
    ValueGrid::from_fn(w, h, f)
}

fn small() -> ValueGrid {
    grid(3, 2, |i, j| (i + 10 * j) as f64)
}

fn heat_model(name: &str) -> Option<PlotModel> {
    let mut m = xy();
    m.axes.push(jet(5));
    let mut s = HeatMapSeries::new(0.0, 2.0, 0.0, 1.0, small());
    let rects = HeatMapRenderMethod::Rectangles;
    let edge = HeatMapCoordinateDefinition::Edge;
    let reverse = |m: &mut PlotModel| {
        let c = m.axes[0].common_mut();
        c.start_position = 1.0;
        c.end_position = 0.0;
    };
    let transpose = |m: &mut PlotModel, s: &mut HeatMapSeries| {
        let c = m.axes[0].common_mut();
        c.position = AxisPosition::Left;
        c.key = "xv".into();
        let c = m.axes[1].common_mut();
        c.position = AxisPosition::Bottom;
        c.key = "yh".into();
        s.x_axis_key = "xv".into();
        s.y_axis_key = "yh".into();
    };
    match name {
        "bitmap center no interp" => s.interpolate = false,
        "bitmap center interp" => {}
        "bitmap edge no interp" => {
            s.interpolate = false;
            s.coordinate_definition = edge;
        }
        "bitmap edge interp" => s.coordinate_definition = edge,
        "rects center" => s.render_method = rects,
        "rects edge" => {
            s.render_method = rects;
            s.coordinate_definition = edge;
        }
        "rects labels" => {
            s.render_method = rects;
            s.label_font_size = 0.3;
        }
        "rects labels format plain" => {
            s.render_method = rects;
            s.label_font_size = 0.25;
            s.label_format_string = "0.0".into();
            s.font_size = 20.0;
        }
        "bitmap labels" => s.label_font_size = 0.3,
        "rects reversed x0 x1" => {
            s.x0 = 2.0;
            s.x1 = 0.0;
            s.render_method = rects;
        }
        "rects reversed axis" => {
            reverse(&mut m);
            s.render_method = rects;
        }
        "bitmap transposed" => {
            transpose(&mut m, &mut s);
            s.interpolate = false;
        }
        "rects transposed" => {
            transpose(&mut m, &mut s);
            s.render_method = rects;
        }
        "bitmap zoomed in" => {
            let x = m.axes[0].common_mut();
            x.minimum = 0.5;
            x.maximum = 1.5;
            let y = m.axes[1].common_mut();
            y.minimum = 0.2;
            y.maximum = 0.8;
            s.interpolate = false;
        }
        "bitmap low high" => {
            let ca = m.axes.get_as_mut::<LinearColorAxis>(2)?;
            ca.minimum = 5.0;
            ca.maximum = 11.0;
            ca.low_color = PlotterColors::BLACK;
            ca.high_color = PlotterColors::WHITE;
            s.interpolate = false;
        }
        "bitmap selected" => {
            s.interpolate = false;
            s.select();
        }
        "rects selected" => {
            s.render_method = rects;
            s.select();
        }
        "bitmap titled" => {
            s.title = "heat".into();
            s.interpolate = false;
        }
        "bitmap NaN cell" | "rects NaN cell" => {
            m.axes.get_as_mut::<LinearColorAxis>(2)?.invalid_number_color = PlotterColors::PINK;
            s.data = grid(3, 2, |i, j| if i == 1 && j == 0 { f64::NAN } else { (i + 10 * j) as f64 });
            if name.starts_with("rects") {
                s.render_method = rects;
                s.label_font_size = 0.2;
            } else {
                s.interpolate = false;
            }
        }
        "cache first" => s.interpolate = false,
        "default axes" => {
            let mut m = PlotModel::new();
            m.axes.push(jet(5));
            m.series.push(HeatMapSeries::new(0.0, 2.0, 0.0, 1.0, small()));
            return Some(m);
        }
        _ => {
            // The logarithmic models: "log<x|y|xy> <bitmap|rects> [edge] [interp]".
            let parts: Vec<&str> = name.split(' ').collect();
            let (logx, logy) = match *parts.first()? {
                "logx" => (true, false),
                "logy" => (false, true),
                "logxy" => (true, true),
                _ => return None,
            };
            let mut m = PlotModel::new();
            if logx {
                m.axes.push(LogarithmicAxis::new(AxisPosition::Bottom));
            } else {
                m.axes.push(LinearAxis::new(AxisPosition::Bottom));
            }
            if logy {
                m.axes.push(LogarithmicAxis::new(AxisPosition::Left));
            } else {
                m.axes.push(LinearAxis::new(AxisPosition::Left));
            }
            m.axes.push(jet(5));
            let mut s = HeatMapSeries::new(1.0, 100.0, 1.0, 1000.0, grid(3, 4, |i, j| (i + 3 * j) as f64));
            s.interpolate = name.contains("interp");
            if parts[1] == "rects" {
                s.render_method = rects;
            }
            if name.contains("edge") {
                s.coordinate_definition = edge;
            }
            m.series.push(s);
            return Some(m);
        }
    }
    m.series.push(s);
    Some(m)
}

fn vector_items() -> Vec<VectorItem> {
    vec![
        VectorItem::new(DataPoint::new(0.0, 0.0), DataVector::new(1.0, 0.0), 1.0),
        VectorItem::new(DataPoint::new(1.0, 1.0), DataVector::new(0.5, 1.0), 3.0),
        VectorItem::new(DataPoint::new(3.0, 0.5), DataVector::new(-1.0, 0.5), 5.0),
    ]
}

fn vector_model(name: &str) -> Option<PlotModel> {
    let mut m = xy();
    m.axes.push(jet(5));
    let mut s = VectorSeries::from_items(vector_items());
    match name {
        "plain" => {}
        "no colour axis" => {
            m.axes.remove(2);
        }
        "colour" => {
            m.axes.remove(2);
            s.color = PlotterColors::RED;
            s.stroke_thickness = 1.0;
        }
        "head 5 2 veeness 1" => {
            s.arrow_head_length = 5.0;
            s.arrow_head_width = 2.0;
            s.arrow_veeness = 1.0;
        }
        "head position 0" => s.arrow_head_position = 0.0,
        "start position 0.5" => s.arrow_start_position = 0.5,
        "start position 1" => s.arrow_start_position = 1.0,
        "labels" => s.label_font_size = 10.0,
        "labels position 0.5" => {
            s.label_font_size = 8.0;
            s.label_format_string = "0.0".into();
            s.arrow_label_position = 0.5;
        }
        "dash join round" => {
            s.line_style = LineStyle::Dash;
            s.line_join = LineJoin::Round;
        }
        "selected" => s.select(),
        "min segment 50" => s.minimum_segment_length = 50.0,
        "NaN value" => s.items.push(VectorItem::new(DataPoint::new(2.0, 2.0), DataVector::new(0.2, 0.2), f64::NAN)),
        "start point" => s.start_point = DataPoint::new(1.0, 1.0),
        "transposed" => {
            let c = m.axes[0].common_mut();
            c.position = AxisPosition::Left;
            c.key = "xv".into();
            let c = m.axes[1].common_mut();
            c.position = AxisPosition::Bottom;
            c.key = "yh".into();
            s.x_axis_key = "xv".into();
            s.y_axis_key = "yh".into();
        }
        _ => return None,
    }
    m.series.push(s);
    Some(m)
}

fn rectangle_model(name: &str) -> Option<PlotModel> {
    let mut m = xy();
    m.axes.push(jet(5));
    let mut s = RectangleSeries::from_items([RectangleItem::new(0.0, 1.0, 0.0, 1.0, 1.0), RectangleItem::new(2.0, 1.5, 0.5, 2.0, 3.0), RectangleItem::from_points(DataPoint::new(3.0, 3.0), DataPoint::new(4.0, 2.5), 5.0)]);
    match name {
        "plain" => {}
        "selected" => s.select(),
        "NaN value" => s.items.push(RectangleItem::new(4.0, 5.0, 0.0, 1.0, f64::NAN)),
        "reversed axis" => {
            let c = m.axes[1].common_mut();
            c.start_position = 1.0;
            c.end_position = 0.0;
        }
        "transposed" => {
            let c = m.axes[0].common_mut();
            c.position = AxisPosition::Left;
            c.key = "xv".into();
            let c = m.axes[1].common_mut();
            c.position = AxisPosition::Bottom;
            c.key = "yh".into();
            s.x_axis_key = "xv".into();
            s.y_axis_key = "yh".into();
        }
        _ => return None,
    }
    m.series.push(s);
    Some(m)
}

fn three_ranges(a: &mut RangeColorAxis) {
    a.add_range(-5.0, 0.0, PlotterColors::BLUE);
    a.add_range(0.0, 5.0, PlotterColors::GREEN);
    a.add_range(5.0, 10.0, PlotterColors::RED);
}

fn color_axes_model(name: &str) -> Option<PlotModel> {
    let mut m = xy();
    let rgb = || PlotterPalette::new([PlotterColors::RED, PlotterColors::GREEN, PlotterColors::BLUE]);
    let (data, rectangles): (ValueGrid, bool) = if name.starts_with("log") {
        let mut a = LogarithmicColorAxis::new(AxisPosition::Right, PlotterPalettes::jet(5));
        a.key = "c".into();
        match name {
            "log jet5 1..1000" => {
                a.minimum = 1.0;
                a.maximum = 1000.0;
            }
            "log jet5 low high" => {
                a.minimum = 1.0;
                a.maximum = 1000.0;
                a.low_color = PlotterColors::BLACK;
                a.high_color = PlotterColors::WHITE;
                a.invalid_number_color = PlotterColors::PINK;
            }
            "log jet4 render as image" => {
                a.palette = PlotterPalettes::jet(4);
                a.minimum = 1.0;
                a.maximum = 1000.0;
                a.render_as_image = true;
            }
            "log hot3 top" => {
                a.position = AxisPosition::Top;
                a.palette = PlotterPalettes::hot(3);
                a.minimum = 10.0;
                a.maximum = 1000.0;
            }
            "log auto range" => {}
            _ => return None,
        }
        // A deliberate difference of the log axes: one ending at exactly 1000 labels it "1000";
        // .NET draws no label there on 1..1000 and "900" on 10..1000. Written as .NET writes it
        // here, these records match call for call - the margin difference (59.8 against 52.6: one
        // more character of 0.6 x 12) is that label alone.
        // ('log hot3 top', 10..1000, stays out of the table: .NET's last TICK is 900 there, not
        // 1000, so its end label - and so its margin - sits elsewhere: the same difference.)
        let at_1000 = "";
        if name != "log auto range" && name != "log hot3 top" { a.label_formatter = Some(std::rc::Rc::new(move |v: f64| if (v - 1000.0).abs() < 1e-9 { at_1000.to_string() } else { crate::utilities::format_number(v, "").unwrap_or_default() })); }
        m.axes.push(a);
        (grid(3, 2, |i, j| 10f64.powi((i + j) as i32)), false)
    } else if name == "linear image reversed low high" {
        let mut a = LinearColorAxis::new(AxisPosition::Right, PlotterPalettes::jet(4));
        a.key = "c".into();
        a.render_as_image = true;
        a.low_color = PlotterColors::BLACK;
        a.high_color = PlotterColors::WHITE;
        a.start_position = 1.0;
        a.end_position = 0.0;
        m.axes.push(a);
        (grid(3, 2, |i, j| (i + j) as f64), false)
    } else if name.starts_with("category") {
        let mut a = CategoryColorAxis::new(AxisPosition::Right, ["a", "b", "c"], rgb());
        a.key = "c".into();
        match name {
            "category 3 labels" => {}
            "category 3 labels 2 colours" => {
                a.palette = PlotterPalette::new([PlotterColors::RED, PlotterColors::GREEN]);
                a.invalid_category_color = PlotterColors::PINK;
            }
            "category no labels" => a.labels.clear(),
            "category top" => {
                a.position = AxisPosition::Top;
                a.labels = vec!["w".into(), "x".into(), "y".into(), "z".into()];
                a.palette = PlotterPalette::new([PlotterColors::RED, PlotterColors::GREEN, PlotterColors::BLUE, PlotterColors::GRAY]);
            }
            "category tick centered" => a.is_tick_centered = true,
            _ => return None,
        }
        m.axes.push(a);
        (grid(3, 2, |i, j| ((i + j) % 3) as f64), true)
    } else if name.starts_with("range") || name.starts_with("scatter on range") {
        let mut a = RangeColorAxis::new(AxisPosition::Right);
        a.key = "c".into();
        match name {
            "range three" => three_ranges(&mut a),
            "range low high" => {
                a.low_color = PlotterColors::BLACK;
                a.high_color = PlotterColors::MAGENTA;
                a.invalid_number_color = PlotterColors::PINK;
                three_ranges(&mut a);
            }
            "range gap overlap" => {
                a.add_range(0.0, 2.0, PlotterColors::BLUE);
                a.add_range(3.0, 6.0, PlotterColors::GREEN);
                a.add_range(5.0, 8.0, PlotterColors::RED);
            }
            "range top explicit range" => {
                a.position = AxisPosition::Top;
                a.minimum = -2.0;
                a.maximum = 12.0;
                three_ranges(&mut a);
            }
            "range none" => {}
            "range cleared" => {
                a.add_range(0.0, 1.0, PlotterColors::BLUE);
                a.clear_ranges();
                a.add_range(1.0, 2.0, PlotterColors::RED);
            }
            _ => return None,
        }
        m.axes.push(a);
        (grid(3, 2, |i, j| -4.0 + 3.3 * (i + 2 * j) as f64), false)
    } else {
        return None;
    };
    let mut s = HeatMapSeries::new(0.0, 2.0, 0.0, 1.0, data);
    s.color_axis_key = "c".into();
    s.interpolate = false;
    if rectangles {
        s.render_method = HeatMapRenderMethod::Rectangles;
    }
    m.series.push(s);
    Some(m)
}

fn round2_model(name: &str) -> Option<PlotModel> {
    if let Some(p) = name.strip_prefix("label contrast ") {
        let pal = match p {
            "jet5" => PlotterPalettes::jet(5),
            "gray11" => PlotterPalettes::gray(11),
            "viridis9" => PlotterPalettes::viridis(9),
            _ => return None,
        };
        let n = pal.colors.len();
        let mut m = xy();
        let mut a = LinearColorAxis::new(AxisPosition::Right, pal);
        a.minimum = -0.5;
        a.maximum = n as f64 - 0.5;
        m.axes.push(a);
        let mut s = HeatMapSeries::new(0.0, (n - 1) as f64, 0.0, 1.0, grid(n, 2, |i, _| i as f64));
        s.render_method = HeatMapRenderMethod::Rectangles;
        s.label_font_size = 0.2;
        s.interpolate = false;
        m.series.push(s);
        return Some(m);
    }
    match name {
        "bitmap interp labels font" => {
            let mut m = xy();
            m.axes.push(jet(5));
            let mut s = HeatMapSeries::new(0.0, 2.0, 0.0, 1.0, grid(3, 2, |i, j| (i + 5 * j) as f64));
            s.label_font_size = 0.25;
            s.text_color = PlotterColors::GREEN;
            s.font = "Mono".into();
            s.font_weight = 700.0;
            m.series.push(s);
            Some(m)
        }
        "log rect labels" => {
            let mut m = PlotModel::new();
            m.axes.push(LogarithmicAxis::new(AxisPosition::Bottom));
            m.axes.push(LinearAxis::new(AxisPosition::Left));
            m.axes.push(jet(5));
            let mut s = HeatMapSeries::new(1.0, 100.0, 0.0, 1.0, grid(3, 2, |i, j| (i + 5 * j) as f64));
            s.label_font_size = 0.25;
            s.render_method = HeatMapRenderMethod::Rectangles;
            m.series.push(s);
            Some(m)
        }
        _ => None,
    }
}

fn model_named(title: &str) -> Option<PlotModel> {
    let (name, _, _) = title_size(title);
    if let Some(n) = name.strip_prefix("HEATMAP ") {
        heat_model(n)
    } else if let Some(n) = name.strip_prefix("VECTOR ") {
        vector_model(n)
    } else if let Some(n) = name.strip_prefix("RECTANGLE ") {
        rectangle_model(n)
    } else if let Some(n) = name.strip_prefix("COLORAXES ") {
        color_axes_model(n)
    } else if let Some(n) = name.strip_prefix("R2 HEAT ") {
        round2_model(n)
    } else {
        None
    }
}

/// The label colours where this library's contrast rule and .NET's differ (documented in
/// `contrast_color`): .NET writes white on 50 % and 60 % gray (#7F7F7F, #999999), this library
/// black (higher contrast).
fn patch_contrast(title: &str, lines: &mut [String]) {
    let rules: &[(&str, &str)] = &[("gray11", "'5.00'"), ("gray11", "'6.00'")];
    // The formatter prints every font as `*` (the font family is asserted in tests_grid).
    for l in lines.iter_mut() {
        *l = l.replace("font=Mono", "font=*");
    }
    for (model, label) in rules {
        if title.contains(model) {
            for l in lines.iter_mut().filter(|l| l.starts_with(&format!("Text {label}"))) {
                *l = l.replace("fill=#FFFFFFFF", "fill=#FF000000");
            }
        }
    }
}

#[test]
fn the_grid_series_and_colour_axes_draw_the_dotnet_libraries_calls() {
    let mut failures = Vec::new();
    for (title, observed) in OBSERVED_GRID_DRAWS {
        let Some(mut m) = model_named(title) else {
            failures.push(format!("{title}: no model"));
            continue;
        };
        m.update(true);
        if let Err(e) = compare(title, observed, &mut m, |l| patch_contrast(title, l)) {
            failures.push(e);
        }
        if let Some(e) = m.get_last_plot_error() {
            failures.push(format!("{title}: error {}", e.message()));
        }
    }
    assert!(failures.is_empty(), "{} of {} differ:\n{}", failures.len(), OBSERVED_GRID_DRAWS.len(), failures.join("\n"));
}

#[test]
fn a_scatter_series_takes_its_colours_from_a_range_colour_axis() {
    // Observed ("COLORAXES scatter on range low high"): one marker call per palette index in
    // order of first appearance: blue, green, red, high (magenta), low (black).
    let mut m = xy();
    let mut a = RangeColorAxis::new(AxisPosition::Right);
    a.key = "c".into();
    a.low_color = PlotterColors::BLACK;
    a.high_color = PlotterColors::MAGENTA;
    three_ranges(&mut a);
    m.axes.push(a);
    let mut s = ScatterSeries { color_axis_key: "c".into(), marker_type: MarkerType::Circle, ..Default::default() };
    for (x, v) in [(1.0, -3.0), (2.0, 1.0), (3.0, 7.0), (4.0, 20.0), (5.0, -20.0)] {
        s.points.push(ScatterPoint::new(x, x).with_value(v));
    }
    m.series.push(s);
    m.update(true);
    let mut rc = RecordingRenderContext::new();
    m.render(&mut rc, PlotterRect::new(0.0, 0.0, 300.0, 200.0));
    let fills: Vec<PlotterColor> = rc.calls.iter().filter_map(|c| match c {
        DrawCall::Ellipses { fill, .. } => Some(*fill),
        _ => None,
    }).collect();
    assert_eq!(fills, vec![PlotterColors::BLUE, PlotterColors::GREEN, PlotterColors::RED, PlotterColors::MAGENTA, PlotterColors::BLACK]);
}

