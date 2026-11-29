//! `PlotterColor`: a straight-alpha sRGB colour of 8 bits per channel, with the two sentinels
//! (Undefined, Automatic), parsing, HSV and the C# colour helpers (`PlotterColorExtensions`).

use std::fmt;

use super::PlotterColors;
use crate::PlotterError;

/// A colour: straight (not premultiplied) alpha, sRGB-encoded, 8 bits per channel (C#
/// `PlotterColor`). Two values are SENTINELS, distinct from every real colour:
/// [`PlotterColors::UNDEFINED`] (0x00000000, "no colour") and [`PlotterColors::AUTOMATIC`]
/// (0x00000001, "the model chooses" - a series then takes the next colour of the model's cycle).
/// Test them with [`is_undefined`](Self::is_undefined), [`is_automatic`](Self::is_automatic) and
/// [`is_invisible`](Self::is_invisible). `Default` is Undefined, as C#'s `default(PlotterColor)`.
///
/// Byte results of the helpers are TRUNCATED, as in C# (127.5 becomes 127); where C# wraps an
/// out-of-range value round (an interpolation with `t` outside 0..1), Rust saturates to 0..255.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct PlotterColor {
    /// Alpha, 0 (transparent) ..255 (opaque); straight, not premultiplied.
    pub a: u8,
    /// Red, 0..255 (sRGB-encoded).
    pub r: u8,
    /// Green, 0..255 (sRGB-encoded).
    pub g: u8,
    /// Blue, 0..255 (sRGB-encoded).
    pub b: u8,
}

impl PlotterColor {
    /// An opaque colour (C# `FromRgb`).
    pub const fn from_rgb(r: u8, g: u8, b: u8) -> PlotterColor {
        PlotterColor { a: 255, r, g, b }
    }

    /// A colour with alpha (C# `FromArgb`; alpha first, as in C#).
    pub const fn from_argb(a: u8, r: u8, g: u8, b: u8) -> PlotterColor {
        PlotterColor { a, r, g, b }
    }

    /// The colour with another alpha (C# `FromAColor(a, color)`).
    pub const fn from_a_color(a: u8, color: PlotterColor) -> PlotterColor {
        PlotterColor { a, ..color }
    }

    /// A colour from 0xAARRGGBB (C# `FromUInt32`).
    pub const fn from_uint32(color: u32) -> PlotterColor {
        PlotterColor { a: (color >> 24) as u8, r: (color >> 16) as u8, g: (color >> 8) as u8, b: color as u8 }
    }

    /// An opaque colour from hue, saturation and value, each 0..1 (C# `FromHsv(hue, sat, val)`).
    pub fn from_hsv(hue: f64, sat: f64, val: f64) -> PlotterColor {
        let (r, g, b) = hsv_to_rgb(hue, sat, val);
        PlotterColor::from_rgb(to_byte(r * 255.0), to_byte(g * 255.0), to_byte(b * 255.0))
    }

    /// An opaque colour from `[hue, saturation, value]` (C# `FromHsv(double[])`).
    pub fn from_hsv_array(hsv: [f64; 3]) -> PlotterColor {
        PlotterColor::from_hsv(hsv[0], hsv[1], hsv[2])
    }

    /// Parses a colour (C# `Parse`): `#RGB`, `#RRGGBB` (and shorter hexadecimal forms, which are
    /// read as a number), `#AARRGGBB`, `r,g,b` or `a,r,g,b` (decimal bytes), or `none` (the
    /// undefined colour). Surrounding white space is ignored. As an addition to C#, the C# colour
    /// names (`Red`, `steelblue`, any case) are accepted too.
    pub fn parse(value: &str) -> Result<PlotterColor, PlotterError> {
        let s = value.trim();
        if s.eq_ignore_ascii_case("none") {
            return Ok(PlotterColors::UNDEFINED);
        }
        if let Some(hex) = s.strip_prefix('#') {
            let invalid = || PlotterError::new(format!("\"{value}\" is not a colour: after '#' write 3, up to 6 or 8 hexadecimal digits (#F00, #FF0000, #80FF0000)"));
            if hex.is_empty() || hex.len() > 8 || hex.len() == 7 || !hex.chars().all(|c| c.is_ascii_hexdigit()) {
                return Err(invalid());
            }
            let n = u32::from_str_radix(hex, 16).map_err(|_| invalid())?;
            return Ok(match hex.len() {
                3 => {
                    let (r, g, b) = (((n >> 8) & 0xF) as u8, ((n >> 4) & 0xF) as u8, (n & 0xF) as u8);
                    PlotterColor::from_rgb(r * 17, g * 17, b * 17)
                }
                8 => PlotterColor::from_uint32(n),
                _ => PlotterColor::from_uint32(n | 0xFF00_0000),
            });
        }
        if s.contains(',') {
            let parts: Vec<&str> = s.split(',').map(|p| p.trim()).collect();
            let bytes: Result<Vec<u8>, _> = parts.iter().map(|p| p.parse::<u8>()).collect();
            return match (bytes, parts.len()) {
                (Ok(b), 3) => Ok(PlotterColor::from_rgb(b[0], b[1], b[2])),
                (Ok(b), 4) => Ok(PlotterColor::from_argb(b[0], b[1], b[2], b[3])),
                _ => Err(PlotterError::new(format!("\"{value}\" is not a colour: write three or four bytes 0..255 separated by commas (r,g,b or a,r,g,b)"))),
            };
        }
        PlotterColors::NAMED
            .iter()
            .find(|(name, _)| name.eq_ignore_ascii_case(s))
            .map(|(_, c)| *c)
            .ok_or_else(|| PlotterError::new(format!("\"{value}\" is not a colour: use #RRGGBB, #AARRGGBB, r,g,b, a,r,g,b, none or a colour name")))
    }

    /// The colour a fraction `t` of the way from `c1` to `c2`, every channel alpha included,
    /// truncated (C# `Interpolate`). Outside 0..1 the channels saturate (C# wraps them round).
    pub fn interpolate(c1: PlotterColor, c2: PlotterColor, t: f64) -> PlotterColor {
        let ch = |a: u8, b: u8| to_byte(a as f64 + (b as f64 - a as f64) * t);
        PlotterColor::from_argb(ch(c1.a, c2.a), ch(c1.r, c2.r), ch(c1.g, c2.g), ch(c1.b, c2.b))
    }

    /// The Euclidean distance between two colours over red, green, blue and alpha, each scaled
    /// to 0..1 (C# `ColorDifference`): 0 for equal colours, 2 at most.
    pub fn color_difference(c1: PlotterColor, c2: PlotterColor) -> f64 {
        let d = |a: u8, b: u8| (a as f64 - b as f64) / 255.0;
        let (dr, dg, db, da) = (d(c1.r, c2.r), d(c1.g, c2.g), d(c1.b, c2.b), d(c1.a, c2.a));
        (dr * dr + dg * dg + db * db + da * da).sqrt()
    }

    /// The distance between the hues of two colours on the hue circle, 0..0.5 (C#
    /// `HueDifference`).
    pub fn hue_difference(c1: PlotterColor, c2: PlotterColor) -> f64 {
        let d = (c1.to_hsv()[0] - c2.to_hsv()[0]).abs();
        if d > 0.5 {
            1.0 - d
        } else {
            d
        }
    }

    /// True for the undefined sentinel, 0x00000000 (C# `IsUndefined()`).
    pub fn is_undefined(self) -> bool {
        self == PlotterColors::UNDEFINED
    }

    /// True for the automatic sentinel, 0x00000001 (C# `IsAutomatic()`).
    pub fn is_automatic(self) -> bool {
        self == PlotterColors::AUTOMATIC
    }

    /// True when nothing would be drawn: alpha 0, which includes both sentinels (C#
    /// `IsInvisible()`).
    pub fn is_invisible(self) -> bool {
        self.a == 0
    }

    /// True when something would be drawn: alpha above 0 (C# `IsVisible()`).
    pub fn is_visible(self) -> bool {
        self.a > 0
    }

    /// `default_color` when this is the automatic sentinel, else this (C# `GetActualColor`).
    pub fn get_actual_color(self, default_color: PlotterColor) -> PlotterColor {
        if self.is_automatic() {
            default_color
        } else {
            self
        }
    }

    /// The colour with its HSV value multiplied by `factor` and kept within 0..1 (C#
    /// `ChangeIntensity`). Alpha is kept.
    pub fn change_intensity(self, factor: f64) -> PlotterColor {
        let [h, s, v] = self.to_hsv();
        PlotterColor::from_a_color(self.a, PlotterColor::from_hsv(h, s, (v * factor).clamp(0.0, 1.0)))
    }

    /// The colour with its HSV saturation multiplied by `factor` and kept within 0..1 (C#
    /// `ChangeSaturation`). Alpha is kept.
    pub fn change_saturation(self, factor: f64) -> PlotterColor {
        let [h, s, v] = self.to_hsv();
        PlotterColor::from_a_color(self.a, PlotterColor::from_hsv(h, (s * factor).clamp(0.0, 1.0), v))
    }

    /// The colour with its alpha multiplied by `factor` (C# `ChangeOpacity`).
    pub fn change_opacity(self, factor: f64) -> PlotterColor {
        PlotterColor::from_a_color(to_byte(self.a as f64 * factor), self)
    }

    /// The colour on the opposite side of the hue circle, same saturation and value (C#
    /// `Complementary()`). Alpha is kept.
    pub fn complementary(self) -> PlotterColor {
        let [h, s, v] = self.to_hsv();
        // Half a turn, subtracted from hues above one half: the arithmetic that gives the .NET
        // library's truncations (observed: the complementary of SteelBlue is #B47845).
        let h2 = if h >= 0.5 { h - 0.5 } else { h + 0.5 };
        PlotterColor::from_a_color(self.a, PlotterColor::from_hsv(h2, s, v))
    }

    /// `[hue, saturation, value]`, each 0..1 (C# `ToHsv()`); hue 0 for greys.
    pub fn to_hsv(self) -> [f64; 3] {
        // Computed on the byte values (the arithmetic that reproduces the .NET results exactly:
        // SteelBlue gives saturation 0.6111111111111112).
        let (r, g, b) = (self.r as f64, self.g as f64, self.b as f64);
        let max = r.max(g).max(b);
        let min = r.min(g).min(b);
        let delta = max - min;
        let s = if max == 0.0 { 0.0 } else { delta / max };
        let mut h = if delta == 0.0 {
            0.0
        } else if r == max {
            (g - b) / delta
        } else if g == max {
            2.0 + (b - r) / delta
        } else {
            4.0 + (r - g) / delta
        };
        h /= 6.0;
        if h < 0.0 {
            h += 1.0;
        }
        [h, s, max / 255.0]
    }

    /// 0xAARRGGBB (C# `ToUint()`).
    pub const fn to_uint(self) -> u32 {
        ((self.a as u32) << 24) | ((self.r as u32) << 16) | ((self.g as u32) << 8) | self.b as u32
    }

    /// `"a,r,g,b"` in decimal (C# `ToByteString()`).
    pub fn to_byte_string(self) -> String {
        format!("{},{},{},{}", self.a, self.r, self.g, self.b)
    }

    /// The C# name of a named colour, or `None` (C# `GetColorName()`).
    pub fn get_color_name(self) -> Option<&'static str> {
        PlotterColors::NAMED.iter().find(|(_, c)| *c == self).map(|(n, _)| *n)
    }

    /// The four bytes R, G, B, A (straight alpha) - the order the renderers take.
    pub const fn to_rgba32(self) -> [u8; 4] {
        [self.r, self.g, self.b, self.a]
    }
}

impl fmt::Display for PlotterColor {
    /// `#aarrggbb` in lower case, as C#'s `ToString()`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "#{:02x}{:02x}{:02x}{:02x}", self.a, self.r, self.g, self.b)
    }
}

/// A channel value to a byte: truncated towards zero, saturated to 0..255 (NaN gives 0).
pub(crate) fn to_byte(v: f64) -> u8 {
    v as u8
}

/// HSV (each 0..1) to RGB (each 0..1).
fn hsv_to_rgb(hue: f64, sat: f64, val: f64) -> (f64, f64, f64) {
    if sat <= 0.0 {
        return (val, val, val);
    }
    let h6 = hue * 6.0;
    let sector = h6.floor();
    let f = h6 - sector;
    let p = val * (1.0 - sat);
    let q = val * (1.0 - sat * f);
    let t = val * (1.0 - sat * (1.0 - f));
    match (sector as i64).rem_euclid(6) {
        0 => (val, t, p),
        1 => (q, val, p),
        2 => (p, val, t),
        3 => (p, q, val),
        4 => (t, p, val),
        _ => (val, p, q),
    }
}
