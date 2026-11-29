//! Catalogue group `axes-datetime`: date/time axes. A date's data value is `DateTimeAxis::to_double(date)` (days since
//! 1899-12-30, as the .NET library's OLE Automation date); the dates are `time` crate values.

use std::f64::consts::PI;

use codebrix_plotter::axes::{AxisPosition, DateTimeAxis, DateTimeIntervalType, LinearAxis};
use codebrix_plotter::series::LineSeries;
use codebrix_plotter::{DataPoint, LineStyle, MarkerType, PlotModel};
use time::{Date, Duration, Month, PrimitiveDateTime, Time};

use super::{as_in_the_catalogue, GalleryPage, PlotEntry};

/// The page.
pub const PAGE: GalleryPage = GalleryPage {
    slug: "axes-datetime",
    title: "Date/time axes",
    description: "Date/time axes: days, weeks, months, years, hours, minutes and seconds, explicit and automatic.",
    plots: &[
        PlotEntry { id: "datetime-days", description: "Daily data for 30 days; interval type Days, string format \"MM-dd\".", build: datetime_days },
        PlotEntry { id: "datetime-weeks", description: "Daily data for 12 weeks; interval type Weeks, string format \"yyyy-MM-dd\".", build: datetime_weeks },
        PlotEntry { id: "datetime-months", description: "Monthly data for two years; interval type Months, string format \"yyyy-MM\".", build: datetime_months },
        PlotEntry { id: "datetime-years", description: "Yearly data for 20 years; interval type Years, default string format.", build: datetime_years },
        PlotEntry { id: "datetime-hours", description: "Hourly data for two days; interval type Hours, default string format.", build: datetime_hours },
        PlotEntry { id: "datetime-minutes", description: "Two-minute data for two hours; interval type Minutes, default string format.", build: datetime_minutes },
        PlotEntry { id: "datetime-seconds", description: "Data every 2 s for two minutes; interval type Seconds, default string format.", build: datetime_seconds },
        PlotEntry { id: "datetime-auto", description: "Three days of hourly data with everything automatic (interval type Auto, no string format).", build: datetime_auto },
    ],
};

fn at(y: i32, m: u8, d: u8, h: u8, mi: u8, s: u8) -> PrimitiveDateTime {
    let month = Month::try_from(m).unwrap_or(Month::January);
    let date = Date::from_calendar_date(y, month, d).unwrap_or(Date::MIN);
    PrimitiveDateTime::new(date, Time::from_hms(h, mi, s).unwrap_or(Time::MIDNIGHT))
}

fn day(y: i32, m: u8, d: u8) -> PrimitiveDateTime {
    at(y, m, d, 0, 0, 0)
}

/// `t + k months`: calendar months, the same day of the month.
fn add_months(t: PrimitiveDateTime, k: i32) -> PrimitiveDateTime {
    let m0 = t.year() * 12 + t.month() as i32 - 1 + k;
    day(m0.div_euclid(12), (m0.rem_euclid(12) + 1) as u8, t.day())
}

/// The shape every model of the group shares: a date/time axis at the bottom (interval type, string format, angle,
/// solid major gridlines or none), a linear axis on the left, one line series (optionally with markers).
fn date_model(title: &str, interval: DateTimeIntervalType, format: &str, angle: f64, grid: bool, marker: Option<(MarkerType, f64)>, points: Vec<DataPoint>) -> PlotModel {
    let mut m = PlotModel { title: title.into(), ..Default::default() };
    let mut x = DateTimeAxis::with_interval(AxisPosition::Bottom, interval, format);
    if grid {
        x.major_gridline_style = LineStyle::Solid;
    }
    x.angle = angle;
    m.axes.push(x);
    m.axes.push(LinearAxis::new(AxisPosition::Left));
    let mut s = LineSeries::from_points(points);
    if let Some((marker_type, size)) = marker {
        s.marker_type = marker_type;
        s.marker_size = size;
    }
    m.series.push(s);
    as_in_the_catalogue(m)
}

fn point(t: PrimitiveDateTime, y: f64) -> DataPoint {
    DateTimeAxis::create_data_point(t, y)
}

fn datetime_days() -> PlotModel {
    let points = (0..30).map(|i| point(day(2026, 1, 1) + Duration::days(i), 10.0 + 3.0 * (i as f64 / 4.0).sin())).collect();
    date_model("Days", DateTimeIntervalType::Days, "MM-dd", 0.0, true, Some((MarkerType::Circle, 2.0)), points)
}

fn datetime_weeks() -> PlotModel {
    let points = (0..84).map(|i| point(day(2026, 2, 2) + Duration::days(i), i as f64 + 8.0 * (i as f64 / 3.0).sin())).collect();
    date_model("Weeks", DateTimeIntervalType::Weeks, "yyyy-MM-dd", 0.0, true, None, points)
}

fn datetime_months() -> PlotModel {
    let points = (0..24).map(|i| point(add_months(day(2025, 1, 1), i), 50.0 + 20.0 * (2.0 * PI * i as f64 / 12.0).sin())).collect();
    date_model("Months", DateTimeIntervalType::Months, "yyyy-MM", -45.0, true, Some((MarkerType::Square, 3.0)), points)
}

fn datetime_years() -> PlotModel {
    let points = (0..20).map(|i| point(day(2006 + i, 1, 1), 100.0 * 1.05f64.powi(i))).collect();
    date_model("Years (default format)", DateTimeIntervalType::Years, "", 0.0, false, None, points)
}

fn datetime_hours() -> PlotModel {
    let points = (0..=48).map(|i| point(day(2026, 3, 1) + Duration::hours(i), 15.0 + 8.0 * (2.0 * PI * (i as f64 - 9.0) / 24.0).sin())).collect();
    date_model("Hours (default format)", DateTimeIntervalType::Hours, "", 0.0, false, None, points)
}

fn datetime_minutes() -> PlotModel {
    let points = (0..=60).map(|i| point(at(2026, 3, 1, 9, 0, 0) + Duration::minutes(2 * i), (i as f64 / 6.0).sin())).collect();
    date_model("Minutes (default format)", DateTimeIntervalType::Minutes, "", 0.0, false, None, points)
}

fn datetime_seconds() -> PlotModel {
    let points = (0..=60).map(|i| point(at(2026, 3, 1, 12, 0, 0) + Duration::seconds(2 * i), (i as f64 / 5.0).cos())).collect();
    date_model("Seconds (default format)", DateTimeIntervalType::Seconds, "", 0.0, false, None, points)
}

fn datetime_auto() -> PlotModel {
    let points = (0..=72).map(|i| point(day(2026, 6, 10) + Duration::hours(i), 20.0 + 5.0 * (2.0 * PI * i as f64 / 24.0).sin() + 0.05 * i as f64)).collect();
    date_model("Automatic interval and format", DateTimeIntervalType::Auto, "", 0.0, false, None, points)
}
