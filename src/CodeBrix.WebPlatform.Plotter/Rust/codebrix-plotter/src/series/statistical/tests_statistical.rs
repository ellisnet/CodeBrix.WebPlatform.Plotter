//! The box plot, histogram and scatter-error models the .NET library was observed drawing
//! (`Program.cs`, sections bs4draw, bs4track, bs4legend, bs4bins,
//! bs4probe, bs4probe4), rebuilt with this crate and compared call for call (the series' clip run,
//! every number to 1e-9), plus their trackers, hit tests, legend symbols, extents, defaults and
//! the binning helpers.

use std::rc::Rc;

use super::tests_catalogue_statistical::catalogue_model;
use super::tests_observed_statistical_data::{OBSERVED_BINS, OBSERVED_STATISTICAL_DRAWS, OBSERVED_STATISTICAL_LEGENDS, OBSERVED_STATISTICAL_SERIES, OBSERVED_STATISTICAL_TRACKS};
use crate::axes::{AxisPosition, CategoryAxis, LinearAxis, LinearColorAxis};
use crate::rendering::RecordingRenderContext;
use crate::series::bar::tests_bar_family::check_track;
use crate::series::bar::tests_observed::{compare, format_call, same_line, title_size};
use crate::series::*;
use crate::{DataPoint, EdgeRenderingMode, LineStyle, MarkerType, PlotModel, PlotterColor, PlotterColors, PlotterPalettes, PlotterRect, ScreenPoint, SelectionMode};

fn with<S>(mut s: S, f: impl FnOnce(&mut S)) -> S {
    f(&mut s);
    s
}

fn b<S: Series + 'static>(s: S) -> Box<dyn Series> {
    Box::new(s)
}

fn no(_: &mut LinearAxis) {}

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

/// A model whose x axis is on the Left ("x") and y axis at the Bottom ("y"): transposed.
fn transposed(mut s: Box<dyn Series>) -> PlotModel {
    let mut m = PlotModel::new();
    let mut x = LinearAxis::new(AxisPosition::Left);
    x.key = "x".into();
    let mut y = LinearAxis::new(AxisPosition::Bottom);
    y.key = "y".into();
    m.axes.push(x);
    m.axes.push(y);
    s.common_mut().x_axis_key = "x".into();
    s.common_mut().y_axis_key = "y".into();
    m.series.push(s);
    m
}

fn boxes() -> BoxPlotSeries {
    BoxPlotSeries::from_items([
        BoxPlotItem::new(0.0, 2.0, 4.0, 5.0, 6.5, 8.0).with_outliers([10.0, 0.5]),
        BoxPlotItem::new(1.0, 3.0, 4.5, 5.5, 7.0, 9.0),
        BoxPlotItem::new(2.0, 1.0, 3.0, 3.5, 5.0, 7.0).with_outliers([8.5]),
    ])
}

fn hist() -> HistogramSeries {
    HistogramSeries::from_items([HistogramItem::new(0.0, 1.0, 2.0, 2), HistogramItem::new(1.0, 3.0, 7.0, 7), HistogramItem::new(3.0, 4.0, 4.0, 4), HistogramItem::new(4.0, 7.0, 6.0, 6)])
}

fn serr() -> ScatterErrorSeries {
    ScatterErrorSeries::from_points([ScatterErrorPoint::new(1.0, 2.0, 0.2, 0.5), ScatterErrorPoint::new(2.0, 3.0, 0.0, 1.0), ScatterErrorPoint::new(3.0, 2.5, 0.5, 0.0), ScatterErrorPoint::new(4.0, 4.0, 0.05, 0.1)])
}

fn shifted(mut s: BoxPlotSeries, dx: f64) -> BoxPlotSeries {
    for it in &mut s.items {
        it.x += dx;
    }
    s
}

fn catalogue(id: &str) -> Option<PlotModel> {
    let mut m = catalogue_model(id)?;
    m.default_font = String::new();
    Some(m)
}

const LABEL_PLACEMENTS: [(&str, LabelPlacement); 4] = [("Outside", LabelPlacement::Outside), ("Inside", LabelPlacement::Inside), ("Middle", LabelPlacement::Middle), ("Base", LabelPlacement::Base)];

/// The model of a table entry by name.
fn statistical_model(name: &str) -> Option<PlotModel> {
    if let Some(mes) = name.strip_prefix("P serr mes ") {
        let mes: f64 = mes.parse().ok()?;
        return Some(xy_model(no, no, vec![b(with(serr(), |s| s.minimum_error_size = mes))]));
    }
    if let Some(p) = name.strip_prefix("hist labels ") {
        let placement = LABEL_PLACEMENTS.iter().find(|(n, _)| *n == p)?.1;
        return Some(xy_model(no, no, vec![b(with(hist(), |s| {
            s.label_format_string = "{0}|{1}|{2}|{3}|{4}".into();
            s.label_placement = placement;
            s.label_margin = 3.0;
            s.items.push(HistogramItem::new(7.0, 8.0, -2.0, 3));
        }))]));
    }
    Some(match name {
        // ---- box plots
        "box catalogue" => catalogue("boxplot")?,
        "box styled catalogue" => catalogue("boxplot-styled")?,
        "box default" => xy_model(no, no, vec![b(boxes())]),
        "box mean line" => xy_model(no, no, vec![b(with(boxes(), |s| {
            s.items[0].mean = 5.5;
            s.items[1].mean = 6.0;
            s.mean_thickness = 3.0;
            s.median_thickness = 4.0;
        }))]),
        "box no box dash" => xy_model(no, no, vec![b(with(boxes(), |s| {
            s.show_box = false;
            s.line_style = LineStyle::Dash;
            s.stroke = PlotterColors::RED;
            s.fill = PlotterColors::YELLOW;
        }))]),
        "box median dot no box" => xy_model(no, no, vec![b(with(boxes(), |s| {
            s.show_box = false;
            s.show_median_as_dot = true;
            s.items[0].mean = 5.5;
            s.show_mean_as_dot = true;
        }))]),
        "box whisker 0 width 1" => xy_model(no, no, vec![b(with(boxes(), |s| {
            s.whisker_width = 0.0;
            s.box_width = 1.0;
        }))]),
        "box outlier types" => xy_model(no, no, vec![
            b(with(boxes(), |s| {
                s.outlier_type = MarkerType::Cross;
                s.outlier_size = 4.0;
            })),
            b(with(shifted(boxes(), 3.0), |s| {
                s.outlier_type = MarkerType::Custom;
                s.outlier_outline = vec![ScreenPoint::new(-1.0, -1.0), ScreenPoint::new(1.0, -1.0), ScreenPoint::new(0.0, 1.0)];
            })),
            b(with(shifted(boxes(), 6.0), |s| s.outlier_type = MarkerType::None)),
        ]),
        "box transposed" => transposed(b(with(boxes(), |s| s.items[0].mean = 5.5))),
        "box selected" => xy_model(no, no, vec![b(with(boxes(), |s| s.select()))]),
        "box selected item" => xy_model(no, no, vec![b(with(boxes(), |s| {
            s.selection_mode = SelectionMode::Single;
            s.select_item(1);
        }))]),
        "box on category axis" => {
            let mut m = PlotModel::new();
            m.axes.push(CategoryAxis::with_labels(AxisPosition::Bottom, ["A", "B", "C"]));
            m.axes.push(LinearAxis::new(AxisPosition::Left));
            m.series.push(boxes());
            m
        }
        "box two series automatic" => xy_model(no, no, vec![b(boxes()), b(shifted(boxes(), 0.4))]),
        "box clipped" => xy_model(|x| {
            x.minimum = 0.5;
            x.maximum = 2.5;
        }, |y| {
            y.minimum = 3.0;
            y.maximum = 7.0;
        }, vec![b(boxes())]),
        "P box mean extent" => xy_model(no, no, vec![b(BoxPlotSeries::from_items([BoxPlotItem::new(0.0, 2.0, 4.0, 5.0, 6.0, 8.0).with_mean(12.0), BoxPlotItem::new(1.0, 3.0, 4.0, 5.0, 6.0, 7.0).with_outliers([-3.0])]))]),
        "P box transposed lines" => transposed(b(BoxPlotSeries { show_median_as_dot: true, ..BoxPlotSeries::from_items([BoxPlotItem::new(0.0, 2.0, 4.0, 5.0, 6.0, 8.0).with_outliers([9.0])]) })),
        "P box then line colour" => xy_model(no, no, vec![b(boxes()), b(LineSeries::from_points([DataPoint::new(0.0, 1.0), DataPoint::new(1.0, 2.0)]))]),
        "P box stroke thickness 3" => xy_model(no, no, vec![b(with(boxes(), |s| {
            s.stroke_thickness = 3.0;
            s.edge_rendering_mode = EdgeRenderingMode::PreferSpeed;
        }))]),
        "track box" => xy_model(no, no, vec![b(with(boxes(), |s| {
            s.title = "B".into();
            s.items[1].mean = 6.0;
        }))]),
        "track box formats" => xy_model(no, no, vec![b(with(boxes(), |s| {
            s.title = "B".into();
            s.series.tracker_format_string = "{0}|{1}|{2}|{3}|{4}|{5}|{6}|{7}|{8}".into();
            s.outlier_tracker_format_string = "{0}|{1}|{2}|{3}".into();
        }))]),
        "P track box titles" => xy_model(|x| x.title = "XT".into(), |y| y.title = "YT".into(), vec![b(with(boxes(), |s| s.title = "B".into()))]),
        // ---- histograms
        "hist catalogue collect" => catalogue("histogram-collect")?,
        "hist catalogue colormapping" => catalogue("histogram-colormapping")?,
        "hist default" => xy_model(no, no, vec![b(hist())]),
        "hist negative" => xy_model(no, no, vec![b(with(hist(), |s| {
            s.items.push(HistogramItem::new(7.0, 8.0, -3.0, 3));
            s.negative_fill_color = PlotterColors::RED;
            s.negative_stroke_color = PlotterColors::BLUE;
            s.stroke_thickness = 2.0;
        }))]),
        "hist negative no colours" => xy_model(no, no, vec![b(with(hist(), |s| {
            s.items.push(HistogramItem::new(7.0, 8.0, -3.0, 3));
            s.stroke_thickness = 1.0;
        }))]),
        "hist base value 1 base line 0.5" => xy_model(no, no, vec![b(with(hist(), |s| {
            s.base_value = 1.0;
            s.base_line = 0.5;
        }))]),
        "hist base value 2 only" => xy_model(no, no, vec![b(with(hist(), |s| s.base_value = 2.0))]),
        "hist item colours" => xy_model(no, no, vec![b(with(hist(), |s| {
            s.items[1].color = PlotterColors::GREEN;
            s.fill_color = PlotterColors::GRAY;
        }))]),
        "hist selected" => xy_model(no, no, vec![b(with(hist(), |s| s.select()))]),
        "hist transposed" => transposed(b(with(hist(), |s| s.label_format_string = "{0}".into()))),
        "hist no items" => xy_model(no, no, vec![b(HistogramSeries::default())]),
        "P hist negative stroke only" => xy_model(no, no, vec![b(with(hist(), |s| {
            s.items.push(HistogramItem::new(7.0, 8.0, -3.0, 3));
            s.negative_stroke_color = PlotterColors::BLUE;
            s.stroke_thickness = 1.0;
        }))]),
        "P hist label margin default" => xy_model(no, no, vec![b(with(hist(), |s| s.label_format_string = "{0}".into()))]),
        "F hist nan and empty" => xy_model(|x| {
            x.minimum = 0.0;
            x.maximum = 6.0;
        }, |y| {
            y.minimum = -3.0;
            y.maximum = 4.0;
        }, vec![b(HistogramSeries::from_items([HistogramItem::new(0.0, 1.0, 2.0, 2), HistogramItem::new(1.0, 1.0, 3.0, 3), HistogramItem::new(f64::NAN, 3.0, 7.0, 7), HistogramItem::new(3.0, 4.0, f64::NAN, 4), HistogramItem::new(5.0, 4.0, 2.0, 1)]))]),
        "track hist" => xy_model(no, no, vec![b(with(hist(), |s| {
            s.title = "H".into();
            s.items.push(HistogramItem::new(7.0, 8.0, -3.0, 3));
        }))]),
        "track hist format" => xy_model(no, no, vec![b(with(hist(), |s| {
            s.title = "H".into();
            s.series.tracker_format_string = "{0}|{1}|{2}|{3}|{4}|{5}|{6}|{7}|{8}|{9}".into();
        }))]),
        "P track hist titles" => xy_model(|x| x.title = "XT".into(), |y| y.title = "YT".into(), vec![b(with(hist(), |s| s.title = "H".into()))]),
        // ---- scatter error
        "serr catalogue" => catalogue("scatter-error")?,
        "serr default" => xy_model(no, no, vec![b(serr())]),
        "serr minimum error size" => xy_model(no, no, vec![b(with(serr(), |s| {
            s.minimum_error_size = 30.0;
            s.error_bar_stop_width = 0.0;
            s.error_bar_color = PlotterColors::RED;
            s.error_bar_stroke_thickness = 2.0;
            s.marker_type = MarkerType::Diamond;
        }))]),
        "serr nan and negative errors" => xy_model(no, no, vec![b(ScatterErrorSeries::from_points([ScatterErrorPoint::new(1.0, 1.0, f64::NAN, 0.5), ScatterErrorPoint::new(2.0, 2.0, -0.3, -0.5), ScatterErrorPoint::new(f64::NAN, 1.0, 0.1, 0.1), ScatterErrorPoint::new(3.0, 3.0, 0.1, f64::NAN)]))]),
        "serr color axis" => {
            let mut m = xy_model(no, no, vec![b(with(serr(), |s| {
                for (p, v) in s.points.iter_mut().zip([1.0, 5.0, 3.0, 1.0]) {
                    p.value = v;
                }
                s.marker_type = MarkerType::Circle;
            }))]);
            m.axes.push(LinearColorAxis::new(AxisPosition::Right, PlotterPalettes::jet(5)));
            m
        }
        "serr selected" => xy_model(no, no, vec![b(with(serr(), |s| s.select()))]),
        "serr select all" => xy_model(no, no, vec![b(with(serr(), |s| {
            s.selection_mode = SelectionMode::Multiple;
            s.select_all(|p| p.y > 2.6);
        }))]),
        "serr transposed" => transposed(b(serr())),
        "serr labels sizes" => xy_model(no, no, vec![b(with(serr(), |s| {
            s.label_format_string = "{0}|{1}".into();
            s.points[0].size = 10.0;
            s.marker_stroke = PlotterColors::BLACK;
        }))]),
        "serr bin size" => xy_model(no, no, vec![b(with(serr(), |s| s.bin_size = 200))]),
        "P serr stop 0" => xy_model(no, no, vec![b(with(serr(), |s| s.error_bar_stop_width = 0.0))]),
        "track serr" => xy_model(no, no, vec![b(with(serr(), |s| s.title = "S".into()))]),
        "track serr format" => xy_model(no, no, vec![b(with(serr(), |s| {
            s.title = "S".into();
            s.series.tracker_format_string = "{0}|{1}|{2}|{3}|{4}|{5}|{6}|{ErrorX}|{ErrorY}".into();
        }))]),
        "P track serr color" => {
            let mut m = xy_model(|x| x.title = "XT".into(), |y| y.title = "YT".into(), vec![b(with(serr(), |s| {
                s.title = "S".into();
                s.series.tracker_format_string = "{0}|{1}|{2}|{3}|{4}|{5}|{6}".into();
                s.points[0].value = 3.0;
            }))]);
            let mut c = LinearColorAxis::new(AxisPosition::Right, PlotterPalettes::viridis(256));
            c.title = "CT".into();
            m.axes.push(c);
            m
        }
        _ => return None,
    })
}

/// Table entries not compared call for call, and why.
const NOT_COMPARED: &[(&str, &str)] = &[
    ("box nan items", "DIFFERENCE: an invalid item (is_valid_point false) is not drawn (.NET drew its parts through NaN); tested in an_invalid_box_is_not_drawn_or_measured"),
    ("P box log", "DIFFERENCE: an item a log axis cannot show is not drawn (.NET drew it at the screen coordinate -1)"),
    ("serr log", "DIFFERENCE: an error end a log axis cannot show is drawn at its clip minimum (.NET: at the screen coordinate -1)"),
    ("hist nan and empty", "DIFFERENCE: items that are not numbers or of zero width leave the extent alone (.NET's became NaN / infinite); compared with fixed axes as F hist nan and empty"),
    ("serr labels sizes", "the scatter series' labels (ScatterSeries): .NET left out the label whose anchor lies above the plot area; the scatter series draws it (clipped)"),
    ("P track serr color", "the scatter series' DIFFERENCE: points without a value are drawn in the marker fill beside a colour axis (.NET left them out); its tracker is compared"),
    ("P hist colormapping null", "a C# null colour mapping threw; here color_mapping None is the default mapping"),
];

/// The patches of the deliberate differences that keep a model comparable.
fn patch(name: &str, lines: &mut Vec<String>) {
    // A box plot's automatic fill is no fill (passed as Undefined, .NET passed the Automatic
    // sentinel - both invisible), and its dots with the automatic fill are in the stroke colour.
    if name.contains("box") {
        for l in lines.iter_mut() {
            if l.starts_with("Ellipse [") && l.contains("fill=#00000001") {
                *l = l.replace("fill=#00000001", "fill=#FF000000");
            }
            *l = l.replace("fill=#00000001", "fill=#00000000");
        }
    }
    // A selected histogram fills its bars with the selection colour (.NET: unchanged).
    if name == "hist selected" {
        for l in lines.iter_mut() {
            *l = l.replace("fill=#FF4E9A06", "fill=#FFFFFF00");
        }
    }
    // Items that are not numbers or of zero width draw nothing.
    if name == "F hist nan and empty" {
        lines.retain(|l| !l.contains("NaN") && !l.contains("Infinity"));
    }
}

#[test]
fn the_statistical_draw_records_are_the_dotnet_libraries() {
    let mut failures = Vec::new();
    let mut compared = 0;
    for (title, lines) in OBSERVED_STATISTICAL_DRAWS {
        let (name, _, _) = title_size(title);
        if NOT_COMPARED.iter().any(|(n, _)| *n == name) {
            continue;
        }
        let Some(mut model) = statistical_model(&name) else {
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
    assert!(compared >= 50, "only {compared} compared");
}

#[test]
fn every_statistical_entry_that_is_not_compared_has_a_table_entry() {
    for (name, why) in NOT_COMPARED {
        assert!(!why.is_empty());
        assert!(OBSERVED_STATISTICAL_DRAWS.iter().any(|(t, _)| title_size(t).0 == *name), "{name} is not in the table");
    }
}

fn series_line(s: &dyn Series) -> Option<String> {
    let c = s.common();
    let title = if c.title.is_empty() { "null".to_string() } else { format!("\"{}\"", c.title) };
    let col = |c: PlotterColor| format!("#{:02X}{:02X}{:02X}{:02X}", c.a, c.r, c.g, c.b);
    let ext = format!("MinX={} MaxX={} MinY={} MaxY={}", c.min_x(), c.max_x(), c.min_y(), c.max_y());
    Some(if let Some(e) = s.downcast_ref::<BoxPlotSeries>() {
        format!("SERIES BoxPlotSeries title={title} Fill={} {ext}", col(e.fill))
    } else if let Some(e) = s.downcast_ref::<HistogramSeries>() {
        format!("SERIES HistogramSeries title={title} ActualFillColor={} ActualBaseLine={} MinValue={} MaxValue={} {ext}", col(e.actual_fill_color()), e.actual_base_line(), e.min_value(), e.max_value())
    } else {
        let e = s.downcast_ref::<ScatterErrorSeries>()?;
        format!("SERIES ScatterErrorSeries title={title} ActualMarkerFillColor={} MinValue={} MaxValue={} {ext}", col(e.actual_marker_fill_color()), e.min_value(), e.max_value())
    })
}

#[test]
fn the_statistical_extents_and_actual_colours_are_the_dotnet_libraries() {
    let mut failures = Vec::new();
    for (title, lines) in OBSERVED_STATISTICAL_SERIES {
        let (name, _, _) = title_size(title);
        if NOT_COMPARED.iter().any(|(n, _)| *n == name) || lines.iter().any(|l| l.starts_with("ERROR")) {
            continue;
        }
        let Some(mut model) = statistical_model(&name) else { continue };
        model.update(true);
        for (e, s) in lines.iter().zip(model.series.iter()) {
            let Some(mut a) = series_line(s) else { continue };
            // DIFFERENCE: the value range of a series without values is NaN (.NET: 0).
            if e.contains("MinValue=0 MaxValue=0") {
                a = a.replace("MinValue=NaN MaxValue=NaN", "MinValue=0 MaxValue=0");
            }
            if !same_line(e, &a) {
                failures.push(format!("{name}\n  .NET: {e}\n  ours: {a}"));
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn the_statistical_trackers_and_hit_tests_are_the_dotnet_libraries() {
    let mut failures = Vec::new();
    let mut checked = 0;
    for (name, entry) in OBSERVED_STATISTICAL_TRACKS {
        let Some(mut model) = statistical_model(name) else {
            failures.push(format!("{name}: no model builder"));
            continue;
        };
        model.render(&mut RecordingRenderContext::new(), PlotterRect::new(0.0, 0.0, 600.0, 400.0));
        // DIFFERENCE: a box plot's tracker index is the item's (.NET: always 0).
        let index = !name.contains("box");
        if let Err(e) = check_track(&model, entry, index, true) {
            failures.push(format!("{name}: {e}"));
        }
        checked += 1;
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
    assert!(checked >= 50, "{checked}");
}

#[test]
fn the_statistical_legend_symbols_are_the_dotnet_libraries() {
    let models: [(&str, PlotModel); 3] = [
        ("box", xy_model(no, no, vec![
            b(boxes()),
            b(with(boxes(), |s| {
                s.show_box = false;
                s.show_median_as_dot = true;
                s.stroke = PlotterColors::RED;
                s.fill = PlotterColors::GOLD;
                s.line_style = LineStyle::Dash;
            })),
            b(with(boxes(), |s| {
                s.show_median_as_dot = true;
                s.whisker_width = 0.0;
                s.box_width = 1.0;
            })),
        ])),
        ("hist", xy_model(no, no, vec![b(hist()), b(with(hist(), |s| {
            s.stroke_color = PlotterColors::RED;
            s.stroke_thickness = 2.0;
            s.fill_color = PlotterColors::GOLD;
        }))])),
        ("serr", xy_model(no, no, vec![b(serr()), b(with(serr(), |s| {
            s.marker_type = MarkerType::Circle;
            s.marker_size = 8.0;
            s.error_bar_color = PlotterColors::RED;
        }))])),
    ];
    let mut checked = 0;
    for (kind, mut model) in models {
        model.render(&mut RecordingRenderContext::new(), PlotterRect::new(0.0, 0.0, 600.0, 400.0));
        let ctx = model.context();
        for (i, s) in model.series.iter().enumerate() {
            let title = format!("legend {kind} {i} (10,20,30,15)");
            let expected = OBSERVED_STATISTICAL_LEGENDS.iter().find(|(t, _)| *t == title).unwrap_or_else(|| panic!("{title}")).1;
            let mut expected: Vec<String> = expected.iter().map(|l| l.to_string()).collect();
            patch(&format!("legend {kind}"), &mut expected);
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
    assert_eq!(checked, 7);
}

/// Our "(start,end,area,count) ..." text of collected items.
fn items_text(items: &[HistogramItem]) -> String {
    items.iter().map(|it| format!("({},{},{},{})", it.range_start, it.range_end, it.area, it.count)).collect::<Vec<_>>().join(" ")
}

fn parse_list(s: &str) -> Vec<f64> {
    s.split(',').map(|v| v.parse().unwrap_or(f64::NAN)).collect()
}

#[test]
fn the_binning_helpers_are_the_dotnet_libraries() {
    let samples: [(&str, Vec<f64>); 4] = [
        ("s1", vec![0.0, 0.5, 1.0, 1.0, 1.5, 2.0, 2.5, 3.0, 3.0, 3.5, 4.0]),
        ("s2", vec![-1.0, 0.0, 1.0, 2.0, 3.0, 4.0, 5.0, 2.0, 2.9999, 4.0001]),
        ("s3", vec![0.25, 0.75, 1.25, f64::NAN, 1.75, f64::INFINITY, f64::NEG_INFINITY, 3.9]),
        ("uneven", vec![0.1, 0.2, 1.5, 1.6, 1.7, 9.0]),
    ];
    let outlier = |s: &str| match s {
        "RejectOutliers" => BinningOutlierMode::RejectOutliers,
        "IgnoreOutliers" => BinningOutlierMode::IgnoreOutliers,
        _ => BinningOutlierMode::CountOutliers,
    };
    let interval = |s: &str| if s == "InclusiveLowerBound" { BinningIntervalType::InclusiveLowerBound } else { BinningIntervalType::InclusiveUpperBound };
    let extreme = |s: &str| if s == "IncludeExtremeValues" { BinningExtremeValueMode::IncludeExtremeValues } else { BinningExtremeValueMode::ExcludeExtremeValues };
    let mut checked = 0;
    for line in OBSERVED_BINS[0].1 {
        if let Some(rest) = line.strip_prefix("UNIFORM (") {
            let (args, result) = rest.split_once(") = ").unwrap();
            let a = parse_list(args);
            let ours = HistogramHelpers::create_uniform_bins(a[0], a[1], a[2] as i32);
            if result.starts_with('<') {
                assert!(ours.is_err(), "{line}");
            } else {
                let expected = parse_list(result.trim_start_matches('[').trim_end_matches(']'));
                assert_eq!(ours.unwrap(), expected, "{line}");
            }
            checked += 1;
            continue;
        }
        let rest = line.strip_prefix("COLLECT ").unwrap();
        let (head, result) = rest.split_once(" = ").unwrap();
        let (label, modes) = head.rsplit_once(' ').unwrap();
        let m: Vec<&str> = modes.split('/').collect();
        let options = BinningOptions::new(outlier(m[0]), interval(m[1]), extreme(m[2]));
        let (sample_name, breaks): (&str, Vec<f64>) = match label {
            "empty samples" => ("", vec![0.0, 1.0, 2.0]),
            "one break" => ("s1", vec![1.0]),
            "no breaks" => ("s1", vec![]),
            "duplicate breaks" => ("s1", vec![0.0, 1.0, 1.0, 2.0]),
            "nan break" => ("s1", vec![0.0, f64::NAN, 2.0]),
            "uneven" => ("uneven", vec![0.0, 1.0, 2.0, 10.0]),
            "null samples" | "null breaks" => continue, // no null in Rust
            _ => {
                let (s, b) = label.split_once(' ').unwrap();
                let b = b.rsplit_once('[').unwrap().1.trim_end_matches(']');
                (s, parse_list(b))
            }
        };
        let data = samples.iter().find(|(n, _)| *n == sample_name).map(|(_, v)| v.clone()).unwrap_or_default();
        let ours = HistogramHelpers::collect(data, breaks, &options);
        if result.starts_with('<') {
            assert!(ours.is_err(), "{line}: {:?}", ours.map(|v| items_text(&v)));
        } else {
            let ours = ours.unwrap_or_else(|e| panic!("{line}: {e:?}"));
            assert!(same_line(result, &items_text(&ours)), "{line}\n  ours: {}", items_text(&ours));
        }
        checked += 1;
    }
    assert!(checked >= 75, "{checked}");
}

#[test]
fn the_catalogue_histogram_collects_the_observed_bins() {
    let m = catalogue_model("histogram-collect").unwrap();
    let h = m.series.get_as::<HistogramSeries>(0).unwrap();
    assert_eq!(h.items.len(), 20);
    let counts: Vec<i32> = h.items.iter().map(|it| it.count).collect();
    assert_eq!(&counts[..12], &[0, 7, 3, 26, 25, 38, 67, 92, 111, 124, 122, 114]);
    assert_eq!(h.items[1].area, 0.007);
}

#[test]
fn the_defaults_are_the_dotnet_libraries() {
    let s = BoxPlotSeries::default();
    assert_eq!((s.box_width, s.whisker_width, s.stroke_thickness, s.median_point_size, s.median_thickness, s.mean_point_size, s.mean_thickness, s.outlier_size), (0.3, 0.5, 1.0, 2.0, 2.0, 2.0, 2.0, 2.0));
    assert!(s.show_box && !s.show_median_as_dot && !s.show_mean_as_dot && s.fill.is_automatic() && s.stroke == PlotterColors::BLACK);
    assert_eq!((s.line_style, s.outlier_type), (LineStyle::Solid, MarkerType::Circle));
    assert_eq!(s.outlier_tracker_format_string, "{0}\n{1}: {2}\nY: {3:0.00}");
    assert_eq!(s.series.tracker_format_string, "{0}\n{1}: {2}\nUpper Whisker: {3:N2}\nThird Quartil: {4:N2}\nMedian: {5:N2}\nFirst Quartil: {6:N2}\nLower Whisker: {7:N2}\nMean: {8:N2}");
    let item = BoxPlotItem::new(1.0, 2.0, 3.0, 4.0, 5.0, 6.0).with_outliers([9.0, 0.5]);
    assert_eq!(item.values(), vec![2.0, 3.0, 4.0, 5.0, 6.0, 9.0, 0.5]);
    assert_eq!(item.to_string(), "1 2 3 4 NaN 5 6 ");
    let item = item.with_mean(4.5);
    assert_eq!(item.values(), vec![2.0, 3.0, 4.0, 5.0, 6.0, 4.5, 9.0, 0.5]);
    assert_eq!(item.to_string(), "1 2 3 4 4.5 5 6 ");
    let h = HistogramSeries::default();
    assert_eq!((h.stroke_thickness, h.label_margin, h.label_placement, h.base_value), (0.0, 0.0, LabelPlacement::Outside, 0.0));
    assert!(h.fill_color.is_automatic() && h.negative_fill_color.is_undefined() && h.negative_stroke_color.is_undefined() && h.base_line.is_nan() && h.stroke_color == PlotterColors::BLACK);
    assert_eq!(h.series.tracker_format_string, "Start: {5}\nEnd: {6}\nValue: {7}\nArea: {8}\nCount: {9}");
    let hi = HistogramItem::new(1.0, 3.0, 4.0, 5);
    assert_eq!((hi.width(), hi.height(), hi.value(), hi.range_center(), hi.to_string()), (2.0, 2.0, 2.0, 2.0, "1 3 4 5".to_string()));
    for (x, y, inside) in [(1.0, 1.0, true), (2.0, 1.0, true), (3.0, 1.0, true), (0.5, 1.0, false), (2.0, 2.0, true), (2.0, 2.5, false), (2.0, 0.0, true), (2.0, -0.1, false)] {
        assert_eq!(hi.contains(DataPoint::new(x, y)), inside, "({x}, {y})");
    }
    let hn = HistogramItem::new(1.0, 3.0, -4.0, 5);
    for (y, inside) in [(-1.0, true), (1.0, false), (-2.0, true), (-2.5, false), (0.0, true)] {
        assert_eq!(hn.contains(DataPoint::new(2.0, y)), inside, "{y}");
    }
    let e = ScatterErrorSeries::default();
    assert_eq!((e.error_bar_color, e.error_bar_stop_width, e.error_bar_stroke_thickness, e.minimum_error_size, e.marker_type, e.marker_size, e.label_margin), (PlotterColors::BLACK, 4.0, 1.0, 0.0, MarkerType::Square, 5.0, 6.0));
    assert_eq!(e.series.tracker_format_string, DEFAULT_TRACKER_FORMAT_STRING);
    assert_eq!(BinningOptions::default(), BinningOptions::new(BinningOutlierMode::RejectOutliers, BinningIntervalType::InclusiveLowerBound, BinningExtremeValueMode::ExcludeExtremeValues));
}

#[test]
fn is_valid_point_is_the_dotnet_libraries() {
    let mut m = xy_model(no, no, vec![b(BoxPlotSeries::from_items([BoxPlotItem::new(1.0, 2.0, 3.0, 4.0, 5.0, 6.0)]))]);
    m.update(true);
    let s = m.series.get_as::<BoxPlotSeries>(0).unwrap();
    let (x, y) = (&m.axes[0], &m.axes[1]);
    let ok = |it: BoxPlotItem| s.is_valid_point(&it, x, y);
    assert!(ok(BoxPlotItem::new(1.0, 2.0, 3.0, 4.0, 5.0, 6.0)));
    assert!(!ok(BoxPlotItem::new(f64::NAN, 2.0, 3.0, 4.0, 5.0, 6.0)));
    assert!(!ok(BoxPlotItem::new(1.0, 2.0, f64::NAN, 4.0, 5.0, 6.0)));
    assert!(!ok(BoxPlotItem::new(1.0, 2.0, 3.0, 4.0, 5.0, 6.0).with_outliers([f64::NAN])));
}

#[test]
fn an_invalid_box_is_not_drawn_or_measured() {
    let mut m = xy_model(no, no, vec![b(BoxPlotSeries::from_items([BoxPlotItem::new(0.0, 2.0, 4.0, 5.0, 6.5, 8.0), BoxPlotItem::new(1.0, f64::NAN, 4.0, 5.0, 6.0, 7.0), BoxPlotItem::new(3.0, 2.0, 4.0, 5.0, 6.0, 7.0).with_outliers([f64::NAN, 9.0])]))]);
    let mut rc = RecordingRenderContext::new();
    m.render(&mut rc, PlotterRect::new(0.0, 0.0, 600.0, 400.0));
    let c = m.series[0].common();
    assert_eq!((c.min_x(), c.max_x(), c.min_y(), c.max_y()), (0.0, 0.0, 2.0, 8.0));
    let rects = rc.calls.iter().filter(|c| matches!(c, crate::rendering::DrawCall::Rectangle { .. })).count();
    assert_eq!(rects, 2, "the valid box and the plot area's border");
}

#[test]
fn a_histogram_and_a_scatter_error_series_with_a_colour_mapping_and_selection_render() {
    let mut m = xy_model(no, no, vec![b(with(hist(), |s| s.color_mapping = Some(Rc::new(|it: &HistogramItem| if it.count > 4 { PlotterColors::RED } else { PlotterColors::BLUE })))), b(with(serr(), |s| {
        s.selection_mode = SelectionMode::Single;
        s.select_item(2);
    }))]);
    let mut rc = RecordingRenderContext::new();
    m.render(&mut rc, PlotterRect::new(0.0, 0.0, 600.0, 400.0));
    assert!(m.get_last_plot_error().is_none());
    let fills: Vec<PlotterColor> = rc.calls.iter().filter_map(|c| if let crate::rendering::DrawCall::Rectangle { fill, .. } = c { Some(*fill) } else { None }).collect();
    assert!(fills.contains(&PlotterColors::RED) && fills.contains(&PlotterColors::BLUE));
}

#[test]
fn the_scatter_error_tracker_passes_the_value_as_a_number() {
    // {6} is the point's value as a number, so a number format applies (as the scatter series:
    // .NET writes "1.50" for {6:0.00}); a point without a value gives empty text.
    let mut m = xy_model(no, no, vec![b(with(serr(), |s| {
        s.title = "S".into();
        s.series.tracker_format_string = "{0}|{6}|{6:0.00}".into();
        s.points[0].value = 1.5;
        s.points[2].value = 2.25;
    }))]);
    m.render(&mut RecordingRenderContext::new(), PlotterRect::new(0.0, 0.0, 600.0, 400.0));
    let ctx = m.context();
    let (x, y) = (ctx.axis(Some(0)).unwrap(), ctx.axis(Some(1)).unwrap());
    for ((px, py), want) in [((1.0, 2.0), "S|1.5|1.50"), ((2.0, 3.0), "S||"), ((3.0, 2.5), "S|2.25|2.25")] {
        let hit = m.series[0].get_nearest_point(&ctx, x.transform_xy(px, py, y), false).expect("a hit");
        assert_eq!(hit.text, want);
    }
}
