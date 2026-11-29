//! The reference catalogue's `axis-extras` models (`CATALOGUE.md`, Part B) built with
//! this crate's API, through [`catalogue_model`] (the demo mirrors it), each drawn
//! into a recording context at the catalogue's 800 x 500 with "Roboto" as the default font: every
//! one draws without error, and a few facts each model is about are checked in the record.

use std::f64::consts::PI;
use std::rc::Rc;

use super::{AxisCommon, AxisLayer, AxisPosition, LinearAxis, TickStyle};
use crate::rendering::{DrawCall, RecordingRenderContext};
use crate::series::{AreaSeries, LineSeries};
use crate::utilities::format_number;
use crate::{DataPoint, LineStyle, PlotModel, PlotterColor, PlotterColors, PlotterRect, PlotterThickness};

/// The ids of the group, in catalogue order.
pub(crate) const AXIS_EXTRAS_IDS: &[&str] = &[
    "axis-extra-gridlines",
    "axis-zero-crossing",
    "axis-tick-styles",
    "axis-label-angles",
    "axis-minor-steps",
    "axis-label-formatter",
    "axis-string-formats",
    "axis-super-exponential",
    "axis-fractions",
    "axis-filters",
    "axis-title-axisline",
    "axis-interval-length",
    "axis-layer-above",
    "axis-crop-gridlines",
];

fn model(title: &str) -> PlotModel {
    PlotModel { title: title.into(), default_font: "Roboto".into(), ..Default::default() }
}

fn axis(position: AxisPosition) -> LinearAxis {
    LinearAxis::new(position)
}

fn keyed(position: AxisPosition, key: &str) -> LinearAxis {
    LinearAxis { axis: AxisCommon { position, key: key.into(), ..Default::default() }, ..Default::default() }
}

fn line(points: impl IntoIterator<Item = DataPoint>) -> LineSeries {
    LineSeries::from_points(points)
}

fn on_axes(mut s: LineSeries, x: &str, y: &str) -> LineSeries {
    s.x_axis_key = x.into();
    s.y_axis_key = y.into();
    s
}

/// A catalogue model of the group `axis-extras` by id, as `CATALOGUE.md` defines it
/// (None for an id outside the group).
pub(crate) fn catalogue_model(id: &str) -> Option<PlotModel> {
    let mut m;
    match id {
        "axis-extra-gridlines" => {
            m = model("Extra gridlines");
            let mut x = axis(AxisPosition::Bottom);
            x.extra_gridlines = vec![2.5, 7.5];
            x.extra_gridline_color = PlotterColors::RED;
            x.extra_gridline_style = LineStyle::Dash;
            x.extra_gridline_thickness = 2.0;
            let mut y = axis(AxisPosition::Left);
            y.extra_gridlines = vec![0.0];
            y.extra_gridline_color = PlotterColors::BLUE;
            m.axes.push(x);
            m.axes.push(y);
            m.series.push(line((0..=100).map(|i| {
                let x = 0.1 * i as f64;
                DataPoint::new(x, x.sin())
            })));
        }
        "axis-zero-crossing" => {
            m = model("Axes at the zero crossing");
            m.plot_area_border_thickness = PlotterThickness::uniform(0.0);
            for p in [AxisPosition::Bottom, AxisPosition::Left] {
                let mut a = axis(p);
                a.position_at_zero_crossing = true;
                a.axisline_style = LineStyle::Solid;
                a.tick_style = TickStyle::Crossing;
                m.axes.push(a);
            }
            m.series.push(line((0..=100).map(|i| {
                let x = -2.0 + 0.04 * i as f64;
                DataPoint::new(x, x * x * x - 2.0 * x)
            })));
        }
        "axis-tick-styles" => {
            m = model("Tick styles");
            for (k, (style, name)) in [(TickStyle::Crossing, "Crossing"), (TickStyle::Inside, "Inside"), (TickStyle::Outside, "Outside"), (TickStyle::None, "None")].into_iter().enumerate() {
                let mut a = keyed(AxisPosition::Bottom, &format!("b{k}"));
                a.position_tier = k as i32;
                a.minimum = 0.0;
                a.maximum = 10.0;
                a.tick_style = style;
                a.major_tick_size = 8.0;
                a.minor_tick_size = 4.0;
                a.title = format!("TickStyle.{name}");
                m.axes.push(a);
            }
            m.axes.push(keyed(AxisPosition::Left, "y"));
            m.series.push(on_axes(line((0..=10).map(|i| DataPoint::new(i as f64, i as f64))), "b0", "y"));
        }
        "axis-label-angles" => {
            m = model("Label angles");
            let mut b = axis(AxisPosition::Bottom);
            b.angle = 90.0;
            b.title = "Angle 90".into();
            let mut t = keyed(AxisPosition::Top, "top");
            t.angle = 45.0;
            t.title = "Angle 45".into();
            let mut l = axis(AxisPosition::Left);
            l.angle = -30.0;
            l.title = "Angle -30".into();
            m.axes.push(b);
            m.axes.push(t);
            m.axes.push(l);
            m.series.push(line((0..=20).map(|i| DataPoint::new(1000.0 * i as f64, 50.0 * (i * i) as f64))));
        }
        "axis-minor-steps" => {
            m = model("Minor steps");
            let mut x = axis(AxisPosition::Bottom);
            (x.minimum, x.maximum, x.major_step, x.minor_step) = (0.0, 5.0, 1.0, 0.25);
            x.minor_tick_size = 6.0;
            x.major_tick_size = 10.0;
            x.major_gridline_style = LineStyle::Solid;
            x.minor_gridline_style = LineStyle::Dot;
            let mut y = axis(AxisPosition::Left);
            (y.minimum, y.maximum, y.major_step, y.minor_step) = (0.0, 1.0, 0.2, 0.05);
            y.minor_gridline_style = LineStyle::Dot;
            m.axes.push(x);
            m.axes.push(y);
            m.series.push(line((0..=50).map(|i| {
                let x = 0.1 * i as f64;
                DataPoint::new(x, x / 5.0)
            })));
        }
        "axis-label-formatter" => {
            m = model("Label formatter");
            let mut x = axis(AxisPosition::Bottom);
            x.label_formatter = Some(Rc::new(|v: f64| format!("{} km", format_number(v, "0").unwrap_or_default())));
            let mut y = axis(AxisPosition::Left);
            y.label_formatter = Some(Rc::new(|v: f64| format!("{}%", format_number(100.0 * v, "0").unwrap_or_default())));
            m.axes.push(x);
            m.axes.push(y);
            m.series.push(line((0..=40).map(|i| {
                let x = 5.0 * i as f64;
                DataPoint::new(x, 1.0 - (-x / 60.0).exp())
            })));
        }
        "axis-string-formats" => {
            m = model("String formats");
            let mut x = keyed(AxisPosition::Bottom, "x");
            (x.minimum, x.maximum) = (0.0, 1_000_000.0);
            x.string_format = "N0".into();
            x.title = "N0".into();
            m.axes.push(x);
            for (k, (key, max, format)) in [("a", 1.0, "0.00"), ("b", 1.0, "P0"), ("c", 100_000.0, "0.0E+0")].into_iter().enumerate() {
                let mut a = keyed(AxisPosition::Left, key);
                a.position_tier = k as i32;
                (a.minimum, a.maximum) = (0.0, max);
                a.string_format = format.into();
                a.title = format.into();
                m.axes.push(a);
            }
            m.series.push(on_axes(line((0..=20).map(|i| DataPoint::new(50_000.0 * i as f64, (i as f64 / 20.0).powi(2)))), "x", "a"));
        }
        "axis-super-exponential" => {
            m = model("Super-exponential format");
            m.axes.push(axis(AxisPosition::Bottom));
            let mut y = axis(AxisPosition::Left);
            y.use_super_exponential_format = true;
            m.axes.push(y);
            m.series.push(line((0..=50).map(|i| DataPoint::new(i as f64, 20_000.0 * (i * i) as f64))));
        }
        "axis-fractions" => {
            m = model("Fractions of pi");
            let mut x = axis(AxisPosition::Bottom);
            (x.minimum, x.maximum, x.major_step, x.minor_step) = (0.0, 2.0 * PI, PI / 2.0, PI / 8.0);
            x.format_as_fractions = true;
            x.fraction_unit = PI;
            x.fraction_unit_symbol = "π".into();
            x.major_gridline_style = LineStyle::Dot;
            m.axes.push(x);
            m.axes.push(axis(AxisPosition::Left));
            m.series.push(line((0..=100).map(|i| {
                let x = 2.0 * PI * i as f64 / 100.0;
                DataPoint::new(x, x.sin())
            })));
        }
        "axis-filters" => {
            m = model("Axis filters");
            let mut x = axis(AxisPosition::Bottom);
            x.filter_min_value = 2.0;
            x.filter_max_value = 8.0;
            x.major_gridline_style = LineStyle::Dot;
            let mut y = axis(AxisPosition::Left);
            y.filter_function = Some(Rc::new(|v: f64| v != 0.0));
            y.major_gridline_style = LineStyle::Dot;
            m.axes.push(x);
            m.axes.push(y);
            m.series.push(line((0..=100).map(|i| {
                let x = 0.1 * i as f64;
                DataPoint::new(x, x.sin())
            })));
        }
        "axis-title-axisline" => {
            m = model("Axis titles and axis lines");
            let mut x = axis(AxisPosition::Bottom);
            x.title = "title at start".into();
            x.title_position = 0.0;
            x.axis_title_distance = 10.0;
            x.title_font_size = 16.0;
            x.title_font_weight = 700.0;
            x.title_color = PlotterColors::DARK_RED;
            x.axisline_style = LineStyle::Solid;
            x.axisline_thickness = 2.0;
            x.axisline_color = PlotterColors::NAVY;
            x.axis_distance = 10.0;
            let mut y = axis(AxisPosition::Left);
            y.title = "title at end".into();
            y.title_position = 1.0;
            y.axis_title_distance = 20.0;
            y.axisline_style = LineStyle::Solid;
            y.axisline_thickness = 2.0;
            y.axisline_color = PlotterColors::NAVY;
            y.axis_tick_to_label_distance = 10.0;
            m.axes.push(x);
            m.axes.push(y);
            m.series.push(line((0..=10).map(|i| DataPoint::new(i as f64, (i as f64).sqrt()))));
        }
        "axis-interval-length" => {
            m = model("Interval length and interval count");
            let mut x = axis(AxisPosition::Bottom);
            x.interval_length = 30.0;
            x.major_gridline_style = LineStyle::Dot;
            let mut y = axis(AxisPosition::Left);
            y.maximum_major_interval_count = 3.0;
            y.major_gridline_style = LineStyle::Dot;
            m.axes.push(x);
            m.axes.push(y);
            m.series.push(line((0..=100).map(|i| {
                let x = 0.1 * i as f64;
                DataPoint::new(x, 10.0 * x.sin())
            })));
        }
        "axis-layer-above" => {
            m = model("Axes above the series");
            for p in [AxisPosition::Bottom, AxisPosition::Left] {
                let mut a = axis(p);
                a.layer = AxisLayer::AboveSeries;
                a.major_gridline_style = LineStyle::Solid;
                a.major_gridline_color = PlotterColor::from_argb(120, 255, 255, 255);
                m.axes.push(a);
            }
            let mut area = AreaSeries::from_points((0..=100).map(|i| {
                let x = 0.1 * i as f64;
                DataPoint::new(x, 2.0 + x.sin())
            }));
            area.color = PlotterColors::STEEL_BLUE;
            area.fill = PlotterColors::STEEL_BLUE;
            m.series.push(area);
        }
        "axis-crop-gridlines" => {
            m = model("Cropped gridlines");
            let mut x = keyed(AxisPosition::Bottom, "x");
            x.major_gridline_style = LineStyle::Solid;
            x.crop_gridlines = true;
            m.axes.push(x);
            for (key, start, end) in [("u", 0.55, 1.0), ("l", 0.0, 0.45)] {
                let mut a = keyed(AxisPosition::Left, key);
                (a.start_position, a.end_position) = (start, end);
                a.major_gridline_style = LineStyle::Solid;
                a.crop_gridlines = true;
                m.axes.push(a);
            }
            let pts = |f: fn(f64) -> f64| (0..=100).map(move |i| DataPoint::new(0.1 * i as f64, f(0.1 * i as f64)));
            m.series.push(on_axes(line(pts(f64::sin)), "x", "u"));
            m.series.push(on_axes(line(pts(f64::cos)), "x", "l"));
        }
        _ => return None,
    }
    Some(m)
}

fn draw(id: &str) -> (PlotModel, RecordingRenderContext) {
    let mut m = catalogue_model(id).unwrap_or_else(|| panic!("no model {id}"));
    m.update(true);
    let mut rc = RecordingRenderContext::new();
    m.render(&mut rc, PlotterRect::new(0.0, 0.0, 800.0, 500.0));
    (m, rc)
}

#[test]
fn every_axis_extras_catalogue_model_draws_without_error() {
    for id in AXIS_EXTRAS_IDS {
        let (m, rc) = draw(id);
        assert!(m.get_last_plot_error().is_none(), "{id}: {:?}", m.get_last_plot_error());
        assert!(!rc.calls.is_empty(), "{id} drew nothing");
    }
    assert!(catalogue_model("no-such-model").is_none());
}

#[test]
fn the_axis_extras_catalogue_models_show_what_they_are_about() {
    // Fractions of pi: the labels are fractions.
    let (_, rc) = draw("axis-fractions");
    for want in ["0", "π/2", "π", "3π/2", "2π"] {
        assert!(rc.texts().contains(&want), "fractions: {want} in {:?}", rc.texts());
    }
    // Super-exponential: 1·10^7 is drawn as "10" with a superscript "7".
    let (_, rc) = draw("axis-super-exponential");
    let texts = rc.texts();
    assert!(texts.windows(2).any(|w| w[0] == "10" && w[1] == "7"), "{texts:?}");
    // Zero crossing: the x axis line runs through the y axis' 0.
    let (m, rc) = draw("axis-zero-crossing");
    let y0 = m.axes[1].transform(0.0);
    let axis_line = rc.calls.iter().any(|c| matches!(c, DrawCall::Line { points, .. } if points.len() == 2 && (points[0].y - y0).abs() < 1e-9 && (points[1].y - y0).abs() < 1e-9));
    assert!(axis_line, "no x axis line at y = {y0}");
    assert!(!rc.texts().contains(&"0"), "both axes at the zero crossing leave 0 unlabelled");
    // Filters: the data range is strictly inside 2..8 (filtered points are not data).
    let (m, _) = draw("axis-filters");
    let x = m.axes[0].common();
    assert!(x.data_minimum() > 2.0 && x.data_maximum() < 8.0, "{} {}", x.data_minimum(), x.data_maximum());
    // Cropped gridlines: each x gridline is drawn once per vertical axis (two segments).
    let (m, rc) = draw("axis-crop-gridlines");
    let (u, l) = (&m.axes[1], &m.axes[2]);
    let spans = [(u.transform(u.common().clip_minimum()), u.transform(u.common().clip_maximum())), (l.transform(l.common().clip_minimum()), l.transform(l.common().clip_maximum()))];
    let cropped = rc.calls.iter().any(|c| matches!(c, DrawCall::LineSegments { points, .. } if points.len() >= 4 && (points[0].y - spans[0].0).abs() < 1e-9 && (points[2].y - spans[1].0).abs() < 1e-9));
    assert!(cropped, "no cropped x gridlines over {spans:?}");
}
