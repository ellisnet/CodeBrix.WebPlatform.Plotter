//! The bar family (C# `BarSeriesBase<T>`, `BarSeries`, the bar layout manager): bars and columns
//! on a [`CategoryAxis`](crate::axes::CategoryAxis), side by side or stacked, with labels.
//!
//! THERE IS NO `ColumnSeries`: one transposable [`BarSeries`] draws both; the AXIS POSITIONS
//! decide. The series' x axis is always its VALUE axis and its y axis its CATEGORY axis: put the
//! category axis on the Left (and the value axis at the Bottom) for horizontal bars - the default
//! axes - or at the Bottom (value axis on the Left, named by `x_axis_key`, the categories by
//! `y_axis_key`) for vertical columns.
//!
//! The rest of the family: [`ErrorBarSeries`], [`IntervalBarSeries`]
//! and [`TornadoBarSeries`] implement [`BarLayoutParticipant`] and are laid out and stacked by the
//! same manager; [`RectangleBarSeries`] draws rectangles in data space and is not category-based.

mod bar_family;
mod bar_layout;
mod bar_series;
mod bar_series_render;
mod error_bar_series;
mod interval_bar_series;
mod rectangle_bar_series;
mod tornado_bar_series;

pub use bar_layout::{BarItemRequest, BarLayout, BarLayoutParticipant, BarPlacement, BarStacking};
pub(crate) use bar_family::{bar_label_may_show, legend_square, selected_fill};
pub(crate) use bar_layout::update_bar_layouts;
pub use bar_series::{BarItem, BarSeries, BarSeriesComputed, LabelPlacement, BAR_SERIES_DEFAULT_TRACKER_FORMAT_STRING};
pub use error_bar_series::{ErrorBarItem, ErrorBarSeries, ErrorBarSeriesComputed, ERROR_BAR_SERIES_DEFAULT_TRACKER_FORMAT_STRING};
pub use interval_bar_series::{IntervalBarItem, IntervalBarSeries, IntervalBarSeriesComputed, INTERVAL_BAR_SERIES_DEFAULT_TRACKER_FORMAT_STRING};
pub use rectangle_bar_series::{RectangleBarItem, RectangleBarSeries, RectangleBarSeriesComputed, RECTANGLE_BAR_SERIES_DEFAULT_TRACKER_FORMAT_STRING};
pub use tornado_bar_series::{TornadoBarItem, TornadoBarSeries, TornadoBarSeriesComputed, TORNADO_BAR_SERIES_DEFAULT_TRACKER_FORMAT_STRING, TORNADO_DEFAULT_MAXIMUM_FILL, TORNADO_DEFAULT_MINIMUM_FILL};

#[cfg(test)]
mod tests;
#[cfg(test)]
pub(crate) mod tests_observed;
#[cfg(test)]
mod tests_observed_draws;
#[cfg(test)]
pub(crate) mod tests_bar_family;
#[cfg(test)]
pub(crate) mod tests_catalogue_bar_family;
#[cfg(test)]
mod tests_observed_bar_family_data;
