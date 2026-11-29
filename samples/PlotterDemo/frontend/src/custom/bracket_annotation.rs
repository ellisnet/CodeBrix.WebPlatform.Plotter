//! AN ANNOTATION OF THE APPLICATION'S OWN: a bracket over a span of x values at a y value, with a text above it (a
//! "this range" marker). Written against the plotter's public `Annotation` trait only: it draws in data
//! coordinates through its resolved axes, so it pans and zooms with the plot, honours selection, and answers hit
//! tests (on its lines, or inside its text).

use std::any::Any;

use codebrix_plotter::annotations::{Annotation, AnnotationCommon};
use codebrix_plotter::rendering::RenderContext;
use codebrix_plotter::{ElementHit, HitTestArguments, HorizontalAlignment, LineJoin, PlotContext, PlotterColor, PlotterColors, PlotterError, PlotterRect, ScreenPoint, VerticalAlignment};

/// The bracket.
#[derive(Clone, Debug)]
pub struct BracketAnnotation {
    /// The members every annotation has (layer, axis keys, clipping, font, selection ...).
    pub annotation: AnnotationCommon,
    /// Where the span starts (x).
    pub x0: f64,
    /// Where the span ends (x).
    pub x1: f64,
    /// The height of the bracket's bar (y).
    pub y: f64,
    /// The text above the bar.
    pub text: String,
    /// The colour of the lines.
    pub color: PlotterColor,
    /// The thickness of the lines.
    pub stroke_thickness: f64,
    /// How far the two ends reach down from the bar, in screen units.
    pub tick_length: f64,
    /// The text's box at the last render (the hit test answers a point inside it).
    text_box: Option<PlotterRect>,
}

impl BracketAnnotation {
    /// A bracket over `x0..x1` at `y`.
    pub fn new(x0: f64, x1: f64, y: f64, text: impl Into<String>) -> BracketAnnotation {
        BracketAnnotation { annotation: AnnotationCommon::default(), x0, x1, y, text: text.into(), color: PlotterColors::DARK_SLATE_GRAY, stroke_thickness: 1.5, tick_length: 8.0, text_box: None }
    }

    /// The bracket's polyline on screen: left foot, left end of the bar, right end, right foot.
    fn polyline(&self, ctx: &PlotContext<'_>) -> Option<[ScreenPoint; 4]> {
        let c = &self.annotation;
        let (x, y) = (ctx.axis(c.x_axis_index())?, ctx.axis(c.y_axis_index())?);
        if !(x.is_valid_value(self.x0) && x.is_valid_value(self.x1) && y.is_valid_value(self.y)) {
            return None;
        }
        let (a, b) = (x.transform_xy(self.x0, self.y, y), x.transform_xy(self.x1, self.y, y));
        let t = self.tick_length;
        Some([ScreenPoint::new(a.x, a.y + t), a, b, ScreenPoint::new(b.x, b.y + t)])
    }
}

impl Annotation for BracketAnnotation {
    fn common(&self) -> &AnnotationCommon {
        &self.annotation
    }
    fn common_mut(&mut self) -> &mut AnnotationCommon {
        &mut self.annotation
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }

    fn render(&mut self, rc: &mut dyn RenderContext, ctx: &PlotContext<'_>) -> Result<(), PlotterError> {
        self.text_box = None;
        let Some(line) = self.polyline(ctx) else { return Ok(()) };
        let c = &self.annotation;
        let color = c.selectable_color(self.color, &ctx.defaults);
        rc.draw_line(&line, color, self.stroke_thickness, c.edge_rendering_mode, None, LineJoin::Miter);
        if !self.text.is_empty() {
            let (font, size, weight) = (c.actual_font(&ctx.defaults), c.actual_font_size(&ctx.defaults), c.font_weight);
            let anchor = ScreenPoint::new((line[1].x + line[2].x) / 2.0, line[1].y - 4.0);
            let text_color = c.selectable_color(c.actual_text_color(&ctx.defaults), &ctx.defaults);
            rc.draw_text(anchor, &self.text, text_color, font, size, weight, 0.0, HorizontalAlignment::Center, VerticalAlignment::Bottom, None);
            let measured = rc.measure_text(&self.text, font, size, weight);
            self.text_box = Some(PlotterRect::new(anchor.x - measured.width / 2.0, anchor.y - measured.height, measured.width, measured.height));
        }
        Ok(())
    }

    /// A hit on one of the bracket's three lines (within the tolerance) or inside its text; `item` None.
    fn hit_test(&self, ctx: &PlotContext<'_>, args: &HitTestArguments) -> Option<ElementHit> {
        let line = self.polyline(ctx)?;
        let p = args.point;
        let nearest = line.windows(2).map(|s| nearest_on_segment(p, s[0], s[1])).min_by(|a, b| a.distance_to(p).total_cmp(&b.distance_to(p)))?;
        if nearest.distance_to(p) <= args.tolerance + self.stroke_thickness / 2.0 {
            return Some(ElementHit { nearest_hit_point: nearest, item: None, index: 0.0 });
        }
        self.text_box.filter(|b| b.contains_point(p)).map(|_| ElementHit { nearest_hit_point: p, item: None, index: 0.0 })
    }
}

fn nearest_on_segment(p: ScreenPoint, a: ScreenPoint, b: ScreenPoint) -> ScreenPoint {
    let (dx, dy) = (b.x - a.x, b.y - a.y);
    let length2 = dx * dx + dy * dy;
    let t = if length2 > 0.0 { (((p.x - a.x) * dx + (p.y - a.y) * dy) / length2).clamp(0.0, 1.0) } else { 0.0 };
    ScreenPoint::new(a.x + t * dx, a.y + t * dy)
}
