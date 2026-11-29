//! The error, interval, tornado and rectangle bar models the .NET library was observed drawing
//! (`Program.cs`, sections bs4draw, bs4track, bs4legend, bs4probe,
//! bs4probe4), rebuilt with this crate and compared call for call (the series' clip run, every
//! number to 1e-9), plus their trackers, hit tests, legend symbols, extents and defaults.

use super::tests_observed::{compare, format_call, same_line, title_size};
use super::tests_observed_bar_family_data::{OBSERVED_BAR_FAMILY_DRAWS, OBSERVED_BAR_FAMILY_LEGENDS, OBSERVED_BAR_FAMILY_SERIES, OBSERVED_BAR_FAMILY_TRACKS};
use crate::axes::{AxisPosition, CategoryAxis, LinearAxis, LogarithmicAxis};
use crate::model::HitTestArguments;
use crate::rendering::RecordingRenderContext;
use crate::series::*;
use crate::{PlotModel, PlotterColor, PlotterColors, PlotterRect, ScreenPoint, SelectionMode};

// ----- builders (the observation program's helpers, in Rust) -----

fn with<S>(mut s: S, f: impl FnOnce(&mut S)) -> S {
    f(&mut s);
    s
}

fn err(ve: &[f64]) -> ErrorBarSeries {
    ErrorBarSeries::from_items(ve.chunks(2).map(|c| ErrorBarItem::new(c[0], c[1])))
}

fn ivl(se: &[f64]) -> IntervalBarSeries {
    IntervalBarSeries::from_items(se.chunks(2).map(|c| IntervalBarItem::new(c[0], c[1])))
}

fn tor(mm: &[f64]) -> TornadoBarSeries {
    TornadoBarSeries::from_pairs(mm.chunks(2).map(|c| (c[0], c[1])))
}

fn rb(r: &[f64]) -> RectangleBarSeries {
    RectangleBarSeries::from_items(r.chunks(4).map(|c| RectangleBarItem::new(c[0], c[1], c[2], c[3])))
}

fn bars(values: &[f64]) -> BarSeries {
    BarSeries::from_values(values.iter().copied())
}

fn no_c(_: &mut CategoryAxis) {}
fn no_v(_: &mut LinearAxis) {}

/// A model with a category axis "c" and a value axis "v"; the series name them.
fn cat_model(columns: bool, labels: &[&str], cc: impl FnOnce(&mut CategoryAxis), cv: impl FnOnce(&mut LinearAxis), series: Vec<Box<dyn Series>>) -> PlotModel {
    let mut m = PlotModel::new();
    let mut c = CategoryAxis::with_labels(if columns { AxisPosition::Bottom } else { AxisPosition::Left }, labels.iter().copied());
    c.key = "c".into();
    let mut v = LinearAxis::new(if columns { AxisPosition::Left } else { AxisPosition::Bottom });
    v.key = "v".into();
    cc(&mut c);
    cv(&mut v);
    m.axes.push(c);
    m.axes.push(v);
    for mut s in series {
        s.common_mut().x_axis_key = "v".into();
        s.common_mut().y_axis_key = "c".into();
        m.series.push(s);
    }
    m
}

fn xy_model(cx: impl FnOnce(&mut LinearAxis), cy: impl FnOnce(&mut LinearAxis), series: Vec<Box<dyn Series>>) -> PlotModel {
    let mut m = PlotModel::new();
    let mut x = LinearAxis::new(AxisPosition::Bottom);
    let mut y = LinearAxis::new(AxisPosition::Left);
    cx(&mut x);
    cy(&mut y);
    m.axes.push(x);
    m.axes.push(y);
    for s in series {
        m.series.push(s);
    }
    m
}

fn b<S: Series + 'static>(s: S) -> Box<dyn Series> {
    Box::new(s)
}

const AB: [&str; 2] = ["A", "B"];
const ABC: [&str; 3] = ["A", "B", "C"];

/// The model of a table entry by name.
pub(super) fn bar_family_model(name: &str) -> Option<PlotModel> {
    let placements = |n: &str| match n {
        "Outside" => LabelPlacement::Outside,
        "Inside" => LabelPlacement::Inside,
        "Middle" => LabelPlacement::Middle,
        _ => LabelPlacement::Base,
    };
    Some(match name {
        // ---- error bars
        "err catalogue" => {
            let mut m = super::tests_catalogue_bar_family::catalogue_model("errorbar")?;
            m.title = String::new();
            m.default_font = String::new();
            m
        }
        "err default columns" => cat_model(true, &ABC, no_c, no_v, vec![b(err(&[5.0, 1.0, 7.0, 2.0, 3.0, 0.5]))]),
        "err horizontal two" => cat_model(false, &ABC, no_c, no_v, vec![b(with(err(&[5.0, 1.0, 7.0, 2.0, 3.0, 0.5]), |s| s.title = "e1".into())), b(with(err(&[4.0, 2.0, -3.0, 1.0, 6.0, 0.0]), |s| s.title = "e2".into()))]),
        "err labels" => cat_model(true, &AB, no_c, no_v, vec![b(with(err(&[5.0, 1.0, -4.0, 2.0]), |s| s.label_format_string = "{0}".into())), b(with(err(&[3.0, 1.0, 6.0, 1.0]), |s| {
            s.label_format_string = "{0:0.0}".into();
            s.label_placement = LabelPlacement::Inside;
        }))]),
        "err label placements" => cat_model(true, &AB, no_c, no_v, vec![b(with(err(&[5.0, 1.0, -4.0, 2.0]), |s| {
            s.label_format_string = "{0}".into();
            s.label_placement = LabelPlacement::Middle;
        })), b(with(err(&[3.0, 1.0, 6.0, 1.0]), |s| {
            s.label_format_string = "{0}".into();
            s.label_placement = LabelPlacement::Base;
        }))]),
        "err and bar" => cat_model(true, &AB, no_c, no_v, vec![b(err(&[5.0, 1.0, 7.0, 2.0])), b(bars(&[3.0, 4.0]))]),
        "err base value 2 width 0.2" => cat_model(true, &AB, no_c, no_v, vec![b(with(err(&[5.0, 1.0, 1.0, 0.5]), |s| {
            s.base_value = 2.0;
            s.error_width = 0.2;
            s.error_stroke_thickness = 3.0;
            s.stroke_color = PlotterColors::RED;
            s.stroke_thickness = 2.0;
        }))]),
        "err selected" => cat_model(true, &AB, no_c, no_v, vec![b(with(err(&[5.0, 1.0, 7.0, 2.0]), |s| s.select()))]),
        "err item colour" => cat_model(true, &AB, no_c, no_v, vec![b(with(err(&[5.0, 1.0, -7.0, 2.0]), |s| {
            s.items[0].color = PlotterColors::RED;
            s.negative_fill_color = PlotterColors::ORANGE;
        }))]),
        "F err stacked" => cat_model(true, &AB, no_c, |v| {
            v.minimum = 0.0;
            v.maximum = 14.0;
        }, vec![b(with(err(&[5.0, 1.0, 7.0, 2.0]), |s| s.is_stacked = true)), b(with(err(&[3.0, 0.5, 4.0, 1.0]), |s| {
            s.is_stacked = true;
            s.label_format_string = "{0}".into();
        }))]),
        "F err negative and nan" => cat_model(true, &["A", "B", "C", "D"], no_c, |v| {
            v.minimum = -8.0;
            v.maximum = 8.0;
        }, vec![b(err(&[-5.0, 1.0, 7.0, f64::NAN, f64::NAN, 1.0, 4.0, -1.0]))]),
        "P err negative extent" => cat_model(true, &AB, no_c, no_v, vec![b(err(&[-5.0, 1.0, 2.0, 3.0]))]),
        "P track err format" => cat_model(true, &AB, |c| c.title = "Cat".into(), |v| v.title = "Val".into(), vec![b(with(err(&[5.0, 1.0, 7.0, 2.0]), |s| {
            s.title = "E".into();
            s.series.tracker_format_string = "{0}|{1}|{2}|{3}|{Error}|{Value}".into();
        }))]),
        "track err" => cat_model(true, &ABC, no_c, no_v, vec![b(with(err(&[5.0, 1.0, 7.0, 2.0, 3.0, 0.5]), |s| s.title = "E".into()))]),
        // ---- interval bars
        "ivl catalogue" => {
            let mut m = super::tests_catalogue_bar_family::catalogue_model("intervalbar")?;
            m.title = "Interval bars".into();
            m.default_font = String::new();
            m
        }
        "ivl labels Middle" | "ivl labels Base" => cat_model(true, &AB, no_c, no_v, vec![b(with(ivl(&[1.0, 3.0, 6.0, 2.0]), |s| {
            s.label_format_string = "{0}-{1}".into();
            s.label_placement = placements(&name[11..]);
            s.label_margin = 4.0;
            s.label_angle = 20.0;
        }))]),
        "P ivl labels Outside" | "P ivl labels Inside" => cat_model(false, &AB, no_c, no_v, vec![b(with(ivl(&[1.0, 3.0, 6.0, 2.0]), |s| {
            s.label_format_string = "{0}-{1}".into();
            s.label_placement = placements(&name[13..]);
        }))]),
        "P ivl nan" => cat_model(true, &["A", "B", "C", "D"], no_c, no_v, vec![b(with(ivl(&[5.0, 2.0, -1.0, 3.0, f64::NAN, 2.0, 1.0, f64::NAN]), |s| s.label_format_string = "{0}".into()))]),
        "P ivl title label" => cat_model(true, &AB, no_c, no_v, vec![b(with(IntervalBarSeries::from_items([IntervalBarItem::with_title(1.0, 2.0, "one"), IntervalBarItem::new(2.0, 4.0)]), |s| s.label_format_string = "{0}".into()))]),
        "P track ivl format" | "P track ivl default" => cat_model(false, &AB, |c| c.title = "Task".into(), |v| v.title = "Week".into(), vec![b(with(IntervalBarSeries::from_items([IntervalBarItem::with_title(1.0, 2.0, "one"), IntervalBarItem::with_title(2.0, 4.0, "two")]), |s| {
            s.title = "T".into();
            s.label_format_string = "{0}".into();
            if name.ends_with("format") {
                s.series.tracker_format_string = "{0}|{1}|{2}|{3}|{4}|{5}".into();
            }
        }))]),
        "F ivl and bars" => cat_model(true, &AB, no_c, no_v, vec![b(with(ivl(&[1.0, 3.0, 2.0, 6.0]), |s| s.label_format_string.clear())), b(bars(&[3.0, 4.0])), b(with(ivl(&[2.0, 5.0, 0.0, 1.0]), |s| s.label_format_string.clear()))]),
        "F ivl and stacked bars" => cat_model(true, &AB, no_c, no_v, vec![b(with(bars(&[3.0, 4.0]), |s| s.is_stacked = true)), b(with(ivl(&[1.0, 3.0, 2.0, 6.0]), |s| s.label_format_string.clear())), b(with(bars(&[1.0, 2.0]), |s| s.is_stacked = true))]),
        "F ivl bar width selected" => cat_model(true, &AB, no_c, no_v, vec![b(with(ivl(&[1.0, 3.0, 2.0, 6.0]), |s| {
            s.bar_width = 0.5;
            s.label_format_string.clear();
            s.select();
        })), b(with(ivl(&[2.0, 5.0, 0.0, 1.0]), |s| {
            s.bar_width = 2.0;
            s.label_format_string.clear();
        }))]),
        "F ivl item colour cat" => cat_model(false, &ABC, no_c, no_v, vec![b(with(IntervalBarSeries::from_items([IntervalBarItem { color: PlotterColors::RED, category_index: 2, ..IntervalBarItem::with_title(1.0, 2.0, "one") }, IntervalBarItem::with_title(2.0, 4.0, "two")]), |s| {
            s.stroke_color = PlotterColors::BLUE;
            s.stroke_thickness = 2.0;
            s.label_format_string = "{0}".into();
        }))]),
        // ---- tornado bars
        "tor catalogue" => {
            let mut m = super::tests_catalogue_bar_family::catalogue_model("tornado")?;
            m.title = "Tornado".into();
            m.default_font = String::new();
            m
        }
        "tor default" => cat_model(false, &ABC, no_c, no_v, vec![b(tor(&[-3.0, 4.0, -1.0, 2.0, -5.0, 1.0]))]),
        "tor base value 5 columns" => cat_model(true, &ABC, no_c, no_v, vec![b(with(tor(&[2.0, 8.0, 4.0, 6.0, 6.0, 9.0]), |s| s.base_value = 5.0))]),
        "tor item base and colours" => cat_model(false, &ABC, no_c, no_v, vec![b(TornadoBarSeries {
            items: vec![TornadoBarItem { minimum_color: PlotterColors::RED, maximum_color: PlotterColors::BLUE, ..TornadoBarItem::with_base(1.0, 5.0, 3.0) }, TornadoBarItem::new(2.0, 4.0), TornadoBarItem::new(f64::NAN, 4.0)],
            base_value: 2.5,
            stroke_color: PlotterColors::BLACK,
            stroke_thickness: 1.0,
            ..Default::default()
        })]),
        "tor labels" => cat_model(false, &AB, no_c, no_v, vec![b(with(tor(&[-3.0, 4.0, -1.0, 2.0]), |s| {
            s.minimum_label_format_string = "{0}".into();
            s.maximum_label_format_string = "{0:0.00}".into();
        }))]),
        "tor labels Inside" | "tor labels Middle" | "tor labels Base" => cat_model(true, &AB, no_c, no_v, vec![b(with(tor(&[-3.0, 4.0, -1.0, 2.0]), |s| {
            s.label_placement = placements(&name[11..]);
            s.label_margin = 3.0;
        }))]),
        "tor and bars" => cat_model(true, &AB, no_c, no_v, vec![b(tor(&[-3.0, 4.0, -1.0, 2.0])), b(bars(&[3.0, 4.0]))]),
        "tor selected" => cat_model(true, &AB, no_c, no_v, vec![b(with(tor(&[-3.0, 4.0, -1.0, 2.0]), |s| s.select()))]),
        "tor min above max" => cat_model(true, &AB, no_c, no_v, vec![b(tor(&[4.0, -3.0, 2.0, 3.0]))]),
        "P tor nan max" => cat_model(true, &AB, no_c, no_v, vec![b(tor(&[-1.0, f64::NAN, -2.0, 3.0]))]),
        "P tor labels empty" => cat_model(true, &["A"], no_c, no_v, vec![b(with(tor(&[-1.0, 2.0]), |s| {
            s.minimum_label_format_string.clear();
            s.maximum_label_format_string.clear();
        }))]),
        "P tor item colours via fill" => cat_model(true, &["A"], no_c, no_v, vec![b(with(tor(&[-1.0, 2.0]), |s| s.items[0].minimum_color = PlotterColors::GREEN))]),
        "track tor" => cat_model(false, &ABC, no_c, no_v, vec![b(with(tor(&[-3.0, 4.0, -1.0, 2.0, -5.0, 1.0]), |s| s.title = "T".into()))]),
        "track tor format" => cat_model(false, &["A"], no_c, no_v, vec![b(with(tor(&[-3.0, 4.0]), |s| {
            s.title = "T".into();
            s.series.tracker_format_string = "{0}|{1}|{2}|{3}|{4}|{5}".into();
        }))]),
        "P track tor titles" => cat_model(false, &AB, |c| c.title = "Factor".into(), |v| v.title = "Effect".into(), vec![b(with(tor(&[-3.0, 4.0, -1.0, 2.0]), |s| s.title = "T".into()))]),
        "P track tor item base" => cat_model(false, &["A"], no_c, no_v, vec![b(TornadoBarSeries { items: vec![TornadoBarItem::with_base(1.0, 5.0, 3.0)], base_value: 2.0, series: SeriesCommon { title: "T".into(), ..TornadoBarSeries::default().series }, ..Default::default() })]),
        // ---- rectangle bars
        "rb catalogue" => {
            let mut m = super::tests_catalogue_bar_family::catalogue_model("rectanglebar")?;
            m.title = "Rectangle bars".into();
            m.default_font = String::new();
            m
        }
        "rb default" => xy_model(no_v, no_v, vec![b(rb(&[0.0, 0.0, 1.0, 1.0, 2.0, 1.0, 3.0, 4.0, 1.5, -1.0, 2.5, 0.5]))]),
        "rb labels" => xy_model(no_v, no_v, vec![b(with(rb(&[0.0, 0.0, 1.0, 1.0, 2.0, 1.0, 3.0, 4.0]), |s| {
            s.label_format_string = "{0}|{1}|{2}|{3}|{4}".into();
            s.items[0].title = "t".into();
            s.fill_color = PlotterColors::GOLD;
        }))]),
        "rb selected" => xy_model(no_v, no_v, vec![b(with(rb(&[0.0, 0.0, 1.0, 1.0, 2.0, 1.0, 3.0, 4.0]), |s| s.select()))]),
        "rb transposed" => {
            let mut m = PlotModel::new();
            let mut x = LinearAxis::new(AxisPosition::Left);
            x.key = "x".into();
            let mut y = LinearAxis::new(AxisPosition::Bottom);
            y.key = "y".into();
            m.axes.push(x);
            m.axes.push(y);
            m.series.push(with(rb(&[0.0, 0.0, 1.0, 2.0, 2.0, 1.0, 3.0, 4.0]), |s| {
                s.x_axis_key = "x".into();
                s.y_axis_key = "y".into();
                s.label_format_string = "{0}".into();
            }));
            m
        }
        "F rb reversed and nan" => xy_model(|x| {
            x.minimum = 0.0;
            x.maximum = 7.0;
        }, |y| {
            y.minimum = 0.0;
            y.maximum = 7.0;
        }, vec![b(rb(&[3.0, 4.0, 1.0, 2.0, f64::NAN, 0.0, 1.0, 1.0, 0.0, 0.0, 0.5, f64::NAN, 5.0, 5.0, 6.0, 6.0]))]),
        "P rb reversed only" => xy_model(no_v, no_v, vec![b(rb(&[3.0, 4.0, 1.0, 2.0, 5.0, 5.0, 6.0, 6.0]))]),
        "P rb label format" => xy_model(no_v, no_v, vec![b(with(rb(&[0.0, 0.0, 1.0, 1.0]), |s| {
            s.label_format_string = "{0:0.0}".into();
            s.items[0].color = PlotterColors::RED;
        }))]),
        "track rb" => xy_model(no_v, no_v, vec![b(with(rb(&[0.0, 0.0, 1.0, 1.0, 2.0, 1.0, 3.0, 4.0, 0.5, 0.5, 2.5, 2.0]), |s| {
            s.title = "R".into();
            s.items[0].title = "first".into();
        }))]),
        "P track rb titles" => xy_model(|x| x.title = "XT".into(), |y| y.title = "YT".into(), vec![b(with(rb(&[0.0, 0.0, 1.0, 1.0]), |s| s.title = "R".into()))]),
        _ => return None,
    })
}

/// Table entries not compared call for call, and why.
const NOT_COMPARED: &[(&str, &str)] = &[
    ("err negative and nan", "DIFFERENCE: NaN values / errors leave the extent alone here (.NET's became NaN, so the axes differ); compared with fixed axes as F err negative and nan"),
    ("err stacked", "DIFFERENCE: the stacked extent (.NET about twice the stack); compared with fixed axes as F err stacked"),
    ("P err stacked single", "DIFFERENCE: the stacked extent; see F err stacked"),
    ("P err stacked single two items", "DIFFERENCE: the stacked extent; see F err stacked"),
    ("P err stacked zero errors", "DIFFERENCE: the stacked extent; see F err stacked"),
    ("P err stacked labels", "DIFFERENCE: the stacked extent; see F err stacked"),
    ("P err nan error only", "DIFFERENCE: a NaN error leaves the extent alone; see F err negative and nan"),
    ("ivl default horizontal", "DIFFERENCE: the default label format {2} threw in .NET after the first bar (here {2} is the title)"),
    ("ivl columns reversed and nan", "DIFFERENCE: the default label format threw in .NET; see P ivl nan"),
    ("ivl labels", "DIFFERENCE: {2} threw in .NET"),
    ("ivl item colour title cat", "DIFFERENCE: the default label format threw in .NET; see F ivl item colour cat"),
    ("ivl and bars", "DIFFERENCE: the default label format threw in .NET; see F ivl and bars"),
    ("ivl and stacked bars", "DIFFERENCE: the default label format threw in .NET; see F ivl and stacked bars"),
    ("ivl bar width", "DIFFERENCE: the default label format threw in .NET; see F ivl bar width selected"),
    ("ivl selected", "DIFFERENCE: the default label format threw in .NET; see F ivl bar width selected"),
    ("F ivl defaults with titles", "DIFFERENCE: {2} (the item's title) threw in .NET; tested in the_interval_labels_show_the_titles_by_default"),
    ("rb reversed and nan", "DIFFERENCE: NaN coordinates leave the extent alone here (.NET's became NaN); see F rb reversed and nan"),
    ("tor and bars", "DIFFERENCE: a tornado series takes a slot of its own and the bars sit beside it (.NET counted the tornado's width but drew the bars over it)"),
    ("P tor nan max", "DIFFERENCE (as the bar series): an item that is not drawn keeps the later items in their own categories (.NET shifted them)"),
    ("F err negative and nan", "DIFFERENCE (as the bar series): a NaN item keeps the later items in their own categories (.NET shifted them); tested in a_nan_error_item_draws_nothing_and_keeps_its_category"),
    ("rb log", "DIFFERENCE: a coordinate a log axis cannot show is drawn at its clip minimum here (.NET: at the screen coordinate -1)"),
];

/// The anchor of a recorded text (`Text '..' at (x,y) ..`).
fn text_anchor(line: &str) -> Option<(f64, f64)> {
    let rest = &line[line.find("' at (")? + 6..];
    let (xy, _) = rest.split_once(')')?;
    let (x, y) = xy.split_once(',')?;
    Some((x.parse().ok()?, y.parse().ok()?))
}

/// The patches of the deliberate differences that keep a model comparable.
fn patch(name: &str, lines: &mut Vec<String>) {
    // An empty label draws nothing (.NET drew an empty text).
    lines.retain(|l| !l.starts_with("Text '' "));
    // DIFFERENCE (bounded work): the label of a bar far outside the clip is neither
    // formatted nor drawn - .NET's label texts anchored more than 500 units outside the picture.
    lines.retain(|l| !(l.starts_with("Text ") && text_anchor(l).is_some_and(|(x, y)| !(-500.0..=1100.0).contains(&x) || !(-500.0..=900.0).contains(&y))));
    // A selected tornado series fills its bars with the selection colour (.NET: unchanged).
    if name == "tor selected" {
        for l in lines.iter_mut().filter(|l| l.starts_with("Rectangle")) {
            *l = l.replace("fill=#FF548AD1", "fill=#FFFFFF00").replace("fill=#FFD85255", "fill=#FFFFFF00");
        }
    }
}

#[test]
fn the_bar_family_draw_records_are_the_dotnet_libraries() {
    let mut failures = Vec::new();
    let mut compared = 0;
    for (title, lines) in OBSERVED_BAR_FAMILY_DRAWS {
        let (name, _, _) = title_size(title);
        if NOT_COMPARED.iter().any(|(n, _)| *n == name) {
            continue;
        }
        let Some(mut model) = bar_family_model(&name) else {
            failures.push(format!("{title}: no model builder"));
            continue;
        };
        model.update(true);
        if let Err(e) = compare(title, lines, &mut model, |l| patch(&name, l)) {
            failures.push(e);
        }
        compared += 1;
    }
    assert!(failures.is_empty(), "{} of {compared} differ:\n{}", failures.len(), failures.join("\n"));
    assert!(compared >= 45, "only {compared} compared");
}

#[test]
fn every_bar_family_entry_that_is_not_compared_has_a_table_entry() {
    for (name, why) in NOT_COMPARED {
        assert!(!why.is_empty());
        assert!(OBSERVED_BAR_FAMILY_DRAWS.iter().any(|(t, _)| title_size(t).0 == *name), "{name} is not in the table");
    }
}

/// Our "SERIES ..." summary line of a bar-family series, as the observation program printed it.
fn series_line(s: &dyn Series) -> String {
    let c = s.common();
    let title = if c.title.is_empty() { "null".to_string() } else { format!("\"{}\"", c.title) };
    let col = |c: PlotterColor| format!("#{:02X}{:02X}{:02X}{:02X}", c.a, c.r, c.g, c.b);
    let ext = format!("MinX={} MaxX={} MinY={} MaxY={}", c.min_x(), c.max_x(), c.min_y(), c.max_y());
    if let Some(e) = s.downcast_ref::<ErrorBarSeries>() {
        format!("SERIES ErrorBarSeries title={title} ActualFillColor={} ActualBaseLine={} {ext}", col(e.actual_fill_color()), e.actual_base_line())
    } else if let Some(e) = s.downcast_ref::<IntervalBarSeries>() {
        format!("SERIES IntervalBarSeries title={title} ActualFillColor={} {ext}", col(e.actual_fill_color()))
    } else if let Some(e) = s.downcast_ref::<TornadoBarSeries>() {
        format!("SERIES TornadoBarSeries title={title} ActualMinimumFillColor={} ActualMaximumFillColor={} {ext}", col(e.actual_minimum_fill_color()), col(e.actual_maximum_fill_color()))
    } else if let Some(e) = s.downcast_ref::<RectangleBarSeries>() {
        format!("SERIES RectangleBarSeries title={title} ActualFillColor={} {ext}", col(e.actual_fill_color()))
    } else if let Some(e) = s.downcast_ref::<BarSeries>() {
        format!("SERIES BarSeries title={title} ActualFillColor={} ActualBaseLine={} {ext}", col(e.actual_fill_color()), e.actual_base_line())
    } else {
        "SERIES ?".to_string()
    }
}

#[test]
fn the_bar_family_extents_and_actual_colours_are_the_dotnet_libraries() {
    let mut failures = Vec::new();
    for (title, lines) in OBSERVED_BAR_FAMILY_SERIES {
        let (name, _, _) = title_size(title);
        if NOT_COMPARED.iter().any(|(n, _)| *n == name) || lines.iter().any(|l| l.starts_with("ERROR")) {
            continue;
        }
        let Some(mut model) = bar_family_model(&name) else { continue };
        model.update(true);
        let ours: Vec<String> = model.series.iter().map(series_line).collect();
        let theirs: Vec<&&str> = lines.iter().filter(|l| l.starts_with("SERIES")).collect();
        for (e, a) in theirs.iter().zip(&ours) {
            if !same_line(e, a) {
                failures.push(format!("{name}\n  .NET: {e}\n  ours: {a}"));
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// One observed tracker entry: label, point, interpolate, result ("null", "error" or
/// "text|dpx|dpy|posx|posy|index"), hit ("null" or "x,y").
pub(crate) fn check_track(model: &PlotModel, entry: &[&str], compare_index: bool, compare_data_point: bool) -> Result<(), String> {
    let (label, px, py, interp, res, hit) = (entry[0], entry[1].parse::<f64>().unwrap(), entry[2].parse::<f64>().unwrap(), entry[3] == "True", entry[4], entry[5]);
    let ctx = model.context();
    let s = &model.series[0];
    let point = ScreenPoint::new(px, py);
    let r = s.get_nearest_point(&ctx, point, interp);
    match (res, &r) {
        ("null", None) | ("error", Some(_)) => {}
        ("null", Some(r)) => return Err(format!("{label}: .NET found nothing, ours {:?}", r.text)),
        (_, None) => return Err(format!("{label}: ours found nothing, .NET {res}")),
        (_, Some(r)) => {
            let mut parts: Vec<&str> = res.rsplitn(6, '|').collect();
            parts.reverse();
            let num = |i: usize| parts[i].parse::<f64>().unwrap();
            let text = r.text.replace('\n', "\\n");
            if text != parts[0] {
                return Err(format!("{label}: text\n  .NET: {}\n  ours: {text}", parts[0]));
            }
            let close = |a: f64, b: f64| (a - b).abs() <= 1e-9 * a.abs().max(b.abs()).max(1.0);
            if compare_data_point && !(close(num(1), r.data_point.x) && close(num(2), r.data_point.y)) {
                return Err(format!("{label}: data point .NET ({}, {}) ours {:?}", num(1), num(2), r.data_point));
            }
            if !(close(num(3), r.position.x) && close(num(4), r.position.y)) {
                return Err(format!("{label}: position .NET ({}, {}) ours {:?}", num(3), num(4), r.position));
            }
            if compare_index && !close(num(5), r.index) {
                return Err(format!("{label}: index .NET {} ours {}", num(5), r.index));
            }
        }
    }
    if res == "error" {
        // .NET threw (a format with an argument it does not have), and its hit test with it; here
        // the text says what is wrong.
        return Ok(());
    }
    let h = s.hit_test(&ctx, &HitTestArguments::new(point, 5.0));
    match (hit, h) {
        ("null", None) => Ok(()),
        ("null", Some(h)) => Err(format!("{label}: .NET hit nothing, ours {:?}", h.nearest_hit_point)),
        (_, None) => Err(format!("{label}: ours hit nothing, .NET {hit}")),
        (_, Some(h)) => {
            let (x, y) = hit.split_once(',').unwrap();
            let (x, y) = (x.parse::<f64>().unwrap(), y.parse::<f64>().unwrap());
            if (x - h.nearest_hit_point.x).abs() > 1e-9 * x.abs().max(1.0) || (y - h.nearest_hit_point.y).abs() > 1e-9 * y.abs().max(1.0) {
                Err(format!("{label}: hit .NET ({x}, {y}) ours {:?}", h.nearest_hit_point))
            } else {
                Ok(())
            }
        }
    }
}

#[test]
fn the_bar_family_trackers_and_hit_tests_are_the_dotnet_libraries() {
    let mut failures = Vec::new();
    let mut checked = 0;
    for (name, entry) in OBSERVED_BAR_FAMILY_TRACKS {
        let Some(mut model) = bar_family_model(name) else {
            failures.push(format!("{name}: no model builder"));
            continue;
        };
        model.render(&mut RecordingRenderContext::new(), PlotterRect::new(0.0, 0.0, 600.0, 400.0));
        // DIFFERENCE: the rectangle bars' data point is the rectangle's centre (.NET: (index, centre y)).
        let rectangle = name.contains("rb");
        if let Err(e) = check_track(&model, entry, true, !rectangle) {
            failures.push(format!("{name}: {e}"));
        }
        checked += 1;
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
    assert!(checked >= 45, "{checked}");
}

#[test]
fn the_rectangle_bar_tracker_reports_the_rectangles_centre_and_the_axes() {
    let mut model = bar_family_model("track rb").unwrap();
    model.render(&mut RecordingRenderContext::new(), PlotterRect::new(0.0, 0.0, 600.0, 400.0));
    let ctx = model.context();
    let p = ctx.axes[0].transform_xy(2.5, 3.0, &ctx.axes[1]);
    let r = model.series[0].get_nearest_point(&ctx, p, false).unwrap();
    assert_eq!((r.data_point.x, r.data_point.y, r.item, r.x_axis, r.y_axis), (2.5, 2.5, Some(1), Some(0), Some(1)));
}

#[test]
fn the_bar_family_legend_symbols_are_the_dotnet_libraries() {
    let models: [(&str, PlotModel); 4] = [
        ("err", cat_model(true, &["A"], no_c, no_v, vec![b(err(&[5.0, 1.0])), b(with(err(&[5.0, 1.0]), |s| {
            s.stroke_color = PlotterColors::RED;
            s.stroke_thickness = 2.0;
            s.error_stroke_thickness = 3.0;
            s.fill_color = PlotterColors::GOLD;
        }))])),
        ("ivl", cat_model(true, &["A"], no_c, no_v, vec![b(ivl(&[1.0, 2.0])), b(with(ivl(&[1.0, 2.0]), |s| {
            s.stroke_color = PlotterColors::RED;
            s.stroke_thickness = 2.0;
            s.fill_color = PlotterColors::GOLD;
        }))])),
        ("tor", cat_model(true, &["A"], no_c, no_v, vec![b(tor(&[-1.0, 2.0])), b(with(tor(&[-1.0, 2.0]), |s| {
            s.stroke_color = PlotterColors::RED;
            s.stroke_thickness = 2.0;
            s.minimum_fill_color = PlotterColors::GOLD;
        }))])),
        ("rb", xy_model(no_v, no_v, vec![b(rb(&[0.0, 0.0, 1.0, 1.0])), b(with(rb(&[0.0, 0.0, 1.0, 1.0]), |s| {
            s.stroke_color = PlotterColors::RED;
            s.stroke_thickness = 2.0;
            s.fill_color = PlotterColors::GOLD;
        }))])),
    ];
    let mut checked = 0;
    for (kind, mut model) in models {
        model.render(&mut RecordingRenderContext::new(), PlotterRect::new(0.0, 0.0, 600.0, 400.0));
        let ctx = model.context();
        for (i, s) in model.series.iter().enumerate() {
            let title = format!("legend {kind} {i} (10,20,30,15)");
            let expected = OBSERVED_BAR_FAMILY_LEGENDS.iter().find(|(t, _)| *t == title).unwrap_or_else(|| panic!("{title}")).1;
            let mut rc = RecordingRenderContext::new();
            s.render_legend(&mut rc, PlotterRect::new(10.0, 20.0, 30.0, 15.0), &ctx);
            let ours: Vec<String> = rc.calls.iter().filter_map(format_call).collect();
            assert_eq!(ours.len(), expected.len(), "{title}: {ours:?}");
            for (e, a) in expected.iter().zip(&ours) {
                assert!(same_line(e, a), "{title}\n  .NET: {e}\n  ours: {a}");
            }
            checked += 1;
        }
    }
    assert_eq!(checked, 8);
}

#[test]
fn the_defaults_are_the_dotnet_libraries() {
    let e = ErrorBarSeries::default();
    assert_eq!((e.bar_width, e.error_stroke_thickness, e.error_width, e.stroke_thickness, e.label_margin, e.base_value), (1.0, 1.0, 0.4, 0.0, 2.0, 0.0));
    assert!(e.fill_color.is_automatic() && e.negative_fill_color.is_undefined() && e.stroke_color == PlotterColors::BLACK && e.base_line.is_nan());
    assert_eq!(e.series.tracker_format_string, "{0}\n{1}: {2}, Error: {Error:0.###}");
    let ei = ErrorBarItem::default();
    assert!(ei.value.is_nan() && ei.error == 0.0 && ei.category_index == -1 && ei.color.is_automatic());
    let i = IntervalBarSeries::default();
    assert_eq!((i.label_format_string.as_str(), i.label_placement, i.label_margin, i.stroke_thickness, i.bar_width), ("{2}", LabelPlacement::Middle, 4.0, 1.0, 1.0));
    assert!(i.is_stacked() && i.overlaps_stack() && i.stack_group().is_empty() && i.fill_color.is_automatic());
    assert_eq!(i.series.tracker_format_string, "{0}\n{1}: {2}\n{3}: {4}");
    let ii = IntervalBarItem::default();
    assert_eq!((ii.start, ii.end, ii.category_index), (0.0, 0.0, -1));
    let t = TornadoBarSeries::default();
    assert_eq!((t.minimum_fill_color, t.maximum_fill_color), (PlotterColor::from_argb(0xFF, 0x54, 0x8A, 0xD1), PlotterColor::from_argb(0xFF, 0xD8, 0x52, 0x55)));
    assert_eq!((t.minimum_label_format_string.as_str(), t.maximum_label_format_string.as_str(), t.label_margin, t.label_placement, t.stroke_thickness), ("{0}", "{0}", 4.0, LabelPlacement::Outside, 1.0));
    let ti = TornadoBarItem::default();
    assert!(ti.minimum.is_nan() && ti.maximum.is_nan() && ti.base_value.is_nan() && ti.minimum_color.is_automatic());
    let r = RectangleBarSeries::default();
    assert_eq!((r.label_format_string.as_str(), r.stroke_thickness, r.stroke_color), ("{4}", 1.0, PlotterColors::BLACK));
    assert_eq!(r.series.tracker_format_string, "{0}\n{1}: {2} {3}\n{4}: {5} {6}");
    let ri = RectangleBarItem::new(1.0, 2.0, 3.0, 4.0);
    assert_eq!((ri.x0, ri.y0, ri.x1, ri.y1), (1.0, 2.0, 3.0, 4.0));
}

#[test]
fn the_interval_labels_show_the_titles_by_default() {
    let mut m = cat_model(false, &ABC, no_c, no_v, vec![b(IntervalBarSeries::from_items([IntervalBarItem::with_title(1.0, 3.0, "one"), IntervalBarItem::with_title(2.0, 6.0, "two"), IntervalBarItem::new(0.0, 4.0)]))]);
    let mut rc = RecordingRenderContext::new();
    m.render(&mut rc, PlotterRect::new(0.0, 0.0, 600.0, 400.0));
    assert!(m.get_last_plot_error().is_none());
    let texts = rc.texts();
    assert!(texts.contains(&"one") && texts.contains(&"two"), "{texts:?}");
    let rects = rc.calls.iter().filter(|c| matches!(c, crate::rendering::DrawCall::Rectangle { .. })).count();
    assert!(rects >= 3);
}

#[test]
fn the_bar_family_uses_the_shared_layout_and_category_axes() {
    // A tornado with no axes gets a category axis on the left, as a bar series does.
    let mut m = PlotModel::new();
    m.series.push(tor(&[-1.0, 2.0, -3.0, 1.0]));
    m.update(true);
    assert!(m.get_last_plot_error().is_none());
    assert!(m.axes.iter().any(|a| a.as_category_axis().is_some()));
    // An error bar series on two linear axes is an update error (as a bar series).
    let mut m = xy_model(no_v, no_v, vec![b(err(&[1.0, 0.5]))]);
    m.update(true);
    assert!(m.get_last_plot_error().is_some());
}

#[test]
fn a_stacked_error_series_extent_holds_its_stack_and_errors() {
    let mut m = cat_model(true, &AB, no_c, no_v, vec![b(with(err(&[5.0, 1.0, 7.0, 2.0]), |s| s.is_stacked = true)), b(with(err(&[3.0, 0.5, 4.0, 1.0]), |s| s.is_stacked = true))]);
    m.update(true);
    let s1 = m.series[1].common();
    assert_eq!((s1.min_x(), s1.max_x()), (0.0, 12.0)); // stack top 11 plus error 1
    let s0 = m.series[0].common();
    assert_eq!((s0.min_x(), s0.max_x()), (0.0, 9.0));
}

#[test]
fn bar_family_models_with_a_log_value_axis_and_selection_render() {
    let mut m = PlotModel::new();
    let mut c = CategoryAxis::with_labels(AxisPosition::Bottom, AB);
    c.key = "c".into();
    m.axes.push(c);
    let mut v = LogarithmicAxis::new(AxisPosition::Left);
    v.key = "v".into();
    m.axes.push(v);
    let mut s = err(&[10.0, 2.0, 100.0, 10.0]);
    s.x_axis_key = "v".into();
    s.y_axis_key = "c".into();
    s.selection_mode = SelectionMode::Single;
    s.select_item(1);
    m.series.push(s);
    let mut rc = RecordingRenderContext::new();
    m.render(&mut rc, PlotterRect::new(0.0, 0.0, 600.0, 400.0));
    assert!(m.get_last_plot_error().is_none(), "{:?}", m.get_last_plot_error());
    assert!(rc.lines().len() >= 6);
}

#[test]
fn a_nan_error_item_draws_nothing_and_keeps_its_category() {
    let mut m = bar_family_model("F err negative and nan").unwrap();
    let mut rc = RecordingRenderContext::new();
    m.render(&mut rc, PlotterRect::new(0.0, 0.0, 600.0, 400.0));
    let s = m.series.get_as::<ErrorBarSeries>(0).unwrap();
    // Items 0, 1 and 3 have bars; item 1's error is NaN (no error lines); item 2 is NaN (no bar).
    assert!(s.item_rectangle(&m.context(), 2).is_none());
    let (r1, r3) = (s.item_rectangle(&m.context(), 1).unwrap(), s.item_rectangle(&m.context(), 3).unwrap());
    assert!(r3.left > r1.left + r1.width * 1.5, "item 3 stays in category 3");
    let lines = rc.calls.iter().filter(|c| matches!(c, crate::rendering::DrawCall::Line { .. })).count();
    assert_eq!(lines, 6, "the error lines of items 0 and 3 (the axes draw segments)");
    assert!(m.series[0].common().min_x().is_finite());
}
