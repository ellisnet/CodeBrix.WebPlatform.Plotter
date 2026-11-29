//! `LineSeries`: a line through data points, with markers, a broken-line pen, smoothing, point
//! labels, the line legend, the decimator and culling (C# `LineSeries`). The drawing, the legend
//! symbol and the tracker are in `line_series_render.rs`.

use std::fmt;
use std::ops::{Deref, DerefMut};

use super::{DecimatorFunction, InterpolationAlgorithmRef, SeriesCommon};
use crate::rendering::MarkerBuffers;
use crate::{DataPoint, LineJoin, LineStyle, MarkerType, PlotterColor, PlotterColors, ScreenPoint};

/// Where a line series writes its title beside the line itself (C# `LineLegendPosition`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum LineLegendPosition {
    /// No title at the line (the default).
    #[default]
    None = 0,
    /// The title left of the line's first point.
    Start = 1,
    /// The title right of the line's last point.
    End = 2,
}

/// A line through data points (C# `LineSeries`).
///
/// ```
/// use std::rc::Rc;
/// use codebrix_plotter::series::{Decimator, InterpolationAlgorithms, LineSeries, SeriesCommon};
/// use codebrix_plotter::{DataPoint, MarkerType, PlotterColors};
/// let line = LineSeries {
///     series: SeriesCommon { title: "sin(x)".into(), ..Default::default() },
///     points: (0..100).map(|i| DataPoint::new(i as f64 * 0.1, (i as f64 * 0.1).sin())).collect(),
///     color: PlotterColors::STEEL_BLUE,
///     marker_type: MarkerType::Circle,
///     interpolation_algorithm: Some(InterpolationAlgorithms::canonical_spline()),
///     decimator: Some(Rc::new(Decimator::decimate)),
///     label_format_string: "{1:0.00}".into(),
///     ..Default::default()
/// };
/// # let _ = line;
/// ```
///
/// DRAWING (observed in the .NET library): the points are transformed to the screen
/// and split into RUNS at every point whose x or y its axis cannot show (NaN, an undefined
/// point, a value a filter rejects). For each run, in order: the broken-line segment from the
/// previous run's last point (when `broken_line_thickness` > 0 and `broken_line_style` is not
/// `None`), the line (smoothed by `interpolation_algorithm`, then reduced by `decimator`, then
/// by `minimum_segment_length`), the markers at the run's points. Then the point labels, then
/// the title at the line's start or end (`line_legend_position`). When the x values never
/// decrease, only the points in the visible x-window are drawn: from one point before the last
/// point at or left of the window's start to the first point right of its end (found by binary
/// search, [`find_window_start_index`](super::find_window_start_index)). Drawing allocates
/// nothing per point once the series' buffers have grown.
///
/// DIFFERENCES FROM .NET (deliberate): Cross, Plus and Star markers with the automatic stroke
/// are drawn in the line's colour (a deliberate difference; .NET draws nothing); the title of
/// `line_legend_position` is placed at the first / last VALID point (.NET uses the first / last
/// point even when it is undefined, and then draws nothing visible); the legend symbol of a line
/// whose style is `None` shows only the marker (.NET still draws a line there).
#[derive(Clone)]
pub struct LineSeries {
    /// The members every series has (the series dereferences to them).
    pub series: SeriesCommon,
    /// The points, in drawing order (C# `Points`).
    pub points: Vec<DataPoint>,
    /// The line colour; Automatic for the next colour of the model's cycle (C# `Color`).
    pub color: PlotterColor,
    /// The line thickness (C# `StrokeThickness`, 2).
    pub stroke_thickness: f64,
    /// The dash style; Automatic for the cycle's style (C# `LineStyle`).
    pub line_style: LineStyle,
    /// A dash pattern of its own, in multiples of the thickness; wins over `line_style` (C#
    /// `Dashes`).
    pub dashes: Option<Vec<f64>>,
    /// How segments meet (C# `LineJoin`, Bevel).
    pub line_join: LineJoin,
    /// The colour of the segments that bridge undefined points; Undefined by default (C#
    /// `BrokenLineColor`).
    pub broken_line_color: PlotterColor,
    /// The dash style of the bridging segments (C# `BrokenLineStyle`, Solid).
    pub broken_line_style: LineStyle,
    /// The thickness of the bridging segments; 0 (the default) draws none (C#
    /// `BrokenLineThickness`).
    pub broken_line_thickness: f64,
    /// The marker shape (C# `MarkerType`, None).
    pub marker_type: MarkerType,
    /// The outline of a Custom marker, in units of the marker size, screen y downwards (C#
    /// `MarkerOutline`); required for `MarkerType::Custom`.
    pub marker_outline: Vec<ScreenPoint>,
    /// The marker size: half the marker's width (C# `MarkerSize`, 3).
    pub marker_size: f64,
    /// The marker fill; Automatic for the line colour (C# `MarkerFill`).
    pub marker_fill: PlotterColor,
    /// The marker outline colour; Automatic draws no outline on the filled markers and the line
    /// colour for Cross, Plus and Star (C# `MarkerStroke`; see the type's differences).
    pub marker_stroke: PlotterColor,
    /// The marker outline thickness (C# `MarkerStrokeThickness`, 1).
    pub marker_stroke_thickness: f64,
    /// The number of points of a circle marker (C# `MarkerResolution`, 0). Kept for parity: the
    /// .NET library draws circles as ellipses whatever the resolution (observed), and so does
    /// this one.
    pub marker_resolution: i32,
    /// Points closer than this to the last point drawn are skipped, in screen units (C#
    /// `MinimumSegmentLength`, 2).
    pub minimum_segment_length: f64,
    /// Smooths the line (C# `InterpolationAlgorithm`, none): e.g.
    /// [`InterpolationAlgorithms::canonical_spline()`](super::InterpolationAlgorithms::canonical_spline).
    pub interpolation_algorithm: Option<InterpolationAlgorithmRef>,
    /// Reduces the screen points of each run before drawing (C# `Decimator`, none): e.g.
    /// [`Decimator::decimate`](super::Decimator::decimate), one segment per pixel column.
    pub decimator: Option<DecimatorFunction>,
    /// The composite format of the point labels, `{0}` the x and `{1}` the y value (also `{X}`,
    /// `{Y}`); empty for no labels (C# `LabelFormatString`).
    pub label_format_string: String,
    /// The distance between a point and its label (C# `LabelMargin`, 6).
    pub label_margin: f64,
    /// Where the title is written beside the line (C# `LineLegendPosition`, None).
    pub line_legend_position: LineLegendPosition,
    /// True to let the tracker move along the line between the points (C#
    /// `CanTrackerInterpolatePoints`, true).
    pub can_tracker_interpolate_points: bool,
    /// What the series computed (read it through the getters).
    pub computed: LineSeriesComputed,
}

/// What a line series computes: its actual colours and style, whether its x values are sorted,
/// and the buffers it keeps between frames (so drawing allocates nothing once they have grown).
#[derive(Clone, Debug)]
pub struct LineSeriesComputed {
    pub(crate) actual_color: PlotterColor,
    pub(crate) actual_line_style: LineStyle,
    pub(crate) actual_marker_fill: PlotterColor,
    pub(crate) x_monotonic: bool,
    pub(crate) window_start: usize,
    /// Where the points with a defined x are (found in `update_max_min`).
    pub(crate) defined: super::tracking::DefinedExtent,
    /// The point count the data extent was found for in `update_max_min` (`None` before).
    pub(crate) extent_len: Option<usize>,
    pub(crate) run: Vec<ScreenPoint>,
    pub(crate) line: super::line_drawing::LineBuffers,
    pub(crate) markers: MarkerBuffers,
}

impl Default for LineSeriesComputed {
    fn default() -> LineSeriesComputed {
        LineSeriesComputed {
            actual_color: PlotterColors::UNDEFINED,
            actual_line_style: LineStyle::Solid,
            actual_marker_fill: PlotterColors::UNDEFINED,
            x_monotonic: false,
            window_start: 0,
            defined: Default::default(),
            extent_len: None,
            run: Vec::new(),
            line: Default::default(),
            markers: MarkerBuffers::default(),
        }
    }
}

impl Default for LineSeries {
    fn default() -> LineSeries {
        LineSeries {
            series: SeriesCommon::default(),
            points: Vec::new(),
            color: PlotterColors::AUTOMATIC,
            stroke_thickness: 2.0,
            line_style: LineStyle::Automatic,
            dashes: None,
            line_join: LineJoin::Bevel,
            broken_line_color: PlotterColors::UNDEFINED,
            broken_line_style: LineStyle::Solid,
            broken_line_thickness: 0.0,
            marker_type: MarkerType::None,
            marker_outline: Vec::new(),
            marker_size: 3.0,
            marker_fill: PlotterColors::AUTOMATIC,
            marker_stroke: PlotterColors::AUTOMATIC,
            marker_stroke_thickness: 1.0,
            marker_resolution: 0,
            minimum_segment_length: 2.0,
            interpolation_algorithm: None,
            decimator: None,
            label_format_string: String::new(),
            label_margin: 6.0,
            line_legend_position: LineLegendPosition::None,
            can_tracker_interpolate_points: true,
            computed: LineSeriesComputed::default(),
        }
    }
}

impl fmt::Debug for LineSeries {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("LineSeries")
            .field("series", &self.series)
            .field("points", &self.points.len())
            .field("color", &self.color)
            .field("stroke_thickness", &self.stroke_thickness)
            .field("line_style", &self.line_style)
            .field("marker_type", &self.marker_type)
            .field("interpolation_algorithm", &self.interpolation_algorithm)
            .field("decimator", &self.decimator.is_some())
            .field("label_format_string", &self.label_format_string)
            .field("line_legend_position", &self.line_legend_position)
            .finish_non_exhaustive()
    }
}

impl LineSeries {
    /// A line series through points, everything else default.
    pub fn from_points(points: impl IntoIterator<Item = DataPoint>) -> LineSeries {
        LineSeries { points: points.into_iter().collect(), ..Default::default() }
    }

    /// The colour drawn, after `update` (C# `ActualColor`).
    pub fn actual_color(&self) -> PlotterColor {
        self.computed.actual_color
    }

    /// The dash style drawn, after `update` (C# `ActualLineStyle`).
    pub fn actual_line_style(&self) -> LineStyle {
        self.computed.actual_line_style
    }

    /// The marker fill drawn, after `update` (C# `ActualMarkerFill`).
    pub fn actual_marker_fill(&self) -> PlotterColor {
        self.computed.actual_marker_fill
    }

    /// The marker stroke drawn (see [`crate::rendering::marker_stroke_for`]).
    pub fn actual_marker_stroke(&self) -> PlotterColor {
        crate::rendering::marker_stroke_for(self.marker_type, self.marker_stroke, self.computed.actual_color)
    }

    /// The dash pattern drawn (C# `ActualDashArray`).
    pub fn actual_dash_array(&self) -> Option<&[f64]> {
        match &self.dashes {
            Some(d) => Some(d.as_slice()),
            None => self.computed.actual_line_style.dash_array(),
        }
    }

    /// True when the line itself is drawn (a visible colour, a thickness, a style or dashes).
    pub(crate) fn line_is_visible(&self) -> bool {
        self.computed.actual_color.is_visible() && crate::foundation::is_positive(self.stroke_thickness) && (self.dashes.is_some() || self.computed.actual_line_style != LineStyle::None)
    }
}

impl Deref for LineSeries {
    type Target = SeriesCommon;
    fn deref(&self) -> &SeriesCommon {
        &self.series
    }
}

impl DerefMut for LineSeries {
    fn deref_mut(&mut self) -> &mut SeriesCommon {
        &mut self.series
    }
}
