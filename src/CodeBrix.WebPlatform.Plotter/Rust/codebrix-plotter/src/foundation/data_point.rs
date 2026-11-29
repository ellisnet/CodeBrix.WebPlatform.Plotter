//! `DataPoint` and `DataVector`: positions and offsets in DATA space (the units of the axes).

use std::ops::{Add, Mul, Neg, Sub};

/// A point in data space (C# `DataPoint`). A coordinate that is NaN makes the point undefined;
/// [`DataPoint::UNDEFINED`] (both coordinates NaN) breaks a line series into segments.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct DataPoint {
    /// The x coordinate.
    pub x: f64,
    /// The y coordinate.
    pub y: f64,
}

impl DataPoint {
    /// The undefined point: both coordinates NaN (C# `DataPoint.Undefined`).
    pub const UNDEFINED: DataPoint = DataPoint { x: f64::NAN, y: f64::NAN };

    /// A point (C# `new DataPoint(x, y)`).
    pub const fn new(x: f64, y: f64) -> DataPoint {
        DataPoint { x, y }
    }

    /// True when neither coordinate is NaN (C# `IsDefined()`). Infinite coordinates count as
    /// defined, as in C#; an axis rejects them later ([`crate::axes::Axis::is_valid_value`]).
    pub fn is_defined(self) -> bool {
        !self.x.is_nan() && !self.y.is_nan()
    }
}

impl Add<DataVector> for DataPoint {
    type Output = DataPoint;
    fn add(self, v: DataVector) -> DataPoint {
        DataPoint::new(self.x + v.x, self.y + v.y)
    }
}

impl Sub<DataVector> for DataPoint {
    type Output = DataPoint;
    fn sub(self, v: DataVector) -> DataPoint {
        DataPoint::new(self.x - v.x, self.y - v.y)
    }
}

impl Sub<DataPoint> for DataPoint {
    type Output = DataVector;
    fn sub(self, p: DataPoint) -> DataVector {
        DataVector::new(self.x - p.x, self.y - p.y)
    }
}

/// An offset in data space (C# `DataVector`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct DataVector {
    /// The x component.
    pub x: f64,
    /// The y component.
    pub y: f64,
}

impl DataVector {
    /// The undefined vector: both components NaN (C# `DataVector.Undefined`).
    pub const UNDEFINED: DataVector = DataVector { x: f64::NAN, y: f64::NAN };

    /// A vector (C# `new DataVector(x, y)`).
    pub const fn new(x: f64, y: f64) -> DataVector {
        DataVector { x, y }
    }

    /// The length (C# `Length`).
    pub fn length(self) -> f64 {
        self.length_squared().sqrt()
    }

    /// The squared length (C# `LengthSquared`).
    pub fn length_squared(self) -> f64 {
        self.x * self.x + self.y * self.y
    }

    /// True when neither component is NaN.
    pub fn is_defined(self) -> bool {
        !self.x.is_nan() && !self.y.is_nan()
    }
}

impl Add for DataVector {
    type Output = DataVector;
    fn add(self, v: DataVector) -> DataVector {
        DataVector::new(self.x + v.x, self.y + v.y)
    }
}

impl Sub for DataVector {
    type Output = DataVector;
    fn sub(self, v: DataVector) -> DataVector {
        DataVector::new(self.x - v.x, self.y - v.y)
    }
}

impl Mul<f64> for DataVector {
    type Output = DataVector;
    fn mul(self, f: f64) -> DataVector {
        DataVector::new(self.x * f, self.y * f)
    }
}

impl Neg for DataVector {
    type Output = DataVector;
    fn neg(self) -> DataVector {
        DataVector::new(-self.x, -self.y)
    }
}
