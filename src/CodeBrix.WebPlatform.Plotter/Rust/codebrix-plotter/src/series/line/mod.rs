//! The rest of the line family (C# `TwoColorLineSeries`, `TwoColorAreaSeries`,
//! `ThreeColorLineSeries`, `ExtrapolationLineSeries`, `StairStepSeries`, `StemSeries`,
//! `FunctionSeries` - all `LineSeries` or `AreaSeries` in .NET - and `LinearBarSeries`).
//!
//! C# inheritance becomes composition here: each of the line-derived series HOLDS a
//! [`LineSeries`](super::LineSeries) as its `line` field (the two-colour area an
//! [`AreaSeries`](super::AreaSeries) as `area`) and dereferences to it, so every line member
//! reads and writes as in C#: `s.points`, `s.color`, `s.marker_type`, and `s.title` through the
//! line's own dereference. The drawing reuses the line's machinery (culling, broken lines,
//! markers, smoothing, decimator, labels, tracker); only what the .NET type changes is new.
//! Observed in the .NET library (the observation program).

mod bands;
mod extrapolation_line_series;
mod function_series;
mod linear_bar_series;
mod stair_step_series;
mod stem_series;
mod support;
mod three_color_line_series;
mod two_color_area_series;
mod two_color_line_series;

pub use extrapolation_line_series::{ExtrapolationLineSeries, ExtrapolationLineSeriesComputed};
pub use function_series::{FunctionDefinition, FunctionRef, FunctionSeries};
pub use linear_bar_series::{LinearBarSeries, LinearBarSeriesComputed};
pub use stair_step_series::{StairStepSeries, StairStepSeriesComputed};
pub use stem_series::{StemSeries, StemSeriesComputed};
pub use three_color_line_series::{ThreeColorLineSeries, ThreeColorLineSeriesComputed};
pub use two_color_area_series::{TwoColorAreaSeries, TwoColorAreaSeriesComputed};
pub use two_color_line_series::{TwoColorLineSeries, TwoColorLineSeriesComputed};

#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_catalogue;
#[cfg(test)]
mod tests_observed;
#[cfg(test)]
mod tests_observed_data;
