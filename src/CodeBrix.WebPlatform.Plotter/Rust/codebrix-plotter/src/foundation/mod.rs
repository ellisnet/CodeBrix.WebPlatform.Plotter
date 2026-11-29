//! The value types of the crate root (C# folder `Foundation`, namespace `CodeBrix.Plotter`):
//! points, vectors, rectangles, sizes, thicknesses, lengths, ranges and the small enumerations.
//! Everything here is re-exported at the crate root.

mod data_point;
mod enums;
mod plotter_rect;
mod plotter_size;
mod screen_point;

pub use data_point::{DataPoint, DataVector};
pub use enums::{
    CursorType, DataRange, EdgeRenderingMode, FontWeights, HorizontalAlignment, PlotLength, PlotLengthUnit, PlotType, SelectionMode,
    TitleHorizontalAlignment, VerticalAlignment,
};
pub use plotter_rect::PlotterRect;
pub use plotter_size::{PlotterSize, PlotterThickness};
pub use screen_point::{ScreenPoint, ScreenVector};

/// True when `v` is a number greater than zero (false for NaN): the guard the crate uses wherever
/// C# would accept "anything but a positive number" as invalid.
pub(crate) fn is_positive(v: f64) -> bool {
    v > 0.0
}

/// True when `a` is greater than `b` (false when either is NaN).
pub(crate) fn is_greater(a: f64, b: f64) -> bool {
    a > b
}

#[cfg(test)]
mod tests;
