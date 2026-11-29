//! Legends (C# namespace `CodeBrix.Plotter.Legends`): the [`LegendBase`] trait, the shared
//! [`LegendBaseCommon`] members (C# `LegendBase`, with the observed C# defaults) and the legend
//! enumerations.
//!
//! [`Legend`] is the library's legend (twelve positions, inside / outside, orientation, item
//! order, symbol placement, columns and rows, group names, maximum sizes, hit-testing of its
//! items); its arithmetic is public in [`legend_layout`] for a legend of your own. The model
//! reserves the space an outside legend asks for ([`LegendBase::reserve_space`], called in every
//! layout pass) and draws the legends last, in collection order.

use std::any::Any;
use std::ops::{Deref, DerefMut};

use crate::model::{ElementCollection, ElementDowncast, ElementHit, HitTestArguments, IntoElement, PlotContext, PlotElementCommon};
use crate::rendering::RenderContext;
use crate::series::Series;
use crate::{HorizontalAlignment, PlotterColor, PlotterColors, PlotterError, PlotterRect, PlotterSize, PlotterThickness, ScreenPoint, SelectionMode};

mod legend;
pub mod legend_layout;

pub use legend::{Legend, LegendLayoutComputed};
pub use legend_layout::{LegendEntry, LegendLayout};

#[cfg(test)]
pub(crate) mod tests_support;
#[cfg(test)]
mod tests_catalogue;
#[cfg(test)]
mod tests_legend;
#[cfg(test)]
mod tests_observed_legends;

/// Where a legend sits (C# `LegendPosition`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum LegendPosition {
    /// Top, at the left.
    TopLeft,
    /// Top, centred.
    TopCenter,
    /// Top, at the right.
    TopRight,
    /// Bottom, at the left.
    BottomLeft,
    /// Bottom, centred.
    BottomCenter,
    /// Bottom, at the right.
    BottomRight,
    /// Left side, at the top.
    LeftTop,
    /// Left side, in the middle.
    LeftMiddle,
    /// Left side, at the bottom.
    LeftBottom,
    /// Right side, at the top (the default).
    #[default]
    RightTop,
    /// Right side, in the middle.
    RightMiddle,
    /// Right side, at the bottom.
    RightBottom,
}

/// Inside or outside the plot area (C# `LegendPlacement`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum LegendPlacement {
    /// Inside the plot area (the default).
    #[default]
    Inside,
    /// Outside, taking space from the plot area.
    Outside,
}

/// How the items run (C# `LegendOrientation`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum LegendOrientation {
    /// In rows.
    Horizontal,
    /// In columns (the default).
    #[default]
    Vertical,
}

/// The order of the items (C# `LegendItemOrder`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum LegendItemOrder {
    /// The series' order (the default).
    #[default]
    Normal,
    /// The reverse order.
    Reverse,
}

/// Which side of the text the symbol is on (C# `LegendSymbolPlacement`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum LegendSymbolPlacement {
    /// Left of the text (the default).
    #[default]
    Left,
    /// Right of the text.
    Right,
}

/// The members every legend has (C# `LegendBase`), with the C# defaults observed on a new C#
/// `Legend` (`OBSERVED.md`). Each legend type holds one as its `legend`
/// field and dereferences to it.
#[derive(Clone, Debug)]
pub struct LegendBaseCommon {
    /// The key series name the legend by (C# `Key`; a series' `legend_key`).
    pub key: String,
    /// The legend's title (C# `LegendTitle`).
    pub legend_title: String,
    /// The items' font; empty for the element font (C# `LegendFont`).
    pub legend_font: String,
    /// The title's font (C# `LegendTitleFont`).
    pub legend_title_font: String,
    /// False to hide this legend (C# `IsLegendVisible`, true).
    pub is_legend_visible: bool,
    /// True to let an outside legend use the full extent of its side (C# `AllowUseFullExtent`).
    pub allow_use_full_extent: bool,
    /// True to list invisible series too (C# `ShowInvisibleSeries`, true).
    pub show_invisible_series: bool,
    /// Where (C# `LegendPosition`, RightTop).
    pub legend_position: LegendPosition,
    /// Inside or outside (C# `LegendPlacement`, Inside).
    pub legend_placement: LegendPlacement,
    /// Rows or columns (C# `LegendOrientation`, Vertical).
    pub legend_orientation: LegendOrientation,
    /// Item order (C# `LegendItemOrder`, Normal).
    pub legend_item_order: LegendItemOrder,
    /// Symbol side (C# `LegendSymbolPlacement`, Left).
    pub legend_symbol_placement: LegendSymbolPlacement,
    /// Item alignment (C# `LegendItemAlignment`, Left).
    pub legend_item_alignment: HorizontalAlignment,
    /// Background (C# `LegendBackground`, Undefined).
    pub legend_background: PlotterColor,
    /// Border colour (C# `LegendBorder`, Undefined).
    pub legend_border: PlotterColor,
    /// Item text colour; Automatic for the text colour (C# `LegendTextColor`).
    pub legend_text_color: PlotterColor,
    /// Title colour; Automatic for the text colour (C# `LegendTitleColor`).
    pub legend_title_color: PlotterColor,
    /// Border thickness (C# `LegendBorderThickness`, 1).
    pub legend_border_thickness: f64,
    /// Padding inside the border (C# `LegendPadding`, 8).
    pub legend_padding: f64,
    /// Margin outside the border (C# `LegendMargin`, 8).
    pub legend_margin: f64,
    /// Space between items in a row (C# `LegendItemSpacing`, 24).
    pub legend_item_spacing: f64,
    /// Space between lines (C# `LegendLineSpacing`, 0).
    pub legend_line_spacing: f64,
    /// Space between columns (C# `LegendColumnSpacing`, 8).
    pub legend_column_spacing: f64,
    /// Symbol length (C# `LegendSymbolLength`, 16).
    pub legend_symbol_length: f64,
    /// Space between symbol and text (C# `LegendSymbolMargin`, 4).
    pub legend_symbol_margin: f64,
    /// Item font size; NaN for the element font size (C# `LegendFontSize`).
    pub legend_font_size: f64,
    /// Item font weight (C# `LegendFontWeight`, 400).
    pub legend_font_weight: f64,
    /// Title font size; NaN for the item font size (C# `LegendTitleFontSize`).
    pub legend_title_font_size: f64,
    /// Title font weight (C# `LegendTitleFontWeight`, 700).
    pub legend_title_font_weight: f64,
    /// The largest width; NaN for no limit (C# `LegendMaxWidth`).
    pub legend_max_width: f64,
    /// The largest height; NaN for no limit (C# `LegendMaxHeight`).
    pub legend_max_height: f64,
    /// The members every element has (C# Legend's selection mode defaults to Single).
    pub element: PlotElementCommon,
    /// What the legend computed (read through the getters).
    pub computed: LegendComputed,
}

/// What a legend computes in layout (C#'s read-only `LegendArea` and `LegendSize`): read through
/// [`LegendBaseCommon::legend_area`] / [`legend_size`](LegendBaseCommon::legend_size); a legend
/// type of your own sets them with [`LegendBaseCommon::set_legend_area`] /
/// [`set_legend_size`](LegendBaseCommon::set_legend_size).
#[derive(Clone, Debug, Default)]
pub struct LegendComputed {
    pub(crate) legend_area: PlotterRect,
    pub(crate) legend_size: PlotterSize,
}

impl Default for LegendBaseCommon {
    fn default() -> LegendBaseCommon {
        LegendBaseCommon {
            key: String::new(),
            legend_title: String::new(),
            legend_font: String::new(),
            legend_title_font: String::new(),
            is_legend_visible: true,
            allow_use_full_extent: false,
            show_invisible_series: true,
            legend_position: LegendPosition::RightTop,
            legend_placement: LegendPlacement::Inside,
            legend_orientation: LegendOrientation::Vertical,
            legend_item_order: LegendItemOrder::Normal,
            legend_symbol_placement: LegendSymbolPlacement::Left,
            legend_item_alignment: HorizontalAlignment::Left,
            legend_background: PlotterColors::UNDEFINED,
            legend_border: PlotterColors::UNDEFINED,
            legend_text_color: PlotterColors::AUTOMATIC,
            legend_title_color: PlotterColors::AUTOMATIC,
            legend_border_thickness: 1.0,
            legend_padding: 8.0,
            legend_margin: 8.0,
            legend_item_spacing: 24.0,
            legend_line_spacing: 0.0,
            legend_column_spacing: 8.0,
            legend_symbol_length: 16.0,
            legend_symbol_margin: 4.0,
            legend_font_size: f64::NAN,
            legend_font_weight: 400.0,
            legend_title_font_size: f64::NAN,
            legend_title_font_weight: 700.0,
            legend_max_width: f64::NAN,
            legend_max_height: f64::NAN,
            element: PlotElementCommon { selection_mode: SelectionMode::Single, ..PlotElementCommon::default() },
            computed: LegendComputed::default(),
        }
    }
}

impl Deref for LegendBaseCommon {
    type Target = PlotElementCommon;
    fn deref(&self) -> &PlotElementCommon {
        &self.element
    }
}

impl DerefMut for LegendBaseCommon {
    fn deref_mut(&mut self) -> &mut PlotElementCommon {
        &mut self.element
    }
}

impl LegendBaseCommon {
    /// The legend's rectangle after layout (C# `LegendArea`).
    pub fn legend_area(&self) -> PlotterRect {
        self.computed.legend_area
    }

    /// The legend's size after measuring (C# `LegendSize`).
    pub fn legend_size(&self) -> PlotterSize {
        self.computed.legend_size
    }

    /// Sets the legend's rectangle (what a legend type does in its layout; the default
    /// `is_point_in_legend` and the model read it).
    ///
    /// ```
    /// use codebrix_plotter::legends::LegendBaseCommon;
    /// use codebrix_plotter::{PlotterRect, PlotterSize};
    ///
    /// let mut legend = LegendBaseCommon::default();
    /// legend.set_legend_size(PlotterSize::new(80.0, 40.0));
    /// legend.set_legend_area(PlotterRect::new(500.0, 10.0, 80.0, 40.0));
    /// assert_eq!(legend.legend_area(), PlotterRect::new(500.0, 10.0, 80.0, 40.0));
    /// assert_eq!(legend.legend_size(), PlotterSize::new(80.0, 40.0));
    /// ```
    pub fn set_legend_area(&mut self, area: PlotterRect) {
        self.computed.legend_area = area;
    }

    /// Sets the legend's measured size (what a legend type does in its layout).
    pub fn set_legend_size(&mut self, size: PlotterSize) {
        self.computed.legend_size = size;
    }
}

/// A legend (C# abstract class `LegendBase`). Implement it for a legend of your own: hold a
/// [`LegendBaseCommon`], return it from `common` / `common_mut`, `self` from `as_any` /
/// `as_any_mut`, and implement [`render`](Self::render).
///
/// The model calls, for each legend whose `is_legend_visible` is true while the model's
/// `is_legend_visible` is true: at layout, before the axes are measured,
/// [`reserve_space`](Self::reserve_space) (an OUTSIDE legend returns the margin it needs on its
/// side, which the model takes off the plot-and-axis area); at render, last,
/// [`render`](Self::render) with the series (each series draws its own symbol through
/// [`Series::render_legend`]). A series belongs to every legend whose `key` equals its
/// `legend_key` (an empty key matches an empty key only - observed).
pub trait LegendBase {
    /// The shared members.
    fn common(&self) -> &LegendBaseCommon;
    /// The shared members, mutable.
    fn common_mut(&mut self) -> &mut LegendBaseCommon;
    /// The legend as `Any`, for typed access.
    fn as_any(&self) -> &dyn Any;
    /// The legend as `Any`, mutable.
    fn as_any_mut(&mut self) -> &mut dyn Any;

    /// The space an outside legend takes from the plot-and-axis area, per side (zero for an
    /// inside legend; zero by default). The model calls it in every layout pass: `available` is
    /// the plot area as that pass estimates it (with the other legends' reservations and the
    /// axes' margins of the pass before), `ctx.plot_and_axis_area` the plot-and-axis area before
    /// any legend took from it. On one side the largest reservation counts.
    fn reserve_space(&mut self, _rc: &mut dyn RenderContext, _ctx: &PlotContext<'_>, _series: &ElementCollection<dyn Series>, _available: PlotterRect) -> PlotterThickness {
        PlotterThickness::ZERO
    }

    /// Lays out and draws the legend and its items (C# `RenderLegends`).
    fn render(&mut self, rc: &mut dyn RenderContext, ctx: &PlotContext<'_>, series: &ElementCollection<dyn Series>) -> Result<(), PlotterError>;

    /// True when a screen point lies in the legend (C# `Legend.IsPointInLegend`).
    fn is_point_in_legend(&self, point: ScreenPoint) -> bool {
        self.common().computed.legend_area.contains_point(point)
    }

    /// Hit-tests the legend (C# `Element.HitTest`): the library's legend answers the item under
    /// the point; no hit by default.
    fn hit_test(&self, _ctx: &PlotContext<'_>, _args: &HitTestArguments) -> Option<ElementHit> {
        None
    }
}

impl<'a> dyn LegendBase + 'a {
    /// The legend as its concrete type.
    pub fn downcast_ref<T: LegendBase + 'static>(&self) -> Option<&T> {
        self.as_any().downcast_ref::<T>()
    }

    /// The legend as its concrete type, mutable.
    pub fn downcast_mut<T: LegendBase + 'static>(&mut self) -> Option<&mut T> {
        self.as_any_mut().downcast_mut::<T>()
    }
}

impl ElementDowncast for dyn LegendBase {
    fn element_as_any(&self) -> &dyn Any {
        self.as_any()
    }
    fn element_as_any_mut(&mut self) -> &mut dyn Any {
        self.as_any_mut()
    }
}

impl<L: LegendBase + 'static> IntoElement<dyn LegendBase> for L {
    fn into_element(self) -> Box<dyn LegendBase> {
        Box::new(self)
    }
}

impl IntoElement<dyn LegendBase> for Box<dyn LegendBase> {
    fn into_element(self) -> Box<dyn LegendBase> {
        self
    }
}
