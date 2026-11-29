//! The small value types and enumerations of the crate root: `PlotLength`, `DataRange`, the
//! alignments, `EdgeRenderingMode`, `PlotType`, `TitleHorizontalAlignment`, `SelectionMode`,
//! `CursorType` and `FontWeights`. Names and members are the C# ones.

/// The unit of a [`PlotLength`] (C# `PlotLengthUnit`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum PlotLengthUnit {
    /// Data units (the axes' units).
    #[default]
    Data,
    /// Screen units (CSS pixels).
    ScreenUnits,
    /// A fraction of the whole view (0..1).
    RelativeToViewport,
    /// A fraction of the plot area (0..1).
    RelativeToPlotArea,
}

/// A length with a unit (C# `PlotLength`), used by image annotations.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PlotLength {
    /// The value, in `unit`.
    pub value: f64,
    /// The unit of `value`.
    pub unit: PlotLengthUnit,
}

impl PlotLength {
    /// A length (C# `new PlotLength(value, unit)`).
    pub const fn new(value: f64, unit: PlotLengthUnit) -> PlotLength {
        PlotLength { value, unit }
    }
}

/// A closed range of data values (C# `DataRange`); undefined when either end is NaN.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct DataRange {
    /// The lower end.
    pub minimum: f64,
    /// The upper end.
    pub maximum: f64,
}

impl DataRange {
    /// The undefined range (C# `DataRange.Undefined`).
    pub const UNDEFINED: DataRange = DataRange { minimum: f64::NAN, maximum: f64::NAN };

    /// A range (C# `new DataRange(min, max)`); the ends are ordered.
    pub fn new(min: f64, max: f64) -> DataRange {
        if max < min {
            DataRange { minimum: max, maximum: min }
        } else {
            DataRange { minimum: min, maximum: max }
        }
    }

    /// True when both ends are numbers (C# `IsDefined()`).
    pub fn is_defined(&self) -> bool {
        !self.minimum.is_nan() && !self.maximum.is_nan()
    }

    /// True when the value lies in the range, ends included (C# `Contains`).
    pub fn contains(&self, value: f64) -> bool {
        self.is_defined() && value >= self.minimum && value <= self.maximum
    }

    /// True when the two ranges overlap (C# `IntersectsWith`).
    pub fn intersects_with(&self, other: DataRange) -> bool {
        self.is_defined() && other.is_defined() && self.minimum <= other.maximum && other.minimum <= self.maximum
    }
}

/// Horizontal alignment of text and images (C# `HorizontalAlignment`; the discriminants are the
/// C# values).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum HorizontalAlignment {
    /// The anchor is the left edge.
    Left = -1,
    /// The anchor is the centre.
    #[default]
    Center = 0,
    /// The anchor is the right edge.
    Right = 1,
}

/// Vertical alignment of text and images (C# `VerticalAlignment`; the discriminants are the C#
/// values).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum VerticalAlignment {
    /// The anchor is the top edge.
    Top = -1,
    /// The anchor is the middle.
    #[default]
    Middle = 0,
    /// The anchor is the bottom edge.
    Bottom = 1,
}

/// How edges are drawn (C# `EdgeRenderingMode`). Elements pass `Automatic` on to the render
/// context unless they resolve it themselves (axes resolve it to `PreferSharpness`, as C# does);
/// the WebGPU context snaps to device pixels and uses fixed-width hairlines for sharpness.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum EdgeRenderingMode {
    /// The element's or the context's default.
    #[default]
    Automatic = 0,
    /// Sharp for straight horizontal and vertical lines, anti-aliased otherwise.
    Adaptive = 1,
    /// Snap to device pixels.
    PreferSharpness = 2,
    /// The cheapest drawing.
    PreferSpeed = 3,
    /// Exact geometry, anti-aliased.
    PreferGeometricAccuracy = 4,
}

impl EdgeRenderingMode {
    /// `default_value` when this is `Automatic`, else this (C# `GetActual(defaultValue)`).
    pub fn get_actual(self, default_value: EdgeRenderingMode) -> EdgeRenderingMode {
        if self == EdgeRenderingMode::Automatic {
            default_value
        } else {
            self
        }
    }
}

/// The kind of plot (C# `PlotType`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum PlotType {
    /// Independent x and y scales.
    #[default]
    XY = 0,
    /// The default x and y axes share one scale (a square in data units is a square on screen).
    Cartesian = 1,
    /// A polar plot (an angle and a magnitude axis; created when the model has none).
    Polar = 2,
}

/// Where the model's title is centred (C# `TitleHorizontalAlignment`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TitleHorizontalAlignment {
    /// Centred over the plot area.
    #[default]
    CenteredWithinPlotArea = 0,
    /// Centred over the whole view.
    CenteredWithinView = 1,
}

/// How many items of an element can be selected (C# `SelectionMode`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum SelectionMode {
    /// The whole element is selected at once.
    #[default]
    All = 0,
    /// One item at a time.
    Single = 1,
    /// Any number of items.
    Multiple = 2,
}

/// The cursor a view shows (C# `CursorType`); the browser view maps it to a CSS cursor.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum CursorType {
    /// The default cursor.
    #[default]
    Default = 0,
    /// Panning.
    Pan = 1,
    /// Drawing a zoom rectangle.
    ZoomRectangle = 2,
    /// Zooming horizontally.
    ZoomHorizontal = 3,
    /// Zooming vertically.
    ZoomVertical = 4,
}

/// The two named font weights (C# static class `FontWeights`; weights are numbers, 400 normal,
/// 700 bold).
#[derive(Clone, Copy, Debug)]
pub struct FontWeights;

impl FontWeights {
    /// Normal weight, 400.
    pub const NORMAL: f64 = 400.0;
    /// Bold weight, 700.
    pub const BOLD: f64 = 700.0;
}
