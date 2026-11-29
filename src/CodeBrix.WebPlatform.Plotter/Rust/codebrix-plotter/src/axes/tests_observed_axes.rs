//! The logarithmic, date and time-span axes against the .NET library's numbers (observed
//! by the observation program): for every observed axis the plot area, the
//! actual range, steps and format, the clip range, screen ends, scale and offset, the desired
//! margin, the label values and texts, the minor ticks, label texts of single values, and pan /
//! zoom sequences. Each axis is built from its SPEC (the same text the C# program built it from):
//! `id|kind|key=value|...` with kind `log`, `dt`, `ts`, `lin`; the data on the axis (`data=`,
//! `gen=start,step,count`, `dgen=date,amount+unit,count`, `dates=`), the size (`w`, `h`), the
//! position (`pos`), pan / zoom operations (`ops`), values to label (`fv`), and C# property names.
//! The other axis is a linear one; the series is a line with y = i % 2.

use time::{Date, Duration, Month, PrimitiveDateTime, Time, UtcOffset, Weekday};

use super::{Axis, AxisPosition, DateTimeAxis, DateTimeIntervalType, LinearAxis, LogarithmicAxis, TimeSpanAxis};
use crate::rendering::RecordingRenderContext;
use crate::series::LineSeries;
use crate::{DataPoint, PlotModel, PlotterRect, ScreenPoint};

#[path = "tests_observed_axes_data.rs"]
mod data;

pub(super) struct ObservedStep {
    pub op: &'static str,
    pub min: f64,
    pub max: f64,
    pub scale: f64,
    pub offset: f64,
    pub labels: &'static [&'static str],
}

pub(super) struct ObservedAxisCase {
    pub spec: &'static str,
    pub error: Option<&'static str>,
    pub plot_area: [f64; 4],
    pub desired_margin: [f64; 4],
    pub min: f64,
    pub max: f64,
    pub major: f64,
    pub minor: f64,
    pub format: Option<&'static str>,
    pub clip: [f64; 2],
    pub screen: [f64; 4],
    pub scale: f64,
    pub offset: f64,
    pub label_count: usize,
    pub label_values: &'static [f64],
    pub labels: &'static [&'static str],
    pub minor_count: usize,
    pub minor_head: &'static [f64],
    pub format_values: &'static [(f64, &'static str)],
    pub steps: &'static [ObservedStep],
}

/// A date of a spec: `yyyy-MM-dd` or `yyyy-MM-ddTHH:mm:ss`.
pub(super) fn parse_date(s: &str) -> PrimitiveDateTime {
    let n = |a: usize, b: usize| s.get(a..b).and_then(|t| t.parse::<i64>().ok()).unwrap_or(0);
    let month = Month::try_from(n(5, 7) as u8).unwrap_or(Month::January);
    let date = Date::from_calendar_date(n(0, 4) as i32, month, n(8, 10) as u8).unwrap_or(Date::MIN);
    let time = if s.len() >= 19 { Time::from_hms(n(11, 13) as u8, n(14, 16) as u8, n(17, 19) as u8).unwrap_or(Time::MIDNIGHT) } else { Time::MIDNIGHT };
    PrimitiveDateTime::new(date, time)
}

/// C# `AddMonths`: the day is kept (the specs only use days that every month has).
fn add_months(t: PrimitiveDateTime, k: i64) -> PrimitiveDateTime {
    let m0 = t.year() as i64 * 12 + t.month() as u8 as i64 - 1 + k;
    let month = Month::try_from((m0.rem_euclid(12) + 1) as u8).unwrap_or(Month::January);
    let date = Date::from_calendar_date(m0.div_euclid(12) as i32, month, t.day()).unwrap_or(t.date());
    PrimitiveDateTime::new(date, t.time())
}

fn add_unit(t: PrimitiveDateTime, unit: &str, k: i64) -> PrimitiveDateTime {
    match unit {
        "ms" => t + Duration::milliseconds(k),
        "s" => t + Duration::seconds(k),
        "min" => t + Duration::minutes(k),
        "h" => t + Duration::hours(k),
        "d" => t + Duration::days(k),
        "mo" => add_months(t, k),
        "y" => add_months(t, 12 * k),
        _ => t,
    }
}

/// The data values of a spec.
fn spec_data(props: &[(&str, &str)]) -> Vec<f64> {
    let mut xs = Vec::new();
    for (k, v) in props {
        match *k {
            "data" if !v.is_empty() => xs.extend(v.split(',').map(|t| t.parse::<f64>().unwrap_or(f64::NAN))),
            "gen" => {
                let a: Vec<f64> = v.split(',').map(|t| t.parse().unwrap_or(0.0)).collect();
                xs.extend((0..a[2] as i64).map(|i| a[0] + i as f64 * a[1]));
            }
            "dates" => xs.extend(v.split(',').map(|t| DateTimeAxis::to_double(parse_date(t)))),
            "dgen" => {
                let a: Vec<&str> = v.split(',').collect();
                let t0 = parse_date(a[0]);
                let digits: String = a[1].chars().take_while(|c| c.is_ascii_digit()).collect();
                let unit = &a[1][digits.len()..];
                let amount: i64 = digits.parse().unwrap_or(1);
                let n: i64 = a[2].parse().unwrap_or(0);
                xs.extend((0..n).map(|i| DateTimeAxis::to_double(add_unit(t0, unit, i * amount))));
            }
            _ => {}
        }
    }
    xs
}

fn interval(v: &str) -> DateTimeIntervalType {
    match v {
        "Manual" => DateTimeIntervalType::Manual,
        "Milliseconds" => DateTimeIntervalType::Milliseconds,
        "Seconds" => DateTimeIntervalType::Seconds,
        "Minutes" => DateTimeIntervalType::Minutes,
        "Hours" => DateTimeIntervalType::Hours,
        "Days" => DateTimeIntervalType::Days,
        "Weeks" => DateTimeIntervalType::Weeks,
        "Months" => DateTimeIntervalType::Months,
        "Years" => DateTimeIntervalType::Years,
        _ => DateTimeIntervalType::Auto,
    }
}

/// Sets a C# property of a spec on an axis; false for a name this harness does not know.
fn set_property(axis: &mut dyn Axis, name: &str, v: &str) -> bool {
    let f = || v.parse::<f64>().unwrap_or(f64::NAN);
    let b = || v == "true" || v == "True";
    if let Some(a) = axis.downcast_mut::<LogarithmicAxis>() {
        match name {
            "Base" => return { a.base = f(); true },
            "PowerPadding" => return { a.power_padding = b(); true },
            _ => {}
        }
    }
    if let Some(a) = axis.downcast_mut::<DateTimeAxis>() {
        match name {
            "IntervalType" => return { a.interval_type = interval(v); true },
            "MinorIntervalType" => return { a.minor_interval_type = interval(v); true },
            "FirstDayOfWeek" => {
                a.first_day_of_week = match v {
                    "Sunday" => Weekday::Sunday,
                    "Thursday" => Weekday::Thursday,
                    _ => Weekday::Monday,
                };
                return true;
            }
            "TimeZone" => return { a.time_zone = UtcOffset::from_whole_seconds((f() * 3600.0) as i32).ok(); true },
            "DateTimePrecision" => {
                let p: Vec<i64> = v.split(':').map(|t| t.parse().unwrap_or(0)).collect();
                a.date_time_precision = Duration::seconds(p[0] * 3600 + p[1] * 60 + p[2]);
                return true;
            }
            _ => {}
        }
    }
    let c = axis.common_mut();
    match name {
        "MinimumPadding" => c.minimum_padding = f(),
        "MaximumPadding" => c.maximum_padding = f(),
        "Minimum" => c.minimum = f(),
        "Maximum" => c.maximum = f(),
        "MajorStep" => c.major_step = f(),
        "MinorStep" => c.minor_step = f(),
        "IntervalLength" => c.interval_length = f(),
        "StringFormat" => c.string_format = v.to_string(),
        "AbsoluteMinimum" => c.absolute_minimum = f(),
        "AbsoluteMaximum" => c.absolute_maximum = f(),
        "MinimumRange" => c.minimum_range = f(),
        "MaximumRange" => c.maximum_range = f(),
        "StartPosition" => c.start_position = f(),
        "EndPosition" => c.end_position = f(),
        "MinimumMargin" => c.minimum_margin = f(),
        "MaximumMargin" => c.maximum_margin = f(),
        "MinimumDataMargin" => c.minimum_data_margin = f(),
        "MaximumDataMargin" => c.maximum_data_margin = f(),
        "IsPanEnabled" => c.is_pan_enabled = b(),
        "IsZoomEnabled" => c.is_zoom_enabled = b(),
        "FilterMinValue" => c.filter_min_value = f(),
        _ => return false,
    }
    true
}

/// The model of a spec (the tested axis is `axes[0]`), its size, its operations and values.
pub(super) struct Built {
    pub model: PlotModel,
    pub rect: PlotterRect,
    pub ops: Vec<String>,
    pub values: Vec<f64>,
}

pub(super) fn build(spec: &str) -> Built {
    let parts: Vec<&str> = spec.split('|').collect();
    let props: Vec<(&str, &str)> = parts[2..].iter().filter_map(|kv| kv.split_once('=')).collect();
    let get = |k: &str| props.iter().find(|(n, _)| *n == k).map(|(_, v)| *v);
    let w = get("w").and_then(|v| v.parse().ok()).unwrap_or(600.0);
    let h = get("h").and_then(|v| v.parse().ok()).unwrap_or(400.0);
    let position = if get("pos") == Some("Left") { AxisPosition::Left } else { AxisPosition::Bottom };
    let mut axis: Box<dyn Axis> = match parts[1] {
        "log" => Box::new(LogarithmicAxis::new(position)),
        "dt" => Box::new(DateTimeAxis::new(position)),
        "ts" => Box::new(TimeSpanAxis::new(position)),
        _ => Box::new(LinearAxis::new(position)),
    };
    for (k, v) in &props {
        if matches!(*k, "data" | "gen" | "dates" | "dgen" | "w" | "h" | "pos" | "ops" | "fv") {
            continue;
        }
        assert!(set_property(axis.as_mut(), k, v), "the harness does not know the property {k} of {spec}");
    }
    let horizontal = position == AxisPosition::Bottom;
    let mut model = PlotModel::new();
    model.axes.push(axis);
    model.axes.push(LinearAxis::new(if horizontal { AxisPosition::Left } else { AxisPosition::Bottom }));
    let xs = spec_data(&props);
    model.series.push(LineSeries::from_points(xs.iter().enumerate().map(|(i, &x)| if horizontal { DataPoint::new(x, (i % 2) as f64) } else { DataPoint::new((i % 2) as f64, x) })));
    let ops = get("ops").map(|o| o.split(';').map(str::to_string).collect()).unwrap_or_default();
    let values = get("fv").map(|o| o.split(',').filter_map(|t| t.parse().ok()).collect()).unwrap_or_default();
    Built { model, rect: PlotterRect::new(0.0, 0.0, w, h), ops, values }
}

fn render(model: &mut PlotModel, rect: PlotterRect) {
    let mut rc = RecordingRenderContext::new();
    model.render(&mut rc, rect);
}

fn close(a: f64, b: f64, rel: f64) -> bool {
    (a.is_nan() && b.is_nan()) || a == b || (a - b).abs() <= rel * a.abs().max(b.abs()).max(1e-300) || (a - b).abs() < 1e-9
}

fn apply_op(axis: &mut dyn Axis, op: &str) {
    let (name, args) = op.split_once(':').unwrap_or((op, ""));
    let a: Vec<f64> = args.split(',').filter_map(|t| t.parse().ok()).collect();
    match name {
        "pan" => axis.pan(a[0]),
        "panpts" => axis.pan_points(ScreenPoint::new(a[0], a[1]), ScreenPoint::new(a[2], a[3])),
        "zoomat" => axis.zoom_at(a[0], a[1]),
        "zoomcenter" => axis.zoom_at_center(a[0]),
        "zoom" => axis.zoom_range(a[0], a[1]),
        "zoomscale" => axis.zoom(a[0]),
        "reset" => axis.reset(),
        _ => panic!("unknown operation {op}"),
    }
}

/// The cases this test does not compare, and why: the deliberate differences from .NET (each
/// in the axis' module notes) and two .NET behaviours outside the axes' own code.
fn skipped_case(spec: &str) -> bool {
    // A log range ending exactly at 1000: .NET labels 900 there (log_ticks notes), and the
    // wider "1000" label changes the whole layout.
    spec.contains("Maximum=1000|") || spec.ends_with("Maximum=1000")
        // Base 1.5: .NET shows one label (it steps by 1 / floor(0.79) powers); here every power.
        || spec.contains("Base=1.5")
}

/// Which checks of a compared case do not apply (deliberate differences).
fn known_difference(case: &ObservedAxisCase, what: &str) -> bool {
    let spec = case.spec;
    // Years: .NET's minor step is 31 (years); ours is the linear minor of the year step.
    let years_minor = case.minor == 31.0 && case.format == Some("yyyy");
    match what {
        "minor_step" => years_minor || spec.contains("MinorIntervalType"),
        // More than MAX_TICKS minor steps in range: .NET keeps the first 1000 (the rest of the
        // axis has none); the crate thins them evenly over the whole axis.
        "minor" => years_minor || spec.contains("MinorIntervalType") || (case.clip[1] - case.clip[0]).abs() / case.minor > super::MAX_TICKS as f64,
        // .NET's linear Pan(delta) on a log axis, meaningless (wrong-sign, zero-width, no
        // positive end) zooms, and a zoom to exactly 1000 (labelled 900 in .NET).
        "step" => spec.contains("|log|") && (spec.contains("ops=pan:") || spec.contains(";pan:") || spec.contains("zoomscale:-") || spec.contains("zoom:0.5,0.5") || spec.contains("zoom:-5,-1") || spec.contains("zoom:10,1000")),
        _ => false,
    }
}

#[test]
fn the_logarithmic_date_and_time_span_axes_are_the_dotnet_libraries() {
    let mut failures: Vec<String> = Vec::new();
    let mut checked = 0usize;
    for case in data::OBSERVED_AXES {
        if skipped_case(case.spec) {
            continue;
        }
        let mut built = build(case.spec);
        render(&mut built.model, built.rect);
        let spec = case.spec;
        let mut fail = |what: &str, ours: String, theirs: String| failures.push(format!("{spec}: {what}: ours {ours} / .NET {theirs}"));
        match (case.error, built.model.get_last_plot_error()) {
            (None, Some(e)) => fail("error", e.to_string(), "none".into()),
            (Some(e), None) => fail("error", "none".into(), e.to_string()),
            _ => {}
        }
        let pa = built.model.plot_area();
        for (i, (o, t)) in [pa.left, pa.top, pa.width, pa.height].iter().zip(case.plot_area.iter()).enumerate() {
            if !close(*o, *t, 1e-9) {
                fail(&format!("plot_area[{i}]"), format!("{o}"), format!("{t}"));
            }
        }
        let axis = built.model.axes.get(0).expect("axis");
        let c = axis.common();
        let nums = [
            ("min", c.actual_minimum(), case.min),
            ("max", c.actual_maximum(), case.max),
            ("clip min", c.clip_minimum(), case.clip[0]),
            ("clip max", c.clip_maximum(), case.clip[1]),
            ("scale", c.scale(), case.scale),
            ("offset", c.offset(), case.offset),
            ("major", c.actual_major_step(), case.major),
        ];
        for (what, o, t) in nums {
            if !close(o, t, 1e-9) {
                fail(what, format!("{o}"), format!("{t}"));
            }
        }
        if !known_difference(case, "minor_step") && !close(c.actual_minor_step(), case.minor, 1e-9) {
            fail("minor", format!("{}", c.actual_minor_step()), format!("{}", case.minor));
        }
        let format = c.actual_string_format();
        let theirs = case.format.unwrap_or("");
        if format != theirs {
            fail("format", format.to_string(), theirs.to_string());
        }
        let s = [c.screen_min().x, c.screen_min().y, c.screen_max().x, c.screen_max().y];
        for i in 0..4 {
            if !close(s[i], case.screen[i], 1e-9) {
                fail(&format!("screen[{i}]"), format!("{}", s[i]), format!("{}", case.screen[i]));
            }
        }
        let m = c.desired_margin();
        let dm = [m.left, m.top, m.right, m.bottom];
        for i in 0..4 {
            if !close(dm[i], case.desired_margin[i], 1e-9) {
                fail(&format!("desired_margin[{i}]"), format!("{}", dm[i]), format!("{}", case.desired_margin[i]));
            }
        }
        let (mut labels, mut majors, mut minors) = (Vec::new(), Vec::new(), Vec::new());
        axis.get_tick_values(&mut labels, &mut majors, &mut minors);
        {
            let texts: Vec<String> = labels.iter().map(|v| axis.format_value(*v)).collect();
            if labels.len() != case.label_count || texts.iter().take(case.labels.len()).ne(case.labels.iter()) {
                fail("labels", format!("{texts:?}"), format!("{:?} ({})", case.labels, case.label_count));
            } else if labels.iter().zip(case.label_values).any(|(o, t)| !close(*o, *t, 1e-9)) {
                fail("label values", format!("{:?}", &labels[..case.label_values.len().min(labels.len())]), format!("{:?}", case.label_values));
            }
        }
        if !known_difference(case, "minor") && (minors.len() != case.minor_count || minors.iter().zip(case.minor_head).any(|(o, t)| !close(*o, *t, 1e-9))) {
            fail("minor ticks", format!("{} {:?}", minors.len(), &minors[..minors.len().min(8)]), format!("{} {:?}", case.minor_count, case.minor_head));
        }
        for (v, text) in case.format_values {
            let ours = axis.format_value(*v);
            if ours != *text {
                fail(&format!("format_value({v})"), ours, text.to_string());
            }
        }
        if !case.steps.is_empty() && !known_difference(case, "step") {
            for (op, step) in built.ops.iter().zip(case.steps) {
                assert_eq!(op, step.op);
                apply_op(built.model.axes.get_mut(0).expect("axis"), op);
                built.model.update(false);
                render(&mut built.model, built.rect);
                let a = built.model.axes.get(0).expect("axis");
                let c = a.common();
                for (what, o, t) in [("min", c.actual_minimum(), step.min), ("max", c.actual_maximum(), step.max), ("scale", c.scale(), step.scale), ("offset", c.offset(), step.offset)] {
                    if !close(o, t, 1e-9) {
                        failures.push(format!("{spec}: after {op}: {what}: ours {o} / .NET {t}"));
                    }
                }
                let (mut l, mut mj, mut mn) = (Vec::new(), Vec::new(), Vec::new());
                a.get_tick_values(&mut l, &mut mj, &mut mn);
                let texts: Vec<String> = l.iter().map(|v| a.format_value(*v)).collect();
                if texts.iter().ne(step.labels.iter()) {
                    failures.push(format!("{spec}: after {op}: labels: ours {texts:?} / .NET {:?}", step.labels));
                }
            }
        }
        let _ = &built.values;
        checked += 1;
    }
    let n = failures.len();
    assert!(failures.is_empty(), "{n} differences in {checked} axes:\n{}", failures.into_iter().take(60).collect::<Vec<_>>().join("\n"));
}
