//! The colour-axis seam (C# `IColorAxis`, `INumericColorAxis`, `ColorAxisExtensions`): what a
//! series that colours its items by value (scatter, heat map, rectangle and vector series) asks
//! of an axis, and how it finds one.
//!
//! THE SEAM: an axis that maps values to colours implements [`ColorAxis`] and answers
//! [`Axis::as_color_axis`] with `Some(self)` (the trait's default answers `None`). It also
//! answers [`Axis::is_xy_axis`] with `false` (it never becomes a model's default x or y axis), and
//! the model still lays it out beside the plot area at its `position` and draws it (the colour
//! bar), as .NET does: [`LinearColorAxis`](super::LinearColorAxis),
//! [`LogarithmicColorAxis`](super::LogarithmicColorAxis),
//! [`CategoryColorAxis`](super::CategoryColorAxis) and [`RangeColorAxis`](super::RangeColorAxis).
//! A series finds its colour axis with [`find_color_axis`]: by key, or - with an empty key - the
//! model's first colour axis (C# `PlotModel.DefaultColorAxis`).

use super::Axis;
use crate::model::ElementCollection;
use crate::PlotterColor;

/// An axis that maps values to colours (C# `IColorAxis`).
pub trait ColorAxis {
    /// The palette index of a value (C# `GetPaletteIndex`): for a numeric colour axis 1 to the
    /// palette's size for values inside the axis' range, 0 below it and size + 1 above it (only
    /// when the low / high colours are set; otherwise the ends clamp), `i32::MIN` for NaN.
    fn get_palette_index(&self, value: f64) -> i32;

    /// The colour of a palette index (C# `GetColor(int paletteIndex)`); an index outside the
    /// palette gives the invalid colour.
    fn get_color_by_index(&self, palette_index: i32) -> PlotterColor;

    /// The colour of a value (C# extension `ColorAxisExtensions.GetColor(axis, value)`).
    fn get_color(&self, value: f64) -> PlotterColor {
        self.get_color_by_index(self.get_palette_index(value))
    }

    /// A key that changes whenever the value-to-colour mapping changes (palette, range bounds,
    /// low / high / invalid colours), for a series that caches colours (the heat map's picture). `None` (the default): the series derives a key from the axis'
    /// actual range and the colours of its palette indices, which is exact for an axis whose
    /// index depends only on its range and palette (the linear and logarithmic colour axes).
    fn mapping_key(&self) -> Option<u64> {
        None
    }
}

/// The colour axis a series uses (C#: by `ColorAxisKey`, else the model's default colour axis):
/// the colour axis whose key is `key`, or with an empty key the first colour axis of the model.
/// `Err` names the key when none has it; `Ok(None)` when the key is empty and the model has no
/// colour axis.
pub fn find_color_axis(axes: &ElementCollection<dyn Axis>, key: &str) -> Result<Option<usize>, crate::PlotterError> {
    if key.is_empty() {
        return Ok(axes.iter().position(|a| a.as_color_axis().is_some()));
    }
    match axes.iter().position(|a| a.as_color_axis().is_some() && a.common().key == key) {
        Some(i) => Ok(Some(i)),
        None => Err(crate::PlotterError::new(format!("cannot find a colour axis with key \"{key}\": add a colour axis (e.g. a LinearColorAxis) with that key, or clear color_axis_key to use the model's first colour axis"))),
    }
}
