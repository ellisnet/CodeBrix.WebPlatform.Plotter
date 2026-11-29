//! The shared piece of the annotations drawn as a line with an optional text along it (C#
//! `PathAnnotation`: line, function and polyline annotations): [`PathAnnotationCommon`] and
//! [`render_path`], which draws a polyline of screen points and its text the way the .NET
//! library does (observed), and [`hit_test_path`].

use std::ops::{Deref, DerefMut};

use super::textual::{draw_text_box, nearest_point_on_polyline, point_in_polygon, text_box_corners};
use super::TextualAnnotationCommon;
use crate::model::{ElementHit, HitTestArguments, PlotContext};
use crate::rendering::{reduce_points, RenderContext};
use crate::{HorizontalAlignment, LineJoin, LineStyle, PlotterColor, PlotterColors, PlotterThickness, ScreenPoint, VerticalAlignment};

/// How the text of a path annotation is turned (C# `AnnotationTextOrientation`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum AnnotationTextOrientation {
    /// Horizontal.
    Horizontal,
    /// Vertical, reading upwards.
    Vertical,
    /// Along the line (the default of path annotations).
    #[default]
    AlongLine,
}

/// The members of every path annotation (C# `PathAnnotation`), with the C# defaults observed on a
/// new C# `LineAnnotation`. A path annotation type holds one as its `path` field and dereferences
/// to it; it dereferences to [`TextualAnnotationCommon`] (the text, its alignments) and on to
/// [`AnnotationCommon`](super::AnnotationCommon).
#[derive(Clone, Debug)]
pub struct PathAnnotationCommon {
    /// The text members.
    pub textual: TextualAnnotationCommon,
    /// The line colour (C# `Color`, blue).
    pub color: PlotterColor,
    /// The dash style (C# `LineStyle`, Dash). `None` draws nothing at all (observed).
    pub line_style: LineStyle,
    /// How segments meet (C# `LineJoin`, Miter).
    pub line_join: LineJoin,
    /// The line thickness (C# `StrokeThickness`, 1).
    pub stroke_thickness: f64,
    /// The smallest x the path covers, in data units (C# `MinimumX`, -f64::MAX).
    pub minimum_x: f64,
    /// The largest x (C# `MaximumX`, f64::MAX).
    pub maximum_x: f64,
    /// The smallest y (C# `MinimumY`, -f64::MAX).
    pub minimum_y: f64,
    /// The largest y (C# `MaximumY`, f64::MAX).
    pub maximum_y: f64,
    /// Space along the line between the text and the line's end it is near (C# `TextMargin`,
    /// 12).
    pub text_margin: f64,
    /// Space on the text's anchored side, along the line (C# `TextPadding`, 0).
    pub text_padding: f64,
    /// Where along the line the text is, 0 (start) to 1 (end) (C# `TextLinePosition`, 1).
    pub text_line_position: f64,
    /// How the text is turned (C# `TextOrientation`, AlongLine).
    pub text_orientation: AnnotationTextOrientation,
    /// Space between the text and its border (C# `BorderPadding`, 0).
    pub border_padding: PlotterThickness,
    /// The fill behind the text (C# `BorderBackground`, Undefined).
    pub border_background: PlotterColor,
    /// The text border's colour (C# `BorderStroke`, Undefined).
    pub border_stroke: PlotterColor,
    /// The text border's thickness (C# `BorderStrokeThickness`, 0).
    pub border_stroke_thickness: f64,
    /// Points closer than this to the last one drawn are skipped (C# `MinimumSegmentLength`, 2).
    pub minimum_segment_length: f64,
    /// What the path computed when it was drawn last.
    pub computed: PathAnnotationComputed,
}

/// What a path annotation computed when it was drawn last: its screen points and its text box
/// (for hit-testing), and buffers kept between frames.
#[derive(Clone, Debug, Default)]
pub struct PathAnnotationComputed {
    pub(crate) screen_points: Vec<ScreenPoint>,
    pub(crate) reduced: Vec<ScreenPoint>,
    pub(crate) text_bounds: Option<[ScreenPoint; 4]>,
}

impl Default for PathAnnotationCommon {
    fn default() -> PathAnnotationCommon {
        PathAnnotationCommon {
            textual: TextualAnnotationCommon { text_horizontal_alignment: HorizontalAlignment::Right, text_vertical_alignment: VerticalAlignment::Top, ..Default::default() },
            color: PlotterColors::BLUE,
            line_style: LineStyle::Dash,
            line_join: LineJoin::Miter,
            stroke_thickness: 1.0,
            minimum_x: -f64::MAX,
            maximum_x: f64::MAX,
            minimum_y: -f64::MAX,
            maximum_y: f64::MAX,
            text_margin: 12.0,
            text_padding: 0.0,
            text_line_position: 1.0,
            text_orientation: AnnotationTextOrientation::AlongLine,
            border_padding: PlotterThickness::ZERO,
            border_background: PlotterColors::UNDEFINED,
            border_stroke: PlotterColors::UNDEFINED,
            border_stroke_thickness: 0.0,
            minimum_segment_length: 2.0,
            computed: PathAnnotationComputed::default(),
        }
    }
}

impl Deref for PathAnnotationCommon {
    type Target = TextualAnnotationCommon;
    fn deref(&self) -> &TextualAnnotationCommon {
        &self.textual
    }
}

impl DerefMut for PathAnnotationCommon {
    fn deref_mut(&mut self) -> &mut TextualAnnotationCommon {
        &mut self.textual
    }
}

impl PathAnnotationCommon {
    /// The screen points drawn last (C#'s screen points), empty before the first render.
    pub fn screen_points(&self) -> &[ScreenPoint] {
        &self.computed.screen_points
    }

    /// Mutable access to the screen point buffer, for a path annotation type that fills it
    /// before calling [`render_path`].
    pub fn screen_points_mut(&mut self) -> &mut Vec<ScreenPoint> {
        &mut self.computed.screen_points
    }
}

/// Draws a path annotation whose screen points are in `path.computed.screen_points` (a path
/// type fills them through [`PathAnnotationCommon::screen_points_mut`], in data order), as
/// observed in the .NET library:
///
/// - the polyline, reduced by `minimum_segment_length`, in `color` (the selection colour while
///   selected), `stroke_thickness`, the dash pattern of `line_style`, `line_join`; nothing at all
///   (text neither) for `LineStyle::None`;
/// - the text, when not empty: its anchor lies at `text_line_position` of the line's screen
///   length - for Left / Right alignment moved `text_margin` towards the line's middle (forwards
///   below 0.5, backwards from 0.5) and `text_padding` away from its anchored side (forwards for
///   Left, backwards for Right); on a reversed x axis the line is read the other way round
///   (no text for fewer than two points or an undefined point on the line). The
///   text is turned along the line (the angle kept within -90..90 degrees), horizontal or upward
///   by `text_orientation` (`text_rotation` is not used); behind it a box of the text grown by
///   `border_padding`, filled with `border_background` and outlined with `border_stroke` (always
///   drawn, as in .NET, even when both are invisible); the text in the element's font and text
///   colour.
pub fn render_path(path: &mut PathAnnotationCommon, rc: &mut dyn RenderContext, ctx: &PlotContext<'_>) {
    path.computed.text_bounds = None;
    if path.line_style == LineStyle::None || path.computed.screen_points.is_empty() {
        return;
    }
    let e = &path.textual.annotation.element;
    let color = e.selectable_color(path.color, &ctx.defaults);
    let PathAnnotationComputed { screen_points, reduced, .. } = &mut path.computed;
    reduce_points(screen_points, path.minimum_segment_length, reduced);
    rc.draw_line(reduced, color, path.stroke_thickness, e.edge_rendering_mode, path.line_style.dash_array(), path.line_join);
    let t = &path.textual;
    if t.text.is_empty() {
        return;
    }
    let points: &[ScreenPoint] = screen_points;
    // Observed (function and polyline annotations): no text for fewer than two
    // points or a line through an undefined point; the text is read from the line's far end
    // when the annotation's x axis is reversed (for a line annotation, whose points run in
    // increasing x, the same as "drawn right to left").
    if points.len() < 2 {
        return;
    }
    let reversed = ctx.axis(path.textual.annotation.x_axis_index()).is_some_and(|a| a.common().is_reversed());
    let font = e.actual_font(&ctx.defaults);
    let size = e.actual_font_size(&ctx.defaults);
    let measured = rc.measure_text(&t.text, font, size, e.font_weight);
    let length: f64 = points.windows(2).map(|w| w[0].distance_to(w[1])).sum();
    if !length.is_finite() {
        return;
    }
    let pos = path.text_line_position;
    let mut d = pos * length;
    match t.text_horizontal_alignment {
        HorizontalAlignment::Left => d += if pos < 0.5 { path.text_margin } else { -path.text_margin } + path.text_padding,
        HorizontalAlignment::Right => d += if pos < 0.5 { path.text_margin } else { -path.text_margin } - path.text_padding,
        HorizontalAlignment::Center => {}
    }
    let (anchor, direction) = point_along(points, reversed, d);
    let mut angle = direction.to_degrees();
    if angle >= 90.0 {
        angle -= 180.0;
    } else if angle < -90.0 {
        angle += 180.0;
    }
    let rotation = match path.text_orientation {
        AnnotationTextOrientation::AlongLine => angle,
        AnnotationTextOrientation::Horizontal => 0.0,
        AnnotationTextOrientation::Vertical => -90.0,
    };
    let corners = text_box_corners(anchor, measured, t.text_horizontal_alignment, t.text_vertical_alignment, path.border_padding, rotation);
    draw_text_box(rc, &corners, rotation, path.border_background, path.border_stroke, path.border_stroke_thickness, e.edge_rendering_mode);
    rc.draw_text(anchor, &t.text, e.actual_text_color(&ctx.defaults), font, size, e.font_weight, rotation, t.text_horizontal_alignment, t.text_vertical_alignment, None);
    path.computed.text_bounds = Some(corners);
}

/// The point at distance `d` along a polyline (read from its end when `reversed`), clamped to
/// the polyline, and the direction (radians) of the segment it is on.
fn point_along(points: &[ScreenPoint], reversed: bool, d: f64) -> (ScreenPoint, f64) {
    let n = points.len();
    let at = |i: usize| if reversed { points[n - 1 - i] } else { points[i] };
    if n == 1 {
        return (points[0], 0.0);
    }
    let mut remaining = d.max(0.0);
    for i in 0..n - 1 {
        let (a, b) = (at(i), at(i + 1));
        let l = a.distance_to(b);
        let dir = (b.y - a.y).atan2(b.x - a.x);
        if remaining <= l || i == n - 2 {
            let t = if l > 0.0 { (remaining / l).min(1.0) } else { 0.0 };
            return (ScreenPoint::new(a.x + (b.x - a.x) * t, a.y + (b.y - a.y) * t), dir);
        }
        remaining -= l;
    }
    (at(n - 1), 0.0)
}

/// Hit-tests a path annotation as drawn last: the nearest point of its line when nearer than
/// the tolerance (observed: strictly nearer), else a point inside its text box (the point
/// itself).
pub fn hit_test_path(path: &PathAnnotationCommon, _ctx: &PlotContext<'_>, args: &HitTestArguments) -> Option<ElementHit> {
    if let Some((q, d)) = nearest_point_on_polyline(args.point, &path.computed.screen_points) {
        if d < args.tolerance || d == 0.0 {
            return Some(ElementHit { nearest_hit_point: q, item: None, index: 0.0 });
        }
    }
    let b = path.computed.text_bounds?;
    point_in_polygon(args.point, &b).then_some(ElementHit { nearest_hit_point: args.point, item: None, index: 0.0 })
}
