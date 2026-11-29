//! The polar and plot-type models the .NET library was observed drawing (the observation program
//! `Program.cs`), rebuilt with this crate and compared call for call with the
//! recording context (every number to 1e-9 relative, every other token exactly), and their
//! layouts (plot area, axis ranges, steps, scales, offsets, margins).

use super::tests_observed_polar_data::{OBSERVED_POLAR_DRAWS, OBSERVED_POLAR_LAYOUTS};
use super::{AngleAxis, AngleAxisFullPlotArea, MagnitudeAxis, MagnitudeAxisFullPlotArea};
use crate::axes::{Axis, AxisLayer, AxisPosition, LinearAxis, TickStyle};
use crate::legends::{Legend, LegendPlacement, LegendPosition};
use crate::rendering::{DrawCall, RecordingRenderContext};
use crate::series::{AreaSeries, InterpolationAlgorithms, LineSeries, ScatterPoint, ScatterSeries};
use crate::{DataPoint, LineStyle, MarkerType, PlotModel, PlotType, PlotterColor, PlotterColors, PlotterRect, PlotterThickness, ScreenPoint};

// ----- the comparer -----

fn points(v: &[ScreenPoint]) -> String {
    let one = |p: &ScreenPoint| format!("({},{})", p.x, p.y);
    if v.len() <= 16 {
        v.iter().map(one).collect::<Vec<_>>().join(" ")
    } else {
        let head: Vec<String> = v[..8].iter().map(one).collect();
        let tail: Vec<String> = v[v.len() - 8..].iter().map(one).collect();
        format!("{} ...{} {}", head.join(" "), v.len(), tail.join(" "))
    }
}

fn color(c: PlotterColor) -> String {
    format!("#{:02X}{:02X}{:02X}{:02X}", c.a, c.r, c.g, c.b)
}

fn rect(r: &PlotterRect) -> String {
    format!("[L{} T{} W{} H{}]", r.left, r.top, r.width, r.height)
}

fn dashes(d: &Option<Vec<f64>>) -> String {
    match d {
        None => "solid".to_string(),
        Some(d) => format!("dash[{}]", d.iter().map(|v| v.to_string()).collect::<Vec<_>>().join(",")),
    }
}

/// One recorded call as the observation program printed it (fonts as `*`).
fn format_call(c: &DrawCall) -> Option<String> {
    Some(match c {
        DrawCall::Line { points: p, stroke, thickness, edge_rendering_mode, dash_array, line_join } => format!("Line n={} {} stroke={} t={} {:?} {} {:?}", p.len(), points(p), color(*stroke), thickness, edge_rendering_mode, dashes(dash_array), line_join),
        DrawCall::LineSegments { points: p, stroke, thickness, edge_rendering_mode, dash_array, line_join } => {
            format!("LineSegments n={} {} stroke={} t={} {:?} {} {:?}", p.len(), points(p), color(*stroke), thickness, edge_rendering_mode, dashes(dash_array), line_join)
        }
        DrawCall::Polygon { points: p, fill, stroke, thickness, edge_rendering_mode, dash_array, line_join } => {
            format!("Polygon n={} {} fill={} stroke={} t={} {:?} {} {:?}", p.len(), points(p), color(*fill), color(*stroke), thickness, edge_rendering_mode, dashes(dash_array), line_join)
        }
        DrawCall::Polygons { polygons, fill, stroke, thickness, edge_rendering_mode } => {
            format!("Polygons n={} fill={} stroke={} t={} {:?} {}", polygons.len(), color(*fill), color(*stroke), thickness, edge_rendering_mode, polygons.iter().map(|p| points(p)).collect::<Vec<_>>().join(" | "))
        }
        DrawCall::Rectangle { rectangle, fill, stroke, thickness, edge_rendering_mode } => format!("Rectangle {} fill={} stroke={} t={} {:?}", rect(rectangle), color(*fill), color(*stroke), thickness, edge_rendering_mode),
        DrawCall::Rectangles { rectangles, fill, stroke, thickness, edge_rendering_mode } => {
            format!("Rectangles n={} fill={} stroke={} t={} {:?} {}", rectangles.len(), color(*fill), color(*stroke), thickness, edge_rendering_mode, rectangles.iter().map(rect).collect::<Vec<_>>().join(" "))
        }
        DrawCall::Ellipse { extents, fill, stroke, thickness, edge_rendering_mode } => format!("Ellipse {} fill={} stroke={} t={} {:?}", rect(extents), color(*fill), color(*stroke), thickness, edge_rendering_mode),
        DrawCall::Ellipses { extents, fill, stroke, thickness, edge_rendering_mode } => {
            format!("Ellipses n={} fill={} stroke={} t={} {:?} {}", extents.len(), color(*fill), color(*stroke), thickness, edge_rendering_mode, extents.iter().map(rect).collect::<Vec<_>>().join(" "))
        }
        DrawCall::Text { position, text, fill, font_size, font_weight, rotation, horizontal_alignment, vertical_alignment, max_size, .. } => format!(
            "Text '{}' at ({},{}) fill={} font=* size={} weight={} rot={} {:?}/{:?} max={}",
            text.replace('\n', "\\n"),
            position.x,
            position.y,
            color(*fill),
            font_size,
            font_weight,
            rotation,
            horizontal_alignment,
            vertical_alignment,
            match max_size {
                None => "none".to_string(),
                Some(s) => format!("{}x{}", s.width, if s.height == f64::MAX { "1.7976931348623157E+308".to_string() } else { s.height.to_string() }),
            }
        ),
        DrawCall::Image { .. } => "Image".to_string(),
        DrawCall::PushClip(r) => format!("PushClip {}", rect(r)),
        DrawCall::PopClip => "PopClip".to_string(),
        DrawCall::ToolTip(_) => return None,
        DrawCall::CleanUp => "CleanUp".to_string(),
    })
}

#[derive(Debug, PartialEq)]
enum Token {
    Number(f64),
    Text(String),
}

/// Splits a line into numbers and the text between them (`#AARRGGBB` colours stay text).
fn tokens(line: &str) -> Vec<Token> {
    let chars: Vec<char> = line.chars().collect();
    let mut out = Vec::new();
    let mut text = String::new();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        let prev_is_word = i > 0 && (chars[i - 1].is_ascii_alphanumeric() || chars[i - 1] == '.');
        if c == '#' {
            text.push(c);
            i += 1;
            while i < chars.len() && chars[i].is_ascii_hexdigit() {
                text.push(chars[i]);
                i += 1;
            }
            continue;
        }
        let starts_number = c.is_ascii_digit() || (c == '-' && i + 1 < chars.len() && chars[i + 1].is_ascii_digit() && !prev_is_word);
        if starts_number {
            if !text.is_empty() {
                out.push(Token::Text(std::mem::take(&mut text)));
            }
            let start = i;
            i += 1;
            while i < chars.len() {
                let d = chars[i];
                if d.is_ascii_digit() || d == '.' {
                    i += 1;
                } else if (d == 'E' || d == 'e') && i + 1 < chars.len() && (chars[i + 1].is_ascii_digit() || ((chars[i + 1] == '+' || chars[i + 1] == '-') && i + 2 < chars.len() && chars[i + 2].is_ascii_digit())) {
                    i += 2;
                } else {
                    break;
                }
            }
            let s: String = chars[start..i].iter().collect();
            out.push(Token::Number(s.parse().unwrap_or(f64::NAN)));
            continue;
        }
        text.push(c);
        i += 1;
    }
    if !text.is_empty() {
        out.push(Token::Text(text));
    }
    out
}

/// True when two lines agree: the same text between the numbers, the numbers within 1e-9
/// (relative to their size, at least 1).
pub(super) fn same_line(expected: &str, actual: &str) -> bool {
    let e = tokens(expected);
    let a = tokens(actual);
    e.len() == a.len()
        && e.iter().zip(&a).all(|(x, y)| match (x, y) {
            (Token::Number(p), Token::Number(q)) => (p - q).abs() <= 1e-9 * p.abs().max(q.abs()).max(1.0) || (p.is_nan() && q.is_nan()),
            (Token::Text(p), Token::Text(q)) => p == q,
            _ => false,
        })
}

/// Our recorded lines for a model drawn at a size.
pub(super) fn actual_lines(model: &mut PlotModel, width: f64, height: f64) -> Vec<String> {
    let mut rc = RecordingRenderContext::new();
    model.render(&mut rc, PlotterRect::new(0.0, 0.0, width, height));
    rc.calls.iter().filter_map(format_call).collect()
}

fn title_size(title: &str) -> (f64, f64) {
    let open = title.rfind(" (").expect("a size in the title");
    let (w, h) = title[open + 2..title.len() - 1].split_once('x').expect("WxH");
    (w.parse().expect("width"), h.parse().expect("height"))
}

fn compare(title: &str, observed: &[&str], model: &mut PlotModel) -> Result<(), String> {
    let (w, h) = title_size(title);
    let actual = actual_lines(model, w, h);
    for (i, (e, a)) in observed.iter().zip(&actual).enumerate() {
        if !same_line(e, a) {
            return Err(format!("{title}: line {i} differs\n  .NET: {e}\n  ours: {a}"));
        }
    }
    if observed.len() != actual.len() {
        let more = if observed.len() > actual.len() { format!(".NET has more, next: {}", observed[actual.len()]) } else { format!("ours has more, next: {}", actual[observed.len()]) };
        return Err(format!("{title}: {} lines observed, {} drawn; {more}", observed.len(), actual.len()));
    }
    Ok(())
}

// ----- the models (the observation program's builders, in Rust) -----

fn line(xy: &[f64]) -> LineSeries {
    LineSeries::from_points(xy.chunks(2).map(|p| DataPoint::new(p[0], p[1])))
}

fn polar_model(title: &str, angle: impl crate::model::IntoElement<dyn Axis>, magnitude: impl crate::model::IntoElement<dyn Axis>, border: f64) -> PlotModel {
    let mut m = PlotModel { title: title.into(), plot_type: PlotType::Polar, plot_area_border_thickness: PlotterThickness::uniform(border), ..Default::default() };
    m.axes.push(angle);
    m.axes.push(magnitude);
    m
}

fn spiral() -> LineSeries {
    let mut s = LineSeries::from_points((0..=360).map(|i| DataPoint::new(i as f64 / 90.0, i as f64)));
    s.title = "spiral".into();
    s
}

fn rose(amp: f64, k: f64) -> LineSeries {
    let mut s = LineSeries::from_points((0..=360).map(|i| DataPoint::new(amp * (k * i as f64 * std::f64::consts::PI / 180.0).cos().abs(), i as f64)));
    s.title = "rose".into();
    s
}

/// The catalogue's 32-bit linear congruential generator.
pub(super) struct Lcg(u32);

impl Lcg {
    pub(super) fn new(seed: u32) -> Lcg {
        Lcg(seed)
    }
    pub(super) fn u(&mut self) -> f64 {
        self.0 = self.0.wrapping_mul(1664525).wrapping_add(1013904223);
        self.0 as f64 / 4294967296.0
    }
}

pub(super) fn polar_basic() -> PlotModel {
    let mut a = AngleAxis::with_range(0.0, 360.0, 0.0, 360.0, 30.0);
    a.minor_step = 10.0;
    a.minor_gridline_style = LineStyle::Dot;
    let mut r = MagnitudeAxis::with_range(0.0, f64::NAN);
    r.minor_gridline_style = LineStyle::Dot;
    let mut m = polar_model("Polar", a, r, 0.0);
    m.series.push(spiral());
    m.series.push(rose(3.0, 2.0));
    m
}

pub(super) fn polar_half() -> PlotModel {
    let mut a = AngleAxis::with_range(0.0, 180.0, 0.0, 180.0, 30.0);
    a.minor_step = 10.0;
    let r = MagnitudeAxis::with_range(0.0, 10.0);
    let mut m = polar_model("Half polar", a, r, 0.0);
    let mut rng = Lcg::new(81);
    let mut s = ScatterSeries::from_points((0..40).map(|_| {
        let r = 10.0 * rng.u();
        let t = 180.0 * rng.u();
        ScatterPoint::new(r, t)
    }));
    s.marker_type = MarkerType::Circle;
    s.marker_size = 4.0;
    m.series.push(s);
    m
}

/// The catalogue's radians model; its spiral is the C# `FunctionSeries(t => t, t => t, 0, 6π, 0.01)`
/// written out as a line series of the same points (t accumulated as C# accumulates it).
pub(super) fn polar_radians() -> PlotModel {
    let pi = std::f64::consts::PI;
    let mut a = AngleAxis::with_range(0.0, 2.0 * pi, 0.0, 360.0, pi / 4.0);
    a.minor_step = pi / 16.0;
    a.minor_gridline_style = LineStyle::Dot;
    a.format_as_fractions = true;
    a.fraction_unit = pi;
    a.fraction_unit_symbol = "π".into();
    let mut r = MagnitudeAxis::new();
    r.minor_gridline_style = LineStyle::Dot;
    let mut m = polar_model("Polar, radians", a, r, 0.0);
    let (t1, dt) = (6.0 * pi, 0.01);
    let mut points = Vec::new();
    let mut t = 0.0;
    while t <= t1 + dt * 0.5 {
        points.push(DataPoint::new(t, t));
        t += dt;
    }
    m.series.push(LineSeries::from_points(points));
    m
}

pub(super) fn polar_full(shifted: bool) -> PlotModel {
    let mut a = AngleAxisFullPlotArea::with_range(0.0, 360.0, 0.0, 360.0, 45.0);
    a.minor_step = 15.0;
    a.minor_gridline_style = LineStyle::Dot;
    let mut r = MagnitudeAxisFullPlotArea::with_range(0.0, 5.0);
    if shifted {
        r.midshift_h = -0.6;
        r.midshift_v = 0.6;
    }
    let title = if shifted { "Polar, full plot area, shifted centre" } else { "Polar, full plot area" };
    let mut m = polar_model(title, a, r, 1.0);
    m.series.push(rose(5.0, 3.0));
    m
}

pub(super) fn shapes(title: &str, plot_type: PlotType) -> PlotModel {
    let mut m = PlotModel { title: title.into(), plot_type, ..Default::default() };
    for p in [AxisPosition::Bottom, AxisPosition::Left] {
        let mut a = LinearAxis::new(p);
        a.major_gridline_style = LineStyle::Dot;
        m.axes.push(a);
    }
    let mut circle = LineSeries::from_points((0..=100).map(|i| {
        let a = 2.0 * std::f64::consts::PI * i as f64 / 100.0;
        DataPoint::new(a.cos(), a.sin())
    }));
    circle.title = "circle".into();
    m.series.push(circle);
    let mut square = line(&[-0.5, -0.5, 0.5, -0.5, 0.5, 0.5, -0.5, 0.5, -0.5, -0.5]);
    square.title = "square".into();
    m.series.push(square);
    m
}

fn small_axes() -> (AngleAxis, MagnitudeAxis) {
    let mut a = AngleAxis::with_range(0.0, 360.0, 0.0, 360.0, 90.0);
    a.minor_step = 45.0;
    a.minor_gridline_style = LineStyle::Dot;
    let mut r = MagnitudeAxis::with_range(0.0, 4.0);
    r.major_step = 2.0;
    r.minor_step = 1.0;
    r.minor_gridline_style = LineStyle::Dot;
    (a, r)
}

pub(super) fn small(cfg: impl FnOnce(&mut AngleAxis, &mut MagnitudeAxis)) -> PlotModel {
    let (mut a, mut r) = small_axes();
    cfg(&mut a, &mut r);
    let mut m = polar_model("", a, r, 0.0);
    m.series.push(line(&[1.0, 0.0, 2.0, 45.0, 3.0, 90.0, 4.0, 180.0, 2.0, 270.0]));
    m
}

fn angles(start: f64, end: f64, min: f64, max: f64, step: f64) -> PlotModel {
    let mut a = AngleAxis::with_range(min, max, start, end, step);
    a.minor_step = step / 2.0;
    a.minor_gridline_style = LineStyle::None;
    let mut r = MagnitudeAxis::with_range(0.0, 4.0);
    r.major_step = 2.0;
    r.minor_step = 1.0;
    r.minor_gridline_style = LineStyle::None;
    polar_model("", a, r, 0.0)
}

/// The model of a table entry, by its title (without the size).
fn model_for(name: &str) -> Option<PlotModel> {
    Some(match name {
        "polar-basic" => polar_basic(),
        "polar-half" => polar_half(),
        "polar-radians" => polar_radians(),
        "plottype-cartesian" => shapes("Cartesian (equal scales)", PlotType::Cartesian),
        "plottype-xy" => shapes("XY (independent scales)", PlotType::XY),
        "small default" | "small tall" => small(|_, _| {}),
        "small magnitude from 1" => small(|_, r| r.minimum = 1.0),
        "small no gridlines" => small(|a, r| {
            for c in [&mut a.axis, &mut r.axis] {
                c.major_gridline_style = LineStyle::None;
                c.minor_gridline_style = LineStyle::None;
            }
        }),
        "small ticks crossing inside axislines" => small(|a, r| {
            a.tick_style = TickStyle::Crossing;
            r.tick_style = TickStyle::Inside;
            a.axisline_style = LineStyle::Solid;
            r.axisline_style = LineStyle::Solid;
        }),
        "small titles and label angles" => small(|a, r| {
            a.title = "angle".into();
            r.title = "radius".into();
            a.angle = 30.0;
            r.angle = 20.0;
        }),
        "small colours" => small(|a, r| {
            a.major_gridline_color = PlotterColors::RED;
            a.minor_gridline_color = PlotterColors::BLUE;
            r.major_gridline_color = PlotterColors::GREEN;
            a.major_gridline_thickness = 2.0;
            r.minor_gridline_thickness = 3.0;
            a.tickline_color = PlotterColors::ORANGE;
            a.axis.element.text_color = PlotterColors::PURPLE;
            a.axis.element.font_size = 10.0;
        }),
        "small formats and above series" => small(|a, r| {
            a.string_format = "0.0".into();
            r.string_format = "0.00".into();
            a.layer = AxisLayer::AboveSeries;
        }),
        "small area" => {
            let mut m = small(|_, _| {});
            m.series.clear();
            m.series.push(AreaSeries::from_points([(1.0, 0.0), (2.0, 90.0), (3.0, 180.0), (2.0, 270.0)].map(|(r, t)| DataPoint::new(r, t))));
            m
        }
        "small scatter" => {
            let mut m = small(|_, _| {});
            m.series.clear();
            let mut s = ScatterSeries::from_points([ScatterPoint::new(1.0, 0.0), ScatterPoint::new(2.0, 135.0), ScatterPoint::new(5.0, 200.0)]);
            s.marker_type = MarkerType::Square;
            s.marker_size = 3.0;
            m.series.push(s);
            m
        }
        "small line markers labels NaN" => {
            let mut m = small(|_, _| {});
            m.series.clear();
            let mut s = line(&[1.0, 0.0, 2.0, 45.0, f64::NAN, 90.0, 3.0, 135.0, 4.0, 180.0]);
            s.marker_type = MarkerType::Circle;
            s.marker_size = 3.0;
            s.label_format_string = "{1}".into();
            m.series.push(s);
            m
        }
        "small out of range values" => {
            let mut m = small(|_, _| {});
            m.series.clear();
            m.series.push(line(&[-1.0, 0.0, 2.0, 45.0, 6.0, 90.0, 3.0, 400.0, 2.0, -30.0]));
            m
        }
        "small smoothed" => {
            let mut m = small(|_, _| {});
            m.series.clear();
            let mut s = line(&[1.0, 0.0, 2.0, 120.0, 3.0, 240.0]);
            s.interpolation_algorithm = Some(InterpolationAlgorithms::canonical_spline());
            m.series.push(s);
            m
        }
        "default axes 0..360" => {
            let mut m = polar_model("", AngleAxis::with_range(0.0, 360.0, 0.0, 360.0, f64::NAN), MagnitudeAxis::new(), 0.0);
            m.series.push(line(&[1.0, 0.0, 2.0, 45.0, 3.0, 90.0, 4.0, 180.0, 2.0, 270.0]));
            m
        }
        "polar axes in an XY model" => {
            let mut m = PlotModel::new();
            let mut a = AngleAxis::with_range(0.0, 360.0, 0.0, 360.0, 90.0);
            a.minor_gridline_style = LineStyle::Solid;
            let mut r = MagnitudeAxis::with_range(0.0, 4.0);
            r.major_step = 2.0;
            m.axes.push(a);
            m.axes.push(r);
            m.series.push(line(&[1.0, 0.0, 2.0, 45.0, 3.0, 90.0]));
            m
        }
        "small padding title" => {
            let mut m = small(|_, _| {});
            m.padding = PlotterThickness::new(20.0, 10.0, 30.0, 5.0);
            m.title = "T".into();
            m.subtitle = "S".into();
            m
        }
        "small plot margins" => {
            let mut m = small(|_, _| {});
            m.plot_margins = PlotterThickness::new(50.0, f64::NAN, 10.0, f64::NAN);
            m
        }
        "small outside legend" => {
            let mut m = small(|_, _| {});
            m.legends.push(Legend::new(LegendPosition::RightTop, LegendPlacement::Outside));
            m.series[0].common_mut().title = "line".into();
            m
        }
        other => {
            let rest = other.strip_prefix("ANGLES ")?;
            let v: Vec<f64> = rest.split(' ').map(|kv| kv.split_once('=').map(|(_, v)| v.parse().unwrap_or(f64::NAN)).unwrap_or(f64::NAN)).collect();
            angles(v[0], v[1], v[2], v[3], v[4])
        }
    })
}

#[test]
fn the_polar_and_plot_type_draw_records_are_the_dotnet_libraries() {
    let mut failures = Vec::new();
    for (title, observed) in OBSERVED_POLAR_DRAWS {
        let name = &title[..title.rfind(" (").unwrap_or(title.len())];
        let Some(mut model) = model_for(name) else {
            failures.push(format!("{title}: no model"));
            continue;
        };
        model.update(true);
        if let Err(e) = compare(title, observed, &mut model) {
            failures.push(e);
        }
    }
    assert!(failures.is_empty(), "{} of {} records differ:\n{}", failures.len(), OBSERVED_POLAR_DRAWS.len(), failures.join("\n"));
}

/// The value of `key=` in an observed layout line (up to the next space).
fn field<'a>(line: &'a str, key: &str) -> Option<&'a str> {
    let start = line.find(&format!(" {key}=")).map(|i| i + key.len() + 2).or_else(|| line.strip_prefix(&format!("{key}=")).map(|_| key.len() + 1))?;
    let rest = &line[start..];
    Some(rest.split(' ').next().unwrap_or(rest))
}

#[test]
fn the_polar_layouts_are_the_dotnet_libraries() {
    let mut failures = Vec::new();
    for (title, lines) in OBSERVED_POLAR_LAYOUTS {
        let name = &title[..title.rfind(" (").unwrap_or(title.len())];
        let Some(mut model) = model_for(name).or_else(|| full_model_for(name)).or_else(|| cartesian_model_for(name)) else {
            failures.push(format!("{title}: no model"));
            continue;
        };
        let (w, h) = title_size(title);
        model.update(true);
        let mut rc = RecordingRenderContext::new();
        model.render(&mut rc, PlotterRect::new(0.0, 0.0, w, h));
        for l in lines.iter() {
            if let Some(pa) = l.strip_prefix("PlotArea=").and_then(|r| r.split_once(']')).map(|(a, _)| format!("{a}]")) {
                let pa = pa.as_str();
                let ours = rect(&model.plot_area());
                if !same_line(pa, &ours) {
                    failures.push(format!("{title}: plot area {pa} ours {ours}"));
                }
            } else if let Some(rest) = l.strip_prefix("axis") {
                let i: usize = rest.split(' ').next().and_then(|s| s.parse().ok()).unwrap_or(usize::MAX);
                let Some(a) = model.axes.get(i) else {
                    failures.push(format!("{title}: no axis {i}"));
                    continue;
                };
                let c = a.common();
                let checks = [("min", c.actual_minimum()), ("max", c.actual_maximum()), ("major", c.actual_major_step()), ("minor", c.actual_minor_step()), ("scale", c.scale()), ("offset", c.offset())];
                for (k, v) in checks {
                    if let Some(e) = field(l, k) {
                        if !same_line(e, &v.to_string()) {
                            failures.push(format!("{title}: axis {i} {k} .NET {e} ours {v}"));
                        }
                    }
                }
                if a.polar_axis_kind().is_some() {
                    if let Some(e) = field(l, "margin") {
                        let d = c.desired_margin();
                        let ours = format!("<{},{},{},{}>", d.left, d.top, d.right, d.bottom);
                        if !same_line(e, &ours) {
                            failures.push(format!("{title}: axis {i} margin .NET {e} ours {ours}"));
                        }
                    }
                }
            } else if let Some(rest) = l.strip_prefix("magnitude ticks ") {
                if let Some(i) = model.default_magnitude_axis_index() {
                    let ours = tick_text(model.axes.get(i).expect("axis"));
                    if !same_line(rest, &ours) {
                        failures.push(format!("{title}: magnitude ticks .NET {rest} ours {ours}"));
                    }
                }
            }
        }
    }
    assert!(failures.is_empty(), "{} layout differences:\n{}", failures.len(), failures.join("\n"));
}

fn tick_text(a: &dyn Axis) -> String {
    let (mut l, mut ma, mut mi) = (Vec::new(), Vec::new(), Vec::new());
    a.get_tick_values(&mut l, &mut ma, &mut mi);
    let j = |v: &[f64]| v.iter().map(|x| x.to_string()).collect::<Vec<_>>().join(",");
    format!("labels=[{}] major=[{}] minor=[{}]", j(&l), j(&ma), j(&mi))
}

/// The full-plot-area entries of the "angles" section ("FULL h,v").
fn full_model_for(name: &str) -> Option<PlotModel> {
    let (h, v) = name.strip_prefix("FULL ")?.split_once(',')?;
    let mut a = AngleAxisFullPlotArea::with_range(0.0, 360.0, 0.0, 360.0, 90.0);
    a.minor_step = 45.0;
    a.minor_gridline_style = LineStyle::Dot;
    let mut r = MagnitudeAxisFullPlotArea::with_range(0.0, 4.0);
    r.major_step = 2.0;
    r.minor_step = 1.0;
    r.minor_gridline_style = LineStyle::Dot;
    r.midshift_h = h.parse().ok()?;
    r.midshift_v = v.parse().ok()?;
    Some(polar_model("", a, r, 0.0))
}

/// The entries of the "cartesian" section.
fn cartesian_model_for(name: &str) -> Option<PlotModel> {
    let mut m = shapes("C", PlotType::Cartesian);
    match name {
        "cartesian shapes" | "cartesian small draw" => {}
        "cartesian explicit x -3..3" => {
            m.axes[0].common_mut().minimum = -3.0;
            m.axes[0].common_mut().maximum = 3.0;
        }
        "cartesian explicit y 0..10" => {
            m.axes[1].common_mut().minimum = 0.0;
            m.axes[1].common_mut().maximum = 10.0;
        }
        "cartesian x start 0.5" => m.axes[0].common_mut().start_position = 0.5,
        "cartesian margins" => {
            m.axes[0].common_mut().minimum_margin = 20.0;
            m.axes[1].common_mut().maximum_data_margin = 15.0;
        }
        "cartesian default axes" => {
            m = PlotModel { plot_type: PlotType::Cartesian, ..Default::default() };
            m.series.push(line(&[0.0, 0.0, 10.0, 1.0]));
        }
        _ => return None,
    }
    Some(m)
}
