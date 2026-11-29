//! Hit-testing and the tracker result (C# `HitTestArguments`, `HitTestResult`,
//! `TrackerHitResult`). Elements refer to each other by INDEX into the model's collections, not by
//! reference.

use crate::{DataPoint, PlotterRect, ScreenPoint};

/// Where to hit-test and how far a hit may be (C# `HitTestArguments`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HitTestArguments {
    /// The point, in screen units.
    pub point: ScreenPoint,
    /// The largest distance that still counts as a hit, in screen units.
    pub tolerance: f64,
}

impl HitTestArguments {
    /// The arguments (C# `new HitTestArguments(point, tolerance)`).
    pub fn new(point: ScreenPoint, tolerance: f64) -> HitTestArguments {
        HitTestArguments { point, tolerance }
    }
}

/// Which element of a model (C# `HitTestResult.Element`, a reference there): the collection and
/// the index in it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ElementRef {
    /// `model.axes[index]`.
    Axis(usize),
    /// `model.series[index]`.
    Series(usize),
    /// `model.annotations[index]`.
    Annotation(usize),
    /// `model.legends[index]`.
    Legend(usize),
}

/// What an element's own `hit_test` returns: where it was hit and which of its items (the
/// model adds which element it was, giving a [`HitTestResult`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ElementHit {
    /// The nearest point of the element that was hit, in screen units.
    pub nearest_hit_point: ScreenPoint,
    /// The item hit (a data point's index, a slice's index ...), if the element has items.
    pub item: Option<usize>,
    /// The position along the element's items; fractional between two items (C# `Index`).
    pub index: f64,
}

/// A hit (C# `HitTestResult`): the element, the nearest point hit, the item and its index.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HitTestResult {
    /// The element that was hit.
    pub element: ElementRef,
    /// The nearest point of the element, in screen units.
    pub nearest_hit_point: ScreenPoint,
    /// The item hit, if any.
    pub item: Option<usize>,
    /// The position along the element's items (C# `Index`).
    pub index: f64,
}

impl HitTestResult {
    /// A result from an element's hit.
    pub fn new(element: ElementRef, hit: ElementHit) -> HitTestResult {
        HitTestResult { element, nearest_hit_point: hit.nearest_hit_point, item: hit.item, index: hit.index }
    }
}

/// What a tracker shows (C# `TrackerHitResult`): the series and item, the data point, where it
/// is on screen and the text. The series and axes are INDICES into the model's collections; a
/// series' `get_nearest_point` fills `x_axis` / `y_axis` / `data_point` / `position` / `item` /
/// `index` / `text`, and the model fills `series`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TrackerHitResult {
    /// The series (index into `model.series`).
    pub series: Option<usize>,
    /// The data point.
    pub data_point: DataPoint,
    /// The item (index into the series' items): the point's, or for a point interpolated along a
    /// line the nearest item (as C#).
    pub item: Option<usize>,
    /// The position along the series' items; fractional when interpolated (C# `Index`).
    pub index: f64,
    /// Where the point is, in screen units (C# `Position`).
    pub position: ScreenPoint,
    /// The tracker text (from the series' tracker format string).
    pub text: String,
    /// The extent of the tracker's cross-hair lines (C# `LineExtents`): usually the series'
    /// clipping rectangle.
    pub line_extents: PlotterRect,
    /// The series' x axis (index into `model.axes`).
    pub x_axis: Option<usize>,
    /// The series' y axis (index into `model.axes`).
    pub y_axis: Option<usize>,
}
