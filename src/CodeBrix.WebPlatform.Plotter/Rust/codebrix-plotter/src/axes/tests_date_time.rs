//! DateTimeAxis: defaults (observed `new DateTimeAxis()`), conversions, the interval types and
//! their default formats, week ticks, time zones, the minor interval type, format errors.

use time::{Date, Duration, Month, PrimitiveDateTime, Time, UtcOffset, Weekday};

use super::*;
use crate::rendering::RecordingRenderContext;
use crate::series::LineSeries;
use crate::{DataPoint, PlotModel, PlotterRect};

fn day(y: i32, m: u8, d: u8) -> PrimitiveDateTime {
    PrimitiveDateTime::new(Date::from_calendar_date(y, Month::try_from(m).unwrap(), d).unwrap(), Time::MIDNIGHT)
}

fn model(start: PrimitiveDateTime, step: Duration, n: i64, configure: impl FnOnce(&mut DateTimeAxis)) -> PlotModel {
    let mut m = PlotModel::new();
    let mut x = DateTimeAxis::new(AxisPosition::Bottom);
    configure(&mut x);
    m.axes.push(x);
    m.axes.push(LinearAxis::new(AxisPosition::Left));
    m.series.push(LineSeries::from_points((0..n).map(|i| DateTimeAxis::create_data_point(start + step * i as i32, (i % 2) as f64))));
    m.update(true);
    let mut rc = RecordingRenderContext::new();
    m.render(&mut rc, PlotterRect::new(0.0, 0.0, 600.0, 400.0));
    m
}

fn labels(m: &PlotModel) -> Vec<String> {
    let a = m.axes.get(0).unwrap();
    let (mut l, mut j, mut n) = (Vec::new(), Vec::new(), Vec::new());
    a.get_tick_values(&mut l, &mut j, &mut n);
    l.iter().map(|v| a.format_value(*v)).collect()
}

fn axis(m: &PlotModel) -> &DateTimeAxis {
    m.axes.get_as::<DateTimeAxis>(0).unwrap()
}

#[test]
fn a_new_date_axis_has_the_dotnet_defaults() {
    let a = DateTimeAxis::default();
    assert_eq!(a.position, AxisPosition::Bottom);
    assert_eq!(a.interval_type, DateTimeIntervalType::Auto);
    assert_eq!(a.minor_interval_type, DateTimeIntervalType::Auto);
    assert_eq!(a.calendar_week_rule, CalendarWeekRule::FirstFourDayWeek);
    assert_eq!(a.first_day_of_week, Weekday::Monday);
    assert_eq!(a.date_time_precision, Duration::milliseconds(1));
    assert_eq!(DateTimeAxis::DEFAULT_PRECISION, Duration::milliseconds(1));
    assert!(a.time_zone.is_none());
}

#[test]
fn conversions_and_data_points_are_the_dotnet_ones() {
    assert_eq!(DateTimeAxis::to_double(day(2026, 1, 1)), 46023.0);
    assert_eq!(DateTimeAxis::to_double(day(1899, 12, 30)), 0.0);
    let p = DateTimeAxis::create_data_point(day(2026, 1, 1), 5.0);
    assert_eq!((p.x, p.y), (46023.0, 5.0));
    let p = DateTimeAxis::create_data_point_dates(day(2026, 1, 1), day(2026, 1, 2) + Duration::hours(12));
    assert_eq!((p.x, p.y), (46023.0, 46024.5));
    let p = DateTimeAxis::create_data_point_value_date(3.0, day(2026, 1, 2));
    assert_eq!((p.x, p.y), (3.0, 46024.0));
    let noon = day(2026, 1, 1) + Duration::hours(12);
    assert_eq!(DateTimeAxis::to_date_time(46023.5, Duration::milliseconds(1)), Some(noon));
    assert_eq!(DateTimeAxis::to_double_utc(noon.assume_offset(UtcOffset::from_hms(2, 0, 0).unwrap())), 46023.5 - 2.0 / 24.0);
    let mut a = DateTimeAxis { date_time_precision: Duration::hours(1), ..Default::default() };
    assert_eq!(a.convert_to_date_time(46023.51), Some(noon));
    a.time_zone = UtcOffset::from_hms(2, 0, 0).ok();
    assert_eq!(a.get_value(46023.5), Some(noon + Duration::hours(2)));
    assert_eq!(DateTimeAxis::default().format_value(46023.5), "01/01/2026");
}

#[test]
fn each_interval_type_has_its_default_format_and_calendar_ticks() {
    let start = day(2026, 1, 1);
    let cases: [(DateTimeIntervalType, Duration, i64, &str); 7] = [
        (DateTimeIntervalType::Milliseconds, Duration::milliseconds(3), 101, "HH:mm:ss.fff"),
        (DateTimeIntervalType::Seconds, Duration::seconds(2), 61, "HH:mm:ss"),
        (DateTimeIntervalType::Minutes, Duration::minutes(2), 61, "HH:mm"),
        (DateTimeIntervalType::Hours, Duration::hours(1), 49, "HH:mm"),
        (DateTimeIntervalType::Days, Duration::days(1), 30, "yyyy-MM-dd"),
        (DateTimeIntervalType::Weeks, Duration::days(1), 84, "yyyy/ww"),
        (DateTimeIntervalType::Years, Duration::days(365), 20, "yyyy"),
    ];
    for (t, step, n, format) in cases {
        let m = model(start, step, n, |a| a.interval_type = t);
        assert_eq!(axis(&m).actual_string_format(), format, "{t:?}");
        assert_eq!(axis(&m).actual_interval_type(), t);
        assert!(!labels(&m).is_empty(), "{t:?}");
    }
    // Months: the first of a month, every 5 months from the month of the minimum (observed).
    let m = model(day(2025, 1, 1), Duration::days(31), 24, |a| {
        a.interval_type = DateTimeIntervalType::Months;
        a.string_format = "yyyy-MM".into();
    });
    assert_eq!(labels(&m), ["2025-05", "2025-10", "2026-03", "2026-08"]);
    // Manual: a linear axis in days with short dates.
    let m = model(start, Duration::days(1), 30, |a| a.interval_type = DateTimeIntervalType::Manual);
    assert_eq!(labels(&m)[0], "01/03/2026");
}

#[test]
fn auto_chooses_the_interval_from_the_range() {
    let hours = model(day(2026, 6, 10), Duration::hours(1), 73, |_| {});
    assert_eq!(axis(&hours).actual_interval_type(), DateTimeIntervalType::Minutes);
    assert_eq!(labels(&hours)[..3], ["00:00", "12:00", "00:00"]);
    let months = model(day(2026, 1, 1), Duration::days(1), 200, |_| {});
    assert_eq!(axis(&months).actual_interval_type(), DateTimeIntervalType::Months);
    let years = model(day(2000, 1, 1), Duration::days(365), 20, |_| {});
    assert_eq!(axis(&years).actual_interval_type(), DateTimeIntervalType::Years);
    assert_eq!(axis(&years).actual_string_format(), "yyyy");
}

#[test]
fn week_ticks_sit_on_the_first_day_of_the_week() {
    let monday = model(day(2026, 2, 2), Duration::days(1), 84, |a| a.interval_type = DateTimeIntervalType::Weeks);
    let sunday = model(day(2026, 2, 2), Duration::days(1), 84, |a| {
        a.interval_type = DateTimeIntervalType::Weeks;
        a.first_day_of_week = Weekday::Sunday;
    });
    let first = |m: &PlotModel| {
        let a = m.axes.get(0).unwrap();
        let (mut l, mut j, mut n) = (Vec::new(), Vec::new(), Vec::new());
        a.get_tick_values(&mut l, &mut j, &mut n);
        DateTimeAxis::to_date_time(l[0], Duration::ZERO).unwrap().weekday()
    };
    assert_eq!(first(&monday), Weekday::Monday);
    assert_eq!(first(&sunday), Weekday::Sunday);
    assert_eq!(labels(&monday)[0], "2026/06");
}

#[test]
fn a_time_zone_offset_moves_the_labels_not_the_ticks() {
    let utc = model(day(2026, 3, 1), Duration::hours(1), 25, |a| a.interval_type = DateTimeIntervalType::Hours);
    let plus2 = model(day(2026, 3, 1), Duration::hours(1), 25, |a| {
        a.interval_type = DateTimeIntervalType::Hours;
        a.time_zone = UtcOffset::from_hms(2, 0, 0).ok();
    });
    assert_eq!(labels(&utc)[..2], ["00:00", "04:00"]);
    assert_eq!(labels(&plus2)[..2], ["02:00", "06:00"]);
    let a = axis(&plus2);
    assert_eq!(a.format_date(46023.5, "HH:mm zzz K").unwrap(), "14:00 +02:00 +02:00");
    assert_eq!(axis(&utc).format_date(46023.5, "HH:mm zzz K").unwrap(), "12:00 +00:00 Z");
}

#[test]
fn a_minor_interval_type_sets_the_unit_of_the_minor_ticks() {
    let m = model(day(2026, 1, 1), Duration::days(1), 10, |a| {
        a.interval_type = DateTimeIntervalType::Days;
        a.minor_interval_type = DateTimeIntervalType::Hours;
        a.minor_step = 6.0;
    });
    let a = m.axes.get(0).unwrap();
    let (mut l, mut j, mut n) = (Vec::new(), Vec::new(), Vec::new());
    a.get_tick_values(&mut l, &mut j, &mut n);
    assert!(n.len() > 20, "{}", n.len());
    assert!(n.windows(2).all(|w| (w[1] - w[0] - 0.25).abs() < 1e-9 || (w[1] - w[0] - 0.5).abs() < 1e-9));
}

#[test]
fn a_bad_date_format_is_reported_and_the_labels_fall_back_to_short_dates() {
    let m = model(day(2026, 1, 1), Duration::days(1), 30, |a| a.string_format = "q".into());
    let e = m.get_last_plot_error().expect("format error").to_string();
    assert!(e.contains("\"q\""), "{e}");
    assert_eq!(labels(&m)[0].len(), 10);
    let mut a = DateTimeAxis::with_interval(AxisPosition::Bottom, DateTimeIntervalType::Auto, "yyyy {0}");
    assert!(a.check_string_format().is_err());
    a.label_formatter = Some(std::rc::Rc::new(|v| format!("d{v}")));
    assert!(a.check_string_format().is_ok());
    assert_eq!(a.format_value(1.0), "d1");
    let _ = DataPoint::new(0.0, 0.0);
}

#[test]
fn the_tracker_value_of_a_date_axis_is_its_date() {
    let a = DateTimeAxis { time_zone: UtcOffset::from_hms(2, 0, 0).ok(), ..Default::default() };
    let v = Axis::get_value(&a, 46023.5);
    assert_eq!(crate::utilities::format_composite("{0:yyyy-MM-dd HH:mm}", &[v.as_ref()]).unwrap(), "2026-01-01 14:00");
    let t = TimeSpanAxis::default();
    let d = Axis::get_value(&t, 3661.0);
    assert_eq!(crate::utilities::format_composite("{0:hh\\:mm\\:ss}", &[d.as_ref()]).unwrap(), "01:01:01");
}
