//! The bar models the .NET library was observed drawing (`Program.cs`,
//! sections bar3draw, bar3track, bar3extra, bar3defaults), rebuilt with this crate and compared
//! call for call with the recording context: every number to 1e-9 (relative), every other token
//! exactly. Also the comparer the pie tests use.

use super::tests_observed_draws::OBSERVED_BAR_DRAWS;
use crate::axes::{AxisCommon, AxisPosition, CategoryAxis, LinearAxis};
use crate::rendering::{DrawCall, RecordingRenderContext};
use crate::series::{BarItem, BarSeries, LabelPlacement, LineSeries, SeriesCommon};
use crate::{DataPoint, LineStyle, PlotModel, PlotterColor, PlotterColors, PlotterRect, ScreenPoint, SelectionMode};

/// A point list as the observation program printed it (long lists shortened like the table).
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

/// One recorded call as the .NET observation program printed it (font names as `*`); `None` for
/// what the table leaves out (tool tips).
pub(crate) fn format_call(c: &DrawCall) -> Option<String> {
    Some(match c {
        DrawCall::Line { points: p, stroke, thickness, edge_rendering_mode, dash_array, line_join } => format!("Line {} stroke={} t={} {:?} {} {:?}", points(p), color(*stroke), thickness, edge_rendering_mode, dashes(dash_array), line_join),
        DrawCall::LineSegments { points: p, stroke, thickness, edge_rendering_mode, dash_array, line_join } => {
            format!("LineSegments n={} {} stroke={} t={} {:?} {} {:?}", p.len(), points(p), color(*stroke), thickness, edge_rendering_mode, dashes(dash_array), line_join)
        }
        DrawCall::Polygon { points: p, fill, stroke, thickness, edge_rendering_mode, dash_array, line_join } => {
            format!("Polygon {} fill={} stroke={} t={} {:?} {} {:?}", points(p), color(*fill), color(*stroke), thickness, edge_rendering_mode, dashes(dash_array), line_join)
        }
        DrawCall::Polygons { polygons, fill, stroke, thickness, edge_rendering_mode } => {
            format!("Polygons n={} fill={} stroke={} t={} {:?} {}", polygons.len(), color(*fill), color(*stroke), thickness, edge_rendering_mode, polygons.iter().map(|p| points(p)).collect::<Vec<_>>().join(" | "))
        }
        DrawCall::Rectangle { rectangle, fill, stroke, thickness, edge_rendering_mode } => format!("Rectangle {} fill={} stroke={} t={} {:?}", rect(rectangle), color(*fill), color(*stroke), thickness, edge_rendering_mode),
        DrawCall::Rectangles { rectangles, fill, stroke, thickness, edge_rendering_mode } => {
            format!("Rectangles n={} fill={} stroke={} t={} {:?} {}", rectangles.len(), color(*fill), color(*stroke), thickness, edge_rendering_mode, rectangles.iter().map(rect).collect::<Vec<_>>().join(" "))
        }
        DrawCall::Ellipse { extents, fill, stroke, thickness, edge_rendering_mode } => format!("Ellipse {} fill={} stroke={} t={} {:?}", rect(extents), color(*fill), color(*stroke), thickness, edge_rendering_mode),
        DrawCall::Ellipses { extents, fill, stroke, thickness, edge_rendering_mode } => format!("Ellipses n={} fill={} stroke={} t={} {:?}", extents.len(), color(*fill), color(*stroke), thickness, edge_rendering_mode),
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
                Some(s) => format!("{}x{}", s.width, s.height),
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
pub(crate) fn same_line(expected: &str, actual: &str) -> bool {
    let e = tokens(expected);
    let a = tokens(actual);
    e.len() == a.len()
        && e.iter().zip(&a).all(|(x, y)| match (x, y) {
            (Token::Number(p), Token::Number(q)) => (p - q).abs() <= 1e-9 * p.abs().max(q.abs()).max(1.0) || (p.is_nan() && q.is_nan()),
            (Token::Text(p), Token::Text(q)) => p == q,
            _ => false,
        })
}

/// The observed lines of a table entry, normalised (font names as `*`).
pub(crate) fn expected_lines(lines: &[&str]) -> Vec<String> {
    lines.iter().map(|l| l.replace("font=Segoe UI", "font=*").replace("font=null", "font=*")).collect()
}

/// Our lines for a model drawn at a size; `series_only` keeps the series' clip run (from the
/// second push of a clip to its pop), as the table's "SERIES-ONLY" entries do.
pub(crate) fn actual_lines(model: &mut PlotModel, width: f64, height: f64, series_only: bool) -> Vec<String> {
    let mut rc = RecordingRenderContext::new();
    model.render(&mut rc, PlotterRect::new(0.0, 0.0, width, height));
    let lines: Vec<String> = rc.calls.iter().filter_map(format_call).collect();
    if !series_only {
        return lines;
    }
    let clips: Vec<usize> = lines.iter().enumerate().filter(|(_, l)| l.starts_with("PushClip")).map(|(i, _)| i).collect();
    match clips.get(1) {
        Some(&start) => {
            let end = (start..lines.len()).find(|&i| lines[i] == "PopClip").unwrap_or(lines.len() - 1);
            lines[start..=end].to_vec()
        }
        None => Vec::new(),
    }
}

/// The size in a table title "name (WxH)".
pub(crate) fn title_size(title: &str) -> (String, f64, f64) {
    let open = title.rfind(" (").expect("a size in the title");
    let size = &title[open + 2..title.len() - 1];
    let (w, h) = size.split_once('x').expect("WxH");
    (title[..open].to_string(), w.parse().expect("width"), h.parse().expect("height"))
}

/// Compares one table entry with our drawing; the first difference as the error.
pub(crate) fn compare(title: &str, observed: &[&str], model: &mut PlotModel, patch: impl Fn(&mut Vec<String>)) -> Result<(), String> {
    let (_, w, h) = title_size(title);
    let series_only = observed.first() == Some(&"SERIES-ONLY");
    let mut expected = expected_lines(if series_only { &observed[1..] } else { observed });
    patch(&mut expected);
    let actual = actual_lines(model, w, h, series_only);
    for (i, (e, a)) in expected.iter().zip(&actual).enumerate() {
        if !same_line(e, a) {
            return Err(format!("{title}: line {i} differs\n  .NET: {e}\n  ours: {a}"));
        }
    }
    if expected.len() != actual.len() {
        let more = if expected.len() > actual.len() { format!(".NET has more, next: {}", expected[actual.len()]) } else { format!("ours has more, next: {}", actual[expected.len()]) };
        return Err(format!("{title}: {} lines observed, {} drawn; {more}", expected.len(), actual.len()));
    }
    Ok(())
}

// ----- the models (the observation program's helpers, in Rust) -----

fn bars(values: &[f64]) -> BarSeries {
    BarSeries::from_values(values.iter().copied())
}

fn with(mut s: BarSeries, f: impl FnOnce(&mut BarSeries)) -> BarSeries {
    f(&mut s);
    s
}

fn bar_model(columns: bool, labels: &[&str], cc: impl FnOnce(&mut CategoryAxis), cv: impl FnOnce(&mut LinearAxis), series: Vec<BarSeries>) -> PlotModel {
    let mut m = PlotModel::new();
    let mut c = CategoryAxis::with_labels(if columns { AxisPosition::Bottom } else { AxisPosition::Left }, labels.iter().copied());
    c.key = "c".into();
    let mut v = LinearAxis { axis: AxisCommon { position: if columns { AxisPosition::Left } else { AxisPosition::Bottom }, key: "v".into(), ..Default::default() }, ..Default::default() };
    cc(&mut c);
    cv(&mut v);
    m.axes.push(c);
    m.axes.push(v);
    for mut s in series {
        s.x_axis_key = "v".into();
        s.y_axis_key = "c".into();
        m.series.push(s);
    }
    m
}

fn no_c(_: &mut CategoryAxis) {}
fn no_v(_: &mut LinearAxis) {}

fn stacked(s: BarSeries) -> BarSeries {
    with(s, |s| s.is_stacked = true)
}

fn grouped(s: BarSeries, group: &str) -> BarSeries {
    with(s, |s| {
        s.is_stacked = true;
        s.stack_group = group.into();
    })
}

fn titled(s: BarSeries, title: &str) -> BarSeries {
    with(s, |s| s.title = title.into())
}

fn line(points: &[(f64, f64)], x_key: &str, y_key: &str) -> LineSeries {
    LineSeries { series: SeriesCommon { x_axis_key: x_key.into(), y_axis_key: y_key.into(), ..Default::default() }, points: points.iter().map(|&(x, y)| DataPoint::new(x, y)).collect(), ..Default::default() }
}

const FOUR: [&str; 4] = ["North", "South", "East", "West"];
const QUARTERS: [&str; 4] = ["Q1", "Q2", "Q3", "Q4"];

/// The model of a table entry; `None` for an entry compared elsewhere (see the reasons).
pub(super) fn bar_model_named(name: &str) -> Option<PlotModel> {
    let abc = ["A", "B", "C"];
    let ab = ["A", "B"];
    Some(match name {
        "category axis alone (3 labels, no series)" => {
            let mut m = PlotModel::new();
            m.axes.push(CategoryAxis::with_labels(AxisPosition::Bottom, abc));
            m.axes.push(LinearAxis::new(AxisPosition::Left));
            m
        }
        "columns one series" => bar_model(true, &FOUR, no_c, no_v, vec![bars(&[150.0, 88.0, 165.0, 102.0])]),
        "horizontal two series" => bar_model(false, &FOUR, no_c, no_v, vec![titled(bars(&[120.0, 95.0, 140.0, 70.0]), "2025"), titled(bars(&[150.0, 88.0, 165.0, 102.0]), "2026")]),
        "horizontal no keys" => {
            let mut m = PlotModel::new();
            m.axes.push(CategoryAxis::with_labels(AxisPosition::Left, FOUR));
            m.axes.push(LinearAxis::new(AxisPosition::Bottom));
            m.series.push(bars(&[120.0, 95.0, 140.0, 70.0]));
            m
        }
        "grouped three" => bar_model(true, &QUARTERS, no_c, no_v, vec![bars(&[5.0, 7.0, 6.0, 8.0]), bars(&[3.0, 4.0, 6.0, 5.0]), bars(&[6.0, 5.0, 4.0, 7.0])]),
        "stacked three" => bar_model(true, &QUARTERS, no_c, no_v, vec![grouped(bars(&[5.0, 7.0, 6.0, 8.0]), "s"), grouped(bars(&[3.0, 4.0, 6.0, 5.0]), "s"), grouped(bars(&[6.0, 5.0, 4.0, 7.0]), "s")]),
        "stacked default group" => bar_model(true, &["Q1", "Q2"], no_c, no_v, vec![stacked(bars(&[5.0, 7.0])), stacked(bars(&[3.0, 4.0]))]),
        "stack groups and plain" => bar_model(true, &["Q1", "Q2", "Q3"], no_c, no_v, vec![grouped(bars(&[5.0, 7.0, 6.0]), "a"), grouped(bars(&[3.0, 4.0, 6.0]), "a"), grouped(bars(&[6.0, 5.0, 4.0]), "b"), bars(&[2.0, 3.0, 1.0])]),
        "stacked mixed signs" => bar_model(true, &abc, no_c, no_v, vec![stacked(bars(&[5.0, -3.0, 2.0])), stacked(bars(&[-2.0, -4.0, 3.0])), stacked(bars(&[4.0, 1.0, -6.0]))]),
        "negative fill" => bar_model(
            true,
            &["Jan", "Feb", "Mar", "Apr"],
            no_c,
            |v| v.extra_gridlines = vec![0.0],
            vec![with(bars(&[4.0, -2.0, 6.0, -5.0]), |s| {
                s.fill_color = PlotterColors::SEA_GREEN;
                s.negative_fill_color = PlotterColors::INDIAN_RED;
            })],
        ),
        "negative no negative fill" => bar_model(true, &["Jan", "Feb"], no_c, no_v, vec![bars(&[4.0, -2.0])]),
        "base value 50" => bar_model(
            true,
            &abc,
            no_c,
            no_v,
            vec![with(bars(&[62.0, 45.0, 71.0]), |s| {
                s.base_value = 50.0;
                s.fill_color = PlotterColors::GOLDENROD;
                s.stroke_color = PlotterColors::BLACK;
                s.stroke_thickness = 1.0;
            })],
        ),
        "base line 30" => bar_model(true, &abc, no_c, no_v, vec![with(bars(&[62.0, 45.0, 71.0]), |s| s.base_line = 30.0)]),
        "base value 50 base line 30" => bar_model(
            true,
            &abc,
            no_c,
            no_v,
            vec![with(bars(&[62.0, 45.0, 71.0]), |s| {
                s.base_value = 50.0;
                s.base_line = 30.0;
            })],
        ),
        "stacked base value 10" => bar_model(true, &ab, no_c, no_v, vec![with(stacked(bars(&[5.0, 7.0])), |s| s.base_value = 10.0), with(stacked(bars(&[3.0, -4.0])), |s| s.base_value = 10.0)]),
        "labels placements columns=False" | "labels placements columns=True" => {
            let columns = name.ends_with("True");
            let placements = [LabelPlacement::Outside, LabelPlacement::Inside, LabelPlacement::Middle, LabelPlacement::Base];
            let series = placements
                .iter()
                .enumerate()
                .map(|(k, &p)| {
                    with(bars(&[20.0 + 10.0 * k as f64, -(35.0 + 5.0 * k as f64)]), |s| {
                        s.title = format!("{p:?}");
                        s.label_placement = p;
                        s.label_format_string = "{0:0}".into();
                    })
                })
                .collect();
            bar_model(
                columns,
                &ab,
                no_c,
                |v| {
                    v.maximum_padding = 0.12;
                    v.minimum_padding = 0.12;
                },
                series,
            )
        }
        "labels angle margin color" => bar_model(
            true,
            &ab,
            no_c,
            no_v,
            vec![
                with(bars(&[20.0, -10.0]), |s| {
                    s.label_format_string = "{0}".into();
                    s.label_angle = 30.0;
                    s.label_margin = 5.0;
                    s.label_color = PlotterColors::RED;
                    s.font_size = 10.0;
                }),
                with(bars(&[15.0, 5.0]), |s| {
                    s.label_format_string = "{0}".into();
                    s.label_placement = LabelPlacement::Inside;
                    s.label_angle = -90.0;
                }),
            ],
        ),
        "labels stacked" => bar_model(
            true,
            &ab,
            no_c,
            no_v,
            vec![
                with(stacked(bars(&[5.0, 7.0])), |s| {
                    s.label_format_string = "{0}".into();
                    s.label_placement = LabelPlacement::Middle;
                }),
                with(stacked(bars(&[3.0, 4.0])), |s| s.label_format_string = "{0}".into()),
            ],
        ),
        "label format {0:0.0} units" => bar_model(
            true,
            &ab,
            no_c,
            no_v,
            vec![with(bars(&[5.0, 7.25]), |s| {
                s.label_format_string = "{0:0.0} units".into();
                s.title = "T".into();
            })],
        ),
        "bar widths 0.5 and 2" => bar_model(true, &ab, no_c, no_v, vec![with(bars(&[5.0, 7.0]), |s| s.bar_width = 0.5), with(bars(&[3.0, 4.0]), |s| s.bar_width = 2.0)]),
        "bar width stacked mix" => bar_model(true, &ab, no_c, no_v, vec![with(stacked(bars(&[5.0, 7.0])), |s| s.bar_width = 0.5), with(stacked(bars(&[3.0, 4.0])), |s| s.bar_width = 2.0), bars(&[1.0, 2.0])]),
        "gap width 0" | "gap width 0.2" | "gap width 2" => {
            let g: f64 = name["gap width ".len()..].parse().ok()?;
            bar_model(true, &abc, |c| c.gap_width = g, no_v, vec![bars(&[4.0, 7.0, 5.0]), bars(&[2.0, 3.0, 1.0])])
        }
        "tick centered gridlines" => bar_model(
            true,
            &["A", "B", "C", "D"],
            |c| {
                c.is_tick_centered = true;
                c.major_gridline_style = LineStyle::Solid;
                c.gap_width = 0.2;
            },
            no_v,
            vec![bars(&[4.0, 7.0, 5.0, 6.0])],
        ),
        "gridlines not centered" => bar_model(
            true,
            &abc,
            |c| {
                c.major_gridline_style = LineStyle::Solid;
                c.minor_gridline_style = LineStyle::Dot;
            },
            no_v,
            vec![bars(&[4.0, 7.0, 5.0])],
        ),
        "fewer labels than items" => bar_model(true, &ab, no_c, no_v, vec![bars(&[4.0, 7.0, 5.0, 6.0])]),
        "no labels" => bar_model(true, &[], no_c, no_v, vec![bars(&[4.0, 7.0, 5.0])]),
        "more labels than items" => bar_model(true, &["A", "B", "C", "D", "E"], no_c, no_v, vec![bars(&[4.0, 7.0])]),
        "explicit category indices" => {
            let s = BarSeries { items: vec![BarItem::with_category(4.0, 2), BarItem::new(7.0), BarItem::with_category(5.0, 0), BarItem::new(6.0)], ..Default::default() };
            bar_model(true, &["A", "B", "C", "D"], no_c, no_v, vec![s])
        }
        "uneven series lengths" => bar_model(true, &abc, no_c, no_v, vec![bars(&[4.0, 7.0, 5.0]), bars(&[2.0, 3.0])]),
        "invisible series in group" => bar_model(true, &ab, no_c, no_v, vec![bars(&[4.0, 7.0]), with(bars(&[2.0, 3.0]), |s| s.is_visible = false), bars(&[5.0, 1.0])]),
        "item colours stroke" => {
            let s = BarSeries {
                items: vec![BarItem { color: PlotterColors::RED, ..BarItem::new(4.0) }, BarItem::new(-7.0), BarItem { color: PlotterColors::BLUE, ..BarItem::new(5.0) }],
                stroke_color: PlotterColors::NAVY,
                stroke_thickness: 2.0,
                negative_fill_color: PlotterColors::ORANGE,
                ..Default::default()
            };
            bar_model(true, &abc, no_c, no_v, vec![s])
        }
        "category reversed" => bar_model(
            true,
            &abc,
            |c| {
                c.start_position = 1.0;
                c.end_position = 0.0;
            },
            no_v,
            vec![bars(&[4.0, 7.0, 5.0]), bars(&[1.0, 2.0, 3.0])],
        ),
        "horizontal reversed value" => bar_model(
            false,
            &ab,
            no_c,
            |v| {
                v.start_position = 1.0;
                v.end_position = 0.0;
            },
            vec![bars(&[4.0, 7.0])],
        ),
        "category angle -45" => bar_model(true, &["Category alpha", "Category beta", "Category gamma"], |c| c.angle = -45.0, no_v, vec![bars(&[5.0, 8.0, 3.0])]),
        "category explicit min max" => bar_model(
            true,
            &["A", "B", "C", "D"],
            |c| {
                c.minimum = 0.5;
                c.maximum = 2.5;
            },
            no_v,
            vec![bars(&[4.0, 7.0, 5.0, 6.0])],
        ),
        "category with padding" => bar_model(
            true,
            &abc,
            |c| {
                c.minimum_padding = 0.1;
                c.maximum_padding = 0.1;
            },
            no_v,
            vec![bars(&[4.0, 7.0, 5.0])],
        ),
        "category major step 2" => bar_model(true, &["A", "B", "C", "D", "E"], |c| c.major_step = 2.0, no_v, vec![bars(&[4.0, 7.0, 5.0, 1.0, 2.0])]),
        "bar and line on categories" => {
            let mut m = bar_model(true, &abc, no_c, no_v, vec![bars(&[4.0, 7.0, 5.0])]);
            m.series.push(line(&[(0.0, 3.0), (1.0, 6.0), (2.0, 2.0)], "c", "v"));
            m
        }
        "line on category axis only" => {
            let mut m = PlotModel::new();
            m.axes.push(CategoryAxis::with_labels(AxisPosition::Bottom, abc));
            m.series.push(line(&[(0.0, 3.0), (1.0, 6.0), (2.0, 2.0)], "", ""));
            m
        }
        "selected item" => bar_model(
            true,
            &ab,
            no_c,
            no_v,
            vec![with(bars(&[4.0, 7.0]), |s| {
                s.selection_mode = SelectionMode::Single;
                s.select_item(1);
            })],
        ),
        "selected all" => bar_model(true, &ab, no_c, no_v, vec![with(bars(&[4.0, 7.0]), |s| s.select())]),
        "NaN item" => bar_model(true, &abc, no_c, no_v, vec![bars(&[4.0, f64::NAN, 5.0])]),
        "bar no category axis" => {
            let mut m = PlotModel::new();
            m.series.push(bars(&[4.0, 7.0]));
            m
        }
        "two category axes two series" => {
            let mut m = PlotModel::new();
            let mut c1 = CategoryAxis::with_labels(AxisPosition::Bottom, ab);
            c1.key = "c1".into();
            let mut c2 = CategoryAxis::with_labels(AxisPosition::Top, ["X", "Y", "Z"]);
            c2.key = "c2".into();
            m.axes.push(c1);
            m.axes.push(c2);
            m.axes.push(LinearAxis { axis: AxisCommon { position: AxisPosition::Left, key: "v".into(), ..Default::default() }, ..Default::default() });
            let mut s1 = bars(&[4.0, 7.0]);
            s1.x_axis_key = "v".into();
            s1.y_axis_key = "c1".into();
            let mut s2 = bars(&[1.0, 2.0, 3.0]);
            s2.x_axis_key = "v".into();
            s2.y_axis_key = "c2".into();
            m.series.push(s1);
            m.series.push(s2);
            m
        }
        "track columns" => bar_model(true, &["North", "South", "East"], no_c, no_v, vec![titled(bars(&[150.0, 88.0, 165.0]), "2026"), titled(bars(&[50.0, 60.0, 70.0]), "2025")]),
        "track horizontal" => bar_model(
            false,
            &ab,
            no_c,
            no_v,
            vec![with(bars(&[5.0, -3.0]), |s| {
                s.title = "h".into();
                s.tracker_format_string = "{0}|{1}|{2}|{3}|{4}".into();
            })],
        ),
        "track stacked" => bar_model(true, &ab, no_c, no_v, vec![titled(stacked(bars(&[5.0, 7.0])), "a"), titled(stacked(bars(&[3.0, 4.0])), "b")]),
        "log value axis" => {
            let mut m = PlotModel::new();
            let mut c = CategoryAxis::with_labels(AxisPosition::Bottom, ab);
            c.key = "c".into();
            m.axes.push(c);
            let mut v = crate::axes::LogarithmicAxis::new(AxisPosition::Left);
            v.key = "v".into();
            m.axes.push(v);
            let mut s = bars(&[10.0, 1000.0]);
            s.x_axis_key = "v".into();
            s.y_axis_key = "c".into();
            m.series.push(s);
            m
        }
        "E1 all negative" => bar_model(true, &ab, no_c, no_v, vec![bars(&[-4.0, -7.0])]),
        "E2 base value 50 values above" => bar_model(true, &ab, no_c, no_v, vec![with(bars(&[60.0, 70.0]), |s| s.base_value = 50.0)]),
        "E3 base line 30 values above" => bar_model(true, &ab, no_c, no_v, vec![with(bars(&[60.0, 70.0]), |s| s.base_line = 30.0)]),
        "E4 stacked base 10 small values" => bar_model(true, &ab, no_c, no_v, vec![with(stacked(bars(&[5.0, 12.0])), |s| s.base_value = 10.0), with(stacked(bars(&[3.0, 2.0])), |s| s.base_value = 10.0)]),
        "E5 category no labels line" => {
            let mut m = PlotModel::new();
            m.axes.push(CategoryAxis::new(AxisPosition::Bottom));
            m.series.push(line(&[(0.0, 3.0), (2.0, 6.0)], "", ""));
            m
        }
        "E6 category no labels no series" => {
            let mut m = PlotModel::new();
            m.axes.push(CategoryAxis::new(AxisPosition::Bottom));
            m.axes.push(LinearAxis::new(AxisPosition::Left));
            m
        }
        "E7 stacked uneven presence" => bar_model(true, &abc, no_c, no_v, vec![stacked(bars(&[5.0, 7.0])), stacked(bars(&[3.0])), bars(&[1.0, 2.0, 3.0])]),
        "E9 NaN in second series" => bar_model(true, &ab, no_c, no_v, vec![bars(&[4.0, 7.0]), bars(&[2.0, f64::NAN])]),
        "E10 label and text colour" => bar_model(
            true,
            &["A"],
            no_c,
            no_v,
            vec![with(bars(&[4.0]), |s| {
                s.label_format_string = "{0}".into();
                s.label_color = PlotterColors::RED;
                s.text_color = PlotterColors::BLUE;
            })],
        ),
        "E10b label colour only inside" => bar_model(
            true,
            &["A"],
            no_c,
            no_v,
            vec![with(bars(&[4.0]), |s| {
                s.label_format_string = "{0}".into();
                s.label_color = PlotterColors::RED;
                s.label_placement = LabelPlacement::Inside;
            })],
        ),
        "E18 stacked NaN" => bar_model(true, &ab, no_c, no_v, vec![stacked(bars(&[5.0, f64::NAN])), stacked(bars(&[3.0, 4.0]))]),
        "E19 stacked labels outside negative" => bar_model(true, &["A"], no_c, no_v, vec![with(stacked(bars(&[-5.0])), |s| s.label_format_string = "{0}".into()), with(stacked(bars(&[-3.0])), |s| s.label_format_string = "{0}".into())]),
        "E20 horizontal stacked labels" => bar_model(
            false,
            &["A"],
            no_c,
            no_v,
            vec![
                with(stacked(bars(&[5.0])), |s| {
                    s.label_format_string = "{0}".into();
                    s.label_placement = LabelPlacement::Base;
                }),
                with(stacked(bars(&[3.0])), |s| {
                    s.label_format_string = "{0}".into();
                    s.label_placement = LabelPlacement::Inside;
                }),
            ],
        ),
        "E24 track NaN" => bar_model(true, &ab, no_c, no_v, vec![bars(&[4.0, f64::NAN])]),
        "E25 track base value" => bar_model(true, &ab, no_c, no_v, vec![with(bars(&[62.0, 45.0]), |s| {
            s.base_value = 50.0;
            s.title = "bv".into();
        })]),
        _ => return None,
    })
}

/// Entries not compared call for call here, each with the reason (and the test that covers it).
const NOT_COMPARED: &[(&str, &str)] = &[
    ("label format {0}|{1}", "C# throws and draws its exception; here the bars are drawn and the label format's error is reported (tests: a_label_format_with_a_missing_argument_is_reported)"),
    ("label format {1}", "as above"),
    ("label format {2}", "as above"),
    ("bar on two linear axes", "C# draws its exception text; here the update error (tests: a_bar_series_without_a_category_axis_is_an_update_error)"),
    ("NaN item", "deliberate difference: .NET moves the bars after a NaN item one category down (its position counts only the drawn items); here every item keeps its category (tests: a_missing_value_keeps_the_categories_of_the_bars_after_it)"),
    ("E16 stacked different base values", "deliberate difference: here every stacked bar is inside the value axis' range (tests: stacks_of_different_base_values_stay_inside_the_value_axis)"),
];

#[test]
fn the_bar_draw_records_are_the_dotnet_libraries() {
    let mut failures = Vec::new();
    let mut compared = 0;
    for (title, lines) in OBSERVED_BAR_DRAWS {
        let (name, _, _) = title_size(title);
        if NOT_COMPARED.iter().any(|(n, _)| *n == name) {
            continue;
        }
        let Some(mut model) = bar_model_named(&name) else {
            failures.push(format!("{title}: no model builder"));
            continue;
        };
        model.update(true);
        // DIFFERENCE (label_color does what its name says): the .NET library drew these labels
        // in the text colour.
        let label_colour = |lines: &mut Vec<String>| {
            for l in lines.iter_mut() {
                if l.starts_with("Text '") && l.contains("Center/Middle") && (name == "E10 label and text colour" || name == "E10b label colour only inside" || (name == "labels angle margin color" && l.contains("rot=30"))) {
                    *l = l.replace("fill=#FF0000FF", "fill=#FFFF0000").replace("fill=#FF000000", "fill=#FFFF0000");
                }
            }
        };
        if let Err(e) = compare(title, lines, &mut model, label_colour) {
            failures.push(e);
        }
        compared += 1;
    }
    assert!(failures.is_empty(), "{} of {compared} bar models differ:\n{}", failures.len(), failures.join("\n"));
    assert!(compared >= 60, "only {compared} bar models compared");
}

#[test]
fn every_entry_that_is_not_compared_has_a_reason_and_a_table_entry() {
    for (name, why) in NOT_COMPARED {
        assert!(!why.is_empty());
        assert!(OBSERVED_BAR_DRAWS.iter().any(|(t, _)| title_size(t).0 == *name), "{name} is not in the table");
    }
}
