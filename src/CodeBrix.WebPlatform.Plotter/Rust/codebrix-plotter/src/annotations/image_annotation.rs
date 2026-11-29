//! `ImageAnnotation`: a picture placed in data, screen or relative units (C# `ImageAnnotation`),
//! as observed in the .NET library (`out_image.txt`,
//! `out_extra.txt`).

use std::any::Any;
use std::ops::{Deref, DerefMut};

use super::{Annotation, AnnotationCommon, AnnotationLayer};
use crate::axes::Axis;
use crate::model::{ElementHit, HitTestArguments, PlotContext};
use crate::rendering::RenderContext;
use crate::{HorizontalAlignment, PlotLength, PlotLengthUnit, PlotterError, PlotterImage, PlotterRect, ScreenPoint, ScreenVector, VerticalAlignment};

/// A picture (C# `ImageAnnotation`): an [`PlotterImage`] placed by [`PlotLength`]s, so that it
/// can sit at a data point, at a screen position, or at a fraction of the view or the plot area.
///
/// ```
/// use codebrix_plotter::annotations::ImageAnnotation;
/// use codebrix_plotter::{HorizontalAlignment, PlotLength, PlotLengthUnit, PlotterImage, VerticalAlignment};
/// let image = PlotterImage::from_rgba(2, 2, vec![255; 16]).unwrap();
/// // A logo in the top right corner of the plot area, 80 x 80 screen units:
/// let mut logo = ImageAnnotation::new(image, PlotLength::new(0.95, PlotLengthUnit::RelativeToPlotArea), PlotLength::new(0.05, PlotLengthUnit::RelativeToPlotArea));
/// logo.width = PlotLength::new(80.0, PlotLengthUnit::ScreenUnits);
/// logo.height = PlotLength::new(80.0, PlotLengthUnit::ScreenUnits);
/// logo.horizontal_alignment = HorizontalAlignment::Right;
/// logo.vertical_alignment = VerticalAlignment::Top;
/// logo.opacity = 0.6;
/// ```
///
/// PLACING (observed): `x` / `y` give the anchor - in data units through the annotation's axes
/// (transposed with them), in screen units, or as a fraction of the view (the plot bounds) or of
/// the plot area across / down. `width` / `height` give the size in the same units (data sizes
/// measured through the axes from the anchor, so on transposed axes the data width runs down the
/// screen); a size that is not set (NaN, the default) or comes out as 0 follows the other one by
/// the picture's aspect ratio, and with neither the picture is drawn at its pixel size in
/// screen units. `offset_x` / `offset_y` move it (data offsets through the axes, relative ones
/// as fractions of the width / height). The alignments say which point of the picture is at
/// the anchor (Center / Middle: its middle). It is drawn with `opacity` and `interpolate`.
/// CLIPPING (observed): an image placed in data units (`x` or `y`) is clipped as every
/// annotation; one placed in screen or relative units is not clipped at all. DIFFERENCE: a
/// transposed image with one data and one non-data coordinate is placed (the data coordinate on
/// its axis, the other one on the remaining screen direction); .NET places it at NaN.
///
/// HIT-TESTING (observed): a point inside the picture as drawn last, or on its edge, hits (the
/// point itself); the tolerance is not used. Without an `image_source` rendering reports an
/// error (as .NET).
#[derive(Clone, Debug)]
pub struct ImageAnnotation {
    /// The members every annotation has (the annotation dereferences to them).
    pub annotation: AnnotationCommon,
    /// The picture (C# `ImageSource`, null).
    pub image_source: Option<PlotterImage>,
    /// The anchor's x (C# `X`, 0.5 relative to the plot area).
    pub x: PlotLength,
    /// The anchor's y (C# `Y`, 0.5 relative to the plot area).
    pub y: PlotLength,
    /// A move across (C# `OffsetX`, 0 screen units).
    pub offset_x: PlotLength,
    /// A move down (C# `OffsetY`, 0 screen units).
    pub offset_y: PlotLength,
    /// The width; NaN for the aspect ratio or the pixel size (C# `Width`, NaN screen units).
    pub width: PlotLength,
    /// The height; NaN for the aspect ratio or the pixel size (C# `Height`, NaN screen units).
    pub height: PlotLength,
    /// Which point of the picture is at the anchor, across (C# `HorizontalAlignment`, Center).
    pub horizontal_alignment: HorizontalAlignment,
    /// Which point of the picture is at the anchor, down (C# `VerticalAlignment`, Middle).
    pub vertical_alignment: VerticalAlignment,
    /// The opacity, 0..1 (C# `Opacity`, 1).
    pub opacity: f64,
    /// True to interpolate when the picture is scaled (C# `Interpolate`, true).
    pub interpolate: bool,
    /// What the image computed when it was drawn last.
    pub computed: ImageAnnotationComputed,
}

/// What an image annotation computed when it was drawn last: where the picture went.
#[derive(Clone, Debug, Default)]
pub struct ImageAnnotationComputed {
    pub(crate) rect: Option<PlotterRect>,
}

impl Default for ImageAnnotation {
    fn default() -> ImageAnnotation {
        let half = PlotLength::new(0.5, PlotLengthUnit::RelativeToPlotArea);
        let zero = PlotLength::new(0.0, PlotLengthUnit::ScreenUnits);
        let unset = PlotLength::new(f64::NAN, PlotLengthUnit::ScreenUnits);
        ImageAnnotation {
            annotation: AnnotationCommon { layer: AnnotationLayer::AboveSeries, ..Default::default() },
            image_source: None,
            x: half,
            y: half,
            offset_x: zero,
            offset_y: zero,
            width: unset,
            height: unset,
            horizontal_alignment: HorizontalAlignment::Center,
            vertical_alignment: VerticalAlignment::Middle,
            opacity: 1.0,
            interpolate: true,
            computed: ImageAnnotationComputed::default(),
        }
    }
}

impl ImageAnnotation {
    /// A picture anchored at (`x`, `y`), everything else default.
    pub fn new(image_source: PlotterImage, x: PlotLength, y: PlotLength) -> ImageAnnotation {
        ImageAnnotation { image_source: Some(image_source), x, y, ..Default::default() }
    }

    /// Where the picture was drawn last (screen units), `None` before the first render.
    pub fn actual_bounds(&self) -> Option<PlotterRect> {
        self.computed.rect
    }

    fn is_placed_in_data(&self) -> bool {
        self.x.unit == PlotLengthUnit::Data || self.y.unit == PlotLengthUnit::Data
    }
}

/// A non-data length in screen units: across (`horizontal`) or down; for a position from the
/// view's or plot area's edge, for a length (`is_size`) a fraction of its width or height.
fn screen_length(l: PlotLength, horizontal: bool, is_size: bool, ctx: &PlotContext<'_>) -> f64 {
    let area = match l.unit {
        PlotLengthUnit::RelativeToViewport => ctx.plot_bounds,
        PlotLengthUnit::RelativeToPlotArea => ctx.plot_area,
        PlotLengthUnit::ScreenUnits | PlotLengthUnit::Data => return l.value,
    };
    let (start, extent) = if horizontal { (area.left, area.width) } else { (area.top, area.height) };
    if is_size {
        l.value * extent
    } else {
        start + l.value * extent
    }
}

/// The screen vector of a data vector (`dx` along the x axis, `dy` along the y axis) placed at a
/// data base point.
fn data_vector(xa: &dyn Axis, ya: &dyn Axis, base: (f64, f64), dx: f64, dy: f64) -> ScreenVector {
    xa.transform_xy(base.0 + dx, base.1 + dy, ya) - xa.transform_xy(base.0, base.1, ya)
}

/// The value of a length when it is in data units, else 0.
fn data_part(l: PlotLength) -> f64 {
    if l.unit == PlotLengthUnit::Data {
        l.value
    } else {
        0.0
    }
}

impl Deref for ImageAnnotation {
    type Target = AnnotationCommon;
    fn deref(&self) -> &AnnotationCommon {
        &self.annotation
    }
}

impl DerefMut for ImageAnnotation {
    fn deref_mut(&mut self) -> &mut AnnotationCommon {
        &mut self.annotation
    }
}

impl Annotation for ImageAnnotation {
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

    /// The clip (C# `ImageAnnotation.GetClippingRect`, observed): the usual annotation clip for
    /// an image placed in data units, none for one placed in screen or relative units.
    fn clipping_rect(&self, ctx: &PlotContext<'_>) -> Option<PlotterRect> {
        if !self.is_placed_in_data() {
            return None;
        }
        let c = &self.annotation;
        let r = ctx.clipping_rect(c.computed.x_axis, c.computed.y_axis)?;
        let b = ctx.plot_bounds;
        let x_vertical = ctx.axis(c.computed.x_axis).is_some_and(|a| a.common().is_vertical());
        let (clip_h, clip_v) = if x_vertical { (c.clip_by_y_axis, c.clip_by_x_axis) } else { (c.clip_by_x_axis, c.clip_by_y_axis) };
        let (left, right) = if clip_h { (r.left, r.right()) } else { (b.left, b.right()) };
        let (top, bottom) = if clip_v { (r.top, r.bottom()) } else { (b.top, b.bottom()) };
        Some(PlotterRect::create(left, top, right, bottom))
    }

    fn render(&mut self, rc: &mut dyn RenderContext, ctx: &PlotContext<'_>) -> Result<(), PlotterError> {
        self.computed.rect = None;
        let Some(image) = &self.image_source else {
            return Err(PlotterError::new("an image annotation has no image_source: set it (a PlotterImage) before rendering"));
        };
        let c = &self.annotation;
        let (Some(xa), Some(ya)) = (ctx.axis(c.x_axis_index()), ctx.axis(c.y_axis_index())) else {
            return Ok(());
        };
        let (xd, yd) = (self.x.unit == PlotLengthUnit::Data, self.y.unit == PlotLengthUnit::Data);
        let anchor = if xd && yd {
            xa.transform_xy(self.x.value, self.y.value, ya)
        } else if !xd && !yd {
            ScreenPoint::new(screen_length(self.x, true, false, ctx), screen_length(self.y, false, false, ctx))
        } else {
            let (axis, value, other) = if xd { (xa, self.x.value, self.y) } else { (ya, self.y.value, self.x) };
            let s = axis.transform(value);
            if axis.common().is_vertical() {
                ScreenPoint::new(screen_length(other, true, false, ctx), s)
            } else {
                ScreenPoint::new(s, screen_length(other, false, false, ctx))
            }
        };
        // The data point lengths in data units are measured from: the position where it is in
        // data units and its axis can show it, else the data value under the anchor (a position
        // relative to the plot is no data value - 0 on a logarithmic axis made every length NaN).
        let along = |axis: &dyn Axis, p: ScreenPoint| if axis.common().is_vertical() { p.y } else { p.x };
        let base_of = |axis: &dyn Axis, length: PlotLength| {
            if length.unit == PlotLengthUnit::Data && axis.transform(length.value).is_finite() {
                length.value
            } else {
                axis.inverse_transform(along(axis, anchor))
            }
        };
        let base = (base_of(xa, self.x), base_of(ya, self.y));
        let (w0, h0) = (f64::from(image.width()), f64::from(image.height()));
        let size_vector = data_vector(xa, ya, base, data_part(self.width), data_part(self.height));
        let mut w = if self.width.unit == PlotLengthUnit::Data { size_vector.x.abs() } else { screen_length(self.width, true, true, ctx) };
        let mut h = if self.height.unit == PlotLengthUnit::Data { size_vector.y.abs() } else { screen_length(self.height, false, true, ctx) };
        let (w_set, h_set) = (w > 0.0, h > 0.0);
        match (w_set, h_set) {
            (true, true) => {}
            (true, false) => h = if w0 > 0.0 { w * h0 / w0 } else { 0.0 },
            (false, true) => w = if h0 > 0.0 { h * w0 / h0 } else { 0.0 },
            (false, false) => {
                w = w0;
                h = h0;
            }
        }
        let mut offset = data_vector(xa, ya, base, data_part(self.offset_x), data_part(self.offset_y));
        if self.offset_x.unit != PlotLengthUnit::Data {
            offset.x += screen_length(self.offset_x, true, true, ctx);
        }
        if self.offset_y.unit != PlotLengthUnit::Data {
            offset.y += screen_length(self.offset_y, false, true, ctx);
        }
        let mut left = anchor.x + offset.x;
        let mut top = anchor.y + offset.y;
        match self.horizontal_alignment {
            HorizontalAlignment::Left => {}
            HorizontalAlignment::Center => left -= w / 2.0,
            HorizontalAlignment::Right => left -= w,
        }
        match self.vertical_alignment {
            VerticalAlignment::Top => {}
            VerticalAlignment::Middle => top -= h / 2.0,
            VerticalAlignment::Bottom => top -= h,
        }
        rc.draw_image(image, 0.0, 0.0, w0, h0, left, top, w, h, self.opacity, self.interpolate);
        self.computed.rect = Some(PlotterRect::new(left, top, w, h));
        Ok(())
    }

    fn hit_test(&self, _ctx: &PlotContext<'_>, args: &HitTestArguments) -> Option<ElementHit> {
        let r = self.computed.rect?;
        r.contains_point(args.point).then_some(ElementHit { nearest_hit_point: args.point, item: None, index: 0.0 })
    }
}
