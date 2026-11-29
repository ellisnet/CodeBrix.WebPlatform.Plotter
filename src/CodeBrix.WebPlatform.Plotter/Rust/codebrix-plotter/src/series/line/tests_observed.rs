//! The line-family models the .NET library was observed drawing (the observation program
//! `Program.cs`), rebuilt with this crate and compared call for call with the
//! recording context: every number to 1e-9 (relative), every other token exactly. A deliberate
//! difference is a named patch of the observed calls; a case not compared has its reason.

use super::super::bar::tests_observed::same_line;
use super::tests_observed_data::{OBSERVED_DRAWS, OBSERVED_LEGEND_SYMBOLS};
use super::*;
use crate::axes::{AxisCommon, AxisPosition, LinearAxis, LogarithmicAxis};
use crate::rendering::{DrawCall, RecordingRenderContext, RenderContext};
use crate::series::{InterpolationAlgorithms, LineLegendPosition, LineSeries, Series, SeriesCommon};
use crate::{DataPoint, DataRange, LineStyle, MarkerType, PlotModel, PlotterColor, PlotterColors, PlotterRect, ScreenPoint};

fn pts(v: &[ScreenPoint]) -> String {
    v.iter().map(|p| format!("({},{})", p.x, p.y)).collect::<Vec<_>>().join(" ")
}

fn hex(c: PlotterColor) -> String {
    format!("#{:02X}{:02X}{:02X}{:02X}", c.a, c.r, c.g, c.b)
}

fn rect(r: &PlotterRect) -> String {
    format!("[L{} T{} W{} H{}]", r.left, r.top, r.width, r.height)
}

fn dash(d: &Option<Vec<f64>>) -> String {
    match d {
        None => "solid".into(),
        Some(d) => format!("dash[{}]", d.iter().map(|v| v.to_string()).collect::<Vec<_>>().join(",")),
    }
}

/// A recorded call as the observation program printed it (fonts as `*`).
pub(super) fn format_call(c: &DrawCall) -> Option<String> {
    Some(match c {
        DrawCall::Line { points, stroke, thickness, edge_rendering_mode, dash_array, line_join } => format!("Line n={} {} stroke={} t={} {:?} {} {:?}", points.len(), pts(points), hex(*stroke), thickness, edge_rendering_mode, dash(dash_array), line_join),
        DrawCall::LineSegments { points, stroke, thickness, edge_rendering_mode, dash_array, line_join } => format!("LineSegments n={} {} stroke={} t={} {:?} {} {:?}", points.len(), pts(points), hex(*stroke), thickness, edge_rendering_mode, dash(dash_array), line_join),
        DrawCall::Polygon { points, fill, stroke, thickness, edge_rendering_mode, dash_array, line_join } => format!("Polygon n={} {} fill={} stroke={} t={} {:?} {} {:?}", points.len(), pts(points), hex(*fill), hex(*stroke), thickness, edge_rendering_mode, dash(dash_array), line_join),
        DrawCall::Rectangle { rectangle, fill, stroke, thickness, edge_rendering_mode } => format!("Rectangle {} fill={} stroke={} t={} {:?}", rect(rectangle), hex(*fill), hex(*stroke), thickness, edge_rendering_mode),
        DrawCall::Rectangles { rectangles, fill, stroke, thickness, edge_rendering_mode } => format!("Rectangles n={} {} fill={} stroke={} t={} {:?}", rectangles.len(), rectangles.iter().map(rect).collect::<Vec<_>>().join(" "), hex(*fill), hex(*stroke), thickness, edge_rendering_mode),
        DrawCall::Ellipse { extents, fill, stroke, thickness, edge_rendering_mode } => format!("Ellipse {} fill={} stroke={} t={} {:?}", rect(extents), hex(*fill), hex(*stroke), thickness, edge_rendering_mode),
        DrawCall::Ellipses { extents, fill, stroke, thickness, edge_rendering_mode } => format!("Ellipses n={} {} fill={} stroke={} t={} {:?}", extents.len(), extents.iter().map(rect).collect::<Vec<_>>().join(" "), hex(*fill), hex(*stroke), thickness, edge_rendering_mode),
        DrawCall::Text { position, text, fill, font_size, font_weight, rotation, horizontal_alignment, vertical_alignment, max_size, .. } => format!(
            "Text '{}' at ({},{}) fill={} font=* size={} weight={} rot={} {:?}/{:?} max={}",
            text.replace('\n', "\\n"),
            position.x,
            position.y,
            hex(*fill),
            font_size,
            font_weight,
            rotation,
            horizontal_alignment,
            vertical_alignment,
            match max_size {
                None => "none".to_string(),
                Some(s) => format!("{}x{}", s.width, s.height),
            }
        ),
        DrawCall::PushClip(r) => format!("PushClip {}", rect(r)),
        DrawCall::PopClip => "PopClip".to_string(),
        DrawCall::ToolTip(_) | DrawCall::CleanUp | DrawCall::Image { .. } | DrawCall::Polygons { .. } => return None,
    })
}

/// Lays a model out (`update(true)`, a render) and returns what its first series draws, inside
/// its clip, as the .NET series did: the series is drawn straight into a recording context, so
/// the comparison is of the series' own calls (the model draws everything through the crate's
/// geometric clipping layer, which has no .NET counterpart and hands invisible geometry on cut).
pub(super) fn drawn(m: &mut PlotModel, w: f64, h: f64) -> Vec<String> {
    m.update(true);
    m.render(&mut RecordingRenderContext::new(), PlotterRect::new(0.0, 0.0, w, h));
    assert!(m.get_last_plot_error().is_none(), "{:?}", m.get_last_plot_error());
    let mut series = std::mem::take(&mut m.series);
    let mut rc = RecordingRenderContext::new();
    {
        let ctx = m.context();
        let s = &mut series[0];
        let clip = s.clipping_rect(&ctx);
        if let Some(r) = clip {
            rc.push_clip(r);
        }
        s.render(&mut rc, &ctx).expect("the series draws");
        if clip.is_some() {
            rc.pop_clip();
        }
    }
    m.series = series;
    rc.calls.iter().filter_map(format_call).collect()
}

pub(super) fn dp(v: &[f64]) -> Vec<DataPoint> {
    v.chunks(2).map(|c| DataPoint::new(c[0], c[1])).collect()
}

fn axis(position: AxisPosition, min: f64, max: f64) -> LinearAxis {
    LinearAxis { axis: AxisCommon { position, minimum: min, maximum: max, ..Default::default() }, ..Default::default() }
}

pub(super) fn fixed(x0: f64, x1: f64, y0: f64, y1: f64) -> PlotModel {
    let mut m = PlotModel::new();
    m.axes.push(axis(AxisPosition::Bottom, x0, x1));
    m.axes.push(axis(AxisPosition::Left, y0, y1));
    m
}

pub(super) fn auto() -> PlotModel {
    let mut m = PlotModel::new();
    m.axes.push(LinearAxis::new(AxisPosition::Bottom));
    m.axes.push(LinearAxis::new(AxisPosition::Left));
    m
}

/// The observation program's transposed model: the series' x axis on the Left (key "x"), its
/// y axis at the Bottom (key "y").
fn trans(x0: f64, x1: f64, y0: f64, y1: f64) -> PlotModel {
    let mut m = PlotModel::new();
    let mut a = axis(AxisPosition::Left, x0, x1);
    a.key = "x".into();
    let mut b = axis(AxisPosition::Bottom, y0, y1);
    b.key = "y".into();
    m.axes.push(a);
    m.axes.push(b);
    m
}

fn keyed(mut c: SeriesCommon) -> SeriesCommon {
    c.x_axis_key = "x".into();
    c.y_axis_key = "y".into();
    c
}

fn log_y() -> PlotModel {
    let mut m = PlotModel::new();
    m.axes.push(LinearAxis::new(AxisPosition::Bottom));
    m.axes.push(LogarithmicAxis::new(AxisPosition::Left));
    m
}

fn reversed(mut m: PlotModel, index: usize) -> PlotModel {
    let a = &mut m.axes[index].common_mut();
    a.start_position = 1.0;
    a.end_position = 0.0;
    m
}

const ZIG: [f64; 10] = [0.0, 1.0, 1.0, -1.0, 2.0, 1.5, 3.0, -0.5, 4.0, 0.5];
const CURVE: [f64; 22] = [0.0, 3.0, 1.0, 2.1, 2.0, 1.4, 3.0, 0.9, 4.0, 0.6, 5.0, 0.5, 6.0, 0.6, 7.0, 0.9, 8.0, 1.4, 9.0, 2.1, 10.0, 3.0];
const STEPS: [f64; 16] = [0.0, 1.0, 1.0, 3.0, 2.0, 2.0, 3.0, 5.0, 4.0, 4.0, 5.0, 6.0, 6.0, 3.0, 7.0, 4.0];
const STEM: [f64; 12] = [0.0, 1.0, 1.0, 0.5, 2.0, -0.5, 3.0, 1.5, 4.0, 0.0, 5.0, -0.8];
const BARS: [f64; 12] = [0.0, 1.0, 1.0, 2.5, 2.0, -1.0, 3.0, 0.5, 4.0, -1.5, 5.0, 2.0];
const POS: [f64; 8] = [0.0, 1.0, 1.0, 2.5, 2.0, 1.5, 3.0, 3.0];
const NAN: f64 = f64::NAN;

fn two(p: &[f64], f: impl FnOnce(&mut TwoColorLineSeries)) -> TwoColorLineSeries {
    let mut s = TwoColorLineSeries::from_points(dp(p));
    f(&mut s);
    s
}

fn red_blue(s: &mut TwoColorLineSeries) {
    s.color = PlotterColors::RED;
    s.color2 = PlotterColors::BLUE;
}

fn three(p: &[f64], f: impl FnOnce(&mut ThreeColorLineSeries)) -> ThreeColorLineSeries {
    let mut s = ThreeColorLineSeries::from_points(dp(p));
    f(&mut s);
    s
}

fn extrap(p: &[f64], intervals: &[(f64, f64)], f: impl FnOnce(&mut ExtrapolationLineSeries)) -> ExtrapolationLineSeries {
    let mut s = ExtrapolationLineSeries::from_points(dp(p));
    s.intervals = intervals.iter().map(|&(a, b)| DataRange::new(a, b)).collect();
    f(&mut s);
    s
}

fn stair(p: &[f64], f: impl FnOnce(&mut StairStepSeries)) -> StairStepSeries {
    let mut s = StairStepSeries::from_points(dp(p));
    f(&mut s);
    s
}

fn stem(p: &[f64], f: impl FnOnce(&mut StemSeries)) -> StemSeries {
    let mut s = StemSeries::from_points(dp(p));
    f(&mut s);
    s
}

fn bars(p: &[f64], f: impl FnOnce(&mut LinearBarSeries)) -> LinearBarSeries {
    let mut s = LinearBarSeries::from_points(dp(p));
    f(&mut s);
    s
}

fn area(p: &[f64], p2: &[f64], f: impl FnOnce(&mut TwoColorAreaSeries)) -> TwoColorAreaSeries {
    let mut s = TwoColorAreaSeries::from_points(dp(p));
    s.points2 = dp(p2);
    f(&mut s);
    s
}

fn area_rb(s: &mut TwoColorAreaSeries) {
    s.color = PlotterColors::RED;
    s.color2 = PlotterColors::BLUE;
}

fn with(mut m: PlotModel, s: impl Series + 'static) -> PlotModel {
    m.series.push(s);
    m
}

/// A patch of the observed calls (a deliberate difference).
type Patch = Box<dyn Fn(&mut Vec<String>)>;

/// Replaces `from` by `to` in the `nth` observed line that starts with `kind` (counted from 0).
fn replace_in(kind: &'static str, nth: usize, from: &'static str, to: &'static str) -> Patch {
    Box::new(move |v: &mut Vec<String>| {
        let i = v.iter().enumerate().filter(|(_, l)| l.starts_with(kind)).map(|(i, _)| i).nth(nth).expect("a line to patch");
        assert!(v[i].contains(from), "patch: {from} not in {}", v[i]);
        v[i] = v[i].replace(from, to);
    })
}

/// Replaces `from` by `to` in every observed line.
fn replace_all(from: &'static str, to: &'static str) -> Patch {
    Box::new(move |v: &mut Vec<String>| v.iter_mut().for_each(|l| *l = l.replace(from, to)))
}

/// Removes the observed lines at the given indices.
fn remove(indices: &'static [usize]) -> Patch {
    Box::new(move |v: &mut Vec<String>| {
        for &i in indices.iter().rev() {
            v.remove(i);
        }
    })
}

/// Removes every observed line that starts with `kind`.
fn remove_kind(kind: &'static str) -> Patch {
    Box::new(move |v: &mut Vec<String>| v.retain(|l| !l.starts_with(kind)))
}

/// The model of an observed case (without its size) and the patches of the deliberate
/// differences; `Err(reason)` for a case deliberately not compared.
pub(super) fn observed_case(label: &str) -> Result<(PlotModel, Vec<Patch>), &'static str> {
    let mut patches: Vec<Patch> = Vec::new();
    let z = &ZIG[..];
    let m = if let Some(r) = label.strip_prefix("TWOCOLOR ") {
        let m = fixed(0.0, 4.0, -2.0, 2.0);
        let s = match r {
            "default" => two(z, |_| {}),
            "red blue dash" => {
                patches.push(replace_in("Line", 0, " solid ", " dash[4,1] "));
                two(z, |s| {
                    red_blue(s);
                    s.line_style2 = LineStyle::Dash;
                    s.stroke_thickness = 2.0;
                })
            }
            "limit 0.5" => two(z, |s| {
                s.limit = 0.5;
                red_blue(s)
            }),
            "dashes2" => {
                patches.push(replace_in("Line", 0, "dash[1,1]", "dash[4,2]"));
                two(z, |s| {
                    s.dashes2 = Some(vec![4.0, 2.0]);
                    s.dashes = Some(vec![1.0, 1.0]);
                    red_blue(s)
                })
            }
            "markers" => two(z, |s| {
                s.marker_type = MarkerType::Circle;
                s.marker_size = 3.0;
                red_blue(s)
            }),
            "broken" => two(&[0.0, 1.0, 1.0, -1.0, 2.0, NAN, 3.0, -0.5, 4.0, 0.5], |s| {
                red_blue(s);
                s.broken_line_thickness = 1.0;
                s.broken_line_color = PlotterColors::GRAY;
            }),
            "limit above all" => two(z, |s| {
                s.limit = 5.0;
                red_blue(s)
            }),
            "limit below all" => two(z, |s| {
                s.limit = -5.0;
                red_blue(s)
            }),
            "labels" => two(z, |s| {
                s.label_format_string = "{1}".into();
                red_blue(s)
            }),
            "style2 none" => {
                patches.push(remove(&[1, 2, 3]));
                two(z, |s| {
                    s.line_style2 = LineStyle::None;
                    red_blue(s)
                })
            }
            "color2 automatic" => two(z, |s| s.color2 = PlotterColors::AUTOMATIC),
            "legend end" => two(z, |s| {
                s.title = "tc".into();
                s.line_legend_position = LineLegendPosition::End;
                s.color = PlotterColors::RED;
            }),
            "reversed y" => return Ok((with(reversed(m, 1), two(z, red_blue)), patches)),
            "transposed" => {
                let mut s = two(z, red_blue);
                s.line.series = keyed(s.line.series.clone());
                return Ok((with(trans(0.0, 4.0, -2.0, 2.0), s), patches));
            }
            _ => return Err("no builder"),
        };
        with(m, s)
    } else if let Some(r) = label.strip_prefix("THREECOLOR ") {
        let m = fixed(0.0, 4.0, -2.0, 2.0);
        let limits = |s: &mut ThreeColorLineSeries| {
            s.limit_lo = -0.5;
            s.limit_hi = 0.5;
        };
        let s = match r {
            "default" => three(z, |_| {}),
            "styled" => {
                patches.push(replace_in("Line", 1, " solid ", " dash[1,1] "));
                three(z, |s| {
                    limits(s);
                    s.color_lo = PlotterColors::BLUE;
                    s.color_hi = PlotterColors::RED;
                    s.color = PlotterColors::BLACK;
                    s.line_style_lo = LineStyle::Dot;
                    s.stroke_thickness = 2.0;
                })
            }
            "dashes" => {
                patches.push(replace_in("Line", 1, "dash[1,3]", "dash[2,2]"));
                patches.push(replace_in("Line", 2, "dash[1,3]", "dash[5,1]"));
                three(z, |s| {
                    s.dashes_lo = Some(vec![2.0, 2.0]);
                    s.dashes_hi = Some(vec![5.0, 1.0]);
                    s.dashes = Some(vec![1.0, 3.0]);
                    limits(s);
                })
            }
            "hi style" => {
                patches.push(replace_in("Line", 2, " solid ", " dash[4,1,1,1] "));
                three(z, |s| {
                    s.line_style_hi = LineStyle::DashDot;
                    limits(s);
                })
            }
            "lo above hi" => three(z, |s| {
                s.limit_lo = 0.5;
                s.limit_hi = -0.5;
                s.color_lo = PlotterColors::BLUE;
                s.color_hi = PlotterColors::RED;
                s.color = PlotterColors::BLACK;
            }),
            "markers" => three(z, |s| {
                s.marker_type = MarkerType::Square;
                limits(s);
            }),
            "lo colour undefined" => three(z, |s| {
                s.color_lo = PlotterColors::UNDEFINED;
                limits(s);
            }),
            _ => return Err("no builder"),
        };
        with(m, s)
    } else if let Some(r) = label.strip_prefix("EXTRAP ") {
        // Deliberate: the ordinary bands are drawn in the actual colour (.NET: the raw Automatic).
        patches.push(replace_all("stroke=#00000001 t=2", "stroke=#FF4E9A06 t=2"));
        let c = &CURVE[..];
        let black_gray = |s: &mut ExtrapolationLineSeries| {
            s.color = PlotterColors::BLACK;
            s.extrapolation_color = PlotterColors::GRAY;
            s.extrapolation_line_style = LineStyle::Dash;
            s.stroke_thickness = 2.0;
        };
        let black_red = |s: &mut ExtrapolationLineSeries| {
            s.color = PlotterColors::BLACK;
            s.extrapolation_color = PlotterColors::RED;
        };
        let ignore = |s: &mut ExtrapolationLineSeries| s.ignore_extraplotation_for_scaling = true;
        let (s, auto_axes) = match r {
            "no intervals" => (extrap(c, &[], |_| {}), false),
            "two" => (extrap(c, &[(0.0, 2.0), (8.0, 10.0)], black_gray), false),
            "default ext style" => (extrap(c, &[(2.5, 4.5)], |_| {}), false),
            "ext dashes" => (extrap(c, &[(2.5, 4.5)], |s| s.extrapolation_dashes = Some(vec![3.0, 3.0])), false),
            "overlapping" => (extrap(c, &[(1.0, 4.0), (3.0, 6.0)], black_red), false),
            "unsorted" => (extrap(c, &[(7.0, 9.0), (1.0, 2.0)], black_red), false),
            "outside data" => (extrap(c, &[(-5.0, -1.0), (9.5, 20.0)], black_red), false),
            "scaling ignore true" => (extrap(c, &[(0.0, 2.0), (8.0, 10.0)], ignore), true),
            "scaling ignore false" => (extrap(c, &[(0.0, 2.0), (8.0, 10.0)], |_| {}), true),
            "scaling ignore true inner" => (extrap(c, &[(4.0, 6.0)], ignore), true),
            "scaling ignore true two inner" => (extrap(c, &[(-1.0, 0.5), (4.5, 5.5)], ignore), true),
            "scaling ignore true all" => (extrap(c, &[(-1.0, 20.0)], ignore), true),
            "scaling ignore false inner" => (extrap(c, &[(4.0, 6.0)], |_| {}), true),
            "markers" => (extrap(c, &[(0.0, 2.0)], |s| s.marker_type = MarkerType::Circle), false),
            "broken" => (
                extrap(&[0.0, 3.0, 1.0, 2.1, 2.0, NAN, 3.0, 0.9, 4.0, 0.6], &[(0.0, 2.0)], |s| {
                    s.broken_line_thickness = 1.0;
                    s.broken_line_color = PlotterColors::GRAY;
                }),
                false,
            ),
            "reversed x" => return Ok((with(reversed(fixed(0.0, 10.0, 0.0, 4.0), 0), extrap(c, &[(0.0, 2.0)], black_red)), patches)),
            _ => return Err("no builder"),
        };
        with(if auto_axes { auto() } else { fixed(0.0, 10.0, 0.0, 4.0) }, s)
    } else if let Some(r) = label.strip_prefix("STAIR ") {
        let st = &STEPS[..];
        let m = fixed(0.0, 8.0, 0.0, 7.0);
        let s = match r {
            "default" => stair(st, |_| {}),
            "markers" => stair(st, |s| {
                s.marker_type = MarkerType::Circle;
                s.marker_size = 3.0;
            }),
            "styled verticals" => stair(st, |s| {
                s.color = PlotterColors::STEEL_BLUE;
                s.stroke_thickness = 3.0;
                s.vertical_stroke_thickness = 1.0;
                s.vertical_line_style = LineStyle::Dot;
            }),
            "vertical thickness only" => stair(st, |s| s.vertical_stroke_thickness = 4.0),
            "vertical style none" => {
                patches.push(remove(&[2]));
                stair(st, |s| s.vertical_line_style = LineStyle::None)
            }
            "line style dash" => stair(st, |s| s.line_style = LineStyle::Dash),
            "dashes" => stair(st, |s| {
                s.dashes = Some(vec![2.0, 1.0]);
                s.vertical_stroke_thickness = 1.0;
            }),
            "nan" => stair(&[0.0, 1.0, 1.0, 3.0, 2.0, NAN, 3.0, 5.0, 4.0, 4.0, NAN, NAN, 6.0, 3.0, 7.0, 4.0], |s| s.marker_type = MarkerType::Square),
            "broken" => stair(&[0.0, 1.0, 1.0, 3.0, 2.0, NAN, 3.0, 5.0, 4.0, 4.0], |s| {
                s.broken_line_thickness = 1.0;
                s.broken_line_color = PlotterColors::RED;
            }),
            "one point" => stair(&[2.0, 3.0], |_| {}),
            "labels" => stair(st, |s| s.label_format_string = "{1}".into()),
            "unsorted" => stair(&[0.0, 1.0, 3.0, 3.0, 1.0, 2.0, 5.0, 5.0], |_| {}),
            "legend end" => stair(st, |s| {
                s.title = "st".into();
                s.line_legend_position = LineLegendPosition::End;
            }),
            "window 2..5" => return Ok((with(fixed(2.0, 5.0, 0.0, 7.0), stair(st, |_| {})), patches)),
            "transposed" => {
                let mut s = stair(st, |_| {});
                s.line.series = keyed(s.line.series.clone());
                return Ok((with(trans(0.0, 8.0, 0.0, 7.0), s), patches));
            }
            _ => return Err("no builder"),
        };
        with(m, s)
    } else if let Some(r) = label.strip_prefix("STX ") {
        let st = &STEPS[..];
        let (m, s) = match r {
            "window 2.5..5.5" => (fixed(2.5, 5.5, 0.0, 7.0), stair(st, |_| {})),
            "window -1..3" => (fixed(-1.0, 3.0, 0.0, 7.0), stair(st, |_| {})),
            "window 0..7" => (fixed(0.0, 7.0, 0.0, 7.0), stair(st, |_| {})),
            "window 5..10" => (fixed(5.0, 10.0, 0.0, 7.0), stair(st, |_| {})),
            "window 7.5..9" => (fixed(7.5, 9.0, 0.0, 7.0), stair(st, |_| {})),
            "window 2..5 markers" => (fixed(2.0, 5.0, 0.0, 7.0), stair(st, |s| s.marker_type = MarkerType::Circle)),
            "nan x in middle" => (fixed(0.0, 8.0, 0.0, 7.0), stair(&[0.0, 1.0, 1.0, 3.0, NAN, 2.0, 3.0, 5.0, 4.0, 4.0], |_| {})),
            "decimator" => (fixed(0.0, 8.0, 0.0, 7.0), stair(st, |s| s.decimator = Some(std::rc::Rc::new(crate::series::Decimator::decimate)))),
            "min segment 50" => (fixed(0.0, 8.0, 0.0, 7.0), stair(st, |s| s.minimum_segment_length = 50.0)),
            _ => return Err("no builder"),
        };
        with(m, s)
    } else if let Some(r) = label.strip_prefix("STEM ") {
        let d = &STEM[..];
        let m = fixed(0.0, 5.0, -1.0, 2.0);
        let s = match r {
            "default" => stem(d, |_| {}),
            "markers base 0" => stem(d, |s| {
                s.marker_type = MarkerType::Circle;
                s.marker_size = 4.0;
                s.color = PlotterColors::TEAL;
            }),
            "base 0.5" => stem(d, |s| s.base = 0.5),
            "dash" => stem(d, |s| {
                s.line_style = LineStyle::Dash;
                s.stroke_thickness = 3.0;
            }),
            "nan" => stem(&[0.0, 1.0, 1.0, NAN, 2.0, -0.5, NAN, 1.0, 4.0, 0.0], |s| s.marker_type = MarkerType::Circle),
            "labels" => stem(d, |s| s.label_format_string = "{1}".into()),
            "base outside" => stem(d, |s| s.base = -5.0),
            "base nan" => stem(d, |s| s.base = NAN),
            "legend end" => stem(d, |s| {
                s.title = "stem".into();
                s.line_legend_position = LineLegendPosition::End;
            }),
            "auto axes base -3" => return Ok((with(auto(), stem(d, |s| s.base = -3.0)), patches)),
            "transposed" => {
                let mut s = stem(d, |_| {});
                s.line.series = keyed(s.line.series.clone());
                return Ok((with(trans(0.0, 5.0, -1.0, 2.0), s), patches));
            }
            _ => return Err("no builder"),
        };
        with(m, s)
    } else if let Some(r) = label.strip_prefix("LINEARBAR ") {
        let b = &BARS[..];
        let (m, s) = match r {
            "default" | "labels?" => (fixed(-1.0, 6.0, -2.0, 3.0), bars(b, |_| {})),
            "auto axes" => (auto(), bars(b, |_| {})),
            "styled" => (
                fixed(-1.0, 6.0, -2.0, 3.0),
                bars(b, |s| {
                    s.bar_width = 8.0;
                    s.fill_color = PlotterColor::from_argb(200, 70, 130, 180);
                    s.stroke_color = PlotterColors::STEEL_BLUE;
                    s.stroke_thickness = 1.0;
                    s.negative_fill_color = PlotterColor::from_argb(200, 205, 92, 92);
                    s.negative_stroke_color = PlotterColors::INDIAN_RED;
                }),
            ),
            "negative fill only" => (fixed(-1.0, 6.0, -2.0, 3.0), bars(b, |s| s.negative_fill_color = PlotterColors::RED)),
            "base value 1" => (
                fixed(-1.0, 6.0, -2.0, 3.0),
                bars(b, |s| {
                    s.base_value = 1.0;
                    s.negative_fill_color = PlotterColors::RED;
                }),
            ),
            "base value 1 auto" => (auto(), bars(b, |s| s.base_value = 1.0)),
            "base line 1" => (
                fixed(-1.0, 6.0, -2.0, 3.0),
                bars(b, |s| {
                    s.base_line = 1.0;
                    s.negative_fill_color = PlotterColors::RED;
                }),
            ),
            "base line 1 auto" => (auto(), bars(b, |s| s.base_line = 1.0)),
            "base both" => (
                fixed(-1.0, 6.0, -2.0, 3.0),
                bars(b, |s| {
                    s.base_line = 0.5;
                    s.base_value = 1.0;
                }),
            ),
            "bar width 20 stroke 2" => (
                fixed(-1.0, 6.0, -2.0, 3.0),
                bars(b, |s| {
                    s.bar_width = 20.0;
                    s.stroke_thickness = 2.0;
                    s.stroke_color = PlotterColors::BLACK;
                }),
            ),
            "bar width 0.5" => (fixed(-1.0, 6.0, -2.0, 3.0), bars(b, |s| s.bar_width = 0.5)),
            "fill explicit" => (fixed(-1.0, 6.0, -2.0, 3.0), bars(b, |s| s.fill_color = PlotterColors::GREEN)),
            "nan" => (fixed(-1.0, 6.0, -2.0, 3.0), bars(&[0.0, 1.0, 1.0, NAN, 2.0, -1.0, NAN, 1.0, 4.0, 2.0], |_| {})),
            "unsorted" => return Err("deliberate: the bar width comes from the smallest distance between neighbours (.NET's signed step makes these bars 4 units wide)"),
            "close bars" => (fixed(-1.0, 6.0, -2.0, 3.0), bars(&[0.0, 1.0, 0.1, 2.0, 0.2, 1.5, 3.0, 1.0], |s| s.bar_width = 30.0)),
            "window 1.5..3.5" => (fixed(1.5, 3.5, -2.0, 3.0), bars(b, |_| {})),
            "transposed" => {
                let mut s = bars(b, |_| {});
                s.series = keyed(s.series.clone());
                (trans(-1.0, 6.0, -2.0, 3.0), s)
            }
            "reversed y" => (reversed(fixed(-1.0, 6.0, -2.0, 3.0), 1), bars(b, |s| s.negative_fill_color = PlotterColors::RED)),
            "log y" => (log_y_fixed_x(), bars(&[0.0, 1.0, 1.0, 10.0, 2.0, 100.0, 3.0, 5.0], |_| {})),
            _ => return Err("no builder"),
        };
        with(m, s)
    } else if let Some(r) = label.strip_prefix("LBX ") {
        let p = &POS[..];
        let lb = &[0.0, 5.0, 1.0, 50.0, 2.0, 500.0][..];
        let (m, s) = match r {
            "positive auto" => (auto(), bars(p, |_| {})),
            "positive auto base value 5" => (auto(), bars(p, |s| s.base_value = 5.0)),
            "positive auto base line -2" => (auto(), bars(p, |s| s.base_line = -2.0)),
            "positive auto base line 4 value 0.5" => (
                auto(),
                bars(p, |s| {
                    s.base_line = 4.0;
                    s.base_value = 0.5;
                }),
            ),
            "base value -5 fixed" => (fixed(-1.0, 4.0, -2.0, 3.0), bars(p, |s| s.base_value = -5.0)),
            "base value 10 fixed" => (fixed(-1.0, 4.0, -2.0, 3.0), bars(p, |s| s.base_value = 10.0)),
            "log min 5" => (log_y(), bars(lb, |_| {})),
            "log min 0.02" => (log_y(), bars(&[0.0, 0.02, 1.0, 3.0, 2.0, 0.5], |_| {})),
            "log base line 3" => (log_y(), bars(lb, |s| s.base_line = 3.0)),
            "log base value 10" => (log_y(), bars(lb, |s| s.base_value = 10.0)),
            "single point" => (auto(), bars(&[2.0, 3.0], |_| {})),
            "two equal x" => return Err("deliberate: points at the same x do not make every bar zero wide (.NET draws width 0)"),
            "negative stroke only" => (
                fixed(-1.0, 4.0, -2.0, 3.0),
                bars(&[0.0, 1.0, 1.0, -1.0, 2.0, 2.0], |s| {
                    s.stroke_thickness = 1.0;
                    s.negative_stroke_color = PlotterColors::RED;
                }),
            ),
            "x reversed" => (reversed(fixed(-1.0, 4.0, -2.0, 3.0), 0), bars(&[0.0, 1.0, 1.0, -1.0, 2.0, 2.0, 3.0, 0.5], |_| {})),
            _ => return Err("no builder"),
        };
        with(m, s)
    } else if let Some(r) = label.strip_prefix("TWOCOLORAREA ") {
        let (m, s) = match r {
            "default" => (fixed(0.0, 4.0, -2.0, 2.0), area(z, &[], |_| {})),
            "auto axes" => (auto(), area(z, &[], |_| {})),
            "styled" => (
                fixed(0.0, 4.0, -2.0, 2.0),
                area(z, &[], |s| {
                    s.color = PlotterColors::TOMATO;
                    s.color2 = PlotterColors::LIGHT_BLUE;
                    s.fill = PlotterColor::from_argb(120, 255, 99, 71);
                    s.fill2 = PlotterColor::from_argb(120, 173, 216, 230);
                }),
            ),
            "limit 0.5" => (
                fixed(0.0, 4.0, -2.0, 2.0),
                area(z, &[], |s| {
                    s.limit = 0.5;
                    area_rb(s)
                }),
            ),
            "constant y2 0.5" => (
                fixed(0.0, 4.0, -2.0, 2.0),
                area(z, &[], |s| {
                    s.constant_y2 = 0.5;
                    area_rb(s)
                }),
            ),
            "points2" => (fixed(0.0, 4.0, -2.0, 2.0), area(z, &[0.0, -1.0, 2.0, -1.5, 4.0, -1.0], area_rb)),
            "markers" => (
                fixed(0.0, 4.0, -2.0, 2.0),
                area(z, &[], |s| {
                    s.marker_type = MarkerType::Circle;
                    s.marker_size = 3.0;
                    area_rb(s)
                }),
            ),
            "markers fill2" => (
                fixed(0.0, 4.0, -2.0, 2.0),
                area(z, &[], |s| {
                    s.marker_type = MarkerType::Circle;
                    s.marker_size = 3.0;
                    s.marker_fill2 = PlotterColors::GREEN;
                    s.marker_stroke2 = PlotterColors::BLACK;
                    area_rb(s)
                }),
            ),
            "dashes" => (
                fixed(0.0, 4.0, -2.0, 2.0),
                area(z, &[], |s| {
                    s.dashes = Some(vec![1.0, 1.0]);
                    s.dashes2 = Some(vec![4.0, 2.0]);
                    area_rb(s)
                }),
            ),
            "style2" => (
                fixed(0.0, 4.0, -2.0, 2.0),
                area(z, &[], |s| {
                    s.line_style2 = LineStyle::Dot;
                    area_rb(s)
                }),
            ),
            "all above" => (
                fixed(0.0, 4.0, -2.0, 2.0),
                area(z, &[], |s| {
                    s.limit = -5.0;
                    area_rb(s)
                }),
            ),
            "all below" => (
                fixed(0.0, 4.0, -2.0, 2.0),
                area(z, &[], |s| {
                    s.limit = 5.0;
                    area_rb(s)
                }),
            ),
            "nan" => (fixed(0.0, 4.0, -2.0, 2.0), area(&[0.0, 1.0, 1.0, -1.0, 2.0, NAN, 3.0, -0.5, 4.0, 0.5], &[], area_rb)),
            "reverse2 false" => (
                fixed(0.0, 4.0, -2.0, 2.0),
                area(z, &[], |s| {
                    s.reverse2 = false;
                    area_rb(s)
                }),
            ),
            "transposed" => {
                let mut s = area(z, &[], area_rb);
                s.area.series = keyed(s.area.series.clone());
                (trans(0.0, 4.0, -2.0, 2.0), s)
            }
            _ => return Err("no builder"),
        };
        with(m, s)
    } else if let Some(r) = label.strip_prefix("TAX ") {
        let f = || fixed(0.0, 4.0, -2.0, 2.0);
        let (m, s) = match r {
            "window 0.5..3.5" => (fixed(0.5, 3.5, -2.0, 2.0), area(z, &[], area_rb)),
            "window -2..2" | "window 1.2..2.6" => return Err("deliberate: .NET adds a stray crossing beyond the visible window's last point (outside the plot)"),
            "window 2..6" => (fixed(2.0, 6.0, -2.0, 2.0), area(z, &[], area_rb)),
            "on the limit" => (f(), area(&[0.0, 1.0, 1.0, 0.0, 2.0, -1.0, 3.0, 0.0, 4.0, 0.0, 5.0, 1.0], &[], area_rb)),
            "points2 nan" => (f(), area(z, &[0.0, -1.0, 1.0, NAN, 2.0, -1.5, 4.0, -1.0], area_rb)),
            "points2 limit 0.5" => (
                f(),
                area(z, &[0.0, -1.0, 2.0, -1.5, 4.0, -1.0], |s| {
                    s.limit = 0.5;
                    area_rb(s)
                }),
            ),
            "points2 reverse2 false" => (
                f(),
                area(z, &[0.0, -1.0, 2.0, -1.5, 4.0, -1.0], |s| {
                    s.reverse2 = false;
                    area_rb(s)
                }),
            ),
            "minsegment 30" => (
                f(),
                area(z, &[], |s| {
                    s.minimum_segment_length = 30.0;
                    area_rb(s)
                }),
            ),
            "stroke 0" => (
                f(),
                area(z, &[], |s| {
                    s.stroke_thickness = 0.0;
                    area_rb(s)
                }),
            ),
            "style none" => {
                patches.push(remove_kind("Line "));
                (
                    f(),
                    area(z, &[], |s| {
                        s.line_style = LineStyle::None;
                        area_rb(s)
                    }),
                )
            }
            "decreasing x" => (f(), area(&[4.0, 1.0, 3.0, -1.0, 2.0, 1.5, 1.0, -0.5, 0.0, 0.5], &[], area_rb)),
            "reversed y" => (reversed(f(), 1), area(z, &[], area_rb)),
            _ => return Err("no builder"),
        };
        with(m, s)
    } else if let Some(r) = label.strip_prefix("TA2 ") {
        let (m, s) = match r {
            "points2 constant 0.7 limit 0.5" => (
                fixed(0.0, 4.0, -2.0, 2.0),
                area(z, &[0.0, -1.0, 2.0, -1.5, 4.0, -1.0], |s| {
                    area_rb(s);
                    s.limit = 0.5;
                    s.constant_y2 = 0.7;
                }),
            ),
            "positive auto" => (auto(), area(&[0.0, 1.0, 1.0, 2.0, 2.0, 1.5], &[], |_| {})),
            "positive auto limit 1.2" => (auto(), area(&[0.0, 1.0, 1.0, 2.0, 2.0, 1.5], &[], |s| s.limit = 1.2)),
            "positive auto constant 0.5" => (auto(), area(&[0.0, 1.0, 1.0, 2.0, 2.0, 1.5], &[], |s| s.constant_y2 = 0.5)),
            "positive auto points2" => (auto(), area(&[0.0, 1.0, 1.0, 2.0, 2.0, 1.5], &[0.0, 3.0, 2.0, 4.0], |_| {})),
            "labels and legend" => (fixed(0.0, 4.0, -2.0, 2.0), area(z, &[], |s| s.title = "ta".into())),
            "broken line" => (fixed(0.0, 4.0, -2.0, 2.0), area(&[0.0, 1.0, 1.0, -1.0, 2.0, NAN, 3.0, -0.5, 4.0, 0.5], &[], |_| {})),
            "single point" => (fixed(0.0, 4.0, -2.0, 2.0), area(&[2.0, 1.0], &[], |s| s.marker_type = MarkerType::Square)),
            "empty" => (fixed(0.0, 4.0, -2.0, 2.0), area(&[], &[], |_| {})),
            _ => return Err("no builder"),
        };
        with(m, s)
    } else if let Some(r) = label.strip_prefix("TL2 ") {
        match r {
            "twocolor positive auto limit 5" => with(auto(), two(&[0.0, 1.0, 1.0, 2.0], |s| s.limit = 5.0)),
            "threecolor auto limits outside" => with(
                auto(),
                three(&[0.0, 1.0, 1.0, 2.0], |s| {
                    s.limit_lo = -3.0;
                    s.limit_hi = 5.0;
                }),
            ),
            _ => return Err("no builder"),
        }
    } else if let Some(r) = label.strip_prefix("TLX ") {
        match r {
            "threecolor transposed" => {
                let mut s = three(z, |s| {
                    s.limit_lo = -0.5;
                    s.limit_hi = 0.5;
                });
                s.line.series = keyed(s.line.series.clone());
                with(trans(0.0, 4.0, -2.0, 2.0), s)
            }
            "extrap transposed" => {
                let mut s = extrap(z, &[(1.0, 2.0)], |s| {
                    s.color = PlotterColors::BLACK;
                    s.extrapolation_color = PlotterColors::RED;
                });
                s.line.series = keyed(s.line.series.clone());
                with(trans(0.0, 4.0, -2.0, 2.0), s)
            }
            "extrap window 0.5..3" => with(fixed(0.5, 3.0, -2.0, 2.0), extrap(z, &[(1.0, 2.0)], tlx_black_red)),
            "extrap touching" => with(fixed(0.0, 4.0, -2.0, 2.0), extrap(z, &[(1.0, 2.0), (2.0, 3.0)], tlx_black_red)),
            "extrap dashes main" => with(
                fixed(0.0, 4.0, -2.0, 2.0),
                extrap(z, &[(1.0, 2.0)], |s| {
                    tlx_black_red(s);
                    s.dashes = Some(vec![2.0, 2.0]);
                }),
            ),
            "extrap style automatic" => with(
                fixed(0.0, 4.0, -2.0, 2.0),
                extrap(z, &[(1.0, 2.0)], |s| {
                    tlx_black_red(s);
                    s.line_style = LineStyle::Automatic;
                }),
            ),
            "extrap ext automatic" => {
                // Deliberate: the automatic extrapolation colour is drawn as its actual value.
                patches.push(replace_all("stroke=#00000001", "stroke=#FF000000"));
                with(
                    fixed(0.0, 4.0, -2.0, 2.0),
                    extrap(z, &[(1.0, 2.0)], |s| {
                        s.color = PlotterColors::BLACK;
                        s.extrapolation_color = PlotterColors::AUTOMATIC;
                        s.extrapolation_line_style = LineStyle::Automatic;
                    }),
                )
            }
            "extrap labels legend" => with(
                fixed(0.0, 4.0, -2.0, 2.0),
                extrap(z, &[(1.0, 2.0)], |s| {
                    tlx_black_red(s);
                    s.line_style = LineStyle::Solid;
                    s.line_legend_position = LineLegendPosition::End;
                    s.title = "ex".into();
                    s.label_format_string = "{1}".into();
                }),
            ),
            "twocolor window 0.5..3" => with(fixed(0.5, 3.0, -2.0, 2.0), two(z, red_blue)),
            "twocolor auto" => with(auto(), two(z, red_blue)),
            "threecolor auto" => with(
                auto(),
                three(z, |s| {
                    s.limit_lo = -0.5;
                    s.limit_hi = 0.5;
                }),
            ),
            "twocolor log limit 10" => with(
                log_y(),
                two(&[0.0, 1.0, 1.0, 100.0, 2.0, 5.0, 3.0, 50.0], |s| {
                    s.limit = 10.0;
                    red_blue(s)
                }),
            ),
            "twocolor log limit 0" => return Err("deliberate: a limit the logarithmic axis cannot show is below every value (.NET draws the whole line in color2)"),
            _ => return Err("no builder"),
        }
    } else if label == "FUNCTION drawn sin dx 0.5" {
        with(fixed(-3.0, 3.0, -1.5, 1.5), FunctionSeries::new(f64::sin, -3.0, 3.0, 0.5, "sin"))
    } else {
        return Err("no builder");
    };
    Ok((m, patches))
}

fn tlx_black_red(s: &mut ExtrapolationLineSeries) {
    s.color = PlotterColors::BLACK;
    s.extrapolation_color = PlotterColors::RED;
}

/// The observation program's log case of LINEARBAR: a fixed x axis -1..6, a logarithmic y.
fn log_y_fixed_x() -> PlotModel {
    let mut m = PlotModel::new();
    m.axes.push(axis(AxisPosition::Bottom, -1.0, 6.0));
    m.axes.push(LogarithmicAxis::new(AxisPosition::Left));
    m
}

/// Splits "label (WxH)".
fn label_size(title: &str) -> (&str, f64, f64) {
    let open = title.rfind(" (").expect("a size");
    let (w, h) = title[open + 2..title.len() - 1].split_once('x').expect("WxH");
    (&title[..open], w.parse().unwrap(), h.parse().unwrap())
}

#[test]
fn the_line_family_draw_records_are_the_dotnet_libraries() {
    let mut failures = Vec::new();
    let (mut compared, mut skipped) = (0, Vec::new());
    for (title, observed) in OBSERVED_DRAWS {
        let (label, w, h) = label_size(title);
        let (mut model, patches) = match observed_case(label) {
            Ok(c) => c,
            Err(reason) => {
                skipped.push(format!("{label}: {reason}"));
                continue;
            }
        };
        let mut expected: Vec<String> = observed.iter().map(|s| s.to_string()).collect();
        for p in &patches {
            p(&mut expected);
        }
        let got = drawn(&mut model, w, h);
        compared += 1;
        let first = expected.iter().zip(&got).position(|(e, g)| !same_line(e, g));
        if let Some(i) = first {
            failures.push(format!("{label}: call {i}\n  .NET: {}\n  ours: {}", expected[i], got[i]));
        } else if expected.len() != got.len() {
            failures.push(format!("{label}: {} calls observed, {} drawn; next .NET {:?}, ours {:?}", expected.len(), got.len(), expected.get(got.len()), got.get(expected.len())));
        }
    }
    for s in &skipped {
        assert!(!s.ends_with("no builder"), "an observed case has no builder: {s}");
    }
    assert!(failures.is_empty(), "{} of {compared} cases differ:\n{}", failures.len(), failures.join("\n"));
    assert!(compared > 140, "only {compared} cases compared");
}

#[test]
fn the_legend_symbols_are_the_dotnet_libraries() {
    let mut failures = Vec::new();
    for (case, observed) in OBSERVED_LEGEND_SYMBOLS {
        let series: Box<dyn Series> = match *case {
            "twocolor" => Box::new(two(&[0.0, 0.0, 1.0, 1.0], |s| {
                red_blue(s);
                s.line_style2 = LineStyle::Dash;
            })),
            "twocolor marker" => Box::new(two(&[0.0, 0.0, 1.0, 1.0], |s| {
                red_blue(s);
                s.marker_type = MarkerType::Circle;
            })),
            "twocolorarea" => Box::new(area(&[0.0, 0.0, 1.0, 1.0], &[], area_rb)),
            "twocolorarea auto" => Box::new(area(&[0.0, 0.0, 1.0, 1.0], &[], |_| {})),
            "threecolor" => Box::new(three(&[0.0, 0.0, 1.0, 1.0], |s| {
                s.color_lo = PlotterColors::BLUE;
                s.color_hi = PlotterColors::RED;
                s.color = PlotterColors::BLACK;
            })),
            "extrap" => Box::new(extrap(&[0.0, 0.0, 1.0, 1.0], &[], |s| {
                s.color = PlotterColors::BLACK;
                s.extrapolation_color = PlotterColors::GRAY;
                s.extrapolation_line_style = LineStyle::Dash;
            })),
            "extrap marker" => Box::new(extrap(&[0.0, 0.0, 1.0, 1.0], &[(0.0, 0.5)], |s| {
                s.color = PlotterColors::BLACK;
                s.marker_type = MarkerType::Square;
            })),
            "extrap dashes" => Box::new(extrap(&[0.0, 0.0, 1.0, 1.0], &[], |s| {
                s.color = PlotterColors::BLACK;
                s.extrapolation_dashes = Some(vec![3.0, 1.0]);
            })),
            "stair" => Box::new(stair(&[0.0, 0.0, 1.0, 1.0], |s| s.marker_type = MarkerType::Circle)),
            "stem" => Box::new(stem(&[0.0, 0.0, 1.0, 1.0], |_| {})),
            "linearbar" => Box::new(bars(&[0.0, 0.2, 1.0, 0.8], |_| {})),
            "linearbar styled" => Box::new(bars(&[0.0, 0.2, 1.0, 0.8], |s| {
                s.fill_color = PlotterColors::GREEN;
                s.stroke_color = PlotterColors::BLACK;
                s.stroke_thickness = 2.0;
                s.negative_fill_color = PlotterColors::RED;
            })),
            "function" => Box::new(FunctionSeries::new(|x| x, 0.0, 1.0, 0.5, "")),
            other => panic!("no builder for legend case {other}"),
        };
        let mut m = fixed(0.0, 2.0, 0.0, 1.0);
        m.series.push(series);
        m.update(true);
        let mut rc = RecordingRenderContext::new();
        m.render(&mut rc, PlotterRect::new(0.0, 0.0, 300.0, 200.0));
        let mut rc = RecordingRenderContext::new();
        let ctx = m.context();
        m.series[0].render_legend(&mut rc, PlotterRect::new(10.0, 20.0, 16.0, 10.0), &ctx);
        let got: Vec<String> = rc.calls.iter().filter_map(format_call).collect();
        let ok = got.len() == observed.len() && observed.iter().zip(&got).all(|(e, g)| same_line(e, g));
        if !ok {
            failures.push(format!("{case}:\n  .NET: {observed:?}\n  ours: {got:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// A smoothed line keeps its colours per band (the smoothed cases are not compared: the
/// canonical spline includes its first point here, a deliberate difference).
#[test]
fn a_smoothed_two_colour_line_draws_both_bands() {
    let mut m = with(
        fixed(0.0, 4.0, -2.0, 2.0),
        two(&ZIG, |s| {
            red_blue(s);
            s.interpolation_algorithm = Some(InterpolationAlgorithms::canonical_spline());
        }),
    );
    let calls = drawn(&mut m, 300.0, 200.0);
    assert_eq!(calls.iter().filter(|c| c.starts_with("Line")).count(), 2);
    let _ = LineSeries::default();
}
