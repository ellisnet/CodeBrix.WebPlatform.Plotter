//! The statistical and distribution series (C# `BoxPlotSeries`, `HistogramSeries` with the
//! binning helpers `HistogramHelpers` / `BinningOptions`, and `ScatterErrorSeries`): box plots,
//! histograms and scatter points with error bars. None of them is category-based; they are XY
//! series on any two axes (transposed when the x axis is vertical).

mod box_plot_render;
mod box_plot_series;
mod histogram_helpers;
mod histogram_series;
mod scatter_error_series;

pub use box_plot_series::{BoxPlotItem, BoxPlotSeries, BoxPlotSeriesComputed, BOX_PLOT_SERIES_DEFAULT_OUTLIER_TRACKER_FORMAT_STRING, BOX_PLOT_SERIES_DEFAULT_TRACKER_FORMAT_STRING};
pub use histogram_helpers::{BinningExtremeValueMode, BinningIntervalType, BinningOptions, BinningOutlierMode, HistogramHelpers};
pub use histogram_series::{HistogramColorMapping, HistogramItem, HistogramSeries, HistogramSeriesComputed, HISTOGRAM_SERIES_DEFAULT_TRACKER_FORMAT_STRING};
pub use scatter_error_series::{ScatterErrorPoint, ScatterErrorSeries, ScatterErrorSeriesComputed};

#[cfg(test)]
pub(crate) mod tests_catalogue_statistical;
#[cfg(test)]
mod tests_observed_statistical_data;
#[cfg(test)]
mod tests_statistical;
