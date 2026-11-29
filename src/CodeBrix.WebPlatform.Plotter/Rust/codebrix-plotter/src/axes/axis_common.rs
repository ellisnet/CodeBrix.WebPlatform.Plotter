//! `AxisCommon`: the members every axis has (C# abstract class `Axis`), with the C# defaults
//! (observed from the .NET library).

use std::fmt;
use std::ops::{Deref, DerefMut};
use std::rc::Rc;

use super::{AxisLayer, AxisPosition, TickStyle};
use crate::model::PlotElementCommon;
use crate::{LineStyle, PlotterColor, PlotterColors, PlotterThickness, ScreenPoint};

/// A label formatter: the text of a tick value (C# `Func<double, string> LabelFormatter`).
pub type LabelFormatter = Rc<dyn Fn(f64) -> String>;

/// A filter: true for the values an axis accepts (C# `Func<double, bool> FilterFunction`).
pub type FilterFunction = Rc<dyn Fn(f64) -> bool>;

/// The members every axis has (C# abstract class `Axis`), as public fields with the C# defaults.
/// Each axis type holds one as its `axis` field and DEREFERENCES to it, so `axis.minimum = 0.0`
/// works on a `LinearAxis` directly. It dereferences in turn to the [`PlotElementCommon`]
/// members (`axis.font_size`).
///
/// The values the model COMPUTES (C#'s read-only `ActualMinimum`, `ScreenMin`, `Scale`, ...) are
/// kept in [`computed`](Self::computed) and read through the getters (`actual_minimum()` ...).
///
/// NaN means "automatic" for `minimum`, `maximum`, `major_step`, `minor_step`, the font sizes;
/// an empty string is C#'s null (`key`, `title`, `unit`, `string_format`, `title_font`).
#[derive(Clone)]
pub struct AxisCommon {
    /// Where the axis sits (C# `Position`, default Left).
    pub position: AxisPosition,
    /// The tier: axes on one side are stacked outwards by tier (C# `PositionTier`, default 0).
    pub position_tier: i32,
    /// The key series and annotations name the axis by (C# `Key`).
    pub key: String,
    /// The title (C# `Title`).
    pub title: String,
    /// The unit, written after the title by `title_format_string` (C# `Unit`).
    pub unit: String,
    /// The number format of the labels; empty for the axis type's default (C# `StringFormat`;
    /// a linear axis's default is `g6`). See [`crate::utilities::format_number`].
    pub string_format: String,
    /// The composite format of title and unit (C# `TitleFormatString`, default `"{0} [{1}]"`).
    pub title_format_string: String,
    /// The minimum; NaN for automatic, from the data (C# `Minimum`).
    pub minimum: f64,
    /// The maximum; NaN for automatic, from the data (C# `Maximum`).
    pub maximum: f64,
    /// The lowest value panning and zooming may reach (C# `AbsoluteMinimum`, default
    /// `f64::MIN`).
    pub absolute_minimum: f64,
    /// The highest value panning and zooming may reach (C# `AbsoluteMaximum`, default
    /// `f64::MAX`).
    pub absolute_maximum: f64,
    /// The smallest range shown (C# `MinimumRange`, default 0).
    pub minimum_range: f64,
    /// The largest range shown (C# `MaximumRange`, default infinite).
    pub maximum_range: f64,
    /// The major step; NaN for automatic (C# `MajorStep`).
    pub major_step: f64,
    /// The minor step; NaN for automatic (C# `MinorStep`).
    pub minor_step: f64,
    /// The smallest automatic major step (C# `MinimumMajorStep`, default 0).
    pub minimum_major_step: f64,
    /// The smallest automatic minor step (C# `MinimumMinorStep`, default 0).
    pub minimum_minor_step: f64,
    /// The fewest major intervals an automatic step gives (C# `MinimumMajorIntervalCount`,
    /// default 2).
    pub minimum_major_interval_count: f64,
    /// The most major intervals an automatic step gives (C# `MaximumMajorIntervalCount`,
    /// default `f64::MAX`).
    pub maximum_major_interval_count: f64,
    /// The screen length one major interval aims at (C# `IntervalLength`, default 60).
    pub interval_length: f64,
    /// Padding below the data, a fraction of the data range (C# `MinimumPadding`, 0.01).
    pub minimum_padding: f64,
    /// Padding above the data, a fraction of the data range (C# `MaximumPadding`, 0.01).
    pub maximum_padding: f64,
    /// Screen units kept free inside the plot area at the minimum end (C# `MinimumMargin`).
    pub minimum_margin: f64,
    /// Screen units kept free inside the plot area at the maximum end (C# `MaximumMargin`).
    pub maximum_margin: f64,
    /// Screen units between the minimum end and where the actual minimum is drawn (C#
    /// `MinimumDataMargin`).
    pub minimum_data_margin: f64,
    /// Screen units between the maximum end and where the actual maximum is drawn (C#
    /// `MaximumDataMargin`).
    pub maximum_data_margin: f64,
    /// The style of the major gridlines (C# `MajorGridlineStyle`, default None: no gridlines).
    pub major_gridline_style: LineStyle,
    /// The style of the minor gridlines (C# `MinorGridlineStyle`, default None).
    pub minor_gridline_style: LineStyle,
    /// The style of the axis line (C# `AxislineStyle`, default None: no line).
    pub axisline_style: LineStyle,
    /// The style of the extra gridlines (C# `ExtraGridlineStyle`, default Solid).
    pub extra_gridline_style: LineStyle,
    /// The colour of the major gridlines (C# `MajorGridlineColor`, #40000000).
    pub major_gridline_color: PlotterColor,
    /// The colour of the minor gridlines (C# `MinorGridlineColor`, #20000000).
    pub minor_gridline_color: PlotterColor,
    /// The colour of the axis line (C# `AxislineColor`, black).
    pub axisline_color: PlotterColor,
    /// The colour of the major ticks (C# `TicklineColor`, black).
    pub tickline_color: PlotterColor,
    /// The colour of the minor ticks; Automatic for `tickline_color` (C# `MinorTicklineColor`).
    pub minor_tickline_color: PlotterColor,
    /// The colour of the extra gridlines (C# `ExtraGridlineColor`, black).
    pub extra_gridline_color: PlotterColor,
    /// The colour of the title; Automatic for the text colour (C# `TitleColor`).
    pub title_color: PlotterColor,
    /// The thickness of the major gridlines (C# `MajorGridlineThickness`, 1).
    pub major_gridline_thickness: f64,
    /// The thickness of the minor gridlines (C# `MinorGridlineThickness`, 1).
    pub minor_gridline_thickness: f64,
    /// The thickness of the axis line (C# `AxislineThickness`, 1).
    pub axisline_thickness: f64,
    /// The thickness of the extra gridlines (C# `ExtraGridlineThickness`, 1).
    pub extra_gridline_thickness: f64,
    /// The length of the major ticks (C# `MajorTickSize`, 7).
    pub major_tick_size: f64,
    /// The length of the minor ticks (C# `MinorTickSize`, 4).
    pub minor_tick_size: f64,
    /// Values with a gridline of their own; empty for none (C# `ExtraGridlines`, null).
    pub extra_gridlines: Vec<f64>,
    /// How ticks are drawn (C# `TickStyle`, default Outside).
    pub tick_style: TickStyle,
    /// Below or above the series (C# `Layer`, default BelowSeries).
    pub layer: AxisLayer,
    /// False to hide the axis; it still maps values (C# `IsAxisVisible`, true).
    pub is_axis_visible: bool,
    /// False to stop panning (C# `IsPanEnabled`, true).
    pub is_pan_enabled: bool,
    /// False to stop zooming (C# `IsZoomEnabled`, true).
    pub is_zoom_enabled: bool,
    /// True to draw the axis where the first perpendicular XY axis has the value 0, held inside
    /// the plot area (C# `PositionAtZeroCrossing`); the space round the plot area is reserved as
    /// usual. When the perpendicular axis is at the zero crossing too, the value 0 gets no
    /// label, major tick or major gridline on either.
    pub position_at_zero_crossing: bool,
    /// True to draw each gridline (major, minor, extra) over the screen range of every
    /// perpendicular XY axis instead of across the whole plot area (C# `CropGridlines`).
    pub crop_gridlines: bool,
    /// True to clip the title to `title_clipping_length` of the axis length (C# `ClipTitle`).
    pub clip_title: bool,
    /// True for labels such as 5·10⁴ (C# `UseSuperExponentialFormat`): 0 in the label format,
    /// any other value as mantissa (in `string_format`; empty: the shortest text) times a power
    /// of ten, drawn with a superscript exponent; a mantissa of exactly "1" is left out.
    pub use_super_exponential_format: bool,
    /// Where the axis starts, a fraction 0..1 of the plot area (C# `StartPosition`, 0). An axis
    /// is REVERSED when its start lies beyond its end ([`AxisCommon::is_reversed`]).
    pub start_position: f64,
    /// Where the axis ends, a fraction 0..1 of the plot area (C# `EndPosition`, 1).
    pub end_position: f64,
    /// The rotation of the labels in degrees (C# `Angle`, 0).
    pub angle: f64,
    /// Screen units between the plot area and the axis (C# `AxisDistance`, 0).
    pub axis_distance: f64,
    /// Screen units between the ticks and the labels (C# `AxisTickToLabelDistance`, 4).
    pub axis_tick_to_label_distance: f64,
    /// Screen units kept outside the title (C# `AxisTitleDistance`, 4).
    pub axis_title_distance: f64,
    /// Where the title sits along the axis, 0..1 (C# `TitlePosition`, 0.5).
    pub title_position: f64,
    /// The fraction of the axis length the title is clipped to (C# `TitleClippingLength`, 0.9).
    pub title_clipping_length: f64,
    /// The title's font; empty for the axis font (C# `TitleFont`).
    pub title_font: String,
    /// The title's font size; NaN for the axis font size (C# `TitleFontSize`).
    pub title_font_size: f64,
    /// The title's font weight (C# `TitleFontWeight`, 400).
    pub title_font_weight: f64,
    /// Writes the labels instead of the number format (C# `LabelFormatter`).
    pub label_formatter: Option<LabelFormatter>,
    /// Accepts or rejects values (C# `FilterFunction`): rejected values break lines.
    pub filter_function: Option<FilterFunction>,
    /// Values at or below this are rejected (C# `FilterMinValue`, default `f64::MIN`): a series
    /// breaks its line there and the value widens no range; ticks and labels are not filtered.
    pub filter_min_value: f64,
    /// Values at or above this are rejected (C# `FilterMaxValue`, default `f64::MAX`).
    pub filter_max_value: f64,
    /// The members every element has (fonts, text colour, tool tip, selection).
    pub element: PlotElementCommon,
    /// What the model computed (read it through the getters).
    pub computed: AxisComputed,
}

/// The values the model computes for an axis in `update` and layout (C#'s read-only axis
/// members). Read them through [`AxisCommon`]'s getters; an axis type of the crate (or a custom
/// axis) sets them through the `set_*` methods of [`AxisCommon`].
#[derive(Clone, Debug)]
pub struct AxisComputed {
    pub(crate) actual_minimum: f64,
    pub(crate) actual_maximum: f64,
    pub(crate) actual_major_step: f64,
    pub(crate) actual_minor_step: f64,
    /// The automatic major step before `minimum_major_step` clamped it (the minor step is
    /// derived from it, as in C#).
    pub(crate) calculated_major_step: f64,
    pub(crate) actual_string_format: String,
    pub(crate) actual_title: String,
    pub(crate) clip_minimum: f64,
    pub(crate) clip_maximum: f64,
    pub(crate) data_minimum: f64,
    pub(crate) data_maximum: f64,
    pub(crate) screen_min: ScreenPoint,
    pub(crate) screen_max: ScreenPoint,
    pub(crate) desired_margin: PlotterThickness,
    pub(crate) scale: f64,
    pub(crate) offset: f64,
    /// The range a pan or zoom chose (C#'s internal view range); NaN when not panned or zoomed.
    pub(crate) view_minimum: f64,
    pub(crate) view_maximum: f64,
    /// The screen coordinates (along the axis) where the actual minimum and maximum are drawn:
    /// the axis ends moved in by the margins and data margins.
    pub(crate) data_screen_min: f64,
    pub(crate) data_screen_max: f64,
    /// The screen length of the axis between its start and end positions (no margins): what
    /// the automatic step is chosen for.
    pub(crate) screen_length: f64,
    /// Screen units between the plot area edge and the axis line: the lower tiers' sizes and
    /// tier distances on the axis' side.
    pub(crate) position_tier_min_shift: f64,
    /// The size of the axis' tier (the largest desired margin of its tier on its side).
    pub(crate) position_tier_size: f64,
    /// Where the axis line of the tier is drawn, from the plot area edge (observed in .NET: the
    /// lower tiers' sizes and the distances between them, LESS one `axis_tier_distance` for every
    /// tier but the innermost - the tiers are drawn flush and the distance ends up outside).
    pub(crate) position_tier_line_shift: f64,
    /// The model's `axis_tier_distance` at the last layout (the title's inset from the outer
    /// edge of its tier, as observed).
    pub(crate) axis_tier_distance: f64,
    /// The largest label size measured last (for the label positions).
    pub(crate) max_label_size: crate::PlotterSize,
    /// The plot area the axis was last placed in (by the default placement,
    /// [`defaults::update_transform`](super::defaults::update_transform)): the default pan / zoom
    /// of an axis with a transform of its own place it again there at once.
    pub(crate) last_plot_area: Option<crate::PlotterRect>,
    /// The identity the plot animations give the axis (`crate::animation`; 0 until they see it).
    pub(crate) animation_id: u64,
}

impl Default for AxisComputed {
    fn default() -> AxisComputed {
        AxisComputed {
            actual_minimum: 0.0,
            actual_maximum: 0.0,
            actual_major_step: 0.0,
            actual_minor_step: 0.0,
            calculated_major_step: 0.0,
            actual_string_format: String::new(),
            actual_title: String::new(),
            clip_minimum: 0.0,
            clip_maximum: 0.0,
            data_minimum: f64::NAN,
            data_maximum: f64::NAN,
            screen_min: ScreenPoint::default(),
            screen_max: ScreenPoint::default(),
            desired_margin: PlotterThickness::ZERO,
            scale: 0.0,
            offset: 0.0,
            view_minimum: f64::NAN,
            view_maximum: f64::NAN,
            data_screen_min: 0.0,
            data_screen_max: 0.0,
            screen_length: 0.0,
            position_tier_min_shift: 0.0,
            position_tier_size: 0.0,
            position_tier_line_shift: 0.0,
            axis_tier_distance: 4.0,
            max_label_size: crate::PlotterSize::EMPTY,
            last_plot_area: None,
            animation_id: 0,
        }
    }
}

impl Default for AxisCommon {
    fn default() -> AxisCommon {
        AxisCommon {
            position: AxisPosition::Left,
            position_tier: 0,
            key: String::new(),
            title: String::new(),
            unit: String::new(),
            string_format: String::new(),
            title_format_string: "{0} [{1}]".to_string(),
            minimum: f64::NAN,
            maximum: f64::NAN,
            absolute_minimum: f64::MIN,
            absolute_maximum: f64::MAX,
            minimum_range: 0.0,
            maximum_range: f64::INFINITY,
            major_step: f64::NAN,
            minor_step: f64::NAN,
            minimum_major_step: 0.0,
            minimum_minor_step: 0.0,
            minimum_major_interval_count: 2.0,
            maximum_major_interval_count: f64::MAX,
            interval_length: 60.0,
            minimum_padding: 0.01,
            maximum_padding: 0.01,
            minimum_margin: 0.0,
            maximum_margin: 0.0,
            minimum_data_margin: 0.0,
            maximum_data_margin: 0.0,
            major_gridline_style: LineStyle::None,
            minor_gridline_style: LineStyle::None,
            axisline_style: LineStyle::None,
            extra_gridline_style: LineStyle::Solid,
            major_gridline_color: PlotterColor::from_argb(0x40, 0, 0, 0),
            minor_gridline_color: PlotterColor::from_argb(0x20, 0, 0, 0),
            axisline_color: PlotterColors::BLACK,
            tickline_color: PlotterColors::BLACK,
            minor_tickline_color: PlotterColors::AUTOMATIC,
            extra_gridline_color: PlotterColors::BLACK,
            title_color: PlotterColors::AUTOMATIC,
            major_gridline_thickness: 1.0,
            minor_gridline_thickness: 1.0,
            axisline_thickness: 1.0,
            extra_gridline_thickness: 1.0,
            major_tick_size: 7.0,
            minor_tick_size: 4.0,
            extra_gridlines: Vec::new(),
            tick_style: TickStyle::Outside,
            layer: AxisLayer::BelowSeries,
            is_axis_visible: true,
            is_pan_enabled: true,
            is_zoom_enabled: true,
            position_at_zero_crossing: false,
            crop_gridlines: false,
            clip_title: true,
            use_super_exponential_format: false,
            start_position: 0.0,
            end_position: 1.0,
            angle: 0.0,
            axis_distance: 0.0,
            axis_tick_to_label_distance: 4.0,
            axis_title_distance: 4.0,
            title_position: 0.5,
            title_clipping_length: 0.9,
            title_font: String::new(),
            title_font_size: f64::NAN,
            title_font_weight: 400.0,
            label_formatter: None,
            filter_function: None,
            filter_min_value: f64::MIN,
            filter_max_value: f64::MAX,
            element: PlotElementCommon::default(),
            computed: AxisComputed::default(),
        }
    }
}

impl fmt::Debug for AxisCommon {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("AxisCommon")
            .field("position", &self.position)
            .field("key", &self.key)
            .field("title", &self.title)
            .field("minimum", &self.minimum)
            .field("maximum", &self.maximum)
            .field("computed", &self.computed)
            .finish_non_exhaustive()
    }
}

impl Deref for AxisCommon {
    type Target = PlotElementCommon;
    fn deref(&self) -> &PlotElementCommon {
        &self.element
    }
}

impl DerefMut for AxisCommon {
    fn deref_mut(&mut self) -> &mut PlotElementCommon {
        &mut self.element
    }
}

impl AxisCommon {
    /// Common members at a position, the rest default.
    pub fn at(position: AxisPosition) -> AxisCommon {
        AxisCommon { position, ..AxisCommon::default() }
    }

    /// True for Top and Bottom axes (C# `IsHorizontal()`).
    pub fn is_horizontal(&self) -> bool {
        matches!(self.position, AxisPosition::Top | AxisPosition::Bottom)
    }

    /// True for Left and Right axes (C# `IsVertical()`).
    pub fn is_vertical(&self) -> bool {
        matches!(self.position, AxisPosition::Left | AxisPosition::Right)
    }

    /// True when the start position lies beyond the end position (C# `IsReversed`, read-only:
    /// reverse an axis with `start_position = 1.0, end_position = 0.0`).
    pub fn is_reversed(&self) -> bool {
        self.start_position > self.end_position
    }

    /// The actual minimum, after `update` (C# `ActualMinimum`).
    pub fn actual_minimum(&self) -> f64 {
        self.computed.actual_minimum
    }

    /// The actual maximum, after `update` (C# `ActualMaximum`).
    pub fn actual_maximum(&self) -> f64 {
        self.computed.actual_maximum
    }

    /// The major step, after layout (C# `ActualMajorStep`).
    pub fn actual_major_step(&self) -> f64 {
        self.computed.actual_major_step
    }

    /// The minor step, after layout (C# `ActualMinorStep`).
    pub fn actual_minor_step(&self) -> f64 {
        self.computed.actual_minor_step
    }

    /// The number format of the labels, after layout (C# `ActualStringFormat`).
    pub fn actual_string_format(&self) -> &str {
        &self.computed.actual_string_format
    }

    /// The title with its unit, after layout (C# `ActualTitle`).
    pub fn actual_title(&self) -> &str {
        &self.computed.actual_title
    }

    /// The lowest value drawn inside the axis' ends (C# `ClipMinimum`).
    pub fn clip_minimum(&self) -> f64 {
        self.computed.clip_minimum
    }

    /// The highest value drawn inside the axis' ends (C# `ClipMaximum`).
    pub fn clip_maximum(&self) -> f64 {
        self.computed.clip_maximum
    }

    /// The lowest value the series included, NaN for none (C# `DataMinimum`).
    pub fn data_minimum(&self) -> f64 {
        self.computed.data_minimum
    }

    /// The highest value the series included, NaN for none (C# `DataMaximum`).
    pub fn data_maximum(&self) -> f64 {
        self.computed.data_maximum
    }

    /// The axis' top-left screen point (C# `ScreenMin`): x of the start end of a horizontal
    /// axis, y of the END end of a vertical one (the top, when not reversed), margins included.
    pub fn screen_min(&self) -> ScreenPoint {
        self.computed.screen_min
    }

    /// The axis' bottom-right screen point (C# `ScreenMax`).
    pub fn screen_max(&self) -> ScreenPoint {
        self.computed.screen_max
    }

    /// The margin the axis needs outside the plot area (C# `DesiredMargin`), after layout.
    pub fn desired_margin(&self) -> PlotterThickness {
        self.computed.desired_margin
    }

    /// Screen units per data unit, negative for a vertical axis that is not reversed (C#
    /// `Scale`): `screen = (value - offset) * scale`.
    pub fn scale(&self) -> f64 {
        self.computed.scale
    }

    /// The value at screen coordinate 0 (C# `Offset`).
    pub fn offset(&self) -> f64 {
        self.computed.offset
    }

    /// The pan / zoom range in force, or None when the axis shows its own range.
    pub fn view_range(&self) -> Option<(f64, f64)> {
        if self.computed.view_minimum.is_nan() || self.computed.view_maximum.is_nan() {
            None
        } else {
            Some((self.computed.view_minimum, self.computed.view_maximum))
        }
    }

    /// Sets the pan / zoom VIEW range (what a pan or zoom sets; it wins over `minimum` /
    /// `maximum` and the data until [`Axis::reset`](super::Axis::reset)) and the actual range to
    /// it, with the LINEAR scale and offset for it - no zoom or pan gate, no absolute limits (no
    /// C# counterpart: C#'s view range is internal). A range that cannot be shown (not finite, no
    /// width, beyond the resolution of a double) is refused: `false`, nothing changes. An axis
    /// with a transform of its own then places itself again (its `update_transform`); the
    /// trait's default pan and zoom do that for you.
    pub fn set_view_range(&mut self, minimum: f64, maximum: f64) -> bool {
        super::axis_transform::set_view(self, minimum.min(maximum), minimum.max(maximum))
    }

    /// The plot area the axis was last placed in by the default placement
    /// ([`defaults::update_transform`](super::defaults::update_transform)); `None` before the
    /// first layout.
    pub fn last_plot_area(&self) -> Option<crate::PlotterRect> {
        self.computed.last_plot_area
    }

    /// Sets the actual range (for an axis type's own range resolution or a custom axis).
    pub fn set_actual_max_min(&mut self, minimum: f64, maximum: f64) {
        self.computed.actual_minimum = minimum;
        self.computed.actual_maximum = maximum;
        self.computed.clip_minimum = minimum;
        self.computed.clip_maximum = maximum;
    }

    /// Sets the steps (for an axis type's own interval calculation or a custom axis).
    pub fn set_actual_steps(&mut self, major: f64, minor: f64) {
        self.computed.actual_major_step = major;
        self.computed.actual_minor_step = minor;
    }

    /// Sets the label number format in force (for an axis type's own default format).
    pub fn set_actual_string_format(&mut self, format: impl Into<String>) {
        self.computed.actual_string_format = format.into();
    }

    /// Sets the title with its unit (for a custom axis' own intervals; [`defaults::apply_intervals`](super::defaults::apply_intervals) sets it).
    pub fn set_actual_title(&mut self, title: impl Into<String>) {
        self.computed.actual_title = title.into();
    }

    /// Sets the transform's scale and offset (`screen = (value - offset) * scale` for a linear
    /// axis; a non-linear custom axis keeps its own meaning, used by its own `transform`).
    pub fn set_scale_and_offset(&mut self, scale: f64, offset: f64) {
        self.computed.scale = scale;
        self.computed.offset = offset;
    }

    /// Sets the range of values drawn inside the axis' ends (C# `ClipMinimum` / `ClipMaximum`;
    /// ticks and labels are taken inside it), in either order.
    pub fn set_clip_range(&mut self, minimum: f64, maximum: f64) {
        self.computed.clip_minimum = minimum.min(maximum);
        self.computed.clip_maximum = minimum.max(maximum);
    }

    /// Sets the axis' screen extent (C# `ScreenMin` / `ScreenMax`; see their getters).
    pub fn set_screen_extent(&mut self, screen_min: ScreenPoint, screen_max: ScreenPoint) {
        self.computed.screen_min = screen_min;
        self.computed.screen_max = screen_max;
    }

    /// The screen coordinates along the axis where the actual minimum and maximum are drawn
    /// (the ends moved in by the margins and data margins), after `update_transform`.
    pub fn data_screen_range(&self) -> (f64, f64) {
        (self.computed.data_screen_min, self.computed.data_screen_max)
    }

    /// Sets where the actual minimum and maximum are drawn along the axis.
    pub fn set_data_screen_range(&mut self, minimum: f64, maximum: f64) {
        self.computed.data_screen_min = minimum;
        self.computed.data_screen_max = maximum;
    }

    /// The screen length between the start and end positions (no margins): what the automatic
    /// step is chosen for.
    pub fn screen_length(&self) -> f64 {
        self.computed.screen_length
    }

    /// Sets the screen length the automatic step is chosen for.
    pub fn set_screen_length(&mut self, length: f64) {
        self.computed.screen_length = length;
    }

    /// The automatic major step before `minimum_major_step` raised it (the minor step is derived
    /// from it), after `update_intervals`.
    pub fn calculated_major_step(&self) -> f64 {
        self.computed.calculated_major_step
    }

    /// Sets the calculated major step (for a custom axis' own intervals).
    pub fn set_calculated_major_step(&mut self, step: f64) {
        self.computed.calculated_major_step = step;
    }

    /// Sets the desired margin (for a custom axis' own measuring).
    pub fn set_desired_margin(&mut self, margin: PlotterThickness) {
        self.computed.desired_margin = margin;
    }

    /// Widens the data range to include a value (the default body of C#'s `Include`; NaN is
    /// ignored).
    pub fn include_in_data_range(&mut self, value: f64) {
        if value.is_nan() {
            return;
        }
        let c = &mut self.computed;
        c.data_minimum = if c.data_minimum.is_nan() { value } else { c.data_minimum.min(value) };
        c.data_maximum = if c.data_maximum.is_nan() { value } else { c.data_maximum.max(value) };
    }

    /// Forgets the data range (C# `ResetDataMaxMin`).
    pub fn reset_data_range(&mut self) {
        self.computed.data_minimum = f64::NAN;
        self.computed.data_maximum = f64::NAN;
    }

    /// The default validity test (C# `IsValidValue` of the base axis): a finite number STRICTLY
    /// inside the filter range (observed: `filter_min_value = 2` rejects 2) that the filter
    /// function accepts. Labels and ticks are not filtered (observed); data points are.
    pub fn is_valid_value_default(&self, value: f64) -> bool {
        value.is_finite() && value > self.filter_min_value && value < self.filter_max_value && self.filter_function.as_ref().is_none_or(|f| f(value))
    }

    /// The font the labels are drawn with (the axis font, else the model's default).
    pub(crate) fn label_font_size(&self, defaults: &crate::model::ModelDefaults<'_>) -> f64 {
        self.element.actual_font_size(defaults)
    }

    /// The title's font size (the title font size, else the label font size).
    pub(crate) fn actual_title_font_size(&self, defaults: &crate::model::ModelDefaults<'_>) -> f64 {
        if self.title_font_size.is_nan() {
            self.label_font_size(defaults)
        } else {
            self.title_font_size
        }
    }

    /// The title's font (the title font, else the axis font, else the model's default).
    pub(crate) fn actual_title_font<'a>(&'a self, defaults: &crate::model::ModelDefaults<'a>) -> Option<&'a str> {
        if !self.title_font.is_empty() {
            Some(&self.title_font)
        } else {
            self.element.actual_font(defaults)
        }
    }

    /// The label text of a value without a label formatter (the body of C#'s `FormatValue` of a
    /// numeric axis): the number in the actual string format, or with
    /// `use_super_exponential_format` the super-exponential markup `m·10^{e}` (drawn as math
    /// text by the axis renderer). An untranslatable format string gives the shortest number.
    pub fn format_number_label(&self, x: f64) -> String {
        let format = if self.computed.actual_string_format.is_empty() { self.string_format.as_str() } else { self.computed.actual_string_format.as_str() };
        if self.use_super_exponential_format {
            return super::super_exponential::super_exponential_text(x, format, &self.string_format);
        }
        crate::utilities::format_number(x, format).unwrap_or_else(|_| crate::utilities::format_number(x, "").unwrap_or_default())
    }

    /// The title with the unit through `title_format_string` (C# `ActualTitle`): the plain title
    /// when there is no unit.
    pub(crate) fn compute_actual_title(&self) -> String {
        if self.unit.is_empty() {
            return self.title.clone();
        }
        crate::utilities::format_composite(&self.title_format_string, &[&self.title, &self.unit]).unwrap_or_else(|_| format!("{} [{}]", self.title, self.unit))
    }
}
