//! `PlotterPalette` and `PlotterPalettes`: colour lists for colour axes and the palette makers.

use super::{PlotterColor, PlotterColors};

/// An ordered list of colours (C# `PlotterPalette`); a colour axis maps a value to one of them.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PlotterPalette {
    /// The colours, lowest value first (C# `Colors`).
    pub colors: Vec<PlotterColor>,
}

impl PlotterPalette {
    /// A palette of the given colours (C# `new PlotterPalette(params PlotterColor[])` and
    /// `new PlotterPalette(IEnumerable<PlotterColor>)`).
    pub fn new(colors: impl IntoIterator<Item = PlotterColor>) -> PlotterPalette {
        PlotterPalette { colors: colors.into_iter().collect() }
    }

    /// A palette of `palette_size` colours spread evenly along the key `colors` (C# static
    /// `Interpolate(paletteSize, params colors)`): colour `i` lies at `i / (size - 1)` of the
    /// way from the first key to the last, interpolated between its two neighbouring keys
    /// (channels truncated, as C#). One colour gives the first key; no keys give an empty
    /// palette.
    pub fn interpolate(palette_size: usize, colors: &[PlotterColor]) -> PlotterPalette {
        let mut out = Vec::with_capacity(palette_size);
        if colors.is_empty() {
            return PlotterPalette { colors: out };
        }
        let last = colors.len() - 1;
        for i in 0..palette_size {
            let x = if palette_size > 1 { i as f64 / (palette_size - 1) as f64 } else { 0.0 };
            let position = x * last as f64;
            let index = position.floor() as usize;
            if index >= last {
                out.push(colors[last]);
            } else {
                out.push(PlotterColor::interpolate(colors[index], colors[index + 1], position - index as f64));
            }
        }
        PlotterPalette { colors: out }
    }

    /// The same colours in reverse order (C# `Reverse()`).
    pub fn reverse(&self) -> PlotterPalette {
        PlotterPalette { colors: self.colors.iter().rev().copied().collect() }
    }
}

/// The palette makers (C# static class `PlotterPalettes`). As in C#, most of them are FUNCTIONS
/// taking the number of colours wanted; `blue_white_red31`, `hot64` and `hue64` are the C#
/// properties `BlueWhiteRed31`, `Hot64` and `Hue64`.
///
/// The simple maps are interpolations over key colours ([`PlotterPalette::interpolate`]),
/// written from their definitions; their values match the .NET library's (observed).
///
/// The perceptual maps [`viridis`](Self::viridis), [`inferno`](Self::inferno),
/// [`magma`](Self::magma), [`plasma`](Self::plasma) and [`cividis`](Self::cividis) (C#
/// `Viridis(int numberOfColors = 256)` and so on: pass 256 for the C# default) come from the
/// vendored `colorous` crate, sampled evenly from the first colour of the map to the last.
/// Viridis, Inferno, Magma and Plasma are sampled tables there and come out within a step or two
/// of the .NET values per channel; Cividis is a fitted curve in `colorous` and can differ a
/// little more (a parity cost to judge by eye).
#[derive(Clone, Copy, Debug)]
pub struct PlotterPalettes;

impl PlotterPalettes {
    /// Black, white, red (C# `BlackWhiteRed`).
    pub fn black_white_red(number_of_colors: usize) -> PlotterPalette {
        PlotterPalette::interpolate(number_of_colors, &[PlotterColors::BLACK, PlotterColors::WHITE, PlotterColors::RED])
    }

    /// Blue, white, red (C# `BlueWhiteRed`).
    pub fn blue_white_red(number_of_colors: usize) -> PlotterPalette {
        PlotterPalette::interpolate(number_of_colors, &[PlotterColors::BLUE, PlotterColors::WHITE, PlotterColors::RED])
    }

    /// Cyan to magenta (C# `Cool`).
    pub fn cool(number_of_colors: usize) -> PlotterPalette {
        PlotterPalette::interpolate(number_of_colors, &[PlotterColors::CYAN, PlotterColors::MAGENTA])
    }

    /// Black to white (C# `Gray`).
    pub fn gray(number_of_colors: usize) -> PlotterPalette {
        PlotterPalette::interpolate(number_of_colors, &[PlotterColors::BLACK, PlotterColors::WHITE])
    }

    /// Black, dark red, orange, light yellow, white: red rises first, then green, then blue (C#
    /// `Hot`).
    pub fn hot(number_of_colors: usize) -> PlotterPalette {
        PlotterPalette::interpolate(
            number_of_colors,
            &[PlotterColors::BLACK, PlotterColor::from_rgb(127, 0, 0), PlotterColor::from_rgb(255, 127, 0), PlotterColor::from_rgb(255, 255, 127), PlotterColors::WHITE],
        )
    }

    /// Once round the hue circle: red, yellow, green, cyan, blue, magenta, red (C# `Hue`).
    pub fn hue(number_of_colors: usize) -> PlotterPalette {
        PlotterPalette::interpolate(
            number_of_colors,
            &[PlotterColors::RED, PlotterColors::YELLOW, PlotterColors::GREEN, PlotterColors::CYAN, PlotterColors::BLUE, PlotterColors::MAGENTA, PlotterColors::RED],
        )
    }

    /// Magenta, blue, cyan, green, yellow, red: hues that stay distinct (C# `HueDistinct`).
    pub fn hue_distinct(number_of_colors: usize) -> PlotterPalette {
        PlotterPalette::interpolate(
            number_of_colors,
            &[PlotterColors::MAGENTA, PlotterColors::BLUE, PlotterColors::CYAN, PlotterColors::GREEN, PlotterColors::YELLOW, PlotterColors::RED],
        )
    }

    /// Dark blue, cyan, yellow, orange, dark red (C# `Jet`).
    pub fn jet(number_of_colors: usize) -> PlotterPalette {
        PlotterPalette::interpolate(
            number_of_colors,
            &[PlotterColors::DARK_BLUE, PlotterColors::CYAN, PlotterColors::YELLOW, PlotterColors::ORANGE, PlotterColors::DARK_RED],
        )
    }

    /// Violet, indigo, blue, green, yellow, orange, red (C# `Rainbow`).
    pub fn rainbow(number_of_colors: usize) -> PlotterPalette {
        PlotterPalette::interpolate(
            number_of_colors,
            &[PlotterColors::VIOLET, PlotterColors::INDIGO, PlotterColors::BLUE, PlotterColors::GREEN, PlotterColors::YELLOW, PlotterColors::ORANGE, PlotterColors::RED],
        )
    }

    /// The Viridis map (C# `Viridis`; the C# default count is 256).
    pub fn viridis(number_of_colors: usize) -> PlotterPalette {
        sample_gradient(colorous::VIRIDIS, number_of_colors)
    }

    /// The Inferno map (C# `Inferno`; the C# default count is 256).
    pub fn inferno(number_of_colors: usize) -> PlotterPalette {
        sample_gradient(colorous::INFERNO, number_of_colors)
    }

    /// The Magma map (C# `Magma`; the C# default count is 256).
    pub fn magma(number_of_colors: usize) -> PlotterPalette {
        sample_gradient(colorous::MAGMA, number_of_colors)
    }

    /// The Plasma map (C# `Plasma`; the C# default count is 256).
    pub fn plasma(number_of_colors: usize) -> PlotterPalette {
        sample_gradient(colorous::PLASMA, number_of_colors)
    }

    /// The Cividis map (C# `Cividis`; the C# default count is 256).
    pub fn cividis(number_of_colors: usize) -> PlotterPalette {
        sample_gradient(colorous::CIVIDIS, number_of_colors)
    }

    /// `blue_white_red(31)` (C# property `BlueWhiteRed31`).
    pub fn blue_white_red31() -> PlotterPalette {
        PlotterPalettes::blue_white_red(31)
    }

    /// `hot(64)` (C# property `Hot64`).
    pub fn hot64() -> PlotterPalette {
        PlotterPalettes::hot(64)
    }

    /// `hue(64)` (C# property `Hue64`).
    pub fn hue64() -> PlotterPalette {
        PlotterPalettes::hue(64)
    }
}

/// `n` colours of a colorous gradient, evenly from its first colour (t = 0) to its last (t = 1).
fn sample_gradient(gradient: colorous::Gradient, n: usize) -> PlotterPalette {
    let colors = (0..n)
        .map(|i| {
            let t = if n > 1 { i as f64 / (n - 1) as f64 } else { 0.0 };
            let c = gradient.eval_continuous(t);
            PlotterColor::from_rgb(c.r, c.g, c.b)
        })
        .collect();
    PlotterPalette { colors }
}
