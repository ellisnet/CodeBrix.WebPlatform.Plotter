//! What the view draws OVER the plot: the tracker and the zoom rectangle, with a
//! default look each and a closure for an application's own.

use std::rc::Rc;

use crate::rendering::RenderContext;
use crate::{EdgeRenderingMode, HorizontalAlignment, LineJoin, PlotterColor, PlotterRect, PlotterSize, ScreenPoint, TrackerHitResult, VerticalAlignment};

/// What a tracker or zoom-rectangle look is given besides the hit or the rectangle: the view's
/// area and the model's default text style, read when the overlay is drawn.
#[derive(Clone, Debug, PartialEq)]
pub struct OverlayContext {
    /// The view's area (the plot's rectangle on the canvas), CSS pixels.
    pub client_area: PlotterRect,
    /// The model's plot area (inside the axes), CSS pixels.
    pub plot_area: PlotterRect,
    /// The model's default font family (empty: the registry's first font).
    pub font: String,
    /// The model's default font size.
    pub font_size: f64,
    /// The model's text colour.
    pub text_color: PlotterColor,
}

impl Default for OverlayContext {
    fn default() -> OverlayContext {
        OverlayContext { client_area: PlotterRect::default(), plot_area: PlotterRect::default(), font: String::new(), font_size: 12.0, text_color: PlotterColor::from_rgb(0, 0, 0) }
    }
}

impl OverlayContext {
    /// The font family as a render context takes it (`None`: the registry's first font).
    pub fn font_family(&self) -> Option<&str> {
        if self.font.is_empty() {
            None
        } else {
            Some(&self.font)
        }
    }
}

/// Draws the tracker of a hit (C#: the view's tracker control). The default is
/// [`draw_default_tracker`]; an application gives its own to `PlotLayer::set_tracker_look`.
pub type TrackerLook = Rc<dyn Fn(&mut dyn RenderContext, &TrackerHitResult, &OverlayContext)>;

/// Draws the zoom rectangle (C#: the view's zoom control). The default is
/// [`draw_default_zoom_rectangle`].
pub type ZoomRectangleLook = Rc<dyn Fn(&mut dyn RenderContext, PlotterRect, &OverlayContext)>;

/// The default tracker: thin cross-hair lines through the point across the series' area (the
/// hit's `line_extents`), a small ring on the point, and the tracker text in a light box beside
/// it - above and to the right, moved to the other side where the box would leave the view.
pub fn draw_default_tracker(rc: &mut dyn RenderContext, hit: &TrackerHitResult, ctx: &OverlayContext) {
    let p = hit.position;
    if !p.x.is_finite() || !p.y.is_finite() {
        return;
    }
    let line = PlotterColor::from_argb(0x99, 0x50, 0x50, 0x50);
    let e = hit.line_extents;
    if e.width > 0.0 && e.height > 0.0 && e.width.is_finite() && e.height.is_finite() {
        let cross = [ScreenPoint::new(e.left, p.y), ScreenPoint::new(e.right(), p.y), ScreenPoint::new(p.x, e.top), ScreenPoint::new(p.x, e.bottom())];
        rc.draw_line_segments(&cross, line, 1.0, EdgeRenderingMode::PreferSharpness, None, LineJoin::Miter);
    }
    rc.draw_ellipse(PlotterRect::new(p.x - 3.5, p.y - 3.5, 7.0, 7.0), PlotterColor::from_argb(0xCC, 0xFF, 0xFF, 0xFF), PlotterColor::from_rgb(0x30, 0x30, 0x30), 1.0, EdgeRenderingMode::Automatic);
    let text = hit.text.trim_end();
    if text.is_empty() {
        return;
    }
    let size = rc.measure_text(text, ctx.font_family(), ctx.font_size, 400.0);
    if size == PlotterSize::EMPTY {
        return;
    }
    let (pad, gap) = (6.0, 10.0);
    let (w, h) = (size.width + 2.0 * pad, size.height + 2.0 * pad);
    let area = ctx.client_area;
    let mut left = p.x + gap;
    if left + w > area.right() {
        left = p.x - gap - w;
    }
    let mut top = p.y - gap - h;
    if top < area.top {
        top = p.y + gap;
    }
    left = left.max(area.left);
    top = top.max(area.top);
    rc.draw_rectangle(PlotterRect::new(left, top, w, h), PlotterColor::from_argb(0xF2, 0xFF, 0xFF, 0xFF), PlotterColor::from_argb(0xCC, 0x40, 0x40, 0x40), 1.0, EdgeRenderingMode::PreferSharpness);
    rc.draw_text(ScreenPoint::new(left + pad, top + pad), text, ctx.text_color, ctx.font_family(), ctx.font_size, 400.0, 0.0, HorizontalAlignment::Left, VerticalAlignment::Top, None);
}

/// The default zoom rectangle: a translucent grey area with a darker edge.
pub fn draw_default_zoom_rectangle(rc: &mut dyn RenderContext, rectangle: PlotterRect, _ctx: &OverlayContext) {
    rc.draw_rectangle(rectangle, PlotterColor::from_argb(0x40, 0x60, 0x60, 0x60), PlotterColor::from_argb(0xB0, 0x30, 0x30, 0x30), 1.0, EdgeRenderingMode::PreferSharpness);
}
