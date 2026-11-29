//! `PlotContext` and `ModelDefaults`: the read-only view of a model that an element is handed
//! while it renders, hit-tests or finds its nearest point.

use super::ElementCollection;
use crate::axes::Axis;
use crate::{EdgeRenderingMode, PlotType, PlotterColor, PlotterRect};

/// The model-wide defaults an element falls back on (fonts, colours, edge rendering).
#[derive(Clone, Copy, Debug)]
pub struct ModelDefaults<'a> {
    /// The model's default font family; empty for the render context's default font.
    pub default_font: &'a str,
    /// The model's default font size.
    pub default_font_size: f64,
    /// The model's text colour.
    pub text_color: PlotterColor,
    /// The colour selected elements are drawn in.
    pub selection_color: PlotterColor,
    /// The model's edge rendering mode.
    pub edge_rendering_mode: EdgeRenderingMode,
    /// The plot type.
    pub plot_type: PlotType,
}

/// What an element may read of its model while it draws or answers a query (C# elements reach
/// the model through their `PlotModel` back-pointer; here the model hands this over instead):
/// the axes - resolved, laid out, with their transforms - the areas and the defaults.
#[derive(Clone, Copy, Debug)]
pub struct PlotContext<'a> {
    /// The model's axes; an element finds its own by the indices the model resolved.
    pub axes: &'a ElementCollection<dyn Axis>,
    /// The whole rectangle the model is drawn into (C# `PlotBounds`).
    pub plot_bounds: PlotterRect,
    /// The plot area and the axes around it (C# `PlotAndAxisArea`).
    pub plot_and_axis_area: PlotterRect,
    /// The plot area (C# `PlotArea`).
    pub plot_area: PlotterRect,
    /// The model's defaults.
    pub defaults: ModelDefaults<'a>,
}

impl<'a> PlotContext<'a> {
    /// The axis at an index, if any.
    pub fn axis(&self, index: Option<usize>) -> Option<&'a dyn Axis> {
        index.and_then(|i| self.axes.get(i))
    }

    /// The rectangle between two axes' screen ranges (C# `PlotElementUtilities.GetClippingRect`
    /// of an XY element): the x axis' extent across, the y axis' extent down (swapped for a
    /// transposed element, whose x axis is vertical).
    pub fn clipping_rect(&self, x_axis: Option<usize>, y_axis: Option<usize>) -> Option<PlotterRect> {
        let x = self.axis(x_axis)?;
        let y = self.axis(y_axis)?;
        let (xc, yc) = (x.common(), y.common());
        let (h, v) = if xc.is_vertical() { (yc, xc) } else { (xc, yc) };
        Some(PlotterRect::create(h.screen_min().x, v.screen_min().y, h.screen_max().x, v.screen_max().y))
    }
}
