//! `TimeSpanAxis`: an axis over durations (C# `TimeSpanAxis`).
//!
//! A duration is plotted as its SECONDS ([`TimeSpanAxis::to_double`]). The range, transform, pan
//! and zoom are a linear axis'; the steps come from the time-span list (1 s .. 4 h, then
//! doubling - `date_time_intervals`), the minor step is the linear one of the step, and the
//! labels are .NET time-span formats: without a `string_format` the constant format `c`
//! (`[-][d.]hh:mm:ss[.fffffff]`, "00:01:30"), else the custom format, in which the axis itself
//! makes `:` and `.` literal (so `h:mm` and `mm:ss.fff` work as written). As in .NET a custom
//! format writes no sign.
//!
//! DIFFERENCES from .NET: a `.` in the label format is literal here (in .NET it fails), and a
//! `:` already escaped (`hh\:mm`) works too (in .NET it fails).

use std::any::Any;
use std::ops::{Deref, DerefMut};

use time::Duration;

use super::date_time_intervals as dti;
use super::{axis_ticks, Axis, AxisCommon, AxisPosition};
use crate::utilities;
use crate::{PlotterError, PlotterRect};

/// An axis over durations in seconds (C# `TimeSpanAxis`).
///
/// ```
/// use codebrix_plotter::axes::{AxisPosition, LinearAxis, TimeSpanAxis};
/// use codebrix_plotter::rendering::RecordingRenderContext;
/// use codebrix_plotter::series::LineSeries;
/// use codebrix_plotter::{DataPoint, PlotModel, PlotterRect};
///
/// let mut model = PlotModel::new();
/// model.axes.push(TimeSpanAxis::new(AxisPosition::Bottom));
/// model.axes.push(LinearAxis::new(AxisPosition::Left));
/// model.series.push(LineSeries::from_points((0..=90).map(|i| DataPoint::new(i as f64, (i as f64 / 4.0).cos()))));
/// model.update(true);
/// let mut rc = RecordingRenderContext::new();
/// model.render(&mut rc, PlotterRect::new(0.0, 0.0, 600.0, 400.0));
/// assert!(rc.texts().contains(&"00:01:30"));
/// ```
#[derive(Clone, Debug, Default)]
pub struct TimeSpanAxis {
    /// The members every axis has (default position Left, as C#'s).
    pub axis: AxisCommon,
}

impl TimeSpanAxis {
    /// A time-span axis at a position, everything else default.
    pub fn new(position: AxisPosition) -> TimeSpanAxis {
        TimeSpanAxis { axis: AxisCommon::at(position) }
    }

    /// The seconds of a duration (C# `TimeSpanAxis.ToDouble(TimeSpan)`).
    pub fn to_double(value: Duration) -> f64 {
        utilities::time_span_to_double(value)
    }

    /// The duration of a number of seconds (C# `TimeSpanAxis.ToTimeSpan(double)`); None for a
    /// value that is not a finite number.
    pub fn to_time_span(value: f64) -> Option<Duration> {
        utilities::double_to_time_span(value)
    }

    /// The duration a value stands for (C# `GetValue(x)`).
    pub fn get_value(&self, value: f64) -> Option<Duration> {
        Self::to_time_span(value)
    }

    /// The label of a value (seconds) with a .NET time-span format, `:` and `.` made literal
    /// (empty format: `c`).
    pub fn format_span(value: f64, format: &str) -> Result<String, PlotterError> {
        if !value.is_finite() || value.abs() > 9.2e11 {
            return Ok(String::new());
        }
        let ticks = (value * 1e7).round() as i64;
        utilities::format_ticks(ticks, &escape_separators(format))
    }
}

/// Escapes the unquoted, unescaped `:` and `.` of a time-span format.
fn escape_separators(format: &str) -> String {
    let mut out = String::with_capacity(format.len() + 4);
    let mut quote: Option<char> = None;
    let mut escaped = false;
    for c in format.chars() {
        if escaped {
            out.push(c);
            escaped = false;
            continue;
        }
        match (quote, c) {
            (_, '\\') => {
                escaped = true;
                out.push(c);
            }
            (None, '\'' | '"') => {
                quote = Some(c);
                out.push(c);
            }
            (Some(q), _) if c == q => {
                quote = None;
                out.push(c);
            }
            (None, ':' | '.') => {
                out.push('\\');
                out.push(c);
            }
            _ => out.push(c),
        }
    }
    out
}

impl Deref for TimeSpanAxis {
    type Target = AxisCommon;
    fn deref(&self) -> &AxisCommon {
        &self.axis
    }
}

impl DerefMut for TimeSpanAxis {
    fn deref_mut(&mut self) -> &mut AxisCommon {
        &mut self.axis
    }
}

impl Axis for TimeSpanAxis {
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

    /// The base linear transform (see [`Axis::linear_transform`]): a time-span axis transforms,
    /// places and checks its values exactly as a linear axis does (only its steps and labels are
    /// its own), so large series on it take the fast path.
    fn linear_transform(&self) -> Option<(f64, f64)> {
        Some((self.axis.scale(), self.axis.offset()))
    }

    /// The step from the time-span list (an explicit `major_step` wins).
    fn calculate_actual_interval(&self, _available_size: f64, _max_interval_size: f64) -> f64 {
        let c = &self.axis;
        let range = (c.computed.actual_maximum - c.computed.actual_minimum).abs();
        dti::time_span_step_seconds(range, dti::max_intervals(c), c.minimum_major_interval_count)
    }

    fn update_intervals(&mut self, _plot_area: PlotterRect) {
        let c = &self.axis;
        let calculated = if c.major_step > 0.0 { c.major_step } else { self.calculate_actual_interval(c.computed.screen_length, c.interval_length) };
        axis_ticks::apply_intervals(&mut self.axis, calculated, "");
    }

    /// The duration for the tracker's text, so `{2:hh\\:mm}` formats it; an empty text for a
    /// value that is not a finite number.
    fn get_value(&self, x: f64) -> Box<dyn utilities::FormatArgument> {
        match TimeSpanAxis::get_value(self, x) {
            Some(d) => Box::new(d),
            None => Box::new(String::new()),
        }
    }

    fn format_value(&self, x: f64) -> String {
        let c = &self.axis;
        if let Some(f) = &c.label_formatter {
            return f(x);
        }
        let format = if c.computed.actual_string_format.is_empty() { c.string_format.as_str() } else { c.computed.actual_string_format.as_str() };
        Self::format_span(x, format).unwrap_or_else(|_| Self::format_span(x, "").unwrap_or_default())
    }

    fn check_string_format(&self) -> Result<(), PlotterError> {
        let c = &self.axis;
        if c.string_format.is_empty() || c.label_formatter.is_some() {
            return Ok(());
        }
        Self::format_span(3661.25, &c.string_format).map(|_| ())
    }
}
