//! Super-exponential labels (C# `UseSuperExponentialFormat`), as observed in the .NET library on
//! (the observation program):
//!
//! THE TEXT: 0 is the number in the label format (`"0"`, `"0.00"`); any other value `v` is
//! `m·10^{e}` with `e = floor(log10 |v|)` and `m = v / 10^e` written in the axis'
//! `string_format` (empty: the shortest text that reads back as the same number - NOT the axis'
//! default `g6`: `1.4999999999999998·10^{-1}` is what .NET writes for 0.15); a mantissa written
//! exactly `"1"` is left out (`10^{5}`; `-1·10^{2}` and `1.00·10^{6}` keep theirs). The label is
//! MEASURED as that markup string (as .NET does), and DRAWN as math text.
//!
//! THE DRAWING: every axis label is drawn as math text (`crate::rendering::draw_math_text`, as
//! observed in .NET), so `m·10^{e}` shows its exponent as a superscript at 0.62 of the label size.

use crate::utilities::format_number;

/// The super-exponential label of a value (see the module notes); `zero_format` is the label
/// format the value 0 is written in, `string_format` the axis' own format (empty: shortest).
pub(crate) fn super_exponential_text(x: f64, zero_format: &str, string_format: &str) -> String {
    let number = |v: f64, f: &str| format_number(v, f).unwrap_or_else(|_| format_number(v, "").unwrap_or_default());
    if x == 0.0 || !x.is_finite() {
        return number(x, zero_format);
    }
    let e = x.abs().log10().floor();
    let m = x / 10f64.powf(e);
    let mantissa = number(m, string_format);
    let exponent = number(e, "");
    if mantissa == "1" {
        format!("10^{{{exponent}}}")
    } else {
        format!("{mantissa}·10^{{{exponent}}}")
    }
}
