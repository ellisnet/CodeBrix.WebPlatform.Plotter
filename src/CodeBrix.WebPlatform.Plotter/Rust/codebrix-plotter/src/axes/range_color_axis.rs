//! `RangeColorAxis`: colours for explicit value ranges (C# `RangeColorAxis`), as observed in the
//! .NET library (`out_coloraxes.txt`).

use std::any::Any;
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::ops::{Deref, DerefMut};

use super::color_axis_bar::{measure_color_axis, Bar};
use super::{axis_render, Axis, AxisCommon, AxisPosition, AxisRenderPass, ColorAxis};
use crate::model::{ModelDefaults, PlotContext};
use crate::rendering::RenderContext;
use crate::{PlotterColor, PlotterColors};

/// One range of a [`RangeColorAxis`] (C# `RangeColorAxis.ColorRange`): values from
/// `lower_bound` (included) to `upper_bound` (excluded) take `color`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ColorRange {
    /// The lowest value of the range (C# `LowerBound`).
    pub lower_bound: f64,
    /// The end of the range, not included (C# `UpperBound`).
    pub upper_bound: f64,
    /// The colour (C# `Color`).
    pub color: PlotterColor,
}

/// A colour axis of explicit value ranges (C# `RangeColorAxis`): a value takes the colour of
/// the FIRST range (in the order added) with `lower_bound <= value < upper_bound`; below every
/// range it takes `low_color`, at or above every range `high_color`, when those are set; any
/// other value (between ranges, NaN) takes `invalid_number_color`. Palette indices: the range's
/// index, -1 for the low colour, the number of ranges for the high colour, `i32::MIN` for
/// invalid.
///
/// ```
/// use codebrix_plotter::axes::{AxisPosition, ColorAxis, RangeColorAxis};
/// use codebrix_plotter::PlotterColors;
/// let mut r = RangeColorAxis::new(AxisPosition::Right);
/// r.add_range(-5.0, 0.0, PlotterColors::BLUE);
/// r.add_range(0.0, 5.0, PlotterColors::GREEN);
/// assert_eq!(r.get_color(0.0), PlotterColors::GREEN);
/// assert_eq!(r.get_color(7.0), r.invalid_number_color);
/// ```
///
/// It is laid out and drawn like a linear colour axis (range from the data, ticks, labels; the
/// defaults of `LinearColorAxis`: position `None`, `axis_distance` 20, pan and zoom disabled),
/// with one band per range between its bounds (clipped to the axis' range, in the order added,
/// so a later range is drawn over an earlier one it overlaps), and the low / high blocks.
///
/// DIFFERENCES FROM .NET (deliberate): it is not an XY axis (`is_xy_axis` false, as every colour
/// axis here; .NET answers true); a value equal to the highest upper bound takes the high colour
/// when one is set (.NET: invalid); `get_color_by_index` with an index outside the ranges gives
/// the invalid colour (.NET throws).
#[derive(Clone, Debug)]
pub struct RangeColorAxis {
    /// The members every axis has (the axis dereferences to them).
    pub axis: AxisCommon,
    /// The ranges, in the order added (C# private `ranges`; fill with [`add_range`](Self::add_range)).
    pub ranges: Vec<ColorRange>,
    /// The colour of values at or above every range; Undefined for none (C# `HighColor`).
    pub high_color: PlotterColor,
    /// The colour of values below every range; Undefined for none (C# `LowColor`).
    pub low_color: PlotterColor,
    /// The colour of values in no range, and of NaN (C# `InvalidNumberColor`, gray #808080).
    pub invalid_number_color: PlotterColor,
}

impl Default for RangeColorAxis {
    fn default() -> RangeColorAxis {
        RangeColorAxis {
            axis: AxisCommon { position: AxisPosition::None, axis_distance: 20.0, is_pan_enabled: false, is_zoom_enabled: false, ..AxisCommon::default() },
            ranges: Vec::new(),
            high_color: PlotterColors::UNDEFINED,
            low_color: PlotterColors::UNDEFINED,
            invalid_number_color: PlotterColor::from_rgb(0x80, 0x80, 0x80),
        }
    }
}

impl RangeColorAxis {
    /// A range colour axis at a position, no ranges yet.
    pub fn new(position: AxisPosition) -> RangeColorAxis {
        let mut a = RangeColorAxis::default();
        a.axis.position = position;
        a
    }

    /// Adds a range (C# `AddRange(lowerBound, upperBound, color)`).
    pub fn add_range(&mut self, lower_bound: f64, upper_bound: f64, color: PlotterColor) {
        self.ranges.push(ColorRange { lower_bound, upper_bound, color });
    }

    /// Removes every range (C# `ClearRanges()`).
    pub fn clear_ranges(&mut self) {
        self.ranges.clear();
    }

    fn bounds(&self) -> (f64, f64) {
        let lo = self.ranges.iter().map(|r| r.lower_bound).fold(f64::INFINITY, f64::min);
        let hi = self.ranges.iter().map(|r| r.upper_bound).fold(f64::NEG_INFINITY, f64::max);
        (lo, hi)
    }

    fn render_bar(&self, rc: &mut dyn RenderContext, ctx: &PlotContext<'_>) {
        let Some(bar) = Bar::of(&self.axis, ctx) else { return };
        let c = &self.axis;
        let (min, max) = (c.actual_minimum().min(c.actual_maximum()), c.actual_minimum().max(c.actual_maximum()));
        for r in &self.ranges {
            let (lo, hi) = (r.lower_bound.max(min), r.upper_bound.min(max));
            if lo < hi {
                bar.fill(rc, self.transform(lo), self.transform(hi), r.color);
            }
        }
        bar.end_blocks(rc, self.transform(c.actual_minimum()), self.transform(c.actual_maximum()), self.low_color, self.high_color);
    }
}

impl Deref for RangeColorAxis {
    type Target = AxisCommon;
    fn deref(&self) -> &AxisCommon {
        &self.axis
    }
}

impl DerefMut for RangeColorAxis {
    fn deref_mut(&mut self) -> &mut AxisCommon {
        &mut self.axis
    }
}

impl ColorAxis for RangeColorAxis {
    fn get_palette_index(&self, value: f64) -> i32 {
        if value.is_nan() {
            return i32::MIN;
        }
        if let Some(i) = self.ranges.iter().position(|r| value >= r.lower_bound && value < r.upper_bound) {
            return i as i32;
        }
        let (lo, hi) = self.bounds();
        if !self.low_color.is_undefined() && value < lo {
            -1
        } else if !self.high_color.is_undefined() && value >= hi {
            self.ranges.len() as i32
        } else {
            i32::MIN
        }
    }

    fn get_color_by_index(&self, palette_index: i32) -> PlotterColor {
        let n = self.ranges.len() as i32;
        if palette_index == -1 {
            self.low_color
        } else if palette_index == n {
            self.high_color
        } else if palette_index >= 0 && palette_index < n {
            self.ranges[palette_index as usize].color
        } else {
            self.invalid_number_color
        }
    }

    fn mapping_key(&self) -> Option<u64> {
        let mut h = DefaultHasher::new();
        for r in &self.ranges {
            (r.lower_bound.to_bits(), r.upper_bound.to_bits(), r.color.to_uint()).hash(&mut h);
        }
        (self.low_color.to_uint(), self.high_color.to_uint(), self.invalid_number_color.to_uint()).hash(&mut h);
        Some(h.finish())
    }
}

impl Axis for RangeColorAxis {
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

    fn measure(&mut self, rc: &mut dyn RenderContext, defaults: &ModelDefaults<'_>) {
        let m = measure_color_axis(self, rc, defaults);
        self.axis.set_desired_margin(m);
    }

    fn render(&self, rc: &mut dyn RenderContext, ctx: &PlotContext<'_>, pass: AxisRenderPass) {
        let c = &self.axis;
        if !c.is_axis_visible || matches!(c.position, AxisPosition::None | AxisPosition::All) {
            return;
        }
        if pass == AxisRenderPass::Minor {
            self.render_bar(rc, ctx);
        }
        axis_render::render(self, rc, ctx, pass);
    }
}
