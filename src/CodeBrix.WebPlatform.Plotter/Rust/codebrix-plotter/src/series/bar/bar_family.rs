//! What the error, interval and tornado bars share (C# `BarSeriesBase<T>`'s drawing and tracker
//! helpers), as observed in the .NET library (`out_bs4draw.txt`,
//! `out_bs4track.txt`, `out_bs4probe.txt`): a bar's rectangle from its placement along the
//! category axis and its two ends along the value axis, its label (the bar series' placement
//! rules) and the category-series tracker text.

use super::bar_layout::BarPlacement;
use super::bar_series::LabelPlacement;
use crate::axes::Axis;
use crate::model::{ModelDefaults, PlotElementCommon};
use crate::rendering::RenderContext;
use crate::{HorizontalAlignment, PlotterColor, PlotterRect, ScreenPoint, VerticalAlignment};

/// One bar on the screen: its rectangle and its two ends along the value axis (data units) and
/// its middle along the category axis.
#[derive(Clone, Copy, Debug)]
pub(crate) struct BarGeometry {
    pub(crate) rect: PlotterRect,
    pub(crate) base: f64,
    pub(crate) top: f64,
    pub(crate) center: f64,
}

/// The rectangle of a bar from `base` to `top` along the value axis (`x_axis`) in its placement
/// along the category axis (`y_axis`); `None` when it draws nothing (no category, an end that is
/// not a number or that the value axis cannot show). A base the value axis cannot show (0 on a
/// logarithmic axis) is the axis' clip minimum, as for the bar series.
pub(crate) fn bar_geometry(x_axis: &dyn Axis, y_axis: &dyn Axis, placement: &BarPlacement, base: f64, top: f64) -> Option<BarGeometry> {
    placement.category?;
    if !top.is_finite() || !base.is_finite() || !x_axis.is_valid_value(top) {
        return None;
    }
    let base = if x_axis.is_valid_value(base) { base } else { x_axis.common().clip_minimum() };
    let p0 = x_axis.transform_xy(base, placement.position, y_axis);
    let p1 = x_axis.transform_xy(top, placement.position + placement.width, y_axis);
    Some(BarGeometry { rect: PlotterRect::from_points(p0, p1), base, top, center: placement.center() })
}

/// How a bar label looks (the series' members).
pub(crate) struct BarLabelStyle<'a> {
    pub(crate) placement: LabelPlacement,
    pub(crate) margin: f64,
    pub(crate) angle: f64,
    pub(crate) color: PlotterColor,
    pub(crate) element: &'a PlotElementCommon,
}

/// Draws a bar label (the bar series' rules, observed): centred on the bar across it and placed
/// along it - Outside `margin` beyond the end `top`, Inside `margin` inside it, Middle in the
/// middle, Base `margin` inside the base - each offset by half the label's extent along the value
/// axis (its bounding box rotated by the angle). "Beyond" follows `grows_positive` (the bar grows
/// towards larger values). Alignment Center / Middle, rotated by the angle. Empty text draws
/// nothing.
pub(crate) fn draw_bar_label(rc: &mut dyn RenderContext, defaults: &ModelDefaults<'_>, (x_axis, y_axis): (&dyn Axis, &dyn Axis), g: &BarGeometry, grows_positive: bool, text: &str, style: &BarLabelStyle<'_>) {
    if text.is_empty() {
        return;
    }
    let e = style.element;
    let font = e.actual_font(defaults);
    let size = e.actual_font_size(defaults);
    let extent = rc.measure_text(text, font, size, e.font_weight).rotated_bounds(style.angle);
    let values_horizontal = !x_axis.common().is_vertical();
    let half = if values_horizontal { extent.width * 0.5 } else { extent.height * 0.5 };
    let scale_sign = if x_axis.common().scale() < 0.0 { -1.0 } else { 1.0 };
    let dir = if grows_positive { scale_sign } else { -scale_sign };
    let (s_base, s_top) = (x_axis.transform(g.base), x_axis.transform(g.top));
    let reach = style.margin + half;
    let along = match style.placement {
        LabelPlacement::Outside => s_top + dir * reach,
        LabelPlacement::Inside => s_top - dir * reach,
        LabelPlacement::Middle => (s_base + s_top) * 0.5,
        LabelPlacement::Base => s_base + dir * reach,
    };
    let across = y_axis.transform(g.center);
    let p = if values_horizontal { ScreenPoint::new(along, across) } else { ScreenPoint::new(across, along) };
    let color = if style.color.is_undefined() || style.color.is_automatic() { e.actual_text_color(defaults) } else { style.color };
    rc.draw_text(p, text, color, font, size, e.font_weight, style.angle, HorizontalAlignment::Center, VerticalAlignment::Middle, None);
}

/// An axis title for a category series' tracker: the title, else `fallback` ("Category" /
/// "Value", observed).
pub(crate) fn title_or<'a>(axis: &'a dyn Axis, fallback: &'a str) -> &'a str {
    let t = axis.common().title.as_str();
    if t.is_empty() {
        fallback
    } else {
        t
    }
}

/// How many font sizes (beyond its margin) a bar label may reach from its bar.
const LABEL_REACH_EMS: f64 = 32.0;

/// True when a label of a bar whose screen rectangle is `bar` may be seen: the rectangle reaches
/// the series' clip grown by everything a label can reach (`margin` plus 32 font sizes). The bar
/// family neither formats nor draws the labels of bars further out (bounded work per frame: a
/// zoomed-in view of many bars formats the labels in view, not all of them; .NET formats every
/// label).
pub(crate) fn bar_label_may_show(bar: &PlotterRect, clip: Option<PlotterRect>, font_size: f64, margin: f64) -> bool {
    let Some(c) = clip else { return true };
    let reach = margin.abs() + font_size.abs() * LABEL_REACH_EMS + 1.0;
    if !reach.is_finite() {
        return true;
    }
    let c = c.inflate(reach, reach);
    bar.left <= c.right() && bar.right() >= c.left && bar.top <= c.bottom() && bar.bottom() >= c.top
}

/// The fill of a selected or unselected element: the selection colour while the whole element is
/// selected (C#: a selected bar-family series fills every bar with it), else `color`.
pub(crate) fn selected_fill(element: &PlotElementCommon, color: PlotterColor, defaults: &ModelDefaults<'_>) -> PlotterColor {
    if element.selection.is_everything_selected() {
        defaults.selection_color
    } else {
        color
    }
}

/// True when a point is in a rectangle, its edges included, allowing for the last bits of
/// floating-point rounding (a point on an edge computed through another route still hits).
pub(crate) fn contains(rect: &PlotterRect, p: ScreenPoint) -> bool {
    let eps = 1e-9 * (1.0 + rect.left.abs().max(rect.top.abs()).max(rect.width.abs()).max(rect.height.abs()));
    p.x >= rect.left - eps && p.x <= rect.left + rect.width + eps && p.y >= rect.top - eps && p.y <= rect.top + rect.height + eps
}

/// The bar-family legend symbol: a square of 0.8 of the box' smaller side, centred (observed).
pub(crate) fn legend_square(legend_box: PlotterRect) -> PlotterRect {
    let side = legend_box.width.min(legend_box.height) * 0.8;
    let center = legend_box.center();
    PlotterRect::new(center.x - side * 0.5, center.y - side * 0.5, side, side)
}
