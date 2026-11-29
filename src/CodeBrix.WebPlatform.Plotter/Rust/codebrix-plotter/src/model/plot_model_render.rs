//! `PlotModel::render`: drawing a model into a rectangle of a render context (C#
//! `IPlotModel.Render`), in the .NET library's order (observed,
//! `out_draw.txt`).

use super::{ModelDefaults, PlotContext, PlotModel, PlotterError};
use crate::annotations::AnnotationLayer;
use crate::axes::{AxisLayer, AxisRenderPass};
use crate::rendering::{draw_rectangle_thickness, fill_rectangle, RenderContext};
use crate::{EdgeRenderingMode, HorizontalAlignment, PlotterRect, PlotterSize, ScreenPoint, VerticalAlignment};

impl PlotModel {
    /// Lays the model out in `rect` and draws it (C# `IPlotModel.Render(rc, rect)`). A model that
    /// was never updated is updated first (`update(true)`; C# draws an empty plot then). The
    /// `background` is NOT painted (the host clears with it, as in C#). With a
    /// `rendering_decorator` the drawing goes through the context it returns.
    ///
    /// THE ORDER: the whole rectangle as the clip; the layout; the plot area background;
    /// annotations of the BelowAxes layer; the BelowSeries axes (minor pass of every axis, then
    /// the major pass); annotations of the BelowSeries layer; the visible series, each in its
    /// clip (consecutive elements with the same clip share one push, as observed); annotations of the AboveSeries layer; the title and subtitle; the plot area border;
    /// the AboveSeries axes; the legends; `clean_up`. An update error draws its message at the
    /// top left instead of the plot (as C# does); a series or annotation that fails to draw is
    /// skipped and reported, the rest is drawn.
    ///
    /// CLIPPING (no C# counterpart): everything is drawn through a
    /// [`ClippingRenderContext`](crate::rendering::ClippingRenderContext), so a polyline or
    /// polygon that leaves the clip in force by more than a margin reaches `rc` cut to it (see
    /// [`crate::rendering::clipping`]); geometry inside is handed on unchanged.
    pub fn render(&mut self, rc: &mut dyn RenderContext, rect: PlotterRect) {
        if !self.computed.updated {
            self.update(true);
        }
        let mut buffers = std::mem::take(&mut self.computed.clip_buffers);
        match self.rendering_decorator.clone() {
            Some(decorator) => {
                let mut wrapped = decorator(rc);
                let mut clipping = crate::rendering::ClippingRenderContext::new(&mut *wrapped, &mut buffers);
                self.render_core(&mut clipping, rect);
            }
            None => {
                let mut clipping = crate::rendering::ClippingRenderContext::new(rc, &mut buffers);
                self.render_core(&mut clipping, rect);
            }
        }
        self.computed.clip_buffers = buffers;
    }

    fn render_core(&mut self, rc: &mut dyn RenderContext, rect: PlotterRect) {
        self.computed.render_error = None;
        rc.push_clip(rect);
        if let Some(e) = self.computed.update_error.clone() {
            draw_error(rc, &e);
            rc.pop_clip();
            rc.clean_up();
            return;
        }
        // Plot animations (crate::animation; nothing happens while they are off): the ranges the axes show now,
        // and after the layout the values the transitioning series draw now.
        self.animation_before_layout();
        self.layout(rc, rect);
        self.animation_after_layout();
        let mut first_error: Option<PlotterError> = None;
        let pa = self.computed.plot_area;
        let defaults = ModelDefaults {
            default_font: &self.default_font,
            default_font_size: self.default_font_size,
            text_color: self.text_color,
            selection_color: self.selection_color,
            edge_rendering_mode: self.edge_rendering_mode,
            plot_type: self.plot_type,
        };
        let ctx = PlotContext { axes: &self.axes, plot_bounds: rect, plot_and_axis_area: self.computed.plot_and_axis_area, plot_area: pa, defaults };

        // A model without axes (a pie alone) draws no plot-area background or border (observed).
        let has_axes = !self.axes.is_empty();
        if has_axes && self.plot_area_background.is_visible() {
            fill_rectangle(rc, pa, self.plot_area_background, EdgeRenderingMode::Automatic);
        }
        render_annotations(&mut self.annotations, rc, &ctx, AnnotationLayer::BelowAxes, &mut first_error);
        render_axes(&ctx, rc, AxisLayer::BelowSeries);
        render_annotations(&mut self.annotations, rc, &ctx, AnnotationLayer::BelowSeries, &mut first_error);
        // Consecutive elements with the same clipping rectangle share one clip (observed: the
        // .NET library pushes a clip only when the rectangle changes).
        let mut clip = ClipRun::default();
        for s in self.series.iter_mut() {
            let c = s.common();
            if !c.is_visible || (s.is_xy_series() && (c.computed.x_axis.is_none() || c.computed.y_axis.is_none())) {
                continue;
            }
            clip.set(rc, s.clipping_rect(&ctx));
            rc.set_tool_tip(&s.common().element.tool_tip);
            if let Err(e) = s.render(rc, &ctx) {
                first_error.get_or_insert(e);
            }
        }
        clip.end(rc);
        render_annotations(&mut self.annotations, rc, &ctx, AnnotationLayer::AboveSeries, &mut first_error);
        self.render_title(rc);
        if has_axes {
            draw_rectangle_thickness(rc, pa, self.plot_area_border_color, self.plot_area_border_thickness, EdgeRenderingMode::PreferSharpness);
        }
        render_axes(&ctx, rc, AxisLayer::AboveSeries);
        if self.is_legend_visible {
            for l in self.legends.iter_mut() {
                if l.common().is_legend_visible {
                    if let Err(e) = l.render(rc, &ctx, &self.series) {
                        first_error.get_or_insert(e);
                    }
                }
            }
        }
        rc.pop_clip();
        rc.clean_up();
        if let Some(e) = rc.take_error() {
            first_error.get_or_insert(e);
        }
        self.computed.render_error = first_error;
        // The series get their own values back.
        self.animation_after_render();
    }

    /// Draws the title and the subtitle at the top of the title area (centred over it).
    fn render_title(&self, rc: &mut dyn RenderContext) {
        if self.title.is_empty() && self.subtitle.is_empty() {
            return;
        }
        let ta = self.computed.title_area;
        let x = ta.left + ta.width * 0.5;
        let max_size = if self.clip_title { Some(PlotterSize::new(ta.width * self.title_clipping_length, f64::MAX)) } else { None };
        let font = |f: &str| -> Option<String> {
            if !f.is_empty() {
                Some(f.to_string())
            } else if !self.default_font.is_empty() {
                Some(self.default_font.clone())
            } else {
                None
            }
        };
        let mut y = ta.top;
        rc.set_tool_tip(&self.title_tool_tip);
        if !self.title.is_empty() {
            let f = font(&self.title_font);
            let size = rc.measure_text(&self.title, f.as_deref(), self.title_font_size, self.title_font_weight);
            crate::rendering::draw_math_text(
                rc,
                ScreenPoint::new(x, y),
                &self.title,
                self.title_color.get_actual_color(self.text_color),
                f.as_deref(),
                self.title_font_size,
                self.title_font_weight,
                0.0,
                HorizontalAlignment::Center,
                VerticalAlignment::Top,
                max_size,
            );
            y += size.height;
        }
        if !self.subtitle.is_empty() {
            let f = font(&self.subtitle_font);
            crate::rendering::draw_math_text(
                rc,
                ScreenPoint::new(x, y),
                &self.subtitle,
                self.subtitle_color.get_actual_color(self.text_color),
                f.as_deref(),
                self.subtitle_font_size,
                self.subtitle_font_weight,
                0.0,
                HorizontalAlignment::Center,
                VerticalAlignment::Top,
                max_size,
            );
        }
    }
}

/// Both passes of every axis of a layer.
fn render_axes(ctx: &PlotContext<'_>, rc: &mut dyn RenderContext, layer: AxisLayer) {
    for pass in [AxisRenderPass::Minor, AxisRenderPass::Major] {
        for a in ctx.axes.iter() {
            if a.common().layer == layer {
                a.render(rc, ctx, pass);
            }
        }
    }
}

/// The annotations of a layer, each in its clip.
fn render_annotations(annotations: &mut super::ElementCollection<dyn crate::annotations::Annotation>, rc: &mut dyn RenderContext, ctx: &PlotContext<'_>, layer: AnnotationLayer, first_error: &mut Option<PlotterError>) {
    let mut clip = ClipRun::default();
    for a in annotations.iter_mut() {
        let c = a.common();
        if c.layer != layer || c.computed.x_axis.is_none() || c.computed.y_axis.is_none() {
            continue;
        }
        clip.set(rc, a.clipping_rect(ctx));
        rc.set_tool_tip(&a.common().element.tool_tip);
        if let Err(e) = a.render(rc, ctx) {
            first_error.get_or_insert(e);
        }
    }
    clip.end(rc);
}

/// A run of elements drawn in one clip: the clip is pushed when the rectangle changes and popped
/// at the next change or at the end.
#[derive(Default)]
struct ClipRun {
    current: Option<Option<PlotterRect>>,
}

impl ClipRun {
    fn set(&mut self, rc: &mut dyn RenderContext, rect: Option<PlotterRect>) {
        if self.current == Some(rect) {
            return;
        }
        self.end(rc);
        if let Some(r) = rect {
            rc.push_clip(r);
        }
        self.current = Some(rect);
    }

    fn end(&mut self, rc: &mut dyn RenderContext) {
        if let Some(Some(_)) = self.current {
            rc.pop_clip();
        }
        self.current = None;
    }
}

/// The message of an update error, drawn where the plot would be (C# draws its exception).
fn draw_error(rc: &mut dyn RenderContext, e: &PlotterError) {
    let black = crate::PlotterColors::BLACK;
    rc.draw_text(ScreenPoint::new(10.0, 10.0), "Plotter error", black, None, 12.0, 700.0, 0.0, HorizontalAlignment::Left, VerticalAlignment::Top, None);
    rc.draw_text(ScreenPoint::new(10.0, 28.0), e.message(), black, None, 12.0, 400.0, 0.0, HorizontalAlignment::Left, VerticalAlignment::Top, None);
}
