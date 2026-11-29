//! `PlotterRect`: an axis-aligned rectangle in screen units.

use super::{PlotterSize, PlotterThickness, ScreenPoint};

/// An axis-aligned rectangle in screen units (C# `PlotterRect`): left, top, width, height.
/// Width and height are never negative: the constructors normalise (where C# would throw on a
/// negative size, the Rust constructors clamp it to zero).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PlotterRect {
    /// The left edge.
    pub left: f64,
    /// The top edge.
    pub top: f64,
    /// The width (0 or more).
    pub width: f64,
    /// The height (0 or more).
    pub height: f64,
}

impl PlotterRect {
    /// A rectangle that contains every finite point (C# `PlotterRect.Everything`).
    pub const EVERYTHING: PlotterRect = PlotterRect { left: f64::NEG_INFINITY, top: f64::NEG_INFINITY, width: f64::INFINITY, height: f64::INFINITY };

    /// A rectangle from its left, top, width and height (C# `new PlotterRect(left, top, width,
    /// height)`). A negative or NaN width or height becomes 0.
    pub fn new(left: f64, top: f64, width: f64, height: f64) -> PlotterRect {
        PlotterRect { left, top, width: if width > 0.0 { width } else { 0.0 }, height: if height > 0.0 { height } else { 0.0 } }
    }

    /// The rectangle spanned by two corner coordinates in any order (C# static `Create(x0, y0,
    /// x1, y1)`).
    pub fn create(x0: f64, y0: f64, x1: f64, y1: f64) -> PlotterRect {
        PlotterRect::new(x0.min(x1), y0.min(y1), (x1 - x0).abs(), (y1 - y0).abs())
    }

    /// The rectangle spanned by two corner points (C# `new PlotterRect(p0, p1)`).
    pub fn from_points(p0: ScreenPoint, p1: ScreenPoint) -> PlotterRect {
        PlotterRect::create(p0.x, p0.y, p1.x, p1.y)
    }

    /// A rectangle from its top-left corner and size (C# `new PlotterRect(p0, size)`).
    pub fn from_point_and_size(p0: ScreenPoint, size: PlotterSize) -> PlotterRect {
        PlotterRect::new(p0.x, p0.y, size.width, size.height)
    }

    /// The right edge (C# `Right`).
    pub fn right(&self) -> f64 {
        self.left + self.width
    }

    /// The bottom edge (C# `Bottom`).
    pub fn bottom(&self) -> f64 {
        self.top + self.height
    }

    /// The centre (C# `Center`).
    pub fn center(&self) -> ScreenPoint {
        ScreenPoint::new(self.left + self.width * 0.5, self.top + self.height * 0.5)
    }

    /// The top-left corner (C# `TopLeft`).
    pub fn top_left(&self) -> ScreenPoint {
        ScreenPoint::new(self.left, self.top)
    }

    /// The top-right corner (C# `TopRight`).
    pub fn top_right(&self) -> ScreenPoint {
        ScreenPoint::new(self.right(), self.top)
    }

    /// The bottom-left corner (C# `BottomLeft`).
    pub fn bottom_left(&self) -> ScreenPoint {
        ScreenPoint::new(self.left, self.bottom())
    }

    /// The bottom-right corner (C# `BottomRight`).
    pub fn bottom_right(&self) -> ScreenPoint {
        ScreenPoint::new(self.right(), self.bottom())
    }

    /// True when the point lies inside or on the edge (C# `Contains(x, y)`).
    pub fn contains(&self, x: f64, y: f64) -> bool {
        // Written against the width and height so that EVERYTHING (infinite) contains all points.
        x >= self.left && x - self.left <= self.width && y >= self.top && y - self.top <= self.height
    }

    /// True when the point lies inside or on the edge (C# `Contains(p)`).
    pub fn contains_point(&self, p: ScreenPoint) -> bool {
        self.contains(p.x, p.y)
    }

    /// The rectangle grown by `dx` left and right and `dy` top and bottom (C# `Inflate(dx,
    /// dy)`).
    pub fn inflate(&self, dx: f64, dy: f64) -> PlotterRect {
        PlotterRect::new(self.left - dx, self.top - dy, self.width + dx * 2.0, self.height + dy * 2.0)
    }

    /// The rectangle grown by a thickness on each side (C# `Inflate(PlotterThickness)`).
    pub fn inflate_thickness(&self, t: PlotterThickness) -> PlotterRect {
        PlotterRect::new(self.left - t.left, self.top - t.top, self.width + t.left + t.right, self.height + t.top + t.bottom)
    }

    /// The rectangle shrunk by a thickness on each side (C# `Deflate(PlotterThickness)`).
    pub fn deflate(&self, t: PlotterThickness) -> PlotterRect {
        PlotterRect::new(self.left + t.left, self.top + t.top, self.width - t.left - t.right, self.height - t.top - t.bottom)
    }

    /// The overlap of two rectangles (C# `Intersect`); an empty rectangle when they do not
    /// overlap.
    pub fn intersect(&self, r: PlotterRect) -> PlotterRect {
        let left = self.left.max(r.left);
        let top = self.top.max(r.top);
        let right = self.right().min(r.right());
        let bottom = self.bottom().min(r.bottom());
        if right < left || bottom < top {
            return PlotterRect::new(left, top, 0.0, 0.0);
        }
        PlotterRect::new(left, top, right - left, bottom - top)
    }

    /// The rectangle moved by an offset (C# `Offset(dx, dy)`).
    pub fn offset(&self, dx: f64, dy: f64) -> PlotterRect {
        PlotterRect::new(self.left + dx, self.top + dy, self.width, self.height)
    }

    /// The rectangle clipped to another (C# `Clip`): the same as [`PlotterRect::intersect`].
    pub fn clip(&self, r: PlotterRect) -> PlotterRect {
        self.intersect(r)
    }

    /// The size of the rectangle.
    pub fn size(&self) -> PlotterSize {
        PlotterSize::new(self.width, self.height)
    }
}
