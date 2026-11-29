//! Colours, palettes, pens, line styles and pictures (C# folders `Graphics` / `Foundation`,
//! namespace `CodeBrix.Plotter`). Everything here is re-exported at the crate root.

mod line_style;
mod plotter_color;
mod plotter_colors;
mod plotter_image;
mod plotter_palette;

pub use line_style::{LineJoin, LineStyle, MarkerType, PlotterPen};
pub use plotter_color::PlotterColor;
pub use plotter_colors::PlotterColors;
pub use plotter_image::PlotterImage;
pub use plotter_palette::{PlotterPalette, PlotterPalettes};

#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_palettes;
