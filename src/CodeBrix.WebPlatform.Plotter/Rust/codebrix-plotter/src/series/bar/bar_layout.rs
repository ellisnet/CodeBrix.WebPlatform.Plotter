//! The bar layout and stacking manager (C# `BarSeriesManager`, which `Update()` creates and nobody
//! else sees): it lays out every bar series that shares a [`CategoryAxis`] - the width and offset
//! of each bar in its category, the stacks - and is the one place the bar family's series meet.
//!
//! THE RULES, as observed in the .NET library (`out_bar3draw.txt`,
//! `out_bar3extra.txt`):
//! - only VISIBLE series take part; each is a participant ([`BarLayoutParticipant`]);
//! - the participants of one category axis fill SLOTS in series order: a series that is not
//!   stacked has a slot of its own, stacked series share the slot of their stack group (the
//!   group's first series places it); a slot is as wide as its widest series' `bar_width`;
//! - one width unit is `1 / (1 + gap_width) / (sum of all slot widths)` category units, so all
//!   the slots together take `1 / (1 + gap_width)` of a category;
//! - in each category only the slots that have an ITEM there (whatever its value) are placed,
//!   side by side, centred on the category; a series' bar is centred in its slot, `bar_width`
//!   units wide;
//! - an item's category is its `category_index`, or its position in the items when that is
//!   negative (-1, the default); an item beyond the category count is not drawn;
//! - stacking, per stack group and category: a value >= 0 goes on the positive stack, a negative
//!   one on the negative stack; each stack starts at the `base_value` of the first series that
//!   puts a value on it; NaN values stack nothing. Overlapping stackers (the interval bars) share
//!   the group's slot but stack nothing;
//! - a stacked series' value extent is its own base value plus the group's most negative and most
//!   positive cumulative sums in any category after it (0 included) - the stack's ends whenever
//!   the series of a group share one base value. DIFFERENCE: when they do not, .NET leaves bars
//!   outside the value axis' range; here the bars' own ends join the extent.
//!
//! THE SEAM for the rest of the bar family (error, interval, tornado bars): implement
//! [`BarLayoutParticipant`] (`bar_width`, `stacking`, `base_value`, `bar_items`, `bar_layout_mut`)
//! and return it from [`Series::as_bar_layout_participant`](super::super::Series::as_bar_layout_participant)
//! and its `_mut` twin; read the placements from the [`BarLayout`] while drawing. The rectangle
//! bars and the box plot are not category-based and do not take part.

use std::collections::HashMap;

use crate::axes::{Axis, CategoryAxis};
use crate::model::ElementCollection;
use crate::series::Series;
use crate::PlotterError;

/// How a bar series stacks (C# `IStackableSeries.IsStacked` / `StackGroup` / `OverlapsStack`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BarStacking<'a> {
    /// Not stacked: a slot of its own.
    #[default]
    None,
    /// Stacked with the other series of a stack group (the group name; "" is a group too).
    Stacked(&'a str),
    /// In the slot of a stack group, overlapping (adding nothing to the stacks: C#
    /// `OverlapsStack`, the interval bars).
    Overlapping(&'a str),
}

/// One item of a participant as the manager needs it: its category and the value it stacks.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BarItemRequest {
    /// The item's category (C# `BarItemBase.CategoryIndex`); negative for its position in the
    /// items.
    pub category_index: i32,
    /// The value it puts on its stack (a bar's value); NaN for nothing.
    pub stack_value: f64,
}

/// Where one item's bar goes, in data units of the category axis (computed by the manager).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BarPlacement {
    /// The item's category; `None` when it lies beyond the category count (not drawn).
    pub category: Option<usize>,
    /// Where the bar starts along the category axis (category `i` spans `i - 0.5 .. i + 0.5`).
    pub position: f64,
    /// The bar's width along the category axis.
    pub width: f64,
    /// Where a stacked bar starts along the value axis (the stack's top before it); NaN when the
    /// item is not stacked (the series' own base value applies).
    pub stack_base: f64,
}

impl BarPlacement {
    /// The middle of the bar along the category axis.
    pub fn center(&self) -> f64 {
        self.position + self.width * 0.5
    }
}

/// What the manager computed for one participant: a placement per item (in item order) and, for
/// a stacked series, its value extent. A participant holds one in its computed values.
#[derive(Clone, Debug)]
pub struct BarLayout {
    pub(crate) placements: Vec<BarPlacement>,
    pub(crate) stacked_minimum: f64,
    pub(crate) stacked_maximum: f64,
    pub(crate) category_count: usize,
}

impl Default for BarLayout {
    fn default() -> BarLayout {
        BarLayout { placements: Vec::new(), stacked_minimum: f64::NAN, stacked_maximum: f64::NAN, category_count: 0 }
    }
}

impl BarLayout {
    /// The placements, one per item, in item order.
    pub fn placements(&self) -> &[BarPlacement] {
        &self.placements
    }

    /// The placement of item `index`.
    pub fn placement(&self, index: usize) -> Option<&BarPlacement> {
        self.placements.get(index)
    }

    /// A stacked series' value extent (minimum, maximum); NaN for a series that is not stacked.
    pub fn stacked_extent(&self) -> (f64, f64) {
        (self.stacked_minimum, self.stacked_maximum)
    }

    /// The category count of the axis the series is on.
    pub fn category_count(&self) -> usize {
        self.category_count
    }

    /// Forgets everything (a series that is not laid out, e.g. invisible).
    pub fn clear(&mut self) {
        self.placements.clear();
        self.stacked_minimum = f64::NAN;
        self.stacked_maximum = f64::NAN;
        self.category_count = 0;
    }
}

/// A series' side of the bar layout manager (C# `IBarSeries` / `IStackableSeries`): implement it
/// for a category-based bar series of your own and return it from
/// [`Series::as_bar_layout_participant`](super::super::Series::as_bar_layout_participant). The
/// series' Y AXIS is its category axis (C#: "BarSeries requires a CategoryAxis on the Y Axis").
pub trait BarLayoutParticipant {
    /// The bar width, relative to the other series on the axis (C# `BarWidth`, 1).
    fn bar_width(&self) -> f64;

    /// How the series stacks; not at all by default.
    fn stacking(&self) -> BarStacking<'_> {
        BarStacking::None
    }

    /// Where the series' bars start along the value axis, and where its stacks start (C#
    /// `BaseValue`); 0 by default.
    fn base_value(&self) -> f64 {
        0.0
    }

    /// The items as the manager needs them, into a buffer (cleared by the caller), in item order.
    fn bar_items(&self, out: &mut Vec<BarItemRequest>);

    /// The layout the manager writes (held in the series' computed values).
    fn bar_layout_mut(&mut self) -> &mut BarLayout;

    /// Called after the layout was written, with the series' value axis (its x axis): the series
    /// updates what depends on it (its value extent, its actual base line). Nothing by default.
    fn bar_layout_updated(&mut self, _value_axis: Option<&dyn Axis>) {}
}

/// One participant while the manager works.
struct Participant {
    series: usize,
    axis: usize,
    bar_width: f64,
    group: Option<String>,
    overlapping: bool,
    base_value: f64,
    items: Vec<BarItemRequest>,
}

/// The stacks of one slot in one category.
#[derive(Clone, Copy, Default)]
struct Stack {
    positive_top: Option<f64>,
    negative_top: Option<f64>,
    positive_sum: f64,
    negative_sum: f64,
}

/// The model's bar layout step (a step of the update sequence, `PlotModel::update`): lays out every
/// participant on every category axis and writes the category counts and the layouts. Returns
/// the first error: a participant whose y axis is not a category axis.
pub(crate) fn update_bar_layouts(axes: &mut ElementCollection<dyn Axis>, series: &mut ElementCollection<dyn Series>) -> Option<PlotterError> {
    let mut error: Option<PlotterError> = None;
    let mut participants: Vec<Participant> = Vec::new();
    for (i, s) in series.iter().enumerate() {
        let Some(p) = s.as_bar_layout_participant() else { continue };
        let c = s.common();
        let (Some(_), Some(y)) = (c.x_axis_index(), c.y_axis_index()) else { continue };
        if !c.is_visible {
            continue;
        }
        if axes.get(y).and_then(|a| a.as_category_axis()).is_none() {
            error.get_or_insert_with(|| {
                PlotterError::new(format!(
                    "series {i} is a bar series, and a bar series needs a CategoryAxis as its y axis (C# \"BarSeries requires a CategoryAxis on the Y Axis\"): add a CategoryAxis where the categories go and name it in y_axis_key (horizontal bars: categories Left, values Bottom; columns: categories Bottom with y_axis_key, values Left with x_axis_key)"
                ))
            });
            continue;
        }
        let mut items = Vec::new();
        p.bar_items(&mut items);
        let (group, overlapping) = match p.stacking() {
            BarStacking::None => (None, false),
            BarStacking::Stacked(g) => (Some(g.to_string()), false),
            BarStacking::Overlapping(g) => (Some(g.to_string()), true),
        };
        let bar_width = p.bar_width();
        participants.push(Participant { series: i, axis: y, bar_width: if bar_width.is_finite() && bar_width > 0.0 { bar_width } else { 0.0 }, group, overlapping, base_value: p.base_value(), items });
    }

    let mut results: Vec<(usize, BarLayout)> = Vec::with_capacity(participants.len());
    for (ai, a) in axes.iter_mut().enumerate() {
        let Some(cat) = a.as_category_axis_mut() else { continue };
        let members: Vec<&Participant> = participants.iter().filter(|p| p.axis == ai).collect();
        let resolve = |k: usize, it: &BarItemRequest| if it.category_index < 0 { k } else { it.category_index as usize };
        let count = if !cat.labels.is_empty() {
            cat.labels.len()
        } else {
            members.iter().flat_map(|p| p.items.iter().enumerate().map(|(k, it)| resolve(k, it) + 1)).max().unwrap_or(1).max(1)
        };
        cat.set_category_count(count);
        if members.is_empty() {
            continue;
        }
        layout_axis(cat, count, &members, &mut results);
    }

    for (index, layout) in results {
        let Some(s) = series.get_mut(index) else { continue };
        let x = s.common().x_axis_index();
        let Some(p) = s.as_bar_layout_participant_mut() else { continue };
        *p.bar_layout_mut() = layout;
        p.bar_layout_updated(x.and_then(|i| axes.get(i)));
    }
    error
}

/// Lays out the participants of one category axis.
fn layout_axis(cat: &CategoryAxis, count: usize, members: &[&Participant], results: &mut Vec<(usize, BarLayout)>) {
    let resolve = |k: usize, it: &BarItemRequest| if it.category_index < 0 { k } else { it.category_index as usize };
    // The slots, in series order: (stack group, width); a participant's slot index.
    let mut slots: Vec<(Option<&str>, f64)> = Vec::new();
    let mut slot_of: Vec<usize> = Vec::with_capacity(members.len());
    for p in members {
        let existing = p.group.as_deref().and_then(|g| slots.iter().position(|(sg, _)| *sg == Some(g)));
        let s = match existing {
            Some(s) => {
                slots[s].1 = slots[s].1.max(p.bar_width);
                s
            }
            None => {
                slots.push((p.group.as_deref(), p.bar_width));
                slots.len() - 1
            }
        };
        slot_of.push(s);
    }
    let total: f64 = slots.iter().map(|s| s.1).sum();
    let gap = if cat.gap_width.is_finite() && cat.gap_width > -1.0 { cat.gap_width } else { 1.0 };
    let unit = if total > 0.0 { 1.0 / (1.0 + gap) / total } else { 0.0 };

    // Which slots have an item in each category, and where each slot starts there. Only the
    // (category, slot) cells that hold an item are kept (sparse: a category index of 50 million
    // costs one cell, not 50 million).
    let mut cells: Vec<(usize, usize)> = Vec::new();
    for (m, p) in members.iter().enumerate() {
        for (k, it) in p.items.iter().enumerate() {
            let c = resolve(k, it);
            if c < count {
                cells.push((c, slot_of[m]));
            }
        }
    }
    cells.sort_unstable();
    cells.dedup();
    let mut slot_start: HashMap<(usize, usize), f64> = HashMap::with_capacity(cells.len());
    for row in cells.chunk_by(|a, b| a.0 == b.0) {
        let c = row[0].0;
        let width: f64 = row.iter().map(|&(_, s)| slots[s].1 * unit).sum();
        let mut cursor = c as f64 - width * 0.5;
        for &(_, s) in row {
            slot_start.insert((c, s), cursor);
            cursor += slots[s].1 * unit;
        }
    }

    // Placements and stacks, series by series in order.
    let mut stacks: HashMap<(usize, usize), Stack> = HashMap::with_capacity(cells.len());
    for (m, p) in members.iter().enumerate() {
        let s = slot_of[m];
        let stacked = p.group.is_some() && !p.overlapping;
        let mut layout = BarLayout { placements: Vec::with_capacity(p.items.len()), category_count: count, ..BarLayout::default() };
        let (mut low_sum, mut high_sum) = (0.0f64, 0.0f64);
        for (k, it) in p.items.iter().enumerate() {
            let c = resolve(k, it);
            if c >= count {
                layout.placements.push(BarPlacement { category: None, position: f64::NAN, width: 0.0, stack_base: f64::NAN });
                continue;
            }
            let width = p.bar_width * unit;
            let position = slot_start.get(&(c, s)).copied().unwrap_or(0.0) + (slots[s].1 - p.bar_width) * unit * 0.5;
            let mut stack_base = f64::NAN;
            let v = it.stack_value;
            if stacked && v.is_finite() {
                let st = stacks.entry((c, s)).or_default();
                if v >= 0.0 {
                    let base = st.positive_top.unwrap_or(p.base_value);
                    st.positive_top = Some(base + v);
                    st.positive_sum += v;
                    stack_base = base;
                } else {
                    let base = st.negative_top.unwrap_or(p.base_value);
                    st.negative_top = Some(base + v);
                    st.negative_sum += v;
                    stack_base = base;
                }
            }
            layout.placements.push(BarPlacement { category: Some(c), position, width, stack_base });
        }
        if stacked {
            // .NET's extent: the own base plus the group's most negative and most positive
            // cumulative sums in any category after this series; with the bars' own ends added
            // (they differ only when the group's series have different base values).
            for st in stacks.iter().filter(|((_, slot), _)| *slot == s).map(|(_, st)| st) {
                low_sum = low_sum.min(st.negative_sum);
                high_sum = high_sum.max(st.positive_sum);
            }
            let (mut lo, mut hi) = (p.base_value + low_sum, p.base_value + high_sum);
            for (pl, it) in layout.placements.iter().zip(&p.items) {
                if pl.stack_base.is_finite() {
                    let end = pl.stack_base + it.stack_value;
                    lo = lo.min(pl.stack_base).min(end);
                    hi = hi.max(pl.stack_base).max(end);
                }
            }
            layout.stacked_minimum = lo;
            layout.stacked_maximum = hi;
        }
        results.push((p.series, layout));
    }
}
