//! `PolylineAnnotation`: a line through data points, optionally smoothed (C#
//! `PolylineAnnotation`), as observed in the .NET library
//! (`out_polyline.txt`).

use std::any::Any;
use std::ops::{Deref, DerefMut};

use super::path::{hit_test_path, render_path, PathAnnotationCommon};
use super::{Annotation, AnnotationCommon};
use crate::model::{ElementHit, HitTestArguments, PlotContext};
use crate::rendering::clipping::inflated_clip;
use crate::rendering::RenderContext;
use crate::series::InterpolationAlgorithmRef;
use crate::{DataPoint, PlotterError, ScreenPoint};

/// The screen tolerance smoothing samples a polyline annotation's curve at (the line series'
/// value).
const SMOOTHING_TOLERANCE: f64 = 0.25;

/// A line through data points (C# `PolylineAnnotation`), drawn as a path annotation (colour,
/// dashes, text along the line - see [`PathAnnotationCommon`]).
///
/// ```
/// use codebrix_plotter::annotations::PolylineAnnotation;
/// use codebrix_plotter::series::InterpolationAlgorithms;
/// use codebrix_plotter::DataPoint;
/// let mut a = PolylineAnnotation::from_points([DataPoint::new(1.0, 2.0), DataPoint::new(2.0, 5.0), DataPoint::new(3.0, 3.0)]);
/// a.interpolation_algorithm = Some(InterpolationAlgorithms::canonical_spline());
/// a.text = "smoothed".into();
/// ```
///
/// DRAWING (observed): the points in data order through the annotation's axes; a point that is
/// undefined (or that its axis cannot show) is left out - the line joins its neighbours. With
/// an `interpolation_algorithm` the screen points are smoothed (as a line series smooths) before
/// the path's minimum segment length reduces them. The path's `minimum_x` / `maximum_x` /
/// `minimum_y` / `maximum_y` do not limit a polyline (as .NET). DIFFERENCE (from the shared
/// splines): a smoothed curve starts at the first point (the .NET canonical spline leaves the
/// first point out).
#[derive(Clone, Debug, Default)]
pub struct PolylineAnnotation {
    /// The path members (the annotation dereferences to them).
    pub path: PathAnnotationCommon,
    /// The points, in data units (C# `Points`).
    pub points: Vec<DataPoint>,
    /// The smoothing; `None` for straight segments (C# `InterpolationAlgorithm`, null).
    pub interpolation_algorithm: Option<InterpolationAlgorithmRef>,
    /// Buffers kept between frames.
    pub computed: PolylineAnnotationComputed,
}

/// The buffers a polyline annotation keeps between frames.
#[derive(Clone, Debug, Default)]
pub struct PolylineAnnotationComputed {
    raw: Vec<ScreenPoint>,
}

impl PolylineAnnotation {
    /// A polyline through data points, everything else default.
    pub fn from_points(points: impl IntoIterator<Item = DataPoint>) -> PolylineAnnotation {
        PolylineAnnotation { points: points.into_iter().collect(), ..Default::default() }
    }
}

impl Deref for PolylineAnnotation {
    type Target = PathAnnotationCommon;
    fn deref(&self) -> &PathAnnotationCommon {
        &self.path
    }
}

impl DerefMut for PolylineAnnotation {
    fn deref_mut(&mut self) -> &mut PathAnnotationCommon {
        &mut self.path
    }
}

impl Annotation for PolylineAnnotation {
    fn common(&self) -> &AnnotationCommon {
        &self.path.textual.annotation
    }
    fn common_mut(&mut self) -> &mut AnnotationCommon {
        &mut self.path.textual.annotation
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }

    fn render(&mut self, rc: &mut dyn RenderContext, ctx: &PlotContext<'_>) -> Result<(), PlotterError> {
        self.path.computed.screen_points.clear();
        // Smoothing samples only what can be seen (rendering::clipping): the annotation's clip
        // (else the plot bounds) grown as the model's clipping context grows it for this line.
        let visible = inflated_clip(self.clipping_rect(ctx).unwrap_or(ctx.plot_bounds), ctx.plot_bounds, self.path.stroke_thickness);
        let c = &self.path.textual.annotation;
        let (Some(xa), Some(ya)) = (ctx.axis(c.x_axis_index()), ctx.axis(c.y_axis_index())) else {
            return Ok(());
        };
        let raw = &mut self.computed.raw;
        raw.clear();
        raw.extend(self.points.iter().filter(|p| p.is_defined() && xa.is_valid_value(p.x) && ya.is_valid_value(p.y)).map(|p| xa.transform_xy(p.x, p.y, ya)));
        match &self.interpolation_algorithm {
            Some(alg) if raw.len() > 2 => alg.create_spline_screen_in(raw, false, SMOOTHING_TOLERANCE, visible, &mut self.path.computed.screen_points),
            _ => self.path.computed.screen_points.extend_from_slice(raw),
        }
        render_path(&mut self.path, rc, ctx);
        Ok(())
    }

    fn hit_test(&self, ctx: &PlotContext<'_>, args: &HitTestArguments) -> Option<ElementHit> {
        hit_test_path(&self.path, ctx, args)
    }
}
