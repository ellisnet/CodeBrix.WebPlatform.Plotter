//! The grid and field series (C# `HeatMapSeries`, `ContourSeries`, `RectangleSeries`,
//! `VectorSeries`): values on a grid or at places, coloured through a colour axis
//! ([`crate::axes::ColorAxis`]) or traced as contour lines. The grids are
//! [`ValueGrid`](crate::utilities::ValueGrid)s; the contour tracer is
//! [`crate::utilities::calculate_contour_lines`].

mod contour_series;
mod grid_common;
mod heat_map_series;
mod rectangle_series;
mod vector_series;

pub use contour_series::{ContourSeries, ContourSeriesComputed, CONTOUR_SERIES_DEFAULT_TRACKER_FORMAT_STRING};
pub use grid_common::DEFAULT_COLOR_AXIS_TITLE;
pub use heat_map_series::{HeatMapCoordinateDefinition, HeatMapRenderMethod, HeatMapSeries, HeatMapSeriesComputed, HEAT_MAP_SERIES_DEFAULT_TRACKER_FORMAT_STRING};
pub use rectangle_series::{RectangleItem, RectangleSeries, RectangleSeriesComputed, RECTANGLE_SERIES_DEFAULT_TRACKER_FORMAT_STRING};
pub use vector_series::{VectorItem, VectorSeries, VectorSeriesComputed, VECTOR_SERIES_DEFAULT_TRACKER_FORMAT_STRING};

#[cfg(test)]
pub(crate) mod tests_catalogue;
#[cfg(test)]
mod tests_grid;
#[cfg(test)]
mod tests_observed;
#[cfg(test)]
mod tests_observed_data;
#[cfg(test)]
mod tests_palette_data;
