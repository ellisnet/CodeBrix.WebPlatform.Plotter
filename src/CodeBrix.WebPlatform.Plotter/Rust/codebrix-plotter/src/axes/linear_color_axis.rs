//! `LinearColorAxis`: values to colours through a palette, drawn as a colour bar (C#
//! `LinearColorAxis`), as observed in the .NET library
//! (`out_coloraxis.txt`, `out_barwidth.txt`).

use std::any::Any;
use std::fmt;
use std::ops::{Deref, DerefMut};

use super::color_axis_bar::{measure_color_axis, palette_image, Bar};
use super::{axis_render, axis_transform, Axis, AxisCommon, AxisPosition, AxisRenderPass, ColorAxis};
use crate::model::{ModelDefaults, PlotContext};
use crate::rendering::RenderContext;
use crate::{PlotterColor, PlotterColors, PlotterImage, PlotterPalette, PlotterPalettes, PlotterRect};

/// A colour axis mapping values linearly onto a palette (C# `LinearColorAxis`). The palette's
/// colours split the axis' actual range into equal bands: band `i` (0-based) runs from
/// [`get_low_value(i)`](Self::get_low_value) to [`get_high_value(i)`](Self::get_high_value).
/// Values below / above the range take `low_color` / `high_color` when those are set, else the
/// first / last colour; NaN takes `invalid_number_color`.
///
/// It is laid out and drawn like a vertical or horizontal axis at its `position` (default
/// `None`: not drawn, no room taken - it still colours), with `axis_distance` 20 between the
/// plot area and its axis line; its colour bar lies on the outer side of the axis line, as wide
/// as `major_tick_size` - 2, under the ticks; the low and high colours are blocks of 10 beyond
/// the bar's ends.
///
/// ```
/// use codebrix_plotter::axes::{AxisPosition, ColorAxis, LinearColorAxis};
/// use codebrix_plotter::PlotterPalettes;
/// let mut c = LinearColorAxis::new(AxisPosition::Right, PlotterPalettes::jet(64));
/// c.key = "c".into();
/// c.title = "value".into();
/// # let _ = c.get_color(0.5);
/// ```
#[derive(Clone)]
pub struct LinearColorAxis {
    /// The members every axis has (the axis dereferences to them). The colour axis' defaults
    /// differ from a linear axis': position `None`, `axis_distance` 20, pan and zoom disabled.
    pub axis: AxisCommon,
    /// The colours, lowest value first (C# `Palette`, default `PlotterPalettes::viridis(256)`).
    pub palette: PlotterPalette,
    /// The colour of values above the range; Undefined for the last palette colour (C#
    /// `HighColor`).
    pub high_color: PlotterColor,
    /// The colour of values below the range; Undefined for the first palette colour (C#
    /// `LowColor`).
    pub low_color: PlotterColor,
    /// The colour of NaN (C# `InvalidNumberColor`, gray #808080).
    pub invalid_number_color: PlotterColor,
    /// True to draw the colour bar as one picture of the palette instead of one rectangle per
    /// colour (C# `RenderAsImage`, false).
    pub render_as_image: bool,
    /// What the axis keeps between frames (the picture of the palette).
    pub computed: LinearColorAxisComputed,
}

/// What a linear colour axis keeps between frames: the picture of its palette (for
/// `render_as_image`), rebuilt when the palette or the orientation changes.
#[derive(Clone, Debug, Default)]
pub struct LinearColorAxisComputed {
    pub(crate) image: Option<(PlotterPalette, bool, bool, PlotterImage)>,
}

impl fmt::Debug for LinearColorAxis {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("LinearColorAxis")
            .field("axis", &self.axis)
            .field("palette", &self.palette.colors.len())
            .field("high_color", &self.high_color)
            .field("low_color", &self.low_color)
            .field("invalid_number_color", &self.invalid_number_color)
            .field("render_as_image", &self.render_as_image)
            .finish()
    }
}

impl Default for LinearColorAxis {
    fn default() -> LinearColorAxis {
        LinearColorAxis {
            axis: AxisCommon { position: AxisPosition::None, axis_distance: 20.0, is_pan_enabled: false, is_zoom_enabled: false, ..AxisCommon::default() },
            palette: PlotterPalettes::viridis(256),
            high_color: PlotterColors::UNDEFINED,
            low_color: PlotterColors::UNDEFINED,
            invalid_number_color: PlotterColor::from_rgb(0x80, 0x80, 0x80),
            render_as_image: false,
            computed: LinearColorAxisComputed::default(),
        }
    }
}

impl LinearColorAxis {
    /// A colour axis at a position with a palette, everything else default.
    pub fn new(position: AxisPosition, palette: PlotterPalette) -> LinearColorAxis {
        let mut a = LinearColorAxis { palette, ..Default::default() };
        a.axis.position = position;
        a
    }

    fn band(&self) -> f64 {
        let c = &self.axis;
        (c.actual_maximum() - c.actual_minimum()) / self.palette.colors.len().max(1) as f64
    }

    /// The low end of palette colour `index` (0-based: index 0 is the first colour) (C#
    /// `ColorAxisExtensions.GetLowValue(axis, paletteIndex)`, which counts the palette from 0
    /// although [`get_palette_index`](ColorAxis::get_palette_index) counts it from 1 - observed).
    pub fn get_low_value(&self, index: i32) -> f64 {
        self.axis.actual_minimum() + index as f64 * self.band()
    }

    /// The high end of palette colour `index` (0-based) (C# `GetHighValue`).
    pub fn get_high_value(&self, index: i32) -> f64 {
        self.get_low_value(index + 1)
    }

    /// Rebuilds the picture of the palette when the palette or the bar's direction changed.
    fn refresh_image(&mut self) {
        let n = self.palette.colors.len();
        if !self.render_as_image || n == 0 {
            return;
        }
        let horizontal = self.axis.is_horizontal();
        let (s_min, s_max) = (self.transform(self.axis.actual_minimum()), self.transform(self.axis.actual_maximum()));
        // Row 0 / column 0 is the TOP / LEFT end of the bar.
        let min_first = s_min <= s_max;
        if matches!(&self.computed.image, Some((p, h, m, _)) if *p == self.palette && *h == horizontal && *m == min_first) {
            return;
        }
        self.computed.image = palette_image(&self.palette.colors, horizontal, min_first).map(|img| (self.palette.clone(), horizontal, min_first, img));
    }

    /// The colour bar (the shared colour-bar geometry of `color_axis_bar`, observed): the bands,
    /// or the palette's picture, then - for bands only - the low / high end blocks.
    fn render_bar(&self, rc: &mut dyn RenderContext, ctx: &PlotContext<'_>) {
        let n = self.palette.colors.len();
        let Some(bar) = Bar::of(&self.axis, ctx) else { return };
        if n == 0 {
            return;
        }
        let (s_min, s_max) = (self.transform(self.axis.actual_minimum()), self.transform(self.axis.actual_maximum()));
        if self.render_as_image {
            // A bar drawn as a picture has no low / high end blocks (observed:
            // `COLORAXES linear image reversed low high`).
            if let Some((_, _, _, img)) = &self.computed.image {
                bar.draw_image(rc, img, s_min, s_max);
            }
            return;
        }
        for i in 0..n {
            let (s0, s1) = (self.transform(self.get_low_value(i as i32)), self.transform(self.get_high_value(i as i32)));
            bar.fill(rc, s0, s1, self.palette.colors[i]);
        }
        bar.end_blocks(rc, s_min, s_max, self.low_color, self.high_color);
    }
}

impl Deref for LinearColorAxis {
    type Target = AxisCommon;
    fn deref(&self) -> &AxisCommon {
        &self.axis
    }
}

impl DerefMut for LinearColorAxis {
    fn deref_mut(&mut self) -> &mut AxisCommon {
        &mut self.axis
    }
}

impl ColorAxis for LinearColorAxis {
    fn get_palette_index(&self, value: f64) -> i32 {
        if value.is_nan() {
            return i32::MIN;
        }
        let n = self.palette.colors.len() as i32;
        let (min, max) = (self.axis.actual_minimum(), self.axis.actual_maximum());
        if !self.low_color.is_undefined() && value < min {
            return 0;
        }
        if !self.high_color.is_undefined() && value > max {
            return n + 1;
        }
        let f = ((value - min) / (max - min) * n as f64).floor();
        // DIFFERENCE FROM .NET: an infinite value clamps to the nearer end (.NET gives index 1
        // for +infinity when no high colour is set).
        let i = if f.is_nan() { 0.0 } else { f.clamp(0.0, (n - 1).max(0) as f64) };
        i as i32 + 1
    }

    fn get_color_by_index(&self, palette_index: i32) -> PlotterColor {
        let n = self.palette.colors.len() as i32;
        if palette_index == 0 {
            self.low_color
        } else if palette_index == n + 1 {
            self.high_color
        } else if palette_index >= 1 && palette_index <= n {
            self.palette.colors[(palette_index - 1) as usize]
        } else {
            self.invalid_number_color
        }
    }
}

impl Axis for LinearColorAxis {
    fn common(&self) -> &AxisCommon {
        &self.axis
    }
    fn common_mut(&mut self) -> &mut AxisCommon {
        &mut self.axis
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }

    fn is_xy_axis(&self) -> bool {
        false
    }

    fn as_color_axis(&self) -> Option<&dyn ColorAxis> {
        Some(self)
    }

    /// Measures as a horizontal or vertical axis, except that the labels' overhang beyond the
    /// axis' ends is taken from where the end labels ARE (observed for colour axes: their padded
    /// range puts the end labels inside the axis, and the .NET margin is only what still sticks
    /// out), not from half the largest label.
    fn measure(&mut self, rc: &mut dyn RenderContext, defaults: &ModelDefaults<'_>) {
        let m = measure_color_axis(self, rc, defaults);
        self.axis.set_desired_margin(m);
    }

    fn update_transform(&mut self, plot_area: PlotterRect) {
        axis_transform::update_transform(&mut self.axis, plot_area);
        self.refresh_image();
    }

    fn render(&self, rc: &mut dyn RenderContext, ctx: &PlotContext<'_>, pass: AxisRenderPass) {
        let c = &self.axis;
        if !c.is_axis_visible || matches!(c.position, AxisPosition::None | AxisPosition::All) {
            return;
        }
        if pass == AxisRenderPass::Minor {
            // The bar is drawn before the minor ticks (observed).
            self.render_bar(rc, ctx);
        }
        axis_render::render(self, rc, ctx, pass);
    }
}
