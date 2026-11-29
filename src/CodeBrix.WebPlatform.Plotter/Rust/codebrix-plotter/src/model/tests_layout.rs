//! The layouts of 84 models, against the .NET library's numbers (observed): plot area,
//! title area, margins, and for every axis the actual range, steps, labels, minor tick count,
//! screen ends, scale, offset and desired margin. Each model is built here as the observation
//! program built it in C# (`Program.cs`: `Make(xs, ys, cx, cy, cm)` - the model
//! callback runs before the two axes are added).

use super::*;
use crate::axes::{AxisCommon, AxisPosition, LinearAxis, TickStyle};
use crate::rendering::RecordingRenderContext;
use crate::series::{LineSeries, SeriesCommon};
use crate::{DataPoint, PlotType, PlotterRect, PlotterThickness, TitleHorizontalAlignment};

#[path = "tests_observed_layouts.rs"]
mod observed;

pub(super) struct ObservedAxis {
    pub name: &'static str,
    pub min: f64,
    pub max: f64,
    pub major: f64,
    pub minor: f64,
    pub labels: &'static [&'static str],
    pub minor_count: usize,
    pub screen_min: (f64, f64),
    pub screen_max: (f64, f64),
    pub scale: f64,
    pub offset: f64,
    pub desired_margin: [f64; 4],
}

pub(super) struct ObservedLayout {
    pub case: &'static str,
    pub width: f64,
    pub height: f64,
    pub plot_area: [f64; 4],
    pub title_area: [f64; 4],
    pub margins: [f64; 4],
    pub axes: &'static [ObservedAxis],
}

type AxisFn = fn(&mut LinearAxis);
type ModelFn = fn(&mut PlotModel);

fn line(xs: &[f64], ys: &[f64]) -> LineSeries {
    LineSeries::from_points(xs.iter().zip(ys).map(|(x, y)| DataPoint::new(*x, *y)))
}

fn make(xs: &[f64], ys: &[f64], cx: Option<AxisFn>, cy: Option<AxisFn>, cm: Option<ModelFn>) -> PlotModel {
    let mut m = PlotModel::new();
    let mut x = LinearAxis::new(AxisPosition::Bottom);
    let mut y = LinearAxis::new(AxisPosition::Left);
    if let Some(f) = cx {
        f(&mut x);
    }
    if let Some(f) = cy {
        f(&mut y);
    }
    if let Some(f) = cm {
        f(&mut m);
    }
    m.axes.push(x);
    m.axes.push(y);
    m.series.push(line(xs, ys));
    m
}

fn keyed(position: AxisPosition, key: &str) -> LinearAxis {
    LinearAxis { axis: AxisCommon { position, key: key.into(), ..Default::default() }, ..Default::default() }
}

fn keyed_line(pts: &[(f64, f64)], x_key: &str, y_key: &str) -> LineSeries {
    LineSeries {
        series: SeriesCommon { x_axis_key: x_key.into(), y_axis_key: y_key.into(), ..Default::default() },
        points: pts.iter().map(|(x, y)| DataPoint::new(*x, *y)).collect(),
        ..Default::default()
    }
}

/// The model of an observed case, as the C# observation program built it.
fn build_case(case: &str) -> PlotModel {
    let r = |n: usize, f: &dyn Fn(f64) -> f64| (0..n).map(|i| f(i as f64)).collect::<Vec<f64>>();
    let (zero_ten, zero_hundred) = ([0.0, 10.0], [0.0, 100.0]);
    let (zero_one, one_two) = ([0.0, 1.0], [1.0, 2.0]);
    match case {
        "basic 0..10 squares" => make(&r(11, &|i| i), &r(11, &|i| i * i), None, None, None),
        "hello plot" | "hello plot 640x400" => make(&[0.0, 1.0, 2.0], &[0.0, 3.0, 1.0], None, None, None),
        "sin -10..10" => make(&r(401, &|i| -10.0 + i * 0.05), &r(401, &|i| (-10.0 + i * 0.05).sin()), None, None, None),
        "no series data" => make(&[], &[], None, None, None),
        "no axes no data" => PlotModel::new(),
        "no axes, auto default axes" => {
            let mut m = PlotModel::new();
            m.series.push(line(&[1.0, 3.0], &[2.0, 5.0]));
            m
        }
        "single point" => make(&[5.0], &[7.0], None, None, None),
        "flat y" => make(&[0.0, 1.0, 2.0], &[3.0, 3.0, 3.0], None, None, None),
        "zero flat" => make(&[0.0, 0.0], &[0.0, 0.0], None, None, None),
        "negative" => make(&[-73.0, -12.0], &[-0.5, 0.25], None, None, None),
        "large" => make(&[1000.0, 123456.0], &[1e6, 3.7e7], None, None, None),
        "tiny" => make(&[0.0001, 0.00037], &[1e-7, 9e-7], None, None, None),
        "offset" => make(&[1000.1, 1000.4], &[99.9, 100.2], None, None, None),
        "explicit min/max" => make(&zero_ten, &zero_one, Some(|x| {
            x.minimum = -5.0;
            x.maximum = 20.0;
        }), Some(|y| {
            y.minimum = -1.5;
            y.maximum = 1.5;
        }), None),
        "explicit min only" => make(&zero_ten, &zero_one, Some(|x| x.minimum = 2.0), Some(|y| y.maximum = 0.5), None),
        "padding 0" => make(&zero_ten, &zero_hundred, Some(|x| {
            x.minimum_padding = 0.0;
            x.maximum_padding = 0.0;
        }), Some(|y| {
            y.minimum_padding = 0.0;
            y.maximum_padding = 0.06;
        }), None),
        "padding 0.1" => make(&zero_ten, &zero_hundred, Some(|x| {
            x.minimum_padding = 0.1;
            x.maximum_padding = 0.1;
        }), None, None),
        "major/minor step" => make(&zero_ten, &zero_hundred, Some(|x| {
            x.major_step = 3.0;
            x.minor_step = 1.0;
        }), Some(|y| y.major_step = 25.0), None),
        "minimum range" => make(&[5.0, 5.1], &one_two, Some(|x| x.minimum_range = 10.0), None, None),
        "maximum range" => make(&[0.0, 100.0], &one_two, Some(|x| x.maximum_range = 10.0), None, None),
        "absolute limits" => make(&[-10.0, 100.0], &one_two, Some(|x| {
            x.absolute_minimum = 0.0;
            x.absolute_maximum = 50.0;
        }), None, None),
        "reversed" => make(&zero_ten, &zero_hundred, Some(|x| {
            x.start_position = 1.0;
            x.end_position = 0.0;
        }), Some(|y| {
            y.start_position = 1.0;
            y.end_position = 0.0;
        }), None),
        "interval length 30" => make(&zero_ten, &zero_hundred, Some(|x| x.interval_length = 30.0), Some(|y| y.interval_length = 120.0), None),
        "min major step" => make(&zero_one, &zero_one, Some(|x| x.minimum_major_step = 0.5), Some(|y| y.minimum_minor_step = 0.1), None),
        "max interval count" => make(&[0.0, 100.0], &[0.0, 100.0], Some(|x| x.maximum_major_interval_count = 3.0), Some(|y| y.minimum_major_interval_count = 10.0), None),
        "string format 0.00" => make(&zero_ten, &zero_one, Some(|x| x.string_format = "0.00".into()), Some(|y| y.string_format = "P0".into()), None),
        "titles" => make(&zero_ten, &zero_one, Some(|x| {
            x.title = "Time".into();
            x.unit = "s".into();
        }), Some(|y| y.title = "Value".into()), Some(|m| {
            m.title = "Title".into();
            m.subtitle = "Sub".into();
        })),
        "title only" => make(&zero_ten, &zero_one, None, None, Some(|m| m.title = "Hello".into())),
        "title view-centred" => make(&zero_ten, &zero_one, None, None, Some(|m| {
            m.title = "Hello".into();
            m.title_horizontal_alignment = TitleHorizontalAlignment::CenteredWithinView;
        })),
        "plot margins fixed" => make(&zero_ten, &zero_one, None, None, Some(|m| m.plot_margins = PlotterThickness::new(50.0, 20.0, 30.0, 40.0))),
        "plot margins partial NaN" => make(&zero_ten, &zero_one, None, None, Some(|m| m.plot_margins = PlotterThickness::new(80.0, f64::NAN, f64::NAN, f64::NAN))),
        "padding 20" => make(&zero_ten, &zero_one, None, None, Some(|m| m.padding = PlotterThickness::uniform(20.0))),
        "top/right axes" => make(&zero_ten, &zero_one, Some(|x| x.position = AxisPosition::Top), Some(|y| y.position = AxisPosition::Right), None),
        "tick inside" => make(&zero_ten, &zero_one, Some(|x| x.tick_style = TickStyle::Inside), Some(|y| y.tick_style = TickStyle::None), None),
        "tick crossing" => make(&zero_ten, &zero_one, Some(|x| x.tick_style = TickStyle::Crossing), None, None),
        "axis distance" => make(&zero_ten, &zero_one, Some(|x| {
            x.axis_distance = 10.0;
            x.axis_tick_to_label_distance = 8.0;
        }), Some(|y| y.axis_title_distance = 10.0), None),
        "angle 45" => make(&zero_ten, &zero_one, Some(|x| x.angle = 45.0), Some(|y| y.angle = 90.0), None),
        "axis invisible" => make(&zero_ten, &zero_one, Some(|x| x.is_axis_visible = false), None, None),
        "data margins" => make(&zero_ten, &zero_one, Some(|x| {
            x.minimum_data_margin = 10.0;
            x.maximum_data_margin = 20.0;
        }), Some(|y| {
            y.minimum_margin = 15.0;
            y.maximum_margin = 25.0;
        }), None),
        "start/end positions" => {
            let mut m = PlotModel::new();
            m.axes.push(LinearAxis::new(AxisPosition::Bottom));
            m.axes.push(LinearAxis { axis: AxisCommon { position: AxisPosition::Left, key: "a".into(), start_position: 0.3, end_position: 1.0, title: "A".into(), ..Default::default() }, ..Default::default() });
            m.axes.push(LinearAxis { axis: AxisCommon { position: AxisPosition::Left, key: "b".into(), start_position: 0.0, end_position: 0.25, title: "B".into(), ..Default::default() }, ..Default::default() });
            m.series.push(keyed_line(&[(0.0, 0.0), (10.0, 100.0)], "", "a"));
            m.series.push(keyed_line(&[(0.0, 5.0), (10.0, 1.0)], "", "b"));
            m
        }
        "tiers" => {
            let mut m = PlotModel::new();
            m.axes.push(LinearAxis::new(AxisPosition::Bottom));
            m.axes.push(LinearAxis { axis: AxisCommon { position: AxisPosition::Left, key: "t0".into(), position_tier: 0, title: "T0".into(), ..Default::default() }, ..Default::default() });
            m.axes.push(LinearAxis { axis: AxisCommon { position: AxisPosition::Left, key: "t1".into(), position_tier: 1, title: "T1".into(), ..Default::default() }, ..Default::default() });
            m.axes.push(LinearAxis { axis: AxisCommon { position: AxisPosition::Bottom, key: "b1".into(), position_tier: 1, ..Default::default() }, ..Default::default() });
            m.series.push(keyed_line(&[(0.0, 0.0), (10.0, 100.0)], "", "t0"));
            m.series.push(keyed_line(&[(-3.0, 5.0), (3.0, 1000.0)], "b1", "t1"));
            m
        }
        "invisible series and NaN points" => {
            let mut m = PlotModel::new();
            m.axes.push(LinearAxis::new(AxisPosition::Bottom));
            m.axes.push(LinearAxis::new(AxisPosition::Left));
            m.series.push(line(&[0.0, 10.0], &[0.0, 5.0]));
            let mut hidden = line(&[-100.0, 100.0], &[-100.0, 100.0]);
            hidden.is_visible = false;
            m.series.push(hidden);
            m.series.push(LineSeries::from_points([DataPoint::new(2.0, f64::NAN), DataPoint::new(20.0, 1.0), DataPoint::UNDEFINED]));
            m
        }
        "basic 0..100 size" => make(&[0.0, 100.0], &[0.0, 100.0], None, None, None),
        "iter y 0..3.1" => make(&zero_one, &[0.0, 3.1], None, None, None),
        "iter y 0..2.95" => make(&zero_one, &[0.0, 2.95], None, None, None),
        "iter y 0..3" => make(&zero_one, &[0.0, 3.0], None, None, None),
        "iter y 0..3.3" => make(&zero_one, &[0.0, 3.3], None, None, None),
        "end 0.99" => make(&zero_one, &zero_one, Some(|x| x.end_position = 0.99), Some(|y| y.end_position = 0.99), None),
        "end 0.98" => make(&zero_one, &zero_one, Some(|x| x.end_position = 0.98), Some(|y| y.end_position = 0.98), None),
        "end 0.97" => make(&zero_one, &zero_one, Some(|x| x.end_position = 0.97), Some(|y| y.end_position = 0.97), None),
        "end 0.95" => make(&zero_one, &zero_one, Some(|x| x.end_position = 0.95), Some(|y| y.end_position = 0.95), None),
        "start 0.01" => make(&zero_one, &zero_one, Some(|x| x.start_position = 0.01), Some(|y| y.start_position = 0.01), None),
        "maxmargin 3" => make(&zero_one, &zero_one, Some(|x| x.maximum_margin = 3.0), Some(|y| y.maximum_margin = 3.0), None),
        "title + data margin" => make(&zero_one, &zero_one, None, Some(|y| y.maximum_margin = 20.0), Some(|m| m.title = "T".into())),
        "title + titlepadding 20" => make(&zero_one, &zero_one, None, None, Some(|m| {
            m.title = "T".into();
            m.title_padding = 20.0;
        })),
        "subtitle only" => make(&zero_one, &zero_one, None, None, Some(|m| m.subtitle = "S".into())),
        "two-line title" => make(&zero_one, &zero_one, None, None, Some(|m| m.title = "A\nB".into())),
        "x title only" => make(&zero_one, &zero_one, Some(|x| x.title = "X".into()), None, None),
        "x unit only" => make(&zero_one, &zero_one, Some(|x| x.unit = "m".into()), None, None),
        "font size 20 axis" => make(&zero_one, &zero_one, Some(|x| {
            x.font_size = 20.0;
            x.title = "X".into();
            x.title_font_size = 30.0;
        }), None, Some(|m| m.default_font_size = 10.0)),
        "two right axes tier" => make(&zero_one, &zero_one, None, None, Some(|m| {
            m.axes.push(keyed(AxisPosition::Right, "r0"));
            m.axes.push(LinearAxis { axis: AxisCommon { position: AxisPosition::Right, key: "r1".into(), position_tier: 1, ..Default::default() }, ..Default::default() });
        })),
        "tier gap" => make(&zero_one, &zero_one, None, None, Some(|m| {
            m.axes.push(LinearAxis { axis: AxisCommon { position: AxisPosition::Left, key: "l2".into(), position_tier: 2, ..Default::default() }, ..Default::default() });
        })),
        "hidden tier0" => make(&zero_one, &zero_one, None, Some(|y| y.is_axis_visible = false), Some(|m| {
            m.axes.push(LinearAxis { axis: AxisCommon { position: AxisPosition::Left, key: "l1".into(), position_tier: 1, ..Default::default() }, ..Default::default() });
        })),
        "position none" => make(&zero_one, &zero_one, None, None, Some(|m| {
            m.axes.push(keyed(AxisPosition::None, "n"));
        })),
        "zero snap" => make(&zero_one, &[-0.3, 0.3], None, Some(|y| {
            y.minimum_padding = 0.0;
            y.maximum_padding = 0.0;
            y.major_step = 0.1;
        }), None),
        "zero snap 2" => make(&zero_one, &[-0.7, 0.71], None, Some(|y| {
            y.minimum_padding = 0.0;
            y.maximum_padding = 0.0;
            y.major_step = 0.1;
        }), None),
        "angles" => make(&zero_ten, &zero_one, Some(|x| {
            x.angle = 45.0;
            x.title = "X".into();
        }), Some(|y| y.angle = -30.0), Some(|m| {
            m.axes.push(LinearAxis { axis: AxisCommon { position: AxisPosition::Top, angle: 60.0, key: "t".into(), ..Default::default() }, ..Default::default() });
            m.axes.push(LinearAxis { axis: AxisCommon { position: AxisPosition::Right, key: "r".into(), title: "R".into(), angle: 90.0, ..Default::default() }, ..Default::default() });
        })),
        "cartesian 600x400" => make(&zero_ten, &[0.0, 2.0], None, None, Some(|m| m.plot_type = PlotType::Cartesian)),
        "cartesian tall data" => make(&[0.0, 2.0], &zero_ten, None, None, Some(|m| m.plot_type = PlotType::Cartesian)),
        other => {
            if let Some(range) = other.strip_prefix("y range ") {
                let (lo, hi) = range.split_once("..").unwrap();
                return make(&zero_one, &[lo.parse().unwrap(), hi.parse().unwrap()], None, None, None);
            }
            panic!("no builder for the observed case {other:?}");
        }
    }
}

fn close(a: f64, b: f64) -> bool {
    (a.is_nan() && b.is_nan()) || a == b || (a - b).abs() <= 1e-9 * a.abs().max(b.abs()).max(1.0)
}

thread_local! {
    static CHECKS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

fn check(failures: &mut Vec<String>, case: &str, what: &str, got: f64, want: f64) {
    CHECKS.with(|c| c.set(c.get() + 1));
    if !close(got, want) {
        failures.push(format!("{case}: {what}: got {got:?}, .NET {want:?}"));
    }
}

fn check_rect(f: &mut Vec<String>, case: &str, what: &str, r: PlotterRect, want: [f64; 4]) {
    for (n, g, w) in [("left", r.left, want[0]), ("top", r.top, want[1]), ("width", r.width, want[2]), ("height", r.height, want[3])] {
        check(f, case, &format!("{what}.{n}"), g, w);
    }
}

fn check_thickness(f: &mut Vec<String>, case: &str, what: &str, t: PlotterThickness, want: [f64; 4]) {
    for (n, g, w) in [("left", t.left, want[0]), ("top", t.top, want[1]), ("right", t.right, want[2]), ("bottom", t.bottom, want[3])] {
        check(f, case, &format!("{what}.{n}"), g, w);
    }
}

#[test]
fn every_observed_layout_matches_the_dotnet_library() {
    let mut failures = Vec::new();
    for obs in observed::OBSERVED_LAYOUTS {
        let case = format!("{} ({}x{})", obs.case, obs.width, obs.height);
        let mut model = build_case(obs.case);
        model.update(true);
        let mut rc = RecordingRenderContext::new();
        model.render(&mut rc, PlotterRect::new(0.0, 0.0, obs.width, obs.height));
        if let Some(e) = model.get_last_plot_error() {
            failures.push(format!("{case}: error {e}"));
            continue;
        }
        check_rect(&mut failures, &case, "PlotArea", model.plot_area(), obs.plot_area);
        check_rect(&mut failures, &case, "TitleArea", model.title_area(), obs.title_area);
        check_thickness(&mut failures, &case, "ActualPlotMargins", model.actual_plot_margins(), obs.margins);
        if model.axes.len() != obs.axes.len() {
            failures.push(format!("{case}: {} axes, .NET {}", model.axes.len(), obs.axes.len()));
            continue;
        }
        for (a, o) in model.axes.iter().zip(obs.axes) {
            let c = a.common();
            let name = o.name;
            check(&mut failures, &case, &format!("{name}.min"), c.actual_minimum(), o.min);
            check(&mut failures, &case, &format!("{name}.max"), c.actual_maximum(), o.max);
            check(&mut failures, &case, &format!("{name}.major"), c.actual_major_step(), o.major);
            check(&mut failures, &case, &format!("{name}.minor"), c.actual_minor_step(), o.minor);
            let (mut labels, mut majors, mut minors) = (Vec::new(), Vec::new(), Vec::new());
            a.get_tick_values(&mut labels, &mut majors, &mut minors);
            let texts: Vec<String> = labels.iter().map(|v| a.format_value(*v)).collect();
            if texts != o.labels {
                failures.push(format!("{case}: {name}.labels: got {texts:?}, .NET {:?}", o.labels));
            }
            if minors.len() != o.minor_count {
                failures.push(format!("{case}: {name}.minor ticks: got {}, .NET {}", minors.len(), o.minor_count));
            }
            if c.position != AxisPosition::None {
                check(&mut failures, &case, &format!("{name}.screen_min.x"), c.screen_min().x, o.screen_min.0);
                check(&mut failures, &case, &format!("{name}.screen_min.y"), c.screen_min().y, o.screen_min.1);
                check(&mut failures, &case, &format!("{name}.screen_max.x"), c.screen_max().x, o.screen_max.0);
                check(&mut failures, &case, &format!("{name}.screen_max.y"), c.screen_max().y, o.screen_max.1);
                check(&mut failures, &case, &format!("{name}.scale"), c.scale(), o.scale);
                check(&mut failures, &case, &format!("{name}.offset"), c.offset(), o.offset);
            }
            check_thickness(&mut failures, &case, &format!("{name}.desired_margin"), c.desired_margin(), o.desired_margin);
        }
    }
    let checks = CHECKS.with(|c| c.get());
    println!("{} observed layouts, {checks} numbers compared", observed::OBSERVED_LAYOUTS.len());
    assert!(checks > 2500, "only {checks} numbers compared");
    assert!(failures.is_empty(), "{} differences:\n{}", failures.len(), failures.join("\n"));
}

#[test]
fn the_axis_kinds_used_by_the_observations_exist() {
    // A guard that the case list stays in step with the generated table.
    let names: Vec<&str> = observed::OBSERVED_LAYOUTS.iter().map(|o| o.case).collect();
    assert!(names.contains(&"tiers") && names.contains(&"cartesian 600x400"));
    let m = build_case("tiers");
    assert_eq!(m.axes.len(), 4);
    assert!(m.axes.iter().all(|a| a.is_xy_axis()));
}
