//! `FunctionAnnotation`: the curve of a function across the plot (C# `FunctionAnnotation`), as
//! observed in the .NET library (`out_function.txt`).

use std::any::Any;
use std::fmt;
use std::ops::{Deref, DerefMut};
use std::rc::Rc;

use super::path::{hit_test_path, render_path, PathAnnotationCommon};
use super::{Annotation, AnnotationCommon};
use crate::model::{ElementHit, HitTestArguments, PlotContext};
use crate::rendering::RenderContext;
use crate::PlotterError;

/// Which way a function annotation's equation reads (C# `FunctionAnnotationType`).
///
/// OBSERVED (reference quirk 3): `EquationX` draws `y = f(x)` - the equation takes x and gives
/// y -, `EquationY` draws `x = f(y)`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum FunctionAnnotationType {
    /// `y = f(x)`, sampled across the x axis (the default).
    #[default]
    EquationX = 0,
    /// `x = f(y)`, sampled across the y axis.
    EquationY = 1,
}

/// The equation of a function annotation (C# `Func<double, double>`).
pub type FunctionAnnotationEquation = Rc<dyn Fn(f64) -> f64>;

/// The curve of a function (C# `FunctionAnnotation`), drawn as a path annotation (colour, dashes,
/// limits, text along the line - see [`PathAnnotationCommon`]).
///
/// ```
/// use std::rc::Rc;
/// use codebrix_plotter::annotations::{FunctionAnnotation, FunctionAnnotationType};
/// let parabola = FunctionAnnotation::new(FunctionAnnotationType::EquationX, |x| 2.0 + 0.08 * x * x);
/// assert_eq!(parabola.resolution, 400);
/// let mut wave = FunctionAnnotation::new(FunctionAnnotationType::EquationY, |y| 5.0 + 3.0 * y.sin());
/// wave.text = "x = 5 + 3 sin y".into();
/// ```
///
/// SAMPLING (observed): for `EquationX` the x range is the x axis' visible range limited by
/// `minimum_x` / `maximum_x` (`minimum_y` / `maximum_y` are not used); the step is that range
/// divided by `resolution`, and the samples run from the range's start to one step beyond its
/// end, where the clip hides it (`resolution + 2` samples, one fewer when .NET's adding up of
/// the step rounds past that end - the count is .NET's). `EquationY` likewise samples the y
/// axis' range limited by `minimum_y` / `maximum_y` (`minimum_x` / `maximum_x` unused). Without
/// an `equation` nothing is drawn.
/// DIFFERENCES: the samples are `start + i * step` (.NET adds the step up, so its samples drift
/// by rounding); a sample the function answers with NaN or an infinity is left out, the curve
/// joining its neighbours as a polyline annotation joins across an undefined point (.NET keeps
/// it, and when it is the first sample its path reduction then draws nothing at all); a
/// `resolution` above [`FunctionAnnotation::MAX_RESOLUTION`] samples that many steps (bounded
/// work per frame).
#[derive(Clone)]
pub struct FunctionAnnotation {
    /// The path members (the annotation dereferences to them).
    pub path: PathAnnotationCommon,
    /// Which way the equation reads (C# `Type`, EquationX).
    pub annotation_type: FunctionAnnotationType,
    /// The function; `None` draws nothing (C# `Equation`, null).
    pub equation: Option<FunctionAnnotationEquation>,
    /// How many steps the range is sampled in (C# `Resolution`, 400); at most
    /// [`FunctionAnnotation::MAX_RESOLUTION`] are used.
    pub resolution: i32,
}

impl Default for FunctionAnnotation {
    fn default() -> FunctionAnnotation {
        FunctionAnnotation { path: PathAnnotationCommon::default(), annotation_type: FunctionAnnotationType::EquationX, equation: None, resolution: 400 }
    }
}

impl fmt::Debug for FunctionAnnotation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("FunctionAnnotation")
            .field("path", &self.path)
            .field("annotation_type", &self.annotation_type)
            .field("equation", &self.equation.as_ref().map(|_| "Fn(f64) -> f64"))
            .field("resolution", &self.resolution)
            .finish()
    }
}

impl FunctionAnnotation {
    /// The most steps one frame samples (no C# counterpart: .NET samples any `Resolution`, so a
    /// value of a billion costs a billion calls per frame); a larger `resolution` counts as this.
    pub const MAX_RESOLUTION: i32 = 100_000;

    /// A function annotation of a type and an equation, everything else default.
    pub fn new(annotation_type: FunctionAnnotationType, equation: impl Fn(f64) -> f64 + 'static) -> FunctionAnnotation {
        FunctionAnnotation { annotation_type, equation: Some(Rc::new(equation)), ..Default::default() }
    }
}

impl Deref for FunctionAnnotation {
    type Target = PathAnnotationCommon;
    fn deref(&self) -> &PathAnnotationCommon {
        &self.path
    }
}

impl DerefMut for FunctionAnnotation {
    fn deref_mut(&mut self) -> &mut PathAnnotationCommon {
        &mut self.path
    }
}

impl Annotation for FunctionAnnotation {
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
        let c = &self.path.textual.annotation;
        let (Some(xa), Some(ya)) = (ctx.axis(c.x_axis_index()), ctx.axis(c.y_axis_index())) else {
            return Ok(());
        };
        let Some(f) = self.equation.clone() else {
            return Ok(());
        };
        let p = &self.path;
        let (axis, lo, hi) = match self.annotation_type {
            FunctionAnnotationType::EquationX => (xa.common(), p.minimum_x, p.maximum_x),
            FunctionAnnotationType::EquationY => (ya.common(), p.minimum_y, p.maximum_y),
        };
        let (v0, v1) = (lo.max(axis.actual_minimum()), hi.min(axis.actual_maximum()));
        let resolution = self.resolution.clamp(1, FunctionAnnotation::MAX_RESOLUTION);
        let step = (v1 - v0) / f64::from(resolution);
        let pts = &mut self.path.computed.screen_points;
        if step.is_finite() && step > 0.0 {
            // The samples are v0 + i * step (a multiplication); HOW MANY follows .NET, which adds
            // the step up while the sum is at most one step past the end: resolution + 2
            // samples, or one fewer when the rounding of the sum carries the last one past it.
            let n = resolution as usize + 1;
            let (end, mut acc) = (v1 + step, v0);
            for _ in 0..n {
                acc += step;
            }
            let count = if acc <= end { n + 1 } else { n };
            for i in 0..count {
                let v = v0 + i as f64 * step;
                let w = f(v);
                let p = match self.annotation_type {
                    FunctionAnnotationType::EquationX => xa.transform_xy(v, w, ya),
                    FunctionAnnotationType::EquationY => xa.transform_xy(w, v, ya),
                };
                if p.x.is_finite() && p.y.is_finite() {
                    pts.push(p);
                }
            }
        }
        render_path(&mut self.path, rc, ctx);
        Ok(())
    }

    fn hit_test(&self, ctx: &PlotContext<'_>, args: &HitTestArguments) -> Option<ElementHit> {
        hit_test_path(&self.path, ctx, args)
    }
}
