//! `LogarithmicColorAxis`: values to colours through a palette on a logarithmic scale (C#
//! `LogarithmicColorAxis`), as observed in the .NET library
//! (`out_coloraxes.txt`).

use std::any::Any;
use std::collections::hash_map::DefaultHasher;
use std::fmt;
use std::hash::{Hash, Hasher};
use std::ops::{Deref, DerefMut};

use super::color_axis_bar::{delegate_axis_members, measure_color_axis, palette_image, Bar};
use super::{axis_render, Axis, AxisCommon, AxisPosition, AxisRenderPass, ColorAxis, LogarithmicAxis};
use crate::model::{ModelDefaults, PlotContext};
use crate::rendering::RenderContext;
use crate::{PlotterColor, PlotterColors, PlotterImage, PlotterPalette, PlotterPalettes};

/// A colour axis mapping values onto a palette by their logarithm (C# `LogarithmicColorAxis`):
/// the palette's colours split the axis' range into bands of equal RATIO - band `i` (0-based)
/// runs from [`get_low_value(i)`](Self::get_low_value) to
/// [`get_high_value(i)`](Self::get_high_value). It is a [`LogarithmicAxis`] (range, ticks,
/// labels, transform are that axis'; it dereferences to it) drawn as a colour bar like
/// [`LinearColorAxis`](super::LinearColorAxis), whose defaults it shares: position `None` (not
/// drawn, no room taken - it still colours), `axis_distance` 20, pan and zoom disabled.
///
/// ```
/// use codebrix_plotter::axes::{AxisPosition, ColorAxis, LogarithmicColorAxis};
/// use codebrix_plotter::PlotterPalettes;
/// let mut c = LogarithmicColorAxis::new(AxisPosition::Right, PlotterPalettes::inferno(256));
/// c.key = "c".into();
/// # let _ = c.get_color(10.0);
/// ```
///
/// Observed palette indices (`get_palette_index`): `floor(n * (log v - log min) / (log max -
/// log min)) + 1`; values at or below 0 take the first colour (or the low colour), values above
/// the range the last (or the high colour), NaN the invalid colour.
///
/// DIFFERENCES FROM .NET (deliberate): `get_low_value` / `get_high_value` are the band ends on
/// the logarithmic scale (.NET's generic extension methods compute LINEAR bands for this axis
/// too); +infinity without a high colour takes the last colour (.NET: the first).
#[derive(Clone)]
pub struct LogarithmicColorAxis {
    /// The logarithmic axis it is (the colour axis dereferences to it, and through it to the
    /// [`AxisCommon`] members): `base`, `power_padding` and the range rules are its.
    pub log: LogarithmicAxis,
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
    /// True to draw the colour bar as one picture of the palette (C# `RenderAsImage`, false).
    pub render_as_image: bool,
    /// What the axis keeps between frames (the picture of the palette).
    pub computed: LogarithmicColorAxisComputed,
}

/// What a logarithmic colour axis keeps between frames: the picture of its palette.
#[derive(Clone, Debug, Default)]
pub struct LogarithmicColorAxisComputed {
    pub(crate) image: Option<(PlotterPalette, bool, bool, PlotterImage)>,
}

impl fmt::Debug for LogarithmicColorAxis {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("LogarithmicColorAxis")
            .field("log", &self.log)
            .field("palette", &self.palette.colors.len())
            .field("high_color", &self.high_color)
            .field("low_color", &self.low_color)
            .field("invalid_number_color", &self.invalid_number_color)
            .field("render_as_image", &self.render_as_image)
            .finish()
    }
}

impl Default for LogarithmicColorAxis {
    fn default() -> LogarithmicColorAxis {
        let mut log = LogarithmicAxis::new(AxisPosition::None);
        log.axis = AxisCommon { position: AxisPosition::None, axis_distance: 20.0, is_pan_enabled: false, is_zoom_enabled: false, filter_min_value: 0.0, ..AxisCommon::default() };
        LogarithmicColorAxis {
            log,
            palette: PlotterPalettes::viridis(256),
            high_color: PlotterColors::UNDEFINED,
            low_color: PlotterColors::UNDEFINED,
            invalid_number_color: PlotterColor::from_rgb(0x80, 0x80, 0x80),
            render_as_image: false,
            computed: LogarithmicColorAxisComputed::default(),
        }
    }
}

impl LogarithmicColorAxis {
    /// A logarithmic colour axis at a position with a palette, everything else default.
    pub fn new(position: AxisPosition, palette: PlotterPalette) -> LogarithmicColorAxis {
        let mut a = LogarithmicColorAxis { palette, ..Default::default() };
        a.log.axis.position = position;
        a
    }

    /// The logarithm of the range's ends (natural logarithm).
    fn log_range(&self) -> (f64, f64) {
        let c = &self.log.axis;
        (c.actual_minimum().ln(), c.actual_maximum().ln())
    }

    /// The low end of palette colour `index` (0-based) on the logarithmic scale: `min *
    /// (max / min)^(index / n)`.
    pub fn get_low_value(&self, index: i32) -> f64 {
        let (lo, hi) = self.log_range();
        let n = self.palette.colors.len().max(1) as f64;
        (lo + (hi - lo) * index as f64 / n).exp()
    }

    /// The high end of palette colour `index` (0-based).
    pub fn get_high_value(&self, index: i32) -> f64 {
        self.get_low_value(index + 1)
    }

    fn refresh_image(&mut self) {
        if !self.render_as_image || self.palette.colors.is_empty() {
            return;
        }
        let horizontal = self.log.axis.is_horizontal();
        let min_first = self.transform(self.log.axis.actual_minimum()) <= self.transform(self.log.axis.actual_maximum());
        if matches!(&self.computed.image, Some((p, h, m, _)) if *p == self.palette && *h == horizontal && *m == min_first) {
            return;
        }
        self.computed.image = palette_image(&self.palette.colors, horizontal, min_first).map(|img| (self.palette.clone(), horizontal, min_first, img));
    }

    fn render_bar(&self, rc: &mut dyn RenderContext, ctx: &PlotContext<'_>) {
        let n = self.palette.colors.len();
        let Some(bar) = Bar::of(&self.log.axis, ctx) else { return };
        if n == 0 {
            return;
        }
        let (s_min, s_max) = (self.transform(self.log.axis.actual_minimum()), self.transform(self.log.axis.actual_maximum()));
        match (&self.computed.image, self.render_as_image) {
            (Some((_, _, _, img)), true) => bar.draw_image(rc, img, s_min, s_max),
            _ => {
                for i in 0..n {
                    let (s0, s1) = (self.transform(self.get_low_value(i as i32)), self.transform(self.get_high_value(i as i32)));
                    bar.fill(rc, s0, s1, self.palette.colors[i]);
                }
            }
        }
        // A bar drawn as a picture has no low / high end blocks (observed:
        // `T4 COLORAXES log image low high`).
        if !self.render_as_image {
            bar.end_blocks(rc, s_min, s_max, self.low_color, self.high_color);
        }
    }
}

impl Deref for LogarithmicColorAxis {
    type Target = LogarithmicAxis;
    fn deref(&self) -> &LogarithmicAxis {
        &self.log
    }
}

impl DerefMut for LogarithmicColorAxis {
    fn deref_mut(&mut self) -> &mut LogarithmicAxis {
        &mut self.log
    }
}

impl ColorAxis for LogarithmicColorAxis {
    fn get_palette_index(&self, value: f64) -> i32 {
        if value.is_nan() {
            return i32::MIN;
        }
        let n = self.palette.colors.len() as i32;
        // The position in the range on the logarithmic scale, 0 .. 1 (the range's ends come back
        // from the logarithm within rounding, so the comparisons allow 1e-12).
        let (lo, hi) = self.log_range();
        let t = if value > 0.0 { (value.ln() - lo) / (hi - lo) } else { f64::NEG_INFINITY };
        if !self.low_color.is_undefined() && t < -1e-12 {
            return 0;
        }
        if !self.high_color.is_undefined() && t > 1.0 + 1e-12 {
            return n + 1;
        }
        let f = (t * n as f64).floor();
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

    fn mapping_key(&self) -> Option<u64> {
        let mut h = DefaultHasher::new();
        for c in &self.palette.colors {
            c.to_uint().hash(&mut h);
        }
        (self.low_color.to_uint(), self.high_color.to_uint(), self.invalid_number_color.to_uint()).hash(&mut h);
        Some(h.finish())
    }
}

impl Axis for LogarithmicColorAxis {
    delegate_axis_members!(log);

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

    fn measure(&mut self, rc: &mut dyn RenderContext, defaults: &ModelDefaults<'_>) {
        let m = measure_color_axis(self, rc, defaults);
        self.log.axis.set_desired_margin(m);
    }

    fn update_transform(&mut self, plot_area: crate::PlotterRect) {
        self.log.update_transform(plot_area);
        self.refresh_image();
    }

    fn render(&self, rc: &mut dyn RenderContext, ctx: &PlotContext<'_>, pass: AxisRenderPass) {
        let c = &self.log.axis;
        if !c.is_axis_visible || matches!(c.position, AxisPosition::None | AxisPosition::All) {
            return;
        }
        if pass == AxisRenderPass::Minor {
            self.render_bar(rc, ctx);
        }
        axis_render::render(self, rc, ctx, pass);
    }
}
