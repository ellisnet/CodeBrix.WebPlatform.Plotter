//! `LinearAxis`: an evenly spaced numeric axis (C# `LinearAxis`).

use std::any::Any;
use std::ops::{Deref, DerefMut};

use super::{Axis, AxisCommon, AxisPosition};

/// An evenly spaced numeric axis (C# `LinearAxis`): every behaviour is the [`Axis`] trait's
/// default (the linear one).
///
/// ```
/// use codebrix_plotter::axes::{AxisCommon, AxisPosition, LinearAxis};
/// let x = LinearAxis::new(AxisPosition::Bottom);
/// let mut y = LinearAxis::new(AxisPosition::Left);
/// y.title = "Voltage".into();
/// y.minimum = -1.5;
/// let z = LinearAxis { axis: AxisCommon { position: AxisPosition::Right, key: "z".into(), ..Default::default() }, ..Default::default() };
/// # let _ = (x, y, z);
/// ```
#[derive(Clone, Debug)]
pub struct LinearAxis {
    /// The members every axis has (the axis dereferences to them).
    pub axis: AxisCommon,
    /// True to write the labels as fractions of `fraction_unit` (C# `FormatAsFractions`, false):
    /// `"3π/4"` with `fraction_unit = π` and `fraction_unit_symbol = "π"`, through
    /// [`FractionHelper`](crate::utilities::FractionHelper) (denominators up to 64; other values as
    /// numbers of the unit in `string_format`). A label formatter wins over it.
    pub format_as_fractions: bool,
    /// The unit of fraction labels (C# `FractionUnit`, 1).
    pub fraction_unit: f64,
    /// The symbol written for the fraction unit, e.g. "π" (C# `FractionUnitSymbol`).
    pub fraction_unit_symbol: String,
}

impl Default for LinearAxis {
    fn default() -> LinearAxis {
        LinearAxis { axis: AxisCommon::default(), format_as_fractions: false, fraction_unit: 1.0, fraction_unit_symbol: String::new() }
    }
}

impl LinearAxis {
    /// A linear axis at a position, everything else default (C# `new LinearAxis { Position =
    /// position }`).
    pub fn new(position: AxisPosition) -> LinearAxis {
        LinearAxis { axis: AxisCommon::at(position), ..Default::default() }
    }
}

impl Deref for LinearAxis {
    type Target = AxisCommon;
    fn deref(&self) -> &AxisCommon {
        &self.axis
    }
}

impl DerefMut for LinearAxis {
    fn deref_mut(&mut self) -> &mut AxisCommon {
        &mut self.axis
    }
}

impl Axis for LinearAxis {
    fn common(&self) -> &AxisCommon {
        &self.axis
    }
    fn common_mut(&mut self) -> &mut AxisCommon {
        &mut self.axis
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }

    /// The base linear transform (see [`Axis::linear_transform`]): a linear axis overrides none of
    /// the per-point members.
    fn linear_transform(&self) -> Option<(f64, f64)> {
        Some((self.axis.scale(), self.axis.offset()))
    }

    /// The label formatter's text, else a fraction of the unit (`format_as_fractions`), else
    /// the number (C# `LinearAxis.FormatValue`).
    fn format_value(&self, x: f64) -> String {
        let c = &self.axis;
        if let Some(f) = &c.label_formatter {
            return f(x);
        }
        if self.format_as_fractions {
            return crate::utilities::FractionHelper::convert_to_fraction_string(x, self.fraction_unit, &self.fraction_unit_symbol, 1e-6, &c.string_format);
        }
        c.format_number_label(x)
    }
}
