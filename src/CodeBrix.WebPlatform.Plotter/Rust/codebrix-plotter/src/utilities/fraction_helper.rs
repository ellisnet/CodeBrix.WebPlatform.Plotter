//! `FractionHelper`: a value as a fraction of a unit (C# static class `FractionHelper`), as the
//! .NET library writes it (observed, `out_frac.txt`, through its public
//! `ConvertToFractionString`):
//!
//! - `v = value / unit`; the first denominator `d` from 1 to 64 for which `v * d` lies within
//!   `eps` of a whole number `n` gives the fraction;
//! - `n = 0`: `"0"` (no symbol); `d = 1`: `"n"` and the symbol after it, but the symbol ALONE for
//!   `n = 1` (`"π"`, `"2π"`, `"-1π"`); otherwise `"n/d"` with the symbol after the numerator, the
//!   numerator left out for `n = 1` (`"π/4"`, `"3π/4"`, `"-1π/4"`);
//! - no such denominator: `v` in the number format (empty: the shortest text that reads back as
//!   the same number) with the symbol after it (`"0.6366197723675814π"`).

use super::format_number;

/// The largest denominator tried (observed: 1/64 is a fraction, 1/65 is not).
const MAX_DENOMINATOR: u32 = 64;

/// The fraction helper of the axes (C# static class `FractionHelper`).
#[derive(Clone, Copy, Debug)]
pub struct FractionHelper;

impl FractionHelper {
    /// `value` as a fraction of `unit` (C# `ConvertToFractionString(value, unit = 1, unitSymbol =
    /// null, eps = 1e-6, formatProvider, formatString = null)`; the invariant culture always):
    /// see the module notes. `unit_symbol` empty is C#'s null; `format_string` empty is C#'s
    /// null. A number format this crate cannot translate falls back to the shortest number text.
    ///
    /// ```
    /// use codebrix_plotter::utilities::FractionHelper;
    /// let pi = std::f64::consts::PI;
    /// assert_eq!(FractionHelper::convert_to_fraction_string(0.75 * pi, pi, "π", 1e-6, ""), "3π/4");
    /// assert_eq!(FractionHelper::convert_to_fraction_string(0.5, 1.0, "", 1e-6, ""), "1/2");
    /// assert_eq!(FractionHelper::convert_to_fraction_string(0.123456, 1.0, "", 1e-6, "0.00"), "0.12");
    /// ```
    pub fn convert_to_fraction_string(value: f64, unit: f64, unit_symbol: &str, eps: f64, format_string: &str) -> String {
        let v = value / unit;
        if v.is_finite() {
            for d in 1..=MAX_DENOMINATOR {
                let scaled = v * f64::from(d);
                let n = scaled.round();
                if (scaled - n).abs() < eps {
                    if n == 0.0 {
                        return "0".to_string();
                    }
                    let num = format_number(n, "").unwrap_or_default();
                    let top = match (unit_symbol.is_empty(), n == 1.0) {
                        (true, _) => num,
                        (false, true) => unit_symbol.to_string(),
                        (false, false) => format!("{num}{unit_symbol}"),
                    };
                    return if d == 1 { top } else { format!("{top}/{d}") };
                }
            }
        }
        let text = format_number(v, format_string).unwrap_or_else(|_| format_number(v, "").unwrap_or_default());
        format!("{text}{unit_symbol}")
    }
}
