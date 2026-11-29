//! The axis enumerations (C# namespace `CodeBrix.Plotter.Axes`): `AxisPosition`, `AxisLayer`,
//! `TickStyle`, `AxisChangeTypes`, and the render pass.

/// Where an axis sits (C# `AxisPosition`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum AxisPosition {
    /// Not drawn and taking no space (a colour axis that only maps values, for example).
    None = 0,
    /// Left of the plot area (vertical); the default, as in C#.
    #[default]
    Left = 1,
    /// Right of the plot area (vertical).
    Right = 2,
    /// Above the plot area (horizontal).
    Top = 3,
    /// Below the plot area (horizontal).
    Bottom = 4,
    /// Every side (polar axes).
    All = 5,
}

/// Whether an axis is drawn below or above the series (C# `AxisLayer`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum AxisLayer {
    /// Below the series (the default).
    #[default]
    BelowSeries = 0,
    /// Above the series (and above the plot area border).
    AboveSeries = 1,
}

/// How ticks are drawn (C# `TickStyle`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TickStyle {
    /// Across the axis line (three quarters of the tick size on each side, as observed).
    Crossing = 0,
    /// Into the plot area.
    Inside = 1,
    /// Away from the plot area (the default).
    #[default]
    Outside = 2,
    /// No ticks.
    None = 3,
}

/// What changed an axis (C# `AxisChangeTypes`; C# raised an event with it, which nothing does
/// any more - kept for the controller's and the animation's use).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum AxisChangeTypes {
    /// A zoom.
    #[default]
    Zoom = 0,
    /// A pan.
    Pan = 1,
    /// A reset.
    Reset = 2,
}

/// The two passes an axis is drawn in (C# `Render(rc, pass)` with pass 0 and 1): first the minor
/// gridlines and ticks of EVERY axis of a layer, then the labels, major gridlines, extra
/// gridlines, axis line, major ticks and title of every axis - so no axis' minor lines cover
/// another's labels.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum AxisRenderPass {
    /// Minor gridlines and minor ticks (C# pass 0).
    Minor = 0,
    /// Everything else (C# pass 1).
    Major = 1,
}
