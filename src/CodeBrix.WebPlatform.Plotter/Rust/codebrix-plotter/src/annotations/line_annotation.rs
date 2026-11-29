//! `LineAnnotation`: a horizontal, vertical or sloped straight line (C# `LineAnnotation`).

use std::any::Any;
use std::ops::{Deref, DerefMut};

use super::path::{hit_test_path, render_path, PathAnnotationCommon};
use super::{Annotation, AnnotationCommon};
use crate::model::{ElementHit, HitTestArguments, PlotContext};
use crate::rendering::RenderContext;
use crate::PlotterError;

/// The kind of a line annotation (C# `LineAnnotationType`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum LineAnnotationType {
    /// A horizontal line at `y`.
    Horizontal,
    /// A vertical line at `x`.
    Vertical,
    /// `y = slope * x + intercept` (the default).
    #[default]
    LinearEquation,
}

/// A straight line across the plot (C# `LineAnnotation`), with an optional text along it.
///
/// ```
/// use codebrix_plotter::annotations::{AnnotationTextOrientation, LineAnnotation};
/// use codebrix_plotter::{LineStyle, PlotterColors};
/// let mut limit = LineAnnotation::horizontal(3.0);
/// limit.color = PlotterColors::RED;
/// limit.line_style = LineStyle::Dash;
/// limit.text = "threshold".into();
/// limit.text_orientation = AnnotationTextOrientation::Horizontal;
/// ```
///
/// THE LINE (observed): a horizontal line runs along the x axis' range limited by `minimum_x` /
/// `maximum_x`; a vertical one along the y axis' range limited by `minimum_y` / `maximum_y`; a
/// linear equation from the x axis' range limited by `minimum_x` / `maximum_x`, in data order
/// (smallest x first). DIFFERENCE: a linear equation is also limited to where its y lies within
/// `minimum_y` / `maximum_y` and the y axis' range, so that a steep line's text sits at the end
/// that is on screen (.NET ignores `minimum_y` / `maximum_y` there and places the text at the
/// line's far end, which can be off screen). The line and its text are drawn by
/// [`render_path`]; transposed axes turn it with them.
#[derive(Clone, Debug)]
pub struct LineAnnotation {
    /// The path members (the annotation dereferences to them).
    pub path: PathAnnotationCommon,
    /// Horizontal, vertical or a linear equation (C# `Type`, LinearEquation).
    pub annotation_type: LineAnnotationType,
    /// The x of a vertical line (C# `X`, 0).
    pub x: f64,
    /// The y of a horizontal line (C# `Y`, 0).
    pub y: f64,
    /// The slope of a linear equation (C# `Slope`, 0).
    pub slope: f64,
    /// The intercept of a linear equation (C# `Intercept`, 0).
    pub intercept: f64,
}

impl Default for LineAnnotation {
    fn default() -> LineAnnotation {
        LineAnnotation { path: PathAnnotationCommon::default(), annotation_type: LineAnnotationType::LinearEquation, x: 0.0, y: 0.0, slope: 0.0, intercept: 0.0 }
    }
}

impl LineAnnotation {
    /// A horizontal line at `y`.
    pub fn horizontal(y: f64) -> LineAnnotation {
        LineAnnotation { annotation_type: LineAnnotationType::Horizontal, y, ..Default::default() }
    }

    /// A vertical line at `x`.
    pub fn vertical(x: f64) -> LineAnnotation {
        LineAnnotation { annotation_type: LineAnnotationType::Vertical, x, ..Default::default() }
    }

    /// The line `y = slope * x + intercept`.
    pub fn linear(slope: f64, intercept: f64) -> LineAnnotation {
        LineAnnotation { annotation_type: LineAnnotationType::LinearEquation, slope, intercept, ..Default::default() }
    }

    /// The two data points the line runs between in a laid-out model (smallest coordinate
    /// first), `None` when its axes are unresolved or nothing of it is within its limits.
    pub fn data_points(&self, ctx: &PlotContext<'_>) -> Option<(crate::DataPoint, crate::DataPoint)> {
        let c = &self.path.textual.annotation;
        let xa = ctx.axis(c.x_axis_index())?.common();
        let ya = ctx.axis(c.y_axis_index())?.common();
        let p = &self.path;
        let (x0, x1) = (p.minimum_x.max(xa.clip_minimum()), p.maximum_x.min(xa.clip_maximum()));
        let (y0, y1) = (p.minimum_y.max(ya.clip_minimum()), p.maximum_y.min(ya.clip_maximum()));
        use crate::DataPoint as D;
        match self.annotation_type {
            LineAnnotationType::Horizontal => Some((D::new(x0, self.y), D::new(x1, self.y))),
            LineAnnotationType::Vertical => Some((D::new(self.x, y0), D::new(self.x, y1))),
            LineAnnotationType::LinearEquation => {
                let (mut lo, mut hi) = (x0, x1);
                if self.slope != 0.0 {
                    let (a, b) = ((y0 - self.intercept) / self.slope, (y1 - self.intercept) / self.slope);
                    lo = lo.max(a.min(b));
                    hi = hi.min(a.max(b));
                } else if self.intercept < y0 || self.intercept > y1 {
                    return None;
                }
                if lo.is_nan() || hi.is_nan() || lo > hi {
                    return None;
                }
                let f = |x: f64| self.slope * x + self.intercept;
                Some((D::new(lo, f(lo)), D::new(hi, f(hi))))
            }
        }
    }
}

impl Deref for LineAnnotation {
    type Target = PathAnnotationCommon;
    fn deref(&self) -> &PathAnnotationCommon {
        &self.path
    }
}

impl DerefMut for LineAnnotation {
    fn deref_mut(&mut self) -> &mut PathAnnotationCommon {
        &mut self.path
    }
}

impl Annotation for LineAnnotation {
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
        let ends = self.data_points(ctx);
        let c = &self.path.textual.annotation;
        let (Some(xa), Some(ya)) = (ctx.axis(c.x_axis_index()), ctx.axis(c.y_axis_index())) else {
            return Ok(());
        };
        let pts = &mut self.path.computed.screen_points;
        pts.clear();
        if let Some((a, b)) = ends {
            pts.push(xa.transform_xy(a.x, a.y, ya));
            pts.push(xa.transform_xy(b.x, b.y, ya));
        }
        render_path(&mut self.path, rc, ctx);
        Ok(())
    }

    fn hit_test(&self, ctx: &PlotContext<'_>, args: &HitTestArguments) -> Option<ElementHit> {
        hit_test_path(&self.path, ctx, args)
    }
}
