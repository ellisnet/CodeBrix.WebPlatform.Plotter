//! `LineStyle` with its dash patterns, `LineJoin`, `MarkerType` and `PlotterPen`.

use super::PlotterColor;

/// A line's dash style (C# `LineStyle`; the discriminants are the C# values).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum LineStyle {
    /// A solid line.
    #[default]
    Solid = 0,
    /// Dashes (4, 1).
    Dash = 1,
    /// Dots (1, 1).
    Dot = 2,
    /// Dash, dot (4, 1, 1, 1).
    DashDot = 3,
    /// Dash, dash, dot (4, 1, 4, 1, 1, 1).
    DashDashDot = 4,
    /// Dash, dot, dot (4, 1, 1, 1, 1, 1).
    DashDotDot = 5,
    /// Dash, dash, dot, dot (4, 1, 4, 1, 1, 1, 1, 1).
    DashDashDotDot = 6,
    /// Long dashes (10, 1).
    LongDash = 7,
    /// Long dash, dot (10, 1, 1, 1).
    LongDashDot = 8,
    /// Long dash, dot, dot (10, 1, 1, 1, 1, 1).
    LongDashDotDot = 9,
    /// No line at all.
    None = 10,
    /// The model chooses (a series takes the style of its place in the default cycle).
    Automatic = 11,
}

impl LineStyle {
    /// The styles a model cycles through for automatic line styles, in order: one step each time
    /// the default colour cycle wraps round (observed in the .NET library: series 12 to 22 of an
    /// eleven-colour cycle are dashed, 23 on dotted).
    pub const DEFAULT_CYCLE: [LineStyle; 10] = [
        LineStyle::Solid,
        LineStyle::Dash,
        LineStyle::Dot,
        LineStyle::DashDot,
        LineStyle::DashDashDot,
        LineStyle::DashDotDot,
        LineStyle::DashDashDotDot,
        LineStyle::LongDash,
        LineStyle::LongDashDot,
        LineStyle::LongDashDotDot,
    ];

    /// The dash pattern, in multiples of the stroke thickness (dash, gap, dash, gap, ...), or
    /// `None` for a solid line - also for `None` and `Automatic` (C#
    /// `LineStyleHelper.GetDashArray`, which returns null for those three). The render context
    /// multiplies the pattern by the thickness.
    pub fn dash_array(self) -> Option<&'static [f64]> {
        match self {
            LineStyle::Solid | LineStyle::None | LineStyle::Automatic => None,
            LineStyle::Dash => Some(&[4.0, 1.0]),
            LineStyle::Dot => Some(&[1.0, 1.0]),
            LineStyle::DashDot => Some(&[4.0, 1.0, 1.0, 1.0]),
            LineStyle::DashDashDot => Some(&[4.0, 1.0, 4.0, 1.0, 1.0, 1.0]),
            LineStyle::DashDotDot => Some(&[4.0, 1.0, 1.0, 1.0, 1.0, 1.0]),
            LineStyle::DashDashDotDot => Some(&[4.0, 1.0, 4.0, 1.0, 1.0, 1.0, 1.0, 1.0]),
            LineStyle::LongDash => Some(&[10.0, 1.0]),
            LineStyle::LongDashDot => Some(&[10.0, 1.0, 1.0, 1.0]),
            LineStyle::LongDashDotDot => Some(&[10.0, 1.0, 1.0, 1.0, 1.0, 1.0]),
        }
    }
}

/// How the segments of a line meet (C# `LineJoin`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum LineJoin {
    /// Sharp corners.
    #[default]
    Miter = 0,
    /// Rounded corners.
    Round = 1,
    /// Cut-off corners.
    Bevel = 2,
}

/// The shape of a marker drawn at a data point (C# `MarkerType`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum MarkerType {
    /// No marker.
    #[default]
    None = 0,
    /// A circle.
    Circle = 1,
    /// A square.
    Square = 2,
    /// A diamond.
    Diamond = 3,
    /// A triangle.
    Triangle = 4,
    /// A diagonal cross.
    Cross = 5,
    /// A plus sign.
    Plus = 6,
    /// A star (a cross over a plus).
    Star = 7,
    /// The element's own outline (C# `MarkerOutline`).
    Custom = 8,
}

/// A pen: colour, thickness, dash style and join (C# `PlotterPen`).
#[derive(Clone, Debug, PartialEq)]
pub struct PlotterPen {
    /// The colour.
    pub color: PlotterColor,
    /// The thickness in screen units (default 1).
    pub thickness: f64,
    /// The dash style (default solid).
    pub line_style: LineStyle,
    /// The join (default miter).
    pub line_join: LineJoin,
    /// A dash pattern of its own, in multiples of the thickness; when set it wins over
    /// `line_style` (C# `DashArray`).
    pub dash_array: Option<Vec<f64>>,
}

impl Default for PlotterPen {
    fn default() -> PlotterPen {
        PlotterPen { color: PlotterColor::from_rgb(0, 0, 0), thickness: 1.0, line_style: LineStyle::Solid, line_join: LineJoin::Miter, dash_array: None }
    }
}

impl PlotterPen {
    /// A pen (C# `new PlotterPen(color, thickness = 1, lineStyle = Solid, lineJoin = Miter)`).
    pub fn new(color: PlotterColor, thickness: f64, line_style: LineStyle, line_join: LineJoin) -> PlotterPen {
        PlotterPen { color, thickness, line_style, line_join, dash_array: None }
    }

    /// A pen, or `None` when it would draw nothing: an invisible colour, a thickness of 0 or
    /// less, or the style `None` (C# static `Create`, which returns null then).
    pub fn create(color: PlotterColor, thickness: f64, line_style: LineStyle, line_join: LineJoin) -> Option<PlotterPen> {
        if color.is_invisible() || !crate::foundation::is_positive(thickness) || line_style == LineStyle::None {
            return None;
        }
        Some(PlotterPen::new(color, thickness, line_style, line_join))
    }

    /// The dash pattern drawn: `dash_array` when set, else the style's (C# `ActualDashArray`).
    pub fn actual_dash_array(&self) -> Option<&[f64]> {
        match &self.dash_array {
            Some(d) => Some(d.as_slice()),
            None => self.line_style.dash_array(),
        }
    }
}
