//! `PlotterSize` and `PlotterThickness`.

/// A size in screen units (C# `PlotterSize`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PlotterSize {
    /// The width.
    pub width: f64,
    /// The height.
    pub height: f64,
}

impl PlotterSize {
    /// The empty size, 0 by 0 (C# `PlotterSize.Empty`).
    pub const EMPTY: PlotterSize = PlotterSize { width: 0.0, height: 0.0 };

    /// A size (C# `new PlotterSize(width, height)`).
    pub const fn new(width: f64, height: f64) -> PlotterSize {
        PlotterSize { width, height }
    }

    /// The larger width and the larger height of the two sizes (C# `Include`).
    pub fn include(self, other: PlotterSize) -> PlotterSize {
        PlotterSize::new(self.width.max(other.width), self.height.max(other.height))
    }

    /// The bounding size of this size rotated by `angle` degrees (a rotated text block, as C#'s
    /// `PlotterSizeExtensions.GetBounds` gives for a centred block).
    pub fn rotated_bounds(self, angle_degrees: f64) -> PlotterSize {
        if angle_degrees == 0.0 {
            return self;
        }
        let a = angle_degrees.to_radians();
        let (s, c) = (a.sin().abs(), a.cos().abs());
        PlotterSize::new(self.width * c + self.height * s, self.width * s + self.height * c)
    }
}

/// Four widths, one per side, in screen units (C# `PlotterThickness`): margins, paddings and
/// border thicknesses. A NaN side means "automatic" where a member says so
/// ([`crate::PlotModel::plot_margins`]).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PlotterThickness {
    /// The left side.
    pub left: f64,
    /// The top side.
    pub top: f64,
    /// The right side.
    pub right: f64,
    /// The bottom side.
    pub bottom: f64,
}

impl PlotterThickness {
    /// Zero on every side.
    pub const ZERO: PlotterThickness = PlotterThickness { left: 0.0, top: 0.0, right: 0.0, bottom: 0.0 };

    /// The same thickness on every side (C# `new PlotterThickness(thickness)`).
    pub const fn uniform(thickness: f64) -> PlotterThickness {
        PlotterThickness { left: thickness, top: thickness, right: thickness, bottom: thickness }
    }

    /// A thickness per side (C# `new PlotterThickness(left, top, right, bottom)`).
    pub const fn new(left: f64, top: f64, right: f64, bottom: f64) -> PlotterThickness {
        PlotterThickness { left, top, right, bottom }
    }

    /// The larger value on each side (C# `Include`).
    pub fn include(self, other: PlotterThickness) -> PlotterThickness {
        PlotterThickness::new(self.left.max(other.left), self.top.max(other.top), self.right.max(other.right), self.bottom.max(other.bottom))
    }

    /// True when all four sides are equal.
    pub fn is_uniform(&self) -> bool {
        self.left == self.top && self.left == self.right && self.left == self.bottom
    }
}
