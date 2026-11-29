//! The decimator (C# `Decimator.Decimate`): a long screen polyline reduced to at most four points
//! per column of pixels, as observed in the .NET library
//! (`out_decimator.txt`).

use std::rc::Rc;

use crate::ScreenPoint;

/// A decimator as a line series holds one (C# `Action<List<ScreenPoint>, List<ScreenPoint>>
/// Decimator`): it reads the screen points of a run of the line and writes the points to draw
/// into the output (which it must clear first).
pub type DecimatorFunction = Rc<dyn Fn(&[ScreenPoint], &mut Vec<ScreenPoint>)>;

/// The decimator of the library (C# static class `Decimator`).
pub struct Decimator;

impl Decimator {
    /// Reduces a screen polyline to what one pixel column can show (C# `Decimate(input,
    /// output)`). Every point is rounded to whole screen units (ties to even, as .NET); the
    /// consecutive points of one column (one rounded x) become, in this order: the column's first
    /// point; its lowest y unless that equals the first or the last; its highest y unless that
    /// equals the first, the lowest or the last; its last point unless that equals the point
    /// written before it. A line of a hundred thousand points over a few hundred pixels draws a
    /// few hundred segments that look the same.
    ///
    /// DIFFERENCE FROM .NET: the .NET decimator leaves out the LAST point of the final column
    /// (so a decimated line can stop short of its last point); this one writes it.
    ///
    /// Use it as a line series' decimator: `line.decimator = Some(Rc::new(Decimator::decimate))`.
    pub fn decimate(input: &[ScreenPoint], output: &mut Vec<ScreenPoint>) {
        output.clear();
        let mut column: Option<(f64, f64, f64, f64, f64)> = None; // x, first, min, max, last
        let flush = |c: (f64, f64, f64, f64, f64), output: &mut Vec<ScreenPoint>| {
            let (x, first, min, max, last) = c;
            output.push(ScreenPoint::new(x, first));
            let mut previous = first;
            if min != first && min != last {
                output.push(ScreenPoint::new(x, min));
                previous = min;
            }
            if max != first && max != min && max != last {
                output.push(ScreenPoint::new(x, max));
                previous = max;
            }
            if last != previous {
                output.push(ScreenPoint::new(x, last));
            }
        };
        for p in input {
            let x = p.x.round_ties_even();
            let y = p.y.round_ties_even();
            match &mut column {
                Some(c) if c.0 == x => {
                    c.2 = c.2.min(y);
                    c.3 = c.3.max(y);
                    c.4 = y;
                }
                _ => {
                    if let Some(c) = column.take() {
                        flush(c, output);
                    }
                    column = Some((x, y, y, y, y));
                }
            }
        }
        if let Some(c) = column {
            flush(c, output);
        }
    }
}
