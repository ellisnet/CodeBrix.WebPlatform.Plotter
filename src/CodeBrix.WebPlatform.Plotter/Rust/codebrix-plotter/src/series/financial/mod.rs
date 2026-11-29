//! The financial series (C# `HighLowSeries`, `CandleStickSeries`, `VolumeSeries` and their
//! items): price bars and volume bars over an x that is usually a time (a
//! [`DateTimeAxis`](crate::axes::DateTimeAxis); any x axis works). Observed in
//! the .NET library (the observation program).
//!
//! What they share: an item with a NaN x is skipped; for items sorted by x, drawing culls to the
//! bars that can reach the visible x range by binary search (C# `FindWindowStartIndex`, here
//! [`find_window_start_index`](super::find_window_start_index), also behind `find_by_x`), so a
//! long history pans cheaply; candles and volume bars without a width of their own take 0.8 of
//! the smallest x step.

mod candle_stick_series;
mod common;
mod high_low_series;
mod items;
mod volume_series;

pub use candle_stick_series::{CandleStickSeries, CandleStickSeriesComputed};
pub use high_low_series::{HighLowSeries, HighLowSeriesComputed, HIGH_LOW_SERIES_DEFAULT_TRACKER_FORMAT_STRING};
pub use items::{HighLowItem, OhlcvItem};
pub use volume_series::{VolumeSeries, VolumeSeriesComputed, VolumeStyle, VOLUME_SERIES_DEFAULT_TRACKER_FORMAT_STRING};

#[cfg(test)]
mod tests_financial;
#[cfg(test)]
mod tests_financial_catalogue;
#[cfg(test)]
mod tests_observed_financial;
#[cfg(test)]
mod tests_observed_financial_trackers;
