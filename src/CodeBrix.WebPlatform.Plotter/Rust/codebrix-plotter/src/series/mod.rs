//! Series (C# namespace `CodeBrix.Plotter.Series`): the [`Series`] trait every series type
//! implements, the shared [`SeriesCommon`] members, the update helpers ([`AxisRangeSink`],
//! [`DefaultValueCycle`]); the point series [`LineSeries`], [`AreaSeries`] and [`ScatterSeries`]
//! with what they share: smoothing ([`InterpolationAlgorithms`]), the [`Decimator`], the window
//! search for culling ([`find_window_start_index`]); the bar family (bars, error, interval,
//! tornado and rectangle bars) and the pie; the statistical series ([`BoxPlotSeries`],
//! [`HistogramSeries`] with [`HistogramHelpers`], [`ScatterErrorSeries`]).
//!
//! A SERIES OF YOUR OWN implements [`Series`] over a [`SeriesCommon`] (C#'s custom-series
//! examples subclass `XYAxisSeries`); everything it needs is public:
//!
//! ```
//! use std::any::Any;
//! use codebrix_plotter::rendering::{DrawCall, RecordingRenderContext, RenderContext};
//! use codebrix_plotter::series::{DefaultValueCycle, Series, SeriesCommon};
//! use codebrix_plotter::{DataPoint, PlotContext, PlotModel, PlotterColor, PlotterColors, PlotterError, PlotterRect};
//!
//! /// A band between a lower and an upper value per x.
//! #[derive(Default)]
//! struct BandSeries {
//!     series: SeriesCommon,
//!     items: Vec<(f64, f64, f64)>, // x, low, high
//!     fill: PlotterColor,
//! }
//!
//! impl Series for BandSeries {
//!     fn common(&self) -> &SeriesCommon { &self.series }
//!     fn common_mut(&mut self) -> &mut SeriesCommon { &mut self.series }
//!     fn as_any(&self) -> &dyn Any { self }
//!     fn as_any_mut(&mut self) -> &mut dyn Any { self }
//!     fn update_max_min(&mut self) {
//!         let points: Vec<DataPoint> = self.items.iter().flat_map(|&(x, lo, hi)| [DataPoint::new(x, lo), DataPoint::new(x, hi)]).collect();
//!         self.series.set_data_extent_from_points(points.iter());
//!     }
//!     fn set_default_values(&mut self, cycle: &mut DefaultValueCycle<'_>) {
//!         if self.fill.is_undefined() { self.fill = cycle.next_color().change_opacity(0.5); }
//!     }
//!     fn render(&mut self, rc: &mut dyn RenderContext, ctx: &PlotContext<'_>) -> Result<(), PlotterError> {
//!         let c = self.common();
//!         let (Some(x), Some(y)) = (ctx.axis(c.x_axis_index()), ctx.axis(c.y_axis_index())) else { return Ok(()) };
//!         let mut outline: Vec<_> = self.items.iter().map(|&(px, lo, _)| x.transform_xy(px, lo, y)).collect();
//!         outline.extend(self.items.iter().rev().map(|&(px, _, hi)| x.transform_xy(px, hi, y)));
//!         rc.draw_polygon(&outline, self.fill, PlotterColors::UNDEFINED, 0.0, self.series.edge_rendering_mode, None, Default::default());
//!         Ok(())
//!     }
//! }
//!
//! let mut model = PlotModel::new();
//! model.series.push(BandSeries { items: vec![(0.0, 1.0, 2.0), (1.0, 1.5, 3.0), (2.0, 0.5, 2.5)], ..Default::default() });
//! model.update(true);
//! let mut rc = RecordingRenderContext::new();
//! model.render(&mut rc, PlotterRect::new(0.0, 0.0, 400.0, 300.0));
//! assert!(model.get_last_plot_error().is_none());
//! assert!(rc.calls.iter().any(|c| matches!(c, DrawCall::Polygon { points, .. } if points.len() == 6)));
//! assert_eq!(model.axes[1].common().actual_maximum(), 3.025); // the band's range reached its y axis
//! ```
//!
//! Each series type is a file, or a sub-folder for a family, implementing [`Series`] (the line,
//! bar, statistical and financial families in their folders). The grid and
//! field series ([`HeatMapSeries`], [`ContourSeries`], [`RectangleSeries`], [`VectorSeries`]) are in
//! the `grid` folder.

mod area_series;
mod bar;
mod decimator;
mod financial;
mod grid;
mod interpolation;
mod line;
mod line_drawing;
mod line_series;
mod line_series_render;
mod pie_series;
mod point_projector;
mod scatter_series;
mod series_base;
mod statistical;
pub mod tracking;

pub use area_series::{AreaSeries, AreaSeriesComputed};
pub use bar::{BarItem, BarItemRequest, BarLayout, BarLayoutParticipant, BarPlacement, BarSeries, BarSeriesComputed, BarStacking, LabelPlacement, BAR_SERIES_DEFAULT_TRACKER_FORMAT_STRING};
pub use bar::{ErrorBarItem, ErrorBarSeries, ErrorBarSeriesComputed, ERROR_BAR_SERIES_DEFAULT_TRACKER_FORMAT_STRING};
pub use bar::{IntervalBarItem, IntervalBarSeries, IntervalBarSeriesComputed, INTERVAL_BAR_SERIES_DEFAULT_TRACKER_FORMAT_STRING};
pub use bar::{RectangleBarItem, RectangleBarSeries, RectangleBarSeriesComputed, RECTANGLE_BAR_SERIES_DEFAULT_TRACKER_FORMAT_STRING};
pub use bar::{TornadoBarItem, TornadoBarSeries, TornadoBarSeriesComputed, TORNADO_BAR_SERIES_DEFAULT_TRACKER_FORMAT_STRING, TORNADO_DEFAULT_MAXIMUM_FILL, TORNADO_DEFAULT_MINIMUM_FILL};
pub use statistical::{BinningExtremeValueMode, BinningIntervalType, BinningOptions, BinningOutlierMode, HistogramHelpers};
pub use statistical::{BoxPlotItem, BoxPlotSeries, BoxPlotSeriesComputed, BOX_PLOT_SERIES_DEFAULT_OUTLIER_TRACKER_FORMAT_STRING, BOX_PLOT_SERIES_DEFAULT_TRACKER_FORMAT_STRING};
pub use statistical::{HistogramColorMapping, HistogramItem, HistogramSeries, HistogramSeriesComputed, HISTOGRAM_SERIES_DEFAULT_TRACKER_FORMAT_STRING};
pub use statistical::{ScatterErrorPoint, ScatterErrorSeries, ScatterErrorSeriesComputed};
pub(crate) use bar::update_bar_layouts;
pub use decimator::{Decimator, DecimatorFunction};
pub use financial::{CandleStickSeries, CandleStickSeriesComputed, HighLowItem, HighLowSeries, HighLowSeriesComputed, OhlcvItem, VolumeSeries, VolumeSeriesComputed, VolumeStyle, HIGH_LOW_SERIES_DEFAULT_TRACKER_FORMAT_STRING, VOLUME_SERIES_DEFAULT_TRACKER_FORMAT_STRING};
pub use grid::{ContourSeries, ContourSeriesComputed, HeatMapCoordinateDefinition, HeatMapRenderMethod, HeatMapSeries, HeatMapSeriesComputed, RectangleItem, RectangleSeries, RectangleSeriesComputed, VectorItem, VectorSeries, VectorSeriesComputed, CONTOUR_SERIES_DEFAULT_TRACKER_FORMAT_STRING, DEFAULT_COLOR_AXIS_TITLE, HEAT_MAP_SERIES_DEFAULT_TRACKER_FORMAT_STRING, RECTANGLE_SERIES_DEFAULT_TRACKER_FORMAT_STRING, VECTOR_SERIES_DEFAULT_TRACKER_FORMAT_STRING};
pub use interpolation::{CanonicalSpline, CatmullRomSpline, InterpolationAlgorithm, InterpolationAlgorithmRef, InterpolationAlgorithms};
pub use line::{ExtrapolationLineSeries, ExtrapolationLineSeriesComputed, FunctionDefinition, FunctionRef, FunctionSeries, LinearBarSeries, LinearBarSeriesComputed, StairStepSeries, StairStepSeriesComputed, StemSeries, StemSeriesComputed};
pub use line::{ThreeColorLineSeries, ThreeColorLineSeriesComputed, TwoColorAreaSeries, TwoColorAreaSeriesComputed, TwoColorLineSeries, TwoColorLineSeriesComputed};
pub use line_series::{LineLegendPosition, LineSeries, LineSeriesComputed};
pub use pie_series::{PieSeries, PieSeriesComputed, PieSlice, PieSliceComputed, PIE_SERIES_DEFAULT_TRACKER_FORMAT_STRING};
pub use scatter_series::{ScatterPoint, ScatterSeries, ScatterSeriesComputed};
pub use series_base::{AxisRangeSink, DefaultValueCycle, Series, SeriesCommon, SeriesComputed, DEFAULT_TRACKER_FORMAT_STRING};
pub use tracking::find_window_start_index;

#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_observed_pie_draws;
#[cfg(test)]
mod tests_pie;
#[cfg(test)]
mod tests_area;
#[cfg(test)]
mod tests_catalogue;
#[cfg(test)]
pub(crate) mod tests_format;
#[cfg(test)]
mod tests_line;
#[cfg(test)]
mod tests_large_data;
#[cfg(test)]
mod tests_observed_points;
#[cfg(test)]
mod tests_scatter;
#[cfg(test)]
mod tests_robustness;
#[cfg(test)]
mod tests_smoothing;
#[cfg(test)]
mod tests_sorted_search;
#[cfg(test)]
mod tests_bounded_work;
#[cfg(test)]
mod tests_tracker;
