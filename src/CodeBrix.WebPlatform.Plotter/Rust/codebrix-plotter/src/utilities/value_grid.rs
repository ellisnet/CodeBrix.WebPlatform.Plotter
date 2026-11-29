//! `ValueGrid`: a two-dimensional array of values (the role of C#'s `double[,]` in
//! `HeatMapSeries.Data` and `ContourSeries.Data`).

use std::ops::{Index, IndexMut};

/// A rectangular grid of values indexed `[i, j]` (C# `double[,]`): `i` runs along the FIRST
/// dimension (`width` values, the x direction of a heat map or contour series) and `j` along the
/// second (`height` values, the y direction). Stored contiguously, `j` fastest.
///
/// ```
/// use codebrix_plotter::utilities::ValueGrid;
/// let mut g = ValueGrid::from_fn(3, 2, |i, j| (i + 10 * j) as f64);
/// assert_eq!((g.width(), g.height()), (3, 2));
/// assert_eq!(g[(2, 1)], 12.0);
/// g[(0, 0)] = -1.0;
/// assert_eq!(g.get(0, 0), Some(-1.0));
/// assert_eq!(g.get(3, 0), None);
/// ```
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ValueGrid {
    width: usize,
    height: usize,
    values: Vec<f64>,
}

impl ValueGrid {
    /// A grid of zeros (C# `new double[width, height]`).
    pub fn new(width: usize, height: usize) -> ValueGrid {
        ValueGrid { width, height, values: vec![0.0; width * height] }
    }

    /// A grid whose value at `[i, j]` is `f(i, j)`.
    pub fn from_fn(width: usize, height: usize, mut f: impl FnMut(usize, usize) -> f64) -> ValueGrid {
        let mut values = Vec::with_capacity(width * height);
        for i in 0..width {
            for j in 0..height {
                values.push(f(i, j));
            }
        }
        ValueGrid { width, height, values }
    }

    /// A grid from its columns: `columns[i][j]` becomes `[i, j]` (the C# literal
    /// `new double[,] { { a, b }, { c, d } }` is `from_columns(vec![vec![a, b], vec![c, d]])`).
    /// Columns of different lengths are refused with a message.
    pub fn from_columns(columns: Vec<Vec<f64>>) -> Result<ValueGrid, crate::PlotterError> {
        let width = columns.len();
        let height = columns.first().map_or(0, Vec::len);
        if columns.iter().any(|c| c.len() != height) {
            return Err(crate::PlotterError::new("every column of a ValueGrid must have the same number of values"));
        }
        Ok(ValueGrid { width, height, values: columns.into_iter().flatten().collect() })
    }

    /// The size of the first dimension (C# `GetLength(0)`).
    pub fn width(&self) -> usize {
        self.width
    }

    /// The size of the second dimension (C# `GetLength(1)`).
    pub fn height(&self) -> usize {
        self.height
    }

    /// True when the grid holds no value.
    pub fn is_empty(&self) -> bool {
        self.values.is_empty()
    }

    /// The value at `[i, j]`, `None` outside the grid.
    pub fn get(&self, i: usize, j: usize) -> Option<f64> {
        if i < self.width && j < self.height {
            Some(self.values[i * self.height + j])
        } else {
            None
        }
    }

    /// Sets the value at `[i, j]` (nothing outside the grid).
    pub fn set(&mut self, i: usize, j: usize, value: f64) {
        if i < self.width && j < self.height {
            self.values[i * self.height + j] = value;
        }
    }

    /// All values, `[0, 0]`, `[0, 1]`, ... (`j` fastest).
    pub fn values(&self) -> &[f64] {
        &self.values
    }

    /// All values, mutable (after changing a heat map's values in place, call its `invalidate`).
    pub fn values_mut(&mut self) -> &mut [f64] {
        &mut self.values
    }

    /// The smallest and largest finite value (NaN, NaN when there is none).
    pub fn min_max(&self) -> (f64, f64) {
        let (mut lo, mut hi) = (f64::NAN, f64::NAN);
        for &v in self.values.iter().filter(|v| v.is_finite()) {
            lo = if lo.is_nan() { v } else { lo.min(v) };
            hi = if hi.is_nan() { v } else { hi.max(v) };
        }
        (lo, hi)
    }
}

impl Index<(usize, usize)> for ValueGrid {
    type Output = f64;
    /// The value at `[i, j]`; panics outside the grid (as indexing a slice does).
    fn index(&self, (i, j): (usize, usize)) -> &f64 {
        assert!(i < self.width && j < self.height, "ValueGrid index [{i}, {j}] outside a {} x {} grid", self.width, self.height);
        &self.values[i * self.height + j]
    }
}

impl IndexMut<(usize, usize)> for ValueGrid {
    fn index_mut(&mut self, (i, j): (usize, usize)) -> &mut f64 {
        assert!(i < self.width && j < self.height, "ValueGrid index [{i}, {j}] outside a {} x {} grid", self.width, self.height);
        &mut self.values[i * self.height + j]
    }
}
