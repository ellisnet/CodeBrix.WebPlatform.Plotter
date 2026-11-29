//! Formatting and conversion helpers (C# `StringHelper` and the culture-dependent formatting the
//! C# library leaves to .NET): the .NET number format translator, the composite format
//! formatter for tracker and label strings, the .NET date and time-span format translators
//! ([`format_date_time`], [`format_time_span`]; dates and durations are [`FormatArgument`]s, so
//! `format_composite("{0:yyyy-MM-dd}", &[&date])` works), and the date and duration conversions
//! of the date and time-span axes; the [`ValueGrid`] of the grid series and the contour tracer
//! ([`calculate_contour_lines`], [`automatic_contour_levels`], [`Conrec`]).

mod composite_format;
mod contour;
mod date_format;
mod date_time;
mod fraction_helper;
mod helpers;
mod number_format;
mod number_format_custom;
mod time_span_format;
mod value_grid;

pub use composite_format::{format_composite, FormatArgument};
pub use contour::{automatic_contour_levels, calculate_contour_lines, Conrec, ContourLine};
#[cfg(test)]
use contour::tidy;
pub use date_format::{format_date_time, format_offset_date_time, week_of_year, CalendarWeekRule};
pub(crate) use date_format::{format_parts, DateParts, DateZone};
pub use date_time::{date_time_to_double, double_to_date_time, double_to_time_span, time_span_to_double, DEFAULT_DATE_TIME_PRECISION};
pub use fraction_helper::FractionHelper;
pub use helpers::{ArrayBuilder, ArrayExtensions, Helpers, ScreenPointHelper, StringHelper};
pub use number_format::format_number;
pub use time_span_format::format_time_span;
pub(crate) use time_span_format::format_ticks;
pub use value_grid::ValueGrid;

#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_contour;
#[cfg(test)]
mod tests_date_format;
#[cfg(test)]
mod tests_helpers;
