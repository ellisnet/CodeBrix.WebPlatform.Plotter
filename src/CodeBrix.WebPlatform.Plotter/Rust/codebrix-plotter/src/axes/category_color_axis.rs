//! `CategoryColorAxis`: one colour per category (C# `CategoryColorAxis`), as observed in the
//! .NET library (`out_coloraxes.txt`).

use std::any::Any;
use std::collections::hash_map::DefaultHasher;
use std::fmt;
use std::hash::{Hash, Hasher};
use std::ops::{Deref, DerefMut};

use super::color_axis_bar::{delegate_axis_members, Bar};
use super::{axis_render, Axis, AxisPosition, AxisRenderPass, CategoryAxis, ColorAxis};
use crate::model::{ModelDefaults, PlotContext};
use crate::rendering::RenderContext;
use crate::{PlotterColor, PlotterColors, PlotterPalette};

/// A category axis that is also a colour axis (C# `CategoryColorAxis`): the value `v` belongs to
/// category `v` truncated towards zero, and category `i` takes `palette.colors[i]` (a category
/// without a colour, or a negative one, takes `invalid_category_color`). It is a
/// [`CategoryAxis`] (labels, ticks between the categories, range; it dereferences to it, and bar
/// series can stand on it), drawn with a colour bar: one band per palette colour, from the
/// middle between its category's label and the previous one to the middle towards the next (the
/// first band from the axis' minimum, the last to its maximum).
///
/// ```
/// use codebrix_plotter::axes::{AxisPosition, CategoryColorAxis, ColorAxis};
/// use codebrix_plotter::{PlotterColors, PlotterPalette};
/// let c = CategoryColorAxis::new(AxisPosition::Right, ["Water", "Sand"], PlotterPalette::new([PlotterColors::STEEL_BLUE, PlotterColors::KHAKI]));
/// assert_eq!(c.get_color(1.7), PlotterColors::KHAKI);
/// assert_eq!(c.get_palette_index(-1.0), -1);
/// ```
///
/// Its defaults are a category axis' (observed): position Bottom, `axis_distance` 0, pan and
/// zoom enabled, `major_step` 1, no padding; the palette is empty and the invalid colour
/// Undefined (so set a palette).
///
/// DIFFERENCES FROM .NET (deliberate): it is not an XY axis (`is_xy_axis` false, as every colour
/// axis here; .NET answers true, so there it could become a model's default x axis); NaN takes
/// the invalid colour (.NET: category 0).
#[derive(Clone)]
pub struct CategoryColorAxis {
    /// The category axis it is (the colour axis dereferences to it, and through it to the
    /// [`AxisCommon`](super::AxisCommon) members).
    pub category: CategoryAxis,
    /// One colour per category, in order (C# `Palette`, empty).
    pub palette: PlotterPalette,
    /// The colour of a value with no category colour (C# `InvalidCategoryColor`, Undefined).
    pub invalid_category_color: PlotterColor,
}

impl fmt::Debug for CategoryColorAxis {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("CategoryColorAxis").field("category", &self.category).field("palette", &self.palette.colors.len()).field("invalid_category_color", &self.invalid_category_color).finish()
    }
}

impl Default for CategoryColorAxis {
    fn default() -> CategoryColorAxis {
        CategoryColorAxis { category: CategoryAxis::default(), palette: PlotterPalette::default(), invalid_category_color: PlotterColors::UNDEFINED }
    }
}

impl CategoryColorAxis {
    /// A category colour axis at a position with its labels and colours.
    pub fn new<S: Into<String>>(position: AxisPosition, labels: impl IntoIterator<Item = S>, palette: PlotterPalette) -> CategoryColorAxis {
        CategoryColorAxis { category: CategoryAxis::with_labels(position, labels), palette, ..Default::default() }
    }

    /// The low end of the band of palette colour `index` given the major label values (C#
    /// `GetLowValue(index, majorLabelValues)`): the axis' minimum for the first, else the middle
    /// between the label values of `index - 1` and `index`.
    pub fn get_low_value(&self, index: usize, major_label_values: &[f64]) -> f64 {
        if index == 0 {
            return self.category.axis.actual_minimum();
        }
        match (major_label_values.get(index - 1), major_label_values.get(index)) {
            (Some(a), Some(b)) => (a + b) * 0.5,
            _ => index as f64 - 0.5,
        }
    }

    /// The high end of the band of palette colour `index` (C# `GetHighValue(index,
    /// majorLabelValues)`): the axis' maximum for the last colour, else the middle towards the
    /// next label value.
    pub fn get_high_value(&self, index: usize, major_label_values: &[f64]) -> f64 {
        if index + 1 >= self.palette.colors.len() {
            return self.category.axis.actual_maximum();
        }
        match (major_label_values.get(index), major_label_values.get(index + 1)) {
            (Some(a), Some(b)) => (a + b) * 0.5,
            _ => index as f64 + 0.5,
        }
    }

    fn render_bar(&self, rc: &mut dyn RenderContext, ctx: &PlotContext<'_>) {
        let Some(bar) = Bar::of(&self.category.axis, ctx) else { return };
        let (mut labels, mut majors, mut minors) = (Vec::new(), Vec::new(), Vec::new());
        self.get_tick_values(&mut labels, &mut majors, &mut minors);
        let c = &self.category.axis;
        let (min, max) = (c.actual_minimum().min(c.actual_maximum()), c.actual_minimum().max(c.actual_maximum()));
        for (i, &color) in self.palette.colors.iter().enumerate() {
            let (lo, hi) = (self.get_low_value(i, &labels).max(min), self.get_high_value(i, &labels).min(max));
            if lo < hi {
                bar.fill(rc, self.transform(lo), self.transform(hi), color);
            }
        }
    }
}

impl Deref for CategoryColorAxis {
    type Target = CategoryAxis;
    fn deref(&self) -> &CategoryAxis {
        &self.category
    }
}

impl DerefMut for CategoryColorAxis {
    fn deref_mut(&mut self) -> &mut CategoryAxis {
        &mut self.category
    }
}

impl ColorAxis for CategoryColorAxis {
    /// The category of a value: the value truncated towards zero (observed: -0.6 and 0.6 are
    /// category 0, -1 is -1); NaN gives `i32::MIN` (the invalid colour).
    fn get_palette_index(&self, value: f64) -> i32 {
        if value.is_nan() {
            return i32::MIN;
        }
        value.trunc().clamp(i32::MIN as f64 + 1.0, i32::MAX as f64) as i32
    }

    fn get_color_by_index(&self, palette_index: i32) -> PlotterColor {
        if palette_index >= 0 && (palette_index as usize) < self.palette.colors.len() {
            self.palette.colors[palette_index as usize]
        } else {
            self.invalid_category_color
        }
    }

    fn mapping_key(&self) -> Option<u64> {
        let mut h = DefaultHasher::new();
        for c in &self.palette.colors {
            c.to_uint().hash(&mut h);
        }
        self.invalid_category_color.to_uint().hash(&mut h);
        Some(h.finish())
    }
}

impl Axis for CategoryColorAxis {
    delegate_axis_members!(category);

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

    fn as_category_axis(&self) -> Option<&CategoryAxis> {
        Some(&self.category)
    }

    fn as_category_axis_mut(&mut self) -> Option<&mut CategoryAxis> {
        Some(&mut self.category)
    }

    fn update_transform(&mut self, plot_area: crate::PlotterRect) {
        self.category.update_transform(plot_area);
    }

    /// Measured as a category axis (observed: half the largest label beyond each end).
    fn measure(&mut self, rc: &mut dyn RenderContext, defaults: &ModelDefaults<'_>) {
        let m = super::axis_measure::measure(self, rc, defaults);
        self.category.axis.set_desired_margin(m);
    }

    fn render(&self, rc: &mut dyn RenderContext, ctx: &PlotContext<'_>, pass: AxisRenderPass) {
        let c = &self.category.axis;
        if !c.is_axis_visible || matches!(c.position, AxisPosition::None | AxisPosition::All) {
            return;
        }
        if pass == AxisRenderPass::Minor {
            self.render_bar(rc, ctx);
        }
        axis_render::render(self, rc, ctx, pass);
    }
}
