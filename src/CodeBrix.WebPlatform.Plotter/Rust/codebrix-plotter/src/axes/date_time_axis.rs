//! `DateTimeAxis`: an axis over dates and times (C# `DateTimeAxis`).
//!
//! A date is plotted as its DAY NUMBER (the OLE-automation day number C# uses: days since
//! 1899-12-30 00:00; [`DateTimeAxis::to_double`]). The range, the transform, pan and zoom are a
//! linear axis' (in days). What is the date axis' own: the steps (calendar steps - milliseconds
//! to years, see `date_time_intervals`), where the ticks sit (month and year starts, the first
//! day of the week), and the labels (the .NET date format strings, with a default per interval
//! type).
//!
//! THE DEFAULT LABEL FORMAT per interval type (observed in .NET): Milliseconds `HH:mm:ss.fff`,
//! Seconds `HH:mm:ss`, Minutes and Hours `HH:mm`, Days and Months `yyyy-MM-dd`, Weeks `yyyy/ww`
//! (`ww` the two-digit week number by `calendar_week_rule` and `first_day_of_week`), Years
//! `yyyy`; `Auto` takes the format of the interval it chooses; `Manual` (and an explicit
//! `major_step`, which makes the axis a linear one in days) has none: the labels are short dates
//! (`MM/dd/yyyy`).
//!
//! TIME ZONES: the browser gives a WebAssembly module no time-zone database without JavaScript,
//! so `time_zone` is a FIXED OFFSET (`time::UtcOffset`), not a zone with daylight-saving rules:
//! the axis values are UTC and the labels are written at that offset (set the offset in force for
//! the dates shown). C#'s `TimeZoneInfo` converts with the zone's rules.
//!
//! DIFFERENCES from .NET (each observed there, each a defect for a reader of the plot):
//! - minor ticks of a Years interval are every `max(1, round(minor step))` years (the linear
//!   minor of the year step); .NET draws them every 31 years;
//! - `minor_interval_type` sets the unit of the minor ticks (every `minor_step`, else every one
//!   unit); in .NET it had no visible effect in any case tried;
//! - `ww` / `w` are week-number specifiers outside quoted text only, and `w` alone works; .NET
//!   replaces the letters everywhere in the format (inside quotes too), and `w` alone fails for
//!   weeks 1-9;
//! - with a `time_zone`, `K` and `zzz` write that offset (.NET writes the machine's local
//!   offset there);
//! - a value outside the dates `time` can hold has an empty label (.NET writes 01/01/0001).

use std::any::Any;
use std::ops::{Deref, DerefMut};

use time::{Date, Duration, Month, OffsetDateTime, PrimitiveDateTime, Time, UtcOffset, Weekday};

use super::date_time_intervals::{self as dti, DAYS_PER_MONTH, DAYS_PER_YEAR};
use super::{axis_ticks, Axis, AxisCommon, AxisPosition, AxisUtilities, MAX_TICKS};
use crate::utilities::{self, CalendarWeekRule, DateParts, DateZone};
use crate::{DataPoint, PlotterError, PlotterRect};

/// The interval of a date axis' ticks (C# `DateTimeIntervalType`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum DateTimeIntervalType {
    /// Chosen from the range and the axis length (the default).
    #[default]
    Auto = 0,
    /// A linear axis in days: `major_step` / `minor_step` or the linear automatic steps; short
    /// date labels.
    Manual = 1,
    /// Milliseconds (label format `HH:mm:ss.fff`).
    Milliseconds = 2,
    /// Seconds (`HH:mm:ss`).
    Seconds = 3,
    /// Minutes (`HH:mm`).
    Minutes = 4,
    /// Hours (`HH:mm`).
    Hours = 5,
    /// Days (`yyyy-MM-dd`).
    Days = 6,
    /// Weeks: one tick per week on `first_day_of_week` (`yyyy/ww`).
    Weeks = 7,
    /// Months: ticks on the first of a month (`yyyy-MM-dd`).
    Months = 8,
    /// Years: ticks on January 1 (`yyyy`).
    Years = 9,
}

impl DateTimeIntervalType {
    /// The default label format of the interval type (empty for Auto and Manual).
    pub fn default_string_format(self) -> &'static str {
        match self {
            DateTimeIntervalType::Auto | DateTimeIntervalType::Manual => "",
            DateTimeIntervalType::Milliseconds => "HH:mm:ss.fff",
            DateTimeIntervalType::Seconds => "HH:mm:ss",
            DateTimeIntervalType::Minutes | DateTimeIntervalType::Hours => "HH:mm",
            DateTimeIntervalType::Days | DateTimeIntervalType::Months => "yyyy-MM-dd",
            DateTimeIntervalType::Weeks => "yyyy/ww",
            DateTimeIntervalType::Years => "yyyy",
        }
    }
}

/// What the date axis computed in layout (read through the getters).
#[derive(Clone, Copy, Debug, Default)]
pub struct DateTimeAxisComputed {
    pub(crate) actual_interval_type: DateTimeIntervalType,
    pub(crate) actual_minor_interval_type: DateTimeIntervalType,
}

/// An axis over dates and times (C# `DateTimeAxis`); see the module notes for the steps, the
/// ticks, the label formats and the time zone.
///
/// ```
/// use codebrix_plotter::axes::{AxisPosition, DateTimeAxis, LinearAxis};
/// use codebrix_plotter::rendering::RecordingRenderContext;
/// use codebrix_plotter::series::LineSeries;
/// use codebrix_plotter::{PlotModel, PlotterRect};
/// use time::{Date, Duration, Month, PrimitiveDateTime, Time};
///
/// let start = PrimitiveDateTime::new(Date::from_calendar_date(2026, Month::January, 1).unwrap(), Time::MIDNIGHT);
/// let mut model = PlotModel::new();
/// let mut x = DateTimeAxis::new(AxisPosition::Bottom);
/// x.string_format = "MM-dd".into();
/// model.axes.push(x);
/// model.axes.push(LinearAxis::new(AxisPosition::Left));
/// model.series.push(LineSeries::from_points((0..30).map(|i| DateTimeAxis::create_data_point(start + Duration::days(i), i as f64))));
/// model.update(true);
/// let mut rc = RecordingRenderContext::new();
/// model.render(&mut rc, PlotterRect::new(0.0, 0.0, 600.0, 400.0));
/// assert!(rc.texts().contains(&"01-08"));
/// ```
#[derive(Clone, Debug)]
pub struct DateTimeAxis {
    /// The members every axis has (default position Bottom, as C#'s).
    pub axis: AxisCommon,
    /// The major interval (C# `IntervalType`, default Auto).
    pub interval_type: DateTimeIntervalType,
    /// The minor interval (C# `MinorIntervalType`, default Auto: the interval type's own minor
    /// ticks). See the module notes for the difference from .NET.
    pub minor_interval_type: DateTimeIntervalType,
    /// The rule of week 1 for `ww` labels (C# `CalendarWeekRule`, default FirstFourDayWeek).
    pub calendar_week_rule: CalendarWeekRule,
    /// The first day of a week: week ticks and week numbers (C# `FirstDayOfWeek`, default
    /// Monday).
    pub first_day_of_week: Weekday,
    /// The precision a day number is rounded to before it is written (C# `DateTimePrecision`,
    /// default [`DateTimeAxis::DEFAULT_PRECISION`], 1 ms; zero for none).
    pub date_time_precision: Duration,
    /// The offset the labels are written at; None for UTC (C# `TimeZone`, a `TimeZoneInfo` -
    /// here a fixed offset, see the module notes).
    pub time_zone: Option<UtcOffset>,
    /// What the axis computed.
    pub computed: DateTimeAxisComputed,
}

impl Default for DateTimeAxis {
    fn default() -> DateTimeAxis {
        DateTimeAxis {
            axis: AxisCommon::at(AxisPosition::Bottom),
            interval_type: DateTimeIntervalType::Auto,
            minor_interval_type: DateTimeIntervalType::Auto,
            calendar_week_rule: CalendarWeekRule::FirstFourDayWeek,
            first_day_of_week: Weekday::Monday,
            date_time_precision: DateTimeAxis::DEFAULT_PRECISION,
            time_zone: None,
            computed: DateTimeAxisComputed::default(),
        }
    }
}

impl DateTimeAxis {
    /// The default precision of a day number written as a date (C#
    /// `DateTimeAxis.DefaultPrecision`): one millisecond.
    pub const DEFAULT_PRECISION: Duration = utilities::DEFAULT_DATE_TIME_PRECISION;

    /// A date axis at a position, everything else default.
    pub fn new(position: AxisPosition) -> DateTimeAxis {
        DateTimeAxis { axis: AxisCommon::at(position), ..Default::default() }
    }

    /// A date axis at a position with an interval type and a label format (empty for the type's
    /// default).
    pub fn with_interval(position: AxisPosition, interval_type: DateTimeIntervalType, string_format: &str) -> DateTimeAxis {
        let mut a = DateTimeAxis { interval_type, ..DateTimeAxis::new(position) };
        a.axis.string_format = string_format.to_string();
        a
    }

    /// The day number of a date and time (C# `DateTimeAxis.ToDouble(DateTime)`).
    pub fn to_double(value: PrimitiveDateTime) -> f64 {
        utilities::date_time_to_double(value)
    }

    /// The day number of a date and time with an offset, taken in UTC (the axis' values are UTC).
    pub fn to_double_utc(value: OffsetDateTime) -> f64 {
        let utc = value.to_offset(UtcOffset::UTC);
        utilities::date_time_to_double(PrimitiveDateTime::new(utc.date(), utc.time()))
    }

    /// The date and time of a day number, rounded to `precision` (C# `DateTimeAxis.ToDateTime(
    /// value, precision)`); None for a value that is not a number or lies outside the dates
    /// `time` holds (C# returns `DateTime.MinValue` there; C# throws for a zero precision, which
    /// rounds nothing here).
    pub fn to_date_time(value: f64, precision: Duration) -> Option<PrimitiveDateTime> {
        utilities::double_to_date_time(value, precision)
    }

    /// The date and time (UTC) of a day number at the axis' precision (C#
    /// `ConvertToDateTime(value)`).
    pub fn convert_to_date_time(&self, value: f64) -> Option<PrimitiveDateTime> {
        Self::to_date_time(value, self.date_time_precision)
    }

    /// The date and time of a day number at the axis' precision and in its time zone - what a
    /// label shows (C# `GetValue(x)`).
    pub fn get_value(&self, value: f64) -> Option<PrimitiveDateTime> {
        let t = self.convert_to_date_time(value)?;
        match self.time_zone {
            Some(o) => {
                let local = t.assume_offset(UtcOffset::UTC).checked_to_offset(o)?;
                Some(PrimitiveDateTime::new(local.date(), local.time()))
            }
            None => Some(t),
        }
    }

    /// A data point at a date and a value (C# `CreateDataPoint(DateTime, double)`).
    pub fn create_data_point(x: PrimitiveDateTime, y: f64) -> DataPoint {
        DataPoint::new(Self::to_double(x), y)
    }

    /// A data point at two dates (C# `CreateDataPoint(DateTime, DateTime)`).
    pub fn create_data_point_dates(x: PrimitiveDateTime, y: PrimitiveDateTime) -> DataPoint {
        DataPoint::new(Self::to_double(x), Self::to_double(y))
    }

    /// A data point at a value and a date (C# `CreateDataPoint(double, DateTime)`).
    pub fn create_data_point_value_date(x: f64, y: PrimitiveDateTime) -> DataPoint {
        DataPoint::new(x, Self::to_double(y))
    }

    /// The interval type the axis uses after layout (Auto resolved to the one it chose).
    pub fn actual_interval_type(&self) -> DateTimeIntervalType {
        self.computed.actual_interval_type
    }

    /// The minor interval type the axis uses after layout.
    pub fn actual_minor_interval_type(&self) -> DateTimeIntervalType {
        self.computed.actual_minor_interval_type
    }

    /// The label of a value with a .NET date format (`ww` / `w` are the week number).
    pub fn format_date(&self, value: f64, format: &str) -> Result<String, PlotterError> {
        if format.contains('{') || format.contains('}') {
            return Err(PlotterError::new(format!("the date format \"{format}\" cannot be used on a date axis: braces are not allowed in its string_format")));
        }
        let Some(t) = self.convert_to_date_time(value) else { return Ok(String::new()) };
        let mut parts = DateParts::from_primitive(t, DateZone::Utc);
        if let Some(o) = self.time_zone {
            if let Some(local) = t.assume_offset(UtcOffset::UTC).checked_to_offset(o) {
                parts = DateParts::from_primitive(PrimitiveDateTime::new(local.date(), local.time()), DateZone::Offset(o));
            }
        }
        parts.week = Some(utilities::week_of_year(parts.date, self.calendar_week_rule, self.first_day_of_week));
        let format = if format.is_empty() { "d" } else { format };
        utilities::format_parts(&parts, format)
    }

    /// The interval type of an Auto axis' time step (days).
    fn type_of_time_step(step_days: f64) -> DateTimeIntervalType {
        let seconds = step_days * 86400.0;
        if seconds < 1.0 - 1e-9 {
            DateTimeIntervalType::Milliseconds
        } else if seconds < 60.0 - 1e-6 {
            DateTimeIntervalType::Seconds
        } else if seconds < 86400.0 - 1e-3 {
            DateTimeIntervalType::Minutes
        } else {
            DateTimeIntervalType::Days
        }
    }

    /// The step (in the type's unit) and the actual type for the current range and length.
    fn choose(&self) -> (DateTimeIntervalType, f64) {
        let c = &self.axis;
        let range = (c.computed.actual_maximum - c.computed.actual_minimum).abs();
        let max_i = dti::max_intervals(c);
        let min_count = c.minimum_major_interval_count;
        match self.interval_type {
            DateTimeIntervalType::Auto => {
                if range > DAYS_PER_YEAR {
                    return (DateTimeIntervalType::Years, dti::nice_step(c, range / DAYS_PER_YEAR));
                }
                let s = dti::time_step_days(range, max_i, min_count);
                if s >= DAYS_PER_MONTH {
                    (DateTimeIntervalType::Months, dti::nice_step(c, range / DAYS_PER_MONTH))
                } else {
                    (Self::type_of_time_step(s), s)
                }
            }
            DateTimeIntervalType::Weeks => (DateTimeIntervalType::Weeks, 7.0),
            DateTimeIntervalType::Months => (DateTimeIntervalType::Months, dti::nice_step(c, range / DAYS_PER_MONTH)),
            DateTimeIntervalType::Years => (DateTimeIntervalType::Years, dti::nice_step(c, range / DAYS_PER_YEAR)),
            t => (t, dti::time_step_days(range, max_i, min_count)),
        }
    }

    /// Calendar ticks (months or years) from the month / year of `lo`, every `every` units,
    /// within [lo, hi].
    fn calendar_ticks(lo: f64, hi: f64, years: bool, every: i64, out: &mut Vec<f64>) {
        out.clear();
        let Some(t) = Self::to_date_time(lo, Duration::ZERO) else { return };
        let (mut y, mut m) = (t.year() as i64, t.month() as u8 as i64);
        if years {
            m = 1;
        }
        let every = every.max(1);
        let tol = (hi - lo).abs() * 1e-12;
        for _ in 0..MAX_TICKS * 64 {
            let Ok(month) = Month::try_from(m as u8) else { break };
            let Ok(d) = Date::from_calendar_date(y as i32, month, 1) else { break };
            let v = Self::to_double(PrimitiveDateTime::new(d, Time::MIDNIGHT));
            if v > hi + tol || out.len() >= MAX_TICKS {
                break;
            }
            if v >= lo - tol {
                out.push(v);
            }
            if years {
                y += every;
            } else {
                m += every;
                y += (m - 1) / 12;
                m = (m - 1) % 12 + 1;
            }
        }
    }

    /// Week ticks: on the first day of the week at the time of day of `lo`, every 7 days.
    fn week_ticks(&self, lo: f64, hi: f64, out: &mut Vec<f64>) {
        out.clear();
        let Some(t) = Self::to_date_time(lo, Duration::ZERO) else { return };
        let wanted = self.first_day_of_week.number_days_from_monday() as i64;
        let have = t.weekday().number_days_from_monday() as i64;
        let mut v = lo + ((7 + wanted - have) % 7) as f64;
        while v <= hi + 1e-9 && out.len() < MAX_TICKS {
            out.push(v);
            v += 7.0;
        }
    }

    /// Minor ticks every `every` units of a minor interval type, in [lo, hi].
    fn minor_by_type(&self, t: DateTimeIntervalType, every: f64, lo: f64, hi: f64, out: &mut Vec<f64>) {
        match t {
            DateTimeIntervalType::Months | DateTimeIntervalType::Years => Self::calendar_ticks(lo, hi, t == DateTimeIntervalType::Years, every.round() as i64, out),
            DateTimeIntervalType::Weeks => {
                let mut w = Vec::new();
                self.week_ticks(lo.floor(), hi, &mut w);
                out.clear();
                let stride = (every.round() as usize).max(1);
                out.extend(w.iter().step_by(stride).filter(|v| **v >= lo - 1e-9));
            }
            _ => {
                let unit = match t {
                    DateTimeIntervalType::Milliseconds => 0.001,
                    DateTimeIntervalType::Seconds => 1.0,
                    DateTimeIntervalType::Minutes => 60.0,
                    DateTimeIntervalType::Hours => 3600.0,
                    _ => 86400.0,
                } / 86400.0;
                if axis_ticks::fill_tick_values(lo, hi, unit * every.max(1e-12), MAX_TICKS, out).is_err() {
                    out.clear();
                }
            }
        }
    }
}

impl Deref for DateTimeAxis {
    type Target = AxisCommon;
    fn deref(&self) -> &AxisCommon {
        &self.axis
    }
}

impl DerefMut for DateTimeAxis {
    fn deref_mut(&mut self) -> &mut AxisCommon {
        &mut self.axis
    }
}

impl Axis for DateTimeAxis {
    fn common(&self) -> &AxisCommon {
        &self.axis
    }
    fn common_mut(&mut self) -> &mut AxisCommon {
        &mut self.axis
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }

    /// The base linear transform (see [`Axis::linear_transform`]): a date / time axis transforms,
    /// places and checks its values exactly as a linear axis does (only its steps and labels are
    /// its own), so large series on it take the fast path.
    fn linear_transform(&self) -> Option<(f64, f64)> {
        Some((self.axis.scale(), self.axis.offset()))
    }

    fn update_intervals(&mut self, _plot_area: PlotterRect) {
        if self.axis.major_step > 0.0 || self.interval_type == DateTimeIntervalType::Manual {
            let c = &self.axis;
            let calculated = if c.major_step > 0.0 { c.major_step } else { self.calculate_actual_interval(c.computed.screen_length, c.interval_length) };
            axis_ticks::apply_intervals(&mut self.axis, calculated, "");
            self.computed.actual_interval_type = DateTimeIntervalType::Manual;
            self.computed.actual_minor_interval_type = DateTimeIntervalType::Manual;
            return;
        }
        let (t, step) = self.choose();
        let minor = if self.axis.minor_step > 0.0 {
            self.axis.minor_step
        } else {
            match t {
                DateTimeIntervalType::Weeks => 1.0,
                DateTimeIntervalType::Months | DateTimeIntervalType::Years => AxisUtilities::calculate_minor_interval(step),
                _ => step,
            }
        };
        self.computed.actual_interval_type = t;
        self.computed.actual_minor_interval_type = if self.minor_interval_type == DateTimeIntervalType::Auto { t } else { self.minor_interval_type };
        let format = if self.axis.string_format.is_empty() { t.default_string_format().to_string() } else { self.axis.string_format.clone() };
        let c = &mut self.axis;
        c.computed.calculated_major_step = step;
        c.set_actual_steps(step, minor);
        c.set_actual_string_format(format);
        c.computed.actual_title = c.compute_actual_title();
    }

    /// The date (in the axis' time zone) for the tracker's text, so `{2:yyyy-MM-dd}` formats it;
    /// an empty text for a value outside the dates `time` holds.
    fn get_value(&self, x: f64) -> Box<dyn utilities::FormatArgument> {
        match DateTimeAxis::get_value(self, x) {
            Some(t) => Box::new(t),
            None => Box::new(String::new()),
        }
    }

    fn format_value(&self, x: f64) -> String {
        let c = &self.axis;
        if let Some(f) = &c.label_formatter {
            return f(x);
        }
        let format = if c.computed.actual_string_format.is_empty() { c.string_format.as_str() } else { c.computed.actual_string_format.as_str() };
        self.format_date(x, format).unwrap_or_else(|_| self.format_date(x, "").unwrap_or_default())
    }

    fn check_string_format(&self) -> Result<(), PlotterError> {
        let c = &self.axis;
        if c.string_format.is_empty() || c.label_formatter.is_some() {
            return Ok(());
        }
        self.format_date(46023.5, &c.string_format).map(|_| ())
    }

    fn get_tick_values(&self, major_labels: &mut Vec<f64>, major_ticks: &mut Vec<f64>, minor_ticks: &mut Vec<f64>) {
        let c = &self.axis;
        let t = self.computed.actual_interval_type;
        let (lo, hi) = (c.computed.clip_minimum.min(c.computed.clip_maximum), c.computed.clip_minimum.max(c.computed.clip_maximum));
        let (major, minor) = (c.computed.actual_major_step, c.computed.actual_minor_step);
        match t {
            DateTimeIntervalType::Months | DateTimeIntervalType::Years => Self::calendar_ticks(lo, hi, t == DateTimeIntervalType::Years, major.round() as i64, major_ticks),
            DateTimeIntervalType::Weeks => self.week_ticks(lo, hi, major_ticks),
            _ => {
                if axis_ticks::fill_tick_values(lo, hi, major, MAX_TICKS, major_ticks).is_err() {
                    major_ticks.clear();
                }
            }
        }
        major_labels.clear();
        major_labels.extend_from_slice(major_ticks);
        let minor_type = self.computed.actual_minor_interval_type;
        if minor_type != t && self.minor_interval_type != DateTimeIntervalType::Auto {
            let every = if c.minor_step > 0.0 { c.minor_step } else { 1.0 };
            self.minor_by_type(minor_type, every, lo, hi, minor_ticks);
        } else {
            match t {
                DateTimeIntervalType::Months | DateTimeIntervalType::Years => {
                    if minor.round() >= 1.0 {
                        Self::calendar_ticks(lo, hi, t == DateTimeIntervalType::Years, minor.round() as i64, minor_ticks);
                    } else {
                        Self::calendar_ticks(lo, hi, t == DateTimeIntervalType::Years, 1, minor_ticks);
                    }
                }
                DateTimeIntervalType::Weeks => {
                    if axis_ticks::fill_tick_values(lo, hi, minor.max(1.0), MAX_TICKS, minor_ticks).is_err() {
                        minor_ticks.clear();
                    }
                }
                _ => {
                    if axis_ticks::fill_tick_values(lo, hi, minor, MAX_TICKS, minor_ticks).is_err() {
                        minor_ticks.clear();
                    }
                }
            }
        }
        axis_ticks::filter_minor(major_ticks, minor_ticks);
    }
}
