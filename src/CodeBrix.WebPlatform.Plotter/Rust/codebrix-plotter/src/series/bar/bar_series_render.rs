//! Drawing a bar series, its labels and its tracker (C# `BarSeries.Render`, `RenderLabel`,
//! `GetNearestPoint`), as observed in the .NET library
//! (`out_bar3draw.txt`, `out_bar3track.txt`, `out_bar3extra.txt`):
//!
//! - per item, in order: the bar (`draw_rectangle` with the fill, the stroke colour and
//!   thickness, the series' edge mode or PreferSharpness), then its label;
//! - a bar spans its placement along the category axis and, along the value axis, its base (the
//!   stack's top for a stacked bar, else `base_value`; a base the value axis cannot show - 0 on a
//!   logarithmic axis - is the axis' clip minimum) to base + value (stacked) or the value;
//! - a selected series (`select()`) draws every bar in the model's selection colour; selecting
//!   single items changes nothing (observed);
//! - labels (`label_format_string`, `{0}` the value), centred on the bar across and placed along
//!   it: Outside `label_margin` beyond the end, Inside `label_margin` inside the end, Middle in
//!   the middle, Base `label_margin` inside the base - each offset by half the label's extent
//!   along the value axis (its bounding box rotated by `label_angle`); "beyond" and "inside"
//!   follow the value's sign; alignment Center / Middle, rotated by `label_angle`, in the series'
//!   font and text colour;
//! - the tracker hits the bar the point is inside (edges included), reports the point itself,
//!   the data point (category index, value), the item and its index, and the text of the tracker
//!   format with `{0}` the title, `{1}` the category label, `{2}` the value.

use super::bar_series::{BarSeries, LabelPlacement};
use crate::axes::Axis;
use crate::model::{PlotContext, TrackerHitResult};
use crate::rendering::RenderContext;
use crate::utilities::format_composite;
use super::bar_family::bar_label_may_show;
use crate::{DataPoint, EdgeRenderingMode, HorizontalAlignment, PlotterError, PlotterRect, ScreenPoint, VerticalAlignment};

/// One bar's geometry: its rectangle and its base and top along the value axis (data units).
struct BarGeometry {
    rect: PlotterRect,
    base: f64,
    top: f64,
    center: f64,
}

impl BarSeries {
    /// The two axes, or the error a render without them reports.
    fn bar_axes<'a>(&self, ctx: &PlotContext<'a>) -> Option<(&'a dyn Axis, &'a dyn Axis)> {
        Some((ctx.axis(self.series.computed.x_axis)?, ctx.axis(self.series.computed.y_axis)?))
    }

    /// The geometry of item `index`, `None` when it draws no bar (no placement, beyond the
    /// categories, a value the axis cannot show).
    fn bar_geometry(&self, index: usize, x_axis: &dyn Axis, y_axis: &dyn Axis) -> Option<BarGeometry> {
        let item = self.items.get(index)?;
        let p = self.computed.layout.placement(index)?;
        p.category?;
        if !x_axis.is_valid_value(item.value) {
            return None;
        }
        let stacked = self.is_stacked && !self.overlaps_stack && p.stack_base.is_finite();
        let (mut base, top) = if stacked { (p.stack_base, p.stack_base + item.value) } else { (self.base_value, item.value) };
        if !x_axis.is_valid_value(base) {
            base = x_axis.common().clip_minimum();
        }
        let p0 = x_axis.transform_xy(base, p.position, y_axis);
        let p1 = x_axis.transform_xy(top, p.position + p.width, y_axis);
        Some(BarGeometry { rect: PlotterRect::from_points(p0, p1), base, top, center: p.center() })
    }

    /// The rectangle of item `index` on the screen, after layout (`None` when it draws no bar).
    pub fn item_rectangle(&self, ctx: &PlotContext<'_>, index: usize) -> Option<PlotterRect> {
        let (x, y) = self.bar_axes(ctx)?;
        self.bar_geometry(index, x, y).map(|g| g.rect)
    }

    pub(super) fn render_bars(&mut self, rc: &mut dyn RenderContext, ctx: &PlotContext<'_>) -> Result<(), PlotterError> {
        let Some((x_axis, y_axis)) = self.bar_axes(ctx) else {
            return Err(PlotterError::new("a bar series was rendered without its axes; call model.update(true) after changing the model"));
        };
        let mode = self.series.element.edge_rendering_mode.get_actual(EdgeRenderingMode::PreferSharpness);
        let selected = self.series.element.selection.is_everything_selected();
        // Bounded work: the labels of bars far outside the clip are neither formatted nor drawn.
        let label_clip = ctx.clipping_rect(self.series.computed.x_axis, self.series.computed.y_axis);
        let label_size = self.series.element.actual_font_size(&ctx.defaults);
        let mut first_error = None;
        for i in 0..self.items.len() {
            let Some(g) = self.bar_geometry(i, x_axis, y_axis) else { continue };
            let item = &self.items[i];
            let fill = if selected { ctx.defaults.selection_color } else { self.item_fill_color(item) };
            rc.draw_rectangle(g.rect, fill, self.stroke_color, self.stroke_thickness, mode);
            if !self.label_format_string.is_empty() && bar_label_may_show(&g.rect, label_clip, label_size, self.label_margin) {
                if let Err(e) = self.render_label(rc, ctx, x_axis, y_axis, &g, item.value) {
                    first_error.get_or_insert(e);
                }
            }
        }
        first_error.map_or(Ok(()), Err)
    }

    /// Draws one bar's label.
    fn render_label(&self, rc: &mut dyn RenderContext, ctx: &PlotContext<'_>, x_axis: &dyn Axis, y_axis: &dyn Axis, g: &BarGeometry, value: f64) -> Result<(), PlotterError> {
        let text = format_composite(&self.label_format_string, &[&value])?;
        let d = &ctx.defaults;
        let e = &self.series.element;
        let font = e.actual_font(d);
        let size = e.actual_font_size(d);
        let extent = rc.measure_text(&text, font, size, e.font_weight).rotated_bounds(self.label_angle);
        let values_horizontal = !x_axis.common().is_vertical();
        let half = if values_horizontal { extent.width * 0.5 } else { extent.height * 0.5 };
        // The screen direction in which the bar grows from its base.
        let scale_sign = if x_axis.common().scale() < 0.0 { -1.0 } else { 1.0 };
        let dir = if value >= 0.0 { scale_sign } else { -scale_sign };
        let (s_base, s_top) = (x_axis.transform(g.base), x_axis.transform(g.top));
        let reach = self.label_margin + half;
        let along = match self.label_placement {
            LabelPlacement::Outside => s_top + dir * reach,
            LabelPlacement::Inside => s_top - dir * reach,
            LabelPlacement::Middle => (s_base + s_top) * 0.5,
            LabelPlacement::Base => s_base + dir * reach,
        };
        let across = y_axis.transform(g.center);
        let p = if values_horizontal { ScreenPoint::new(along, across) } else { ScreenPoint::new(across, along) };
        let color = if self.label_color.is_undefined() || self.label_color.is_automatic() { e.actual_text_color(d) } else { self.label_color };
        rc.draw_text(p, &text, color, font, size, e.font_weight, self.label_angle, HorizontalAlignment::Center, VerticalAlignment::Middle, None);
        Ok(())
    }

    /// The tracker result of the bar under a point.
    pub(super) fn bar_under(&self, ctx: &PlotContext<'_>, point: ScreenPoint) -> Option<TrackerHitResult> {
        let (x_axis, y_axis) = self.bar_axes(ctx)?;
        for i in 0..self.items.len() {
            let Some(g) = self.bar_geometry(i, x_axis, y_axis) else { continue };
            if !g.rect.contains_point(point) {
                continue;
            }
            let item = &self.items[i];
            let category = self.computed.layout.placement(i).and_then(|p| p.category).unwrap_or(i);
            let label = y_axis.format_value(category as f64);
            let text = format_composite(&self.series.tracker_format_string, &[&self.series.title.as_str(), &label.as_str(), &item.value]).unwrap_or_else(|e| e.message().to_string());
            return Some(TrackerHitResult {
                series: None,
                data_point: DataPoint::new(category as f64, item.value),
                item: Some(i),
                index: i as f64,
                position: point,
                text,
                line_extents: PlotterRect::default(),
                x_axis: self.series.computed.x_axis,
                y_axis: self.series.computed.y_axis,
            });
        }
        None
    }
}
