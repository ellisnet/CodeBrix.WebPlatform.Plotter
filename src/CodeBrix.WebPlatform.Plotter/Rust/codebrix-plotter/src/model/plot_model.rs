//! `PlotModel`: the root object (C# `PlotModel`): its members, defaults and simple queries.
//! Update, layout, render and the interaction helpers are in the sibling files.

use std::fmt;

use super::{ElementCollection, ModelDefaults, PlotContext, PlotterError};
use crate::annotations::Annotation;
use crate::axes::Axis;
use crate::legends::LegendBase;
use crate::rendering::RenderingDecorator;
use crate::series::Series;
use crate::{EdgeRenderingMode, LineStyle, PlotType, PlotterColor, PlotterColors, PlotterRect, PlotterThickness, TitleHorizontalAlignment};

/// The default colour cycle of a model (C# `new PlotModel().DefaultColors`, observed): eleven
/// colours, the first four of the Tango palette, then red, orange, yellow, green, blue, indigo,
/// violet.
pub const DEFAULT_COLORS: [PlotterColor; 11] = [
    PlotterColor::from_rgb(0x4E, 0x9A, 0x06),
    PlotterColor::from_rgb(0xC8, 0x8D, 0x00),
    PlotterColor::from_rgb(0xCC, 0x00, 0x00),
    PlotterColor::from_rgb(0x20, 0x4A, 0x87),
    PlotterColors::RED,
    PlotterColors::ORANGE,
    PlotterColors::YELLOW,
    PlotterColors::GREEN,
    PlotterColors::BLUE,
    PlotterColors::INDIGO,
    PlotterColors::VIOLET,
];

/// A plot (C# `PlotModel`): four element collections - [`axes`](Self::axes),
/// [`series`](Self::series), [`annotations`](Self::annotations), [`legends`](Self::legends) - and
/// the plot-wide appearance. Build it, call [`update`](Self::update), then
/// [`render`](Self::render) into a rectangle of a render context:
///
/// ```
/// use codebrix_plotter::axes::{AxisPosition, LinearAxis};
/// use codebrix_plotter::rendering::RecordingRenderContext;
/// use codebrix_plotter::series::LineSeries;
/// use codebrix_plotter::{DataPoint, PlotModel, PlotterRect};
///
/// let mut model = PlotModel { title: "Hello, plot".into(), ..Default::default() };
/// model.axes.push(LinearAxis::new(AxisPosition::Bottom));
/// model.axes.push(LinearAxis::new(AxisPosition::Left));
/// model.series.push(LineSeries::from_points([DataPoint::new(0.0, 0.0), DataPoint::new(1.0, 3.0), DataPoint::new(2.0, 1.0)]));
/// model.update(true);
/// let mut rc = RecordingRenderContext::new();
/// model.render(&mut rc, PlotterRect::new(0.0, 0.0, 640.0, 400.0));
/// assert!(model.get_last_plot_error().is_none());
/// ```
///
/// C# `Update` and `Render` are explicit `IPlotModel` members needing a cast; here they are plain
/// methods. Text members follow the crate's rule: an empty `String` is C#'s null. There is no
/// `Culture` (numbers are written with the invariant culture, through
/// [`crate::utilities::format_number`]; a label formatter closure is the full escape), no
/// `SyncRoot` (one thread), no `ToCode()`.
pub struct PlotModel {
    /// The title (C# `Title`).
    pub title: String,
    /// The subtitle, below the title (C# `Subtitle`).
    pub subtitle: String,
    /// The title's tool tip (C# `TitleToolTip`).
    pub title_tool_tip: String,
    /// The title's font; empty for the default font (C# `TitleFont`).
    pub title_font: String,
    /// The subtitle's font; empty for the default font (C# `SubtitleFont`).
    pub subtitle_font: String,
    /// The default font of every element: a family registered in the application's font
    /// registry; empty for the registry's first font (C# `DefaultFont`, "Segoe UI" there - this
    /// crate never uses a system font).
    pub default_font: String,
    /// The title's font size (C# `TitleFontSize`, 18).
    pub title_font_size: f64,
    /// The title's font weight (C# `TitleFontWeight`, 700).
    pub title_font_weight: f64,
    /// The subtitle's font size (C# `SubtitleFontSize`, 14).
    pub subtitle_font_size: f64,
    /// The subtitle's font weight (C# `SubtitleFontWeight`, 400).
    pub subtitle_font_weight: f64,
    /// The default font size of every element (C# `DefaultFontSize`, 12).
    pub default_font_size: f64,
    /// Space below the title (and reported above it in the title area) (C# `TitlePadding`, 6).
    pub title_padding: f64,
    /// The fraction of the title area's width the title is clipped to (C#
    /// `TitleClippingLength`, 0.9).
    pub title_clipping_length: f64,
    /// True to clip the title (C# `ClipTitle`, true).
    pub clip_title: bool,
    /// The title colour; Automatic for the text colour (C# `TitleColor`).
    pub title_color: PlotterColor,
    /// The subtitle colour; Automatic for the text colour (C# `SubtitleColor`).
    pub subtitle_color: PlotterColor,
    /// The default text colour (C# `TextColor`, black).
    pub text_color: PlotterColor,
    /// The background of the whole plot (C# `Background`, Undefined). The model does NOT paint
    /// it in `render` (as in C#, where the view or exporter clears with it): the host clears
    /// with it.
    pub background: PlotterColor,
    /// The background of the plot area (C# `PlotAreaBackground`, Undefined: none).
    pub plot_area_background: PlotterColor,
    /// The plot area border colour (C# `PlotAreaBorderColor`, black).
    pub plot_area_border_color: PlotterColor,
    /// Where the title is centred (C# `TitleHorizontalAlignment`).
    pub title_horizontal_alignment: TitleHorizontalAlignment,
    /// Space round the whole plot (C# `Padding`, 8 on each side).
    pub padding: PlotterThickness,
    /// Fixed margins between the plot-and-axis area and the plot area; NaN sides are automatic,
    /// from the axes (C# `PlotMargins`, all NaN).
    pub plot_margins: PlotterThickness,
    /// The plot area border thickness per side (C# `PlotAreaBorderThickness`, 1).
    pub plot_area_border_thickness: PlotterThickness,
    /// XY, Cartesian (equal scales) or Polar (C# `PlotType`).
    pub plot_type: PlotType,
    /// The default edge rendering (C# `EdgeRenderingMode`).
    pub edge_rendering_mode: EdgeRenderingMode,
    /// The automatic colour cycle of the series (C# `DefaultColors`).
    pub default_colors: Vec<PlotterColor>,
    /// True to give invisible series a colour of the cycle too, so colours do not shift when a
    /// series is hidden (C# `AssignColorsToInvisibleSeries`, true).
    pub assign_colors_to_invisible_series: bool,
    /// False to hide every legend (C# `IsLegendVisible`, true).
    pub is_legend_visible: bool,
    /// Space between two tiers of axes (C# `AxisTierDistance`, 4).
    pub axis_tier_distance: f64,
    /// The colour selected elements are drawn in (C# `SelectionColor`, yellow).
    pub selection_color: PlotterColor,
    /// Wraps the render context before drawing (C# `RenderingDecorator`).
    pub rendering_decorator: Option<RenderingDecorator>,
    /// The axes (C# `Axes`).
    pub axes: ElementCollection<dyn Axis>,
    /// The series (C# `Series`).
    pub series: ElementCollection<dyn Series>,
    /// The annotations (C# `Annotations`).
    pub annotations: ElementCollection<dyn Annotation>,
    /// The legends (C# `Legends`).
    pub legends: ElementCollection<dyn LegendBase>,
    /// The plot animations (no C# counterpart): eased pan / zoom / reset, data
    /// transitions, entrance effects - EVERYTHING OFF by default
    /// ([`PlotAnimationOptions`](crate::animation::PlotAnimationOptions)).
    pub animation: crate::animation::PlotAnimationOptions,
    /// What the model computed (read it through the getters).
    pub computed: PlotModelComputed,
}

/// What a model computes in `update` and layout (C#'s read-only `PlotBounds`, `PlotArea`, ...,
/// the default axes and the last errors). Read through [`PlotModel`]'s getters.
#[derive(Clone, Debug, Default)]
pub struct PlotModelComputed {
    pub(crate) plot_bounds: PlotterRect,
    pub(crate) plot_and_axis_area: PlotterRect,
    pub(crate) plot_area: PlotterRect,
    pub(crate) title_area: PlotterRect,
    pub(crate) actual_plot_margins: PlotterThickness,
    pub(crate) default_x_axis: Option<usize>,
    pub(crate) default_y_axis: Option<usize>,
    pub(crate) color_index: usize,
    pub(crate) update_error: Option<PlotterError>,
    pub(crate) render_error: Option<PlotterError>,
    pub(crate) format_error: Option<PlotterError>,
    pub(crate) updated: bool,
    /// The clipping buffers `render` draws through (kept between frames: no allocation).
    pub(crate) clip_buffers: crate::rendering::ClipBuffers,
    /// The animation state (the state machine of `crate::animation`).
    pub(crate) animation: crate::animation::PlotAnimator,
}

impl Default for PlotModel {
    fn default() -> PlotModel {
        PlotModel {
            title: String::new(),
            subtitle: String::new(),
            title_tool_tip: String::new(),
            title_font: String::new(),
            subtitle_font: String::new(),
            default_font: String::new(),
            title_font_size: 18.0,
            title_font_weight: 700.0,
            subtitle_font_size: 14.0,
            subtitle_font_weight: 400.0,
            default_font_size: 12.0,
            title_padding: 6.0,
            title_clipping_length: 0.9,
            clip_title: true,
            title_color: PlotterColors::AUTOMATIC,
            subtitle_color: PlotterColors::AUTOMATIC,
            text_color: PlotterColors::BLACK,
            background: PlotterColors::UNDEFINED,
            plot_area_background: PlotterColors::UNDEFINED,
            plot_area_border_color: PlotterColors::BLACK,
            title_horizontal_alignment: TitleHorizontalAlignment::CenteredWithinPlotArea,
            padding: PlotterThickness::uniform(8.0),
            plot_margins: PlotterThickness::uniform(f64::NAN),
            plot_area_border_thickness: PlotterThickness::uniform(1.0),
            plot_type: PlotType::XY,
            edge_rendering_mode: EdgeRenderingMode::Automatic,
            default_colors: DEFAULT_COLORS.to_vec(),
            assign_colors_to_invisible_series: true,
            is_legend_visible: true,
            axis_tier_distance: 4.0,
            selection_color: PlotterColors::YELLOW,
            rendering_decorator: None,
            axes: ElementCollection::new(),
            series: ElementCollection::new(),
            annotations: ElementCollection::new(),
            legends: ElementCollection::new(),
            animation: crate::animation::PlotAnimationOptions::default(),
            computed: PlotModelComputed::default(),
        }
    }
}

impl fmt::Debug for PlotModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("PlotModel")
            .field("title", &self.title)
            .field("axes", &self.axes)
            .field("series", &self.series)
            .field("annotations", &self.annotations)
            .field("legends", &self.legends)
            .field("computed", &self.computed)
            .finish_non_exhaustive()
    }
}

impl PlotModel {
    /// A model with every member at its default (C# `new PlotModel()`).
    pub fn new() -> PlotModel {
        PlotModel::default()
    }

    /// The rectangle the model was last laid out in (C# `PlotBounds`).
    pub fn plot_bounds(&self) -> PlotterRect {
        self.computed.plot_bounds
    }

    /// The plot area with the axes round it (C# `PlotAndAxisArea`).
    pub fn plot_and_axis_area(&self) -> PlotterRect {
        self.computed.plot_and_axis_area
    }

    /// The plot area (C# `PlotArea`).
    pub fn plot_area(&self) -> PlotterRect {
        self.computed.plot_area
    }

    /// The title area (C# `TitleArea`).
    pub fn title_area(&self) -> PlotterRect {
        self.computed.title_area
    }

    /// The margins in force between the plot-and-axis area and the plot area (C#
    /// `ActualPlotMargins`).
    pub fn actual_plot_margins(&self) -> PlotterThickness {
        self.computed.actual_plot_margins
    }

    /// The width of the plot bounds (C# `Width`).
    pub fn width(&self) -> f64 {
        self.computed.plot_bounds.width
    }

    /// The height of the plot bounds (C# `Height`).
    pub fn height(&self) -> f64 {
        self.computed.plot_bounds.height
    }

    /// The index of the default x axis (C# `DefaultXAxis`): the first horizontal XY axis, after
    /// `update`.
    pub fn default_x_axis_index(&self) -> Option<usize> {
        self.computed.default_x_axis
    }

    /// The index of the default y axis (C# `DefaultYAxis`): the first vertical XY axis.
    pub fn default_y_axis_index(&self) -> Option<usize> {
        self.computed.default_y_axis
    }

    /// The default x axis (C# `DefaultXAxis`).
    pub fn default_x_axis(&self) -> Option<&dyn Axis> {
        self.computed.default_x_axis.and_then(|i| self.axes.get(i))
    }

    /// The default y axis (C# `DefaultYAxis`).
    pub fn default_y_axis(&self) -> Option<&dyn Axis> {
        self.computed.default_y_axis.and_then(|i| self.axes.get(i))
    }

    /// The index of the default colour axis (C# `DefaultColorAxis`): the FIRST colour axis in
    /// `axes` (observed: with a linear and a range colour axis the first added is the default),
    /// the one a series with an empty `color_axis_key` uses; `None` without colour axes. Read
    /// from the collection as it is now (no `update` needed).
    pub fn default_color_axis_index(&self) -> Option<usize> {
        crate::axes::find_color_axis(&self.axes, "").ok().flatten()
    }

    /// The default colour axis (C# `DefaultColorAxis`); see
    /// [`default_color_axis_index`](Self::default_color_axis_index).
    pub fn default_color_axis(&self) -> Option<&dyn Axis> {
        self.default_color_axis_index().and_then(|i| self.axes.get(i))
    }

    /// The index of the axis with a key (C# `GetAxisOrDefault` without the default).
    pub fn get_axis_index(&self, key: &str) -> Option<usize> {
        self.axes.iter().position(|a| a.common().key == key)
    }

    /// The axis with a key (C# `GetAxis`, which throws when there is none).
    pub fn get_axis(&self, key: &str) -> Result<&dyn Axis, PlotterError> {
        self.get_axis_index(key).and_then(|i| self.axes.get(i)).ok_or_else(|| missing_axis(key))
    }

    /// The axis with a key, mutable.
    pub fn get_axis_mut(&mut self, key: &str) -> Result<&mut (dyn Axis + 'static), PlotterError> {
        let i = self.get_axis_index(key).ok_or_else(|| missing_axis(key))?;
        self.axes.get_mut(i).ok_or_else(|| missing_axis(key))
    }

    /// The axis with a key as its concrete type (`model.get_axis_as::<LinearAxis>("y")`).
    pub fn get_axis_as<T: Axis + 'static>(&self, key: &str) -> Option<&T> {
        self.get_axis(key).ok()?.downcast_ref::<T>()
    }

    /// The axis with a key as its concrete type, mutable.
    pub fn get_axis_as_mut<T: Axis + 'static>(&mut self, key: &str) -> Option<&mut T> {
        self.get_axis_mut(key).ok()?.downcast_mut::<T>()
    }

    /// The legend with a key (C# `GetLegend`).
    pub fn get_legend(&self, key: &str) -> Option<&dyn LegendBase> {
        self.legends.iter().find(|l| l.common().key == key)
    }

    /// The legend with a key, mutable.
    pub fn get_legend_mut(&mut self, key: &str) -> Option<&mut (dyn LegendBase + 'static)> {
        let i = self.legends.iter().position(|l| l.common().key == key)?;
        self.legends.get_mut(i)
    }

    /// The legend with a key as its concrete type (`model.get_legend_as::<Legend>("")`).
    pub fn get_legend_as<T: LegendBase + 'static>(&self, key: &str) -> Option<&T> {
        self.get_legend(key)?.downcast_ref::<T>()
    }

    /// The axis with a key, else `default` (C# `GetAxisOrDefault(key, defaultAxis)`; an empty
    /// key gives `default`).
    pub fn get_axis_or_default<'a>(&'a self, key: &str, default: Option<&'a dyn Axis>) -> Option<&'a dyn Axis> {
        if key.is_empty() {
            return default;
        }
        self.get_axis(key).ok().or(default)
    }

    /// The next colour of the default cycle, moving the model's own counter on (C#
    /// `GetDefaultColor()`; `update` starts the cycle afresh each time).
    pub fn get_default_color(&mut self) -> PlotterColor {
        let n = self.default_colors.len();
        let c = if n == 0 { PlotterColors::BLACK } else { self.default_colors[self.computed.color_index % n] };
        self.computed.color_index += 1;
        c
    }

    /// The line style that goes with the colour taken last (C# `GetDefaultLineStyle()`).
    pub fn get_default_line_style(&self) -> LineStyle {
        let n = self.default_colors.len().max(1);
        LineStyle::DEFAULT_CYCLE[(self.computed.color_index.saturating_sub(1) / n) % LineStyle::DEFAULT_CYCLE.len()]
    }

    /// The last error of an update or render, if any (C# `GetLastPlotException()`): errors are
    /// captured, never panicked. An update error is cleared by the next update, a render error
    /// by the next render.
    pub fn get_last_plot_error(&self) -> Option<&PlotterError> {
        self.computed.render_error.as_ref().or(self.computed.update_error.as_ref()).or(self.computed.format_error.as_ref())
    }

    /// The model's defaults as elements see them.
    pub fn defaults(&self) -> ModelDefaults<'_> {
        ModelDefaults {
            default_font: &self.default_font,
            default_font_size: self.default_font_size,
            text_color: self.text_color,
            selection_color: self.selection_color,
            edge_rendering_mode: self.edge_rendering_mode,
            plot_type: self.plot_type,
        }
    }

    /// The read-only context elements are handed (the axes, the areas, the defaults), after
    /// layout: for a caller that asks an element directly (a tracker, a hit test).
    pub fn context(&self) -> PlotContext<'_> {
        PlotContext {
            axes: &self.axes,
            plot_bounds: self.computed.plot_bounds,
            plot_and_axis_area: self.computed.plot_and_axis_area,
            plot_area: self.computed.plot_area,
            defaults: self.defaults(),
        }
    }
}

fn missing_axis(key: &str) -> PlotterError {
    PlotterError::new(format!("cannot find an axis with key \"{key}\": add an axis with that key, or name an existing one"))
}
