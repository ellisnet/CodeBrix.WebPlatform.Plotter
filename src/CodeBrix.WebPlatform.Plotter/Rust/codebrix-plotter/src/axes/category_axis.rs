//! `CategoryAxis`: discrete, labelled categories - the axis a bar series stands on (C#
//! `CategoryAxis`).
//!
//! THE RULES, as observed in the .NET library (`out_bar3*.txt`):
//! - category `i` sits at the value `i`; the axis' data range takes in `-0.5` and
//!   `category count - 0.5`, with no padding by default, so each category owns one unit;
//! - the category count is the number of `labels`, or - without labels - the largest category
//!   index any bar series on the axis uses, plus one (at least one); without labels the labels are
//!   the numbers "1", "2", ... (as many as the categories or the data range need);
//! - the major step is 1 (`major_step` defaults to 1), the minor step 1 and there are no minor
//!   ticks; the labels sit at the multiples of the major step, the major ticks (and gridlines)
//!   BETWEEN the categories, at the label values minus one half - or on the labels with
//!   `is_tick_centered`;
//! - a value's label is the label at the value truncated towards zero (so 0.6 is still the first
//!   category, -0.6 too); a value outside the labels has no label;
//! - the range, transform, pan and zoom are a linear axis' (explicit `minimum` / `maximum`,
//!   paddings, reversal all work as there).
//!
//! The per-category layout of the bars (widths, offsets, stacking) is the bar layout manager's
//! ([`crate::series::BarLayoutParticipant`]); it writes the category count here during `update`.

use std::any::Any;
use std::borrow::Cow;
use std::ops::{Deref, DerefMut};

use super::{axis_range, axis_ticks, Axis, AxisCommon, AxisPosition};
use crate::PlotterRect;

/// Discrete, labelled categories (C# `CategoryAxis`): add one label per category, in order.
///
/// ```
/// use codebrix_plotter::axes::{AxisPosition, CategoryAxis, LinearAxis};
/// use codebrix_plotter::rendering::RecordingRenderContext;
/// use codebrix_plotter::series::{BarItem, BarSeries, SeriesCommon};
/// use codebrix_plotter::{PlotModel, PlotterRect};
///
/// // Horizontal bars: the categories on the left, the values at the bottom, no keys needed.
/// let mut model = PlotModel::new();
/// model.axes.push(CategoryAxis::with_labels(AxisPosition::Left, ["North", "South", "East", "West"]));
/// model.axes.push(LinearAxis::new(AxisPosition::Bottom));
/// model.series.push(BarSeries::from_values([120.0, 95.0, 140.0, 70.0]));
/// model.update(true);
/// let mut rc = RecordingRenderContext::new();
/// model.render(&mut rc, PlotterRect::new(0.0, 0.0, 600.0, 400.0));
/// assert!(model.get_last_plot_error().is_none());
/// assert!(rc.texts().contains(&"South"));
/// ```
///
/// C# `ItemsSource` + `LabelField` (reflection binding) are replaced by filling `labels` from your
/// own items: `CategoryAxis::with_labels(position, items.iter().map(|i| i.name.as_str()))`.
#[derive(Clone, Debug)]
pub struct CategoryAxis {
    /// The members every axis has (the axis dereferences to them). The C# defaults of a category
    /// axis differ from a linear axis': position Bottom, `major_step` 1, no padding.
    pub axis: AxisCommon,
    /// The labels, one per category, in order (C# `Labels`).
    pub labels: Vec<String>,
    /// The gap between the bars of neighbouring categories, as a fraction of the bars' width (C#
    /// `GapWidth`, 1: the bars of a category take half of it).
    pub gap_width: f64,
    /// True to put the major ticks and gridlines on the categories instead of between them (C#
    /// `IsTickCentered`, false).
    pub is_tick_centered: bool,
    /// What the axis computed (read it through the getters).
    pub computed: CategoryAxisComputed,
}

/// What a category axis computes in `update`: the category count (from the labels and the bar
/// series on it) and how many labels it shows.
#[derive(Clone, Debug, Default)]
pub struct CategoryAxisComputed {
    pub(crate) category_count: usize,
    pub(crate) actual_label_count: usize,
}

impl Default for CategoryAxis {
    fn default() -> CategoryAxis {
        CategoryAxis {
            axis: AxisCommon { position: AxisPosition::Bottom, major_step: 1.0, minimum_padding: 0.0, maximum_padding: 0.0, ..AxisCommon::default() },
            labels: Vec::new(),
            gap_width: 1.0,
            is_tick_centered: false,
            computed: CategoryAxisComputed::default(),
        }
    }
}

impl CategoryAxis {
    /// A category axis at a position, no labels yet (C# `new CategoryAxis { Position = position }`).
    pub fn new(position: AxisPosition) -> CategoryAxis {
        let mut a = CategoryAxis::default();
        a.axis.position = position;
        a
    }

    /// A category axis at a position with its labels, in order.
    pub fn with_labels<S: Into<String>>(position: AxisPosition, labels: impl IntoIterator<Item = S>) -> CategoryAxis {
        let mut a = CategoryAxis::new(position);
        a.labels = labels.into_iter().map(Into::into).collect();
        a
    }

    /// The number of categories, after `update`: the labels' count, or without labels the
    /// categories the bar series use (at least one).
    pub fn category_count(&self) -> usize {
        self.computed.category_count
    }

    /// The labels shown, after `update` (C# `ActualLabels`): the `labels`, or without labels the
    /// numbers "1", "2", ... (allocates; [`actual_label`](Self::actual_label) reads one).
    pub fn actual_labels(&self) -> Vec<String> {
        (0..self.computed.actual_label_count).filter_map(|i| self.actual_label(i).map(Cow::into_owned)).collect()
    }

    /// The label of category `index`, if it has one (after `update`).
    pub fn actual_label(&self, index: usize) -> Option<Cow<'_, str>> {
        if !self.labels.is_empty() {
            self.labels.get(index).map(|s| Cow::Borrowed(s.as_str()))
        } else if index < self.computed.actual_label_count {
            Some(Cow::Owned((index + 1).to_string()))
        } else {
            None
        }
    }

    /// The label at a value along the axis (C# `GetValue(x)`): the category the value truncates
    /// to; `None` outside the labels, and `None` for NaN (DIFFERENCE: .NET answers the first
    /// label for NaN, observed in `out_bar3defaults.txt` - a value that is not a
    /// number names no category).
    pub fn get_value(&self, x: f64) -> Option<Cow<'_, str>> {
        if x.is_nan() {
            return None;
        }
        let index = x as i64;
        if index < 0 {
            return None;
        }
        self.actual_label(index as usize)
    }

    /// Sets the category count (the bar layout manager does this during `update`).
    pub(crate) fn set_category_count(&mut self, count: usize) {
        self.computed.category_count = count;
    }

    /// The count of categories before the model's first update: the labels, else one.
    fn effective_count(&self) -> usize {
        if self.computed.category_count > 0 {
            self.computed.category_count
        } else {
            self.labels.len().max(1)
        }
    }
}

impl Deref for CategoryAxis {
    type Target = AxisCommon;
    fn deref(&self) -> &AxisCommon {
        &self.axis
    }
}

impl DerefMut for CategoryAxis {
    fn deref_mut(&mut self) -> &mut AxisCommon {
        &mut self.axis
    }
}

impl Axis for CategoryAxis {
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

    fn as_category_axis(&self) -> Option<&CategoryAxis> {
        Some(self)
    }

    fn as_category_axis_mut(&mut self) -> Option<&mut CategoryAxis> {
        Some(self)
    }

    /// The categories' range (-0.5 to count - 0.5) joins the data range, then the linear
    /// resolution runs; the labels shown follow.
    fn update_actual_max_min(&mut self) {
        let n = self.effective_count();
        self.axis.include_in_data_range(-0.5);
        self.axis.include_in_data_range(n as f64 - 0.5);
        axis_range::update_actual_max_min(&mut self.axis);
        self.computed.actual_label_count = if self.labels.is_empty() {
            let data_max = self.axis.computed.data_maximum;
            let reach = if data_max.is_finite() && data_max >= 0.0 { (data_max.floor() as usize).saturating_add(1) } else { 0 };
            n.max(reach)
        } else {
            self.labels.len()
        };
    }

    /// The major step is `major_step` (1 by default; automatic when NaN), the minor step
    /// `minor_step` or 1; the actual string format is `g6`, as in C# (the labels themselves are
    /// the category labels).
    fn update_intervals(&mut self, _plot_area: PlotterRect) {
        let c = &self.axis;
        let calculated = if c.major_step > 0.0 { c.major_step } else { self.calculate_actual_interval(c.computed.screen_length, c.interval_length) };
        axis_ticks::apply_intervals(&mut self.axis, calculated, "g6");
        let minor = if self.axis.minor_step > 0.0 { self.axis.minor_step } else { 1.0 };
        let major = self.axis.computed.actual_major_step;
        self.axis.set_actual_steps(major, minor);
    }

    /// The category label of a value (the label formatter's text when one is set); empty outside
    /// the labels.
    fn format_value(&self, x: f64) -> String {
        if let Some(f) = &self.axis.label_formatter {
            return f(x);
        }
        self.get_value(x).map(Cow::into_owned).unwrap_or_default()
    }

    /// Labels at the multiples of the major step, major ticks between the categories (or on
    /// them, `is_tick_centered`), no minor ticks.
    fn get_tick_values(&self, major_labels: &mut Vec<f64>, major_ticks: &mut Vec<f64>, minor_ticks: &mut Vec<f64>) {
        let c = &self.axis.computed;
        let (lo, hi) = (c.clip_minimum.min(c.clip_maximum), c.clip_minimum.max(c.clip_maximum));
        let step = c.actual_major_step;
        if axis_ticks::fill_tick_values(lo, hi, step, axis_ticks::MAX_TICKS, major_labels).is_err() {
            major_labels.clear();
        }
        if self.is_tick_centered {
            major_ticks.clear();
            major_ticks.extend_from_slice(major_labels);
        } else {
            if axis_ticks::fill_tick_values(lo + 0.5, hi + 0.5, step, axis_ticks::MAX_TICKS, major_ticks).is_err() {
                major_ticks.clear();
            }
            for v in major_ticks.iter_mut() {
                *v -= 0.5;
            }
        }
        minor_ticks.clear();
    }
}
