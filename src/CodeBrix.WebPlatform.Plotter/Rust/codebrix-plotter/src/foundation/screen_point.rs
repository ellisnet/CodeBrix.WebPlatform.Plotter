//! `ScreenPoint` and `ScreenVector`: positions and offsets in SCREEN units (CSS pixels, origin
//! at the top left, y growing downwards), as the C# library's screen units.

use std::ops::{Add, Mul, Neg, Sub};

/// A point in screen units (C# `ScreenPoint`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ScreenPoint {
    /// The x coordinate (CSS pixels from the left).
    pub x: f64,
    /// The y coordinate (CSS pixels from the top).
    pub y: f64,
}

impl ScreenPoint {
    /// The undefined point: both coordinates NaN (C# `ScreenPoint.Undefined`).
    pub const UNDEFINED: ScreenPoint = ScreenPoint { x: f64::NAN, y: f64::NAN };

    /// A point (C# `new ScreenPoint(x, y)`).
    pub const fn new(x: f64, y: f64) -> ScreenPoint {
        ScreenPoint { x, y }
    }

    /// True when either coordinate is NaN (C# static `ScreenPoint.IsUndefined(p)`).
    pub fn is_undefined(self) -> bool {
        self.x.is_nan() || self.y.is_nan()
    }

    /// The distance to another point (C# `DistanceTo`).
    pub fn distance_to(self, p: ScreenPoint) -> f64 {
        self.distance_to_squared(p).sqrt()
    }

    /// The squared distance to another point (C# `DistanceToSquared`).
    pub fn distance_to_squared(self, p: ScreenPoint) -> f64 {
        let dx = p.x - self.x;
        let dy = p.y - self.y;
        dx * dx + dy * dy
    }
}

impl Add<ScreenVector> for ScreenPoint {
    type Output = ScreenPoint;
    fn add(self, v: ScreenVector) -> ScreenPoint {
        ScreenPoint::new(self.x + v.x, self.y + v.y)
    }
}

impl Sub<ScreenVector> for ScreenPoint {
    type Output = ScreenPoint;
    fn sub(self, v: ScreenVector) -> ScreenPoint {
        ScreenPoint::new(self.x - v.x, self.y - v.y)
    }
}

impl Sub<ScreenPoint> for ScreenPoint {
    type Output = ScreenVector;
    fn sub(self, p: ScreenPoint) -> ScreenVector {
        ScreenVector::new(self.x - p.x, self.y - p.y)
    }
}

/// An offset in screen units (C# `ScreenVector`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ScreenVector {
    /// The x component.
    pub x: f64,
    /// The y component.
    pub y: f64,
}

impl ScreenVector {
    /// A vector (C# `new ScreenVector(x, y)`).
    pub const fn new(x: f64, y: f64) -> ScreenVector {
        ScreenVector { x, y }
    }

    /// The length (C# `Length`).
    pub fn length(self) -> f64 {
        self.length_squared().sqrt()
    }

    /// The squared length (C# `LengthSquared`).
    pub fn length_squared(self) -> f64 {
        self.x * self.x + self.y * self.y
    }

    /// Scales the vector to length 1 in place (C# `Normalize()`); a zero vector stays zero.
    pub fn normalize(&mut self) {
        *self = self.normalized();
    }

    /// The vector scaled to length 1 (a zero vector stays zero).
    pub fn normalized(self) -> ScreenVector {
        let l = self.length();
        if l > 0.0 {
            ScreenVector::new(self.x / l, self.y / l)
        } else {
            self
        }
    }
}

impl Add for ScreenVector {
    type Output = ScreenVector;
    fn add(self, v: ScreenVector) -> ScreenVector {
        ScreenVector::new(self.x + v.x, self.y + v.y)
    }
}

impl Sub for ScreenVector {
    type Output = ScreenVector;
    fn sub(self, v: ScreenVector) -> ScreenVector {
        ScreenVector::new(self.x - v.x, self.y - v.y)
    }
}

impl Mul<f64> for ScreenVector {
    type Output = ScreenVector;
    fn mul(self, f: f64) -> ScreenVector {
        ScreenVector::new(self.x * f, self.y * f)
    }
}

impl Neg for ScreenVector {
    type Output = ScreenVector;
    fn neg(self) -> ScreenVector {
        ScreenVector::new(-self.x, -self.y)
    }
}
