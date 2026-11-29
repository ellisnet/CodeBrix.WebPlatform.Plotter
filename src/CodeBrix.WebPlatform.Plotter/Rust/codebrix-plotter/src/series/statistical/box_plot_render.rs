//! Drawing a box plot series, its legend symbol and its tracker (C# `BoxPlotSeries.Render`,
//! `RenderLegend`, `GetNearestPoint`), as observed in the .NET library
//! (`out_bs4draw.txt`, `out_bs4legend.txt`, `out_bs4track.txt`,
//! `out_bs4probe.txt`):
//!
//! - per valid item, in order: the upper whisker (from the upper whisker to the box top), the
//!   lower whisker (from the box bottom to the lower whisker) - both in the line style; the upper
//!   and the lower cap (solid, `whisker_width` times the box width long; none for a whisker width
//!   of 0); the box (`show_box`; fill, stroke, stroke thickness); the median - a solid line across
//!   the box `median_thickness` times the stroke thickness thick, or a dot of radius
//!   `median_point_size`; the mean when it is a number - a DASHED line across the box
//!   `mean_thickness` times the stroke thickness thick, or a dot of radius `mean_point_size`;
//!   lines and the box in the series' edge mode or PreferSharpness, solid lines miter joined;
//!   dots without an outline in the series' own edge mode;
//! - then all the outliers of all items in ONE marker call (the outlier type and size, the fill,
//!   the stroke and stroke thickness);
//! - a selected series draws everything in the selection colour (fill and stroke);
//! - the legend symbol: a box over the middle 0.4 of the box height and 0.48 of its width, its
//!   whiskers to the top and bottom, the caps, the median; solid; the series' edge mode or
//!   PreferGeometricAccuracy;
//! - the tracker: the nearest of the outliers and of the whisker-to-whisker lines (the point
//!   projected onto them), by screen distance; an outlier reports the outlier format, a box the
//!   tracker format with the box values.
//!
//! DIFFERENCES FROM .NET (deliberate): an item that is not valid (`is_valid_point`) is not drawn
//! (.NET drew its parts, through NaN or at the screen coordinate -1); a median or mean DOT with
//! the automatic fill is drawn in the stroke colour (.NET drew it in the invisible automatic
//! colour); the tracker's index is the item's index and it names the series' axes (.NET: 0 and
//! none).

use super::box_plot_series::BoxPlotSeries;
use crate::model::{PlotContext, TrackerHitResult};
use crate::rendering::{draw_markers, MarkerSizes, MarkerStyle, RenderContext};
use crate::series::tracking::axis_title_or;
use crate::utilities::{format_composite, FormatArgument};
use crate::{DataPoint, EdgeRenderingMode, LineJoin, LineStyle, MarkerType, PlotterColor, PlotterColors, PlotterError, PlotterRect, ScreenPoint};

/// The colours of one drawing: stroke, box fill, dot fill.
struct BoxColors {
    stroke: PlotterColor,
    fill: PlotterColor,
    dot: PlotterColor,
}

impl BoxPlotSeries {
    fn colors(&self, ctx: &PlotContext<'_>) -> BoxColors {
        if self.series.element.selection.is_everything_selected() {
            let s = ctx.defaults.selection_color;
            return BoxColors { stroke: s, fill: s, dot: s };
        }
        let fill = self.actual_fill();
        BoxColors { stroke: self.stroke, fill, dot: if fill.is_visible() { fill } else { self.stroke } }
    }

    pub(super) fn render_boxes(&mut self, rc: &mut dyn RenderContext, ctx: &PlotContext<'_>) -> Result<(), PlotterError> {
        let (Some(x), Some(y)) = (ctx.axis(self.series.computed.x_axis), ctx.axis(self.series.computed.y_axis)) else {
            return Err(PlotterError::new("a box plot series was rendered without its axes; call model.update(true) after changing the model"));
        };
        if self.outlier_type == MarkerType::Custom && self.outlier_outline.is_empty() {
            return Err(PlotterError::new("the outlier type is Custom but outlier_outline is empty: set outlier_outline (points in units of the outlier size), or choose another outlier type"));
        }
        let colors = self.colors(ctx);
        let raw_mode = self.series.element.edge_rendering_mode;
        let mode = raw_mode.get_actual(EdgeRenderingMode::PreferSharpness);
        let t = |px: f64, py: f64| x.transform_xy(px, py, y);
        let dashes = self.line_style.dash_array();
        let st = self.stroke_thickness;
        let mut outliers = std::mem::take(&mut self.computed.outliers);
        outliers.clear();
        for item in &self.items {
            if !self.is_valid_point(item, x, y) {
                continue;
            }
            let half = self.box_width * 0.5;
            let line = |rc: &mut dyn RenderContext, a: ScreenPoint, b: ScreenPoint, thickness: f64, d: Option<&[f64]>| rc.draw_line(&[a, b], colors.stroke, thickness, mode, d, LineJoin::Miter);
            line(rc, t(item.x, item.upper_whisker), t(item.x, item.box_top), st, dashes);
            line(rc, t(item.x, item.box_bottom), t(item.x, item.lower_whisker), st, dashes);
            if self.whisker_width > 0.0 {
                let cap = half * self.whisker_width;
                line(rc, t(item.x - cap, item.upper_whisker), t(item.x + cap, item.upper_whisker), st, None);
                line(rc, t(item.x - cap, item.lower_whisker), t(item.x + cap, item.lower_whisker), st, None);
            }
            if self.show_box {
                rc.draw_rectangle(PlotterRect::from_points(t(item.x - half, item.box_bottom), t(item.x + half, item.box_top)), colors.fill, colors.stroke, st, mode);
            }
            if self.show_median_as_dot {
                dot(rc, t(item.x, item.median), self.median_point_size, colors.dot, raw_mode);
            } else {
                line(rc, t(item.x - half, item.median), t(item.x + half, item.median), self.median_thickness * st, None);
            }
            if !item.mean.is_nan() {
                if self.show_mean_as_dot {
                    dot(rc, t(item.x, item.mean), self.mean_point_size, colors.dot, raw_mode);
                } else {
                    line(rc, t(item.x - half, item.mean), t(item.x + half, item.mean), self.mean_thickness * st, LineStyle::Dash.dash_array());
                }
            }
            outliers.extend(item.outliers.iter().map(|&o| t(item.x, o)));
        }
        let style = MarkerStyle { marker_type: self.outlier_type, outline: &self.outlier_outline, fill: colors.fill, stroke: colors.stroke, stroke_thickness: st, edge_rendering_mode: raw_mode };
        draw_markers(rc, &outliers, MarkerSizes::Uniform(self.outlier_size), &style, &mut self.computed.markers);
        self.computed.outliers = outliers;
        Ok(())
    }

    /// The legend symbol (module notes).
    pub(super) fn render_box_legend(&self, rc: &mut dyn RenderContext, b: PlotterRect, ctx: &PlotContext<'_>) {
        let colors = self.colors(ctx);
        let mode = self.series.element.edge_rendering_mode.get_actual(EdgeRenderingMode::PreferGeometricAccuracy);
        let xm = b.left + b.width * 0.5;
        let (top, bottom) = (b.top, b.top + b.height);
        let (box_top, box_bottom, mid) = (top + b.height * 0.3, top + b.height * 0.7, top + b.height * 0.5);
        let width = b.width * 0.48;
        let st = self.stroke_thickness;
        let line = |rc: &mut dyn RenderContext, x0: f64, y0: f64, x1: f64, y1: f64, thickness: f64| rc.draw_line(&[ScreenPoint::new(x0, y0), ScreenPoint::new(x1, y1)], colors.stroke, thickness, mode, None, LineJoin::Miter);
        line(rc, xm, top, xm, box_top, st);
        line(rc, xm, box_bottom, xm, bottom, st);
        if self.whisker_width > 0.0 {
            let cap = width * self.whisker_width * 0.5;
            line(rc, xm - cap, bottom, xm + cap, bottom, st);
            line(rc, xm - cap, top, xm + cap, top, st);
        }
        if self.show_box {
            rc.draw_rectangle(PlotterRect::new(xm - width * 0.5, box_top, width, box_bottom - box_top), colors.fill, colors.stroke, st, mode);
        }
        if self.show_median_as_dot {
            dot(rc, ScreenPoint::new(xm, mid), self.median_point_size, colors.dot, mode);
        } else {
            line(rc, xm - width * 0.5, mid, xm + width * 0.5, mid, self.median_thickness * st);
        }
    }

    /// The nearest outlier or point on a whisker-to-whisker line (module notes).
    pub(super) fn nearest_box_point(&self, ctx: &PlotContext<'_>, point: ScreenPoint) -> Option<TrackerHitResult> {
        let c = &self.series.computed;
        let (x, y) = (ctx.axis(c.x_axis)?, ctx.axis(c.y_axis)?);
        // (squared distance, item, outlier index or None for the line, screen point)
        let mut best: Option<(f64, usize, Option<usize>, ScreenPoint)> = None;
        let mut consider = |d: f64, i: usize, o: Option<usize>, p: ScreenPoint| {
            if d.is_finite() && best.is_none_or(|b| d < b.0) {
                best = Some((d, i, o, p));
            }
        };
        for (i, item) in self.items.iter().enumerate() {
            if !self.is_valid_point(item, x, y) {
                continue;
            }
            for (k, &o) in item.outliers.iter().enumerate() {
                let p = x.transform_xy(item.x, o, y);
                consider(p.distance_to_squared(point), i, Some(k), p);
            }
            let (a, b) = (x.transform_xy(item.x, item.lower_whisker, y), x.transform_xy(item.x, item.upper_whisker, y));
            let q = project(a, b, point);
            consider(q.distance_to_squared(point), i, None, q);
        }
        let (_, i, outlier, p) = best?;
        let item = &self.items[i];
        let title = self.series.title.as_str();
        let x_title = axis_title_or(x, "X");
        let (text, data_point) = match outlier {
            Some(k) => {
                let o = item.outliers[k];
                let args: [&dyn FormatArgument; 4] = [&title, &x_title, &item.x, &o];
                (format_composite(&self.outlier_tracker_format_string, &args), DataPoint::new(item.x, o))
            }
            None => {
                let args: [&dyn FormatArgument; 9] = [&title, &x_title, &item.x, &item.upper_whisker, &item.box_top, &item.median, &item.box_bottom, &item.lower_whisker, &item.mean];
                (format_composite(&self.series.tracker_format_string, &args), x.inverse_transform_xy(p.x, p.y, y))
            }
        };
        let text = text.unwrap_or_else(|e| e.message().to_string());
        Some(TrackerHitResult { series: None, data_point, item: Some(i), index: i as f64, position: p, text, line_extents: PlotterRect::default(), x_axis: c.x_axis, y_axis: c.y_axis })
    }
}

/// A dot of a radius without an outline (the median and mean dots).
fn dot(rc: &mut dyn RenderContext, center: ScreenPoint, radius: f64, fill: PlotterColor, mode: EdgeRenderingMode) {
    rc.draw_ellipse(PlotterRect::new(center.x - radius, center.y - radius, radius * 2.0, radius * 2.0), fill, PlotterColors::UNDEFINED, 0.0, mode);
}

/// The point of the segment a-b nearest to p.
fn project(a: ScreenPoint, b: ScreenPoint, p: ScreenPoint) -> ScreenPoint {
    let (dx, dy) = (b.x - a.x, b.y - a.y);
    let l2 = dx * dx + dy * dy;
    let t = if l2 > 0.0 { (((p.x - a.x) * dx + (p.y - a.y) * dy) / l2).clamp(0.0, 1.0) } else { 0.0 };
    ScreenPoint::new(a.x + t * dx, a.y + t * dy)
}

