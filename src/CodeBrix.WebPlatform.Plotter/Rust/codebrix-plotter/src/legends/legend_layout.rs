//! The arithmetic of a [`Legend`](super::Legend): which series it lists, in what order and
//! groups, how the items flow into columns (vertical) or rows (horizontal), the legend's size,
//! and where it sits. Written from the .NET library's observed layouts
//! (`out_legend*.txt`); every rule below is an observation unless it says
//! "difference".

use crate::model::{ElementCollection, ModelDefaults};
use crate::rendering::RenderContext;
use crate::series::Series;
use crate::{PlotterRect, PlotterSize};

use super::{LegendBaseCommon, LegendOrientation, LegendPlacement, LegendPosition};

/// One placed thing of a legend's layout: a series' item or a group name.
#[derive(Clone, Debug, PartialEq)]
pub struct LegendEntry {
    /// The series the item stands for (index into `model.series`); `None` for a group name.
    pub series: Option<usize>,
    /// The text drawn (the series' title or the group name).
    pub text: String,
    /// Where the entry starts, relative to the legend's inner origin (the top left inside the
    /// padding, below the title).
    pub x: f64,
    /// The top of the entry, relative to the inner origin.
    pub y: f64,
    /// The measured size of the text.
    pub text_size: PlotterSize,
    /// The width of the column the item is in (vertical legends; the item's own width in a
    /// horizontal one).
    pub column_width: f64,
    /// False for an invisible series listed because `show_invisible_series` is on (its text is
    /// drawn in `series_invisible_text_color` and it has no symbol).
    pub visible: bool,
}

/// What a legend measured: its entries, its size and the size of its title.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LegendLayout {
    /// The items and group names, in drawing order.
    pub entries: Vec<LegendEntry>,
    /// The legend's size (C# `LegendSize`).
    pub size: PlotterSize,
    /// The measured title (zero without a title).
    pub title_size: PlotterSize,
    /// The orientation in force (side positions are always vertical).
    pub orientation: LegendOrientation,
}

/// The fonts a legend draws with, resolved against the model's defaults.
#[derive(Clone, Debug)]
pub(crate) struct LegendFonts {
    pub item_font: Option<String>,
    pub item_size: f64,
    pub item_weight: f64,
    pub title_font: Option<String>,
    pub title_size: f64,
    pub title_weight: f64,
    pub group_font: Option<String>,
    pub group_size: f64,
    pub group_weight: f64,
}

impl LegendFonts {
    /// Observed fallbacks: the item font is `legend_font`, else the model's default font (the
    /// element's own `font` / `font_size` are NOT used); the title and group fonts fall back to
    /// the model's default font (not to `legend_font`); their sizes to the item size.
    pub(crate) fn resolve(c: &LegendBaseCommon, group: (&str, f64, f64), defaults: &ModelDefaults<'_>) -> LegendFonts {
        let default_font = if defaults.default_font.is_empty() { None } else { Some(defaults.default_font.to_string()) };
        let pick = |f: &str| if f.is_empty() { default_font.clone() } else { Some(f.to_string()) };
        let item_size = if c.legend_font_size.is_nan() { defaults.default_font_size } else { c.legend_font_size };
        LegendFonts {
            item_font: pick(&c.legend_font),
            item_size,
            item_weight: c.legend_font_weight,
            title_font: pick(&c.legend_title_font),
            title_size: if c.legend_title_font_size.is_nan() { item_size } else { c.legend_title_font_size },
            title_weight: c.legend_title_font_weight,
            group_font: pick(group.0),
            group_size: if group.1.is_nan() { item_size } else { group.1 },
            group_weight: group.2,
        }
    }
}

/// The orientation a legend is laid out in: a legend on the left or right side is always
/// vertical (observed; .NET also rewrites the property - difference: the Rust field keeps what
/// was set).
pub fn actual_orientation(position: LegendPosition, orientation: LegendOrientation) -> LegendOrientation {
    match position {
        LegendPosition::LeftTop | LegendPosition::LeftMiddle | LegendPosition::LeftBottom | LegendPosition::RightTop | LegendPosition::RightMiddle | LegendPosition::RightBottom => LegendOrientation::Vertical,
        _ => orientation,
    }
}

/// The series a legend lists, in order: titled series with `render_in_legend` whose
/// `legend_key` equals the legend's `key` (empty matches empty only), visible ones and - with
/// `show_invisible_series` - invisible ones; reversed for `LegendItemOrder::Reverse`; then
/// grouped by `series_group_name`, groups in order of first appearance (an empty group name is a
/// group without a heading).
pub(crate) fn legend_groups(c: &LegendBaseCommon, series: &ElementCollection<dyn Series>) -> Vec<(String, Vec<usize>)> {
    let mut items: Vec<usize> = series
        .iter()
        .enumerate()
        .filter(|(_, s)| {
            let sc = s.common();
            sc.render_in_legend && !sc.title.is_empty() && sc.legend_key == c.key && (sc.is_visible || c.show_invisible_series)
        })
        .map(|(i, _)| i)
        .collect();
    if c.legend_item_order == super::LegendItemOrder::Reverse {
        items.reverse();
    }
    let mut groups: Vec<(String, Vec<usize>)> = Vec::new();
    for i in items {
        let name = series.get(i).map(|s| s.common().series_group_name.clone()).unwrap_or_default();
        match groups.iter_mut().find(|(n, _)| *n == name) {
            Some(g) => g.1.push(i),
            None => groups.push((name, vec![i])),
        }
    }
    groups
}

/// The size a legend may take, from the plot area `pa` and the plot-and-axis area `paa` the
/// model estimates (observed): inside, the plot area less the margin on each side, the height
/// also limited by `legend_max_height` (less the margins); outside on the left or right, the
/// plot area's height (the plot-and-axis area's with `allow_use_full_extent`) limited by
/// `legend_max_height`; outside at the top or bottom, the plot area's width (or the
/// plot-and-axis area's) and the plot-and-axis area's height limited by `legend_max_height`.
pub fn available_legend_size(c: &LegendBaseCommon, pa: PlotterRect, paa: PlotterRect) -> PlotterSize {
    let limit = |v: f64, max: f64| if max.is_nan() { v } else { v.min(max) };
    let m = c.legend_margin;
    match c.legend_placement {
        LegendPlacement::Inside => PlotterSize::new(pa.width - 2.0 * m, limit(pa.height, c.legend_max_height) - 2.0 * m),
        LegendPlacement::Outside => {
            let full = c.allow_use_full_extent;
            if is_side_position(c.legend_position) {
                PlotterSize::new(paa.width, limit(if full { paa.height } else { pa.height }, c.legend_max_height))
            } else {
                PlotterSize::new(if full { paa.width } else { pa.width }, limit(paa.height, c.legend_max_height))
            }
        }
    }
}

/// True for the six positions on the left or right side.
pub(crate) fn is_side_position(p: LegendPosition) -> bool {
    matches!(p, LegendPosition::LeftTop | LegendPosition::LeftMiddle | LegendPosition::LeftBottom | LegendPosition::RightTop | LegendPosition::RightMiddle | LegendPosition::RightBottom)
}

/// Measures and lays out a legend's items in an available size (see
/// [`available_legend_size`]).
///
/// VERTICAL: items run down a column; each item row is its text's height plus
/// `legend_line_spacing`; a named group starts with a heading row (repeated at the top of a
/// column the group continues in); a new column starts (after `legend_column_spacing`) when the
/// next row - a group's heading with its first item - would pass the available height. A
/// column is as wide as its widest item (symbol length + symbol margin + text; headings do not
/// widen it).
///
/// HORIZONTAL: items run along a row, `legend_item_spacing` between two items of a group; a
/// named group's heading takes half an item spacing on each side; a new row starts when the
/// next item would pass the available width; rows are as high as their highest entry, with
/// `legend_line_spacing` between rows. With `legend_max_width` smaller than the unlimited width,
/// the legend is that wide and the rows wrap within it (DIFFERENCE: .NET measures the height of
/// the unlimited rows, so its wrapped rows below the second are cut off; here the legend is as
/// high as its rows).
///
/// THE SIZE: the widest column set (or row) or the title's width plus one padding, whichever is
/// wider, plus the padding on both sides; the title's height, the items' height and the padding
/// on both sides (a legend with no items is as high as two titles - observed); limited by
/// `legend_max_width` and by the available size.
pub(crate) fn measure_legend(
    rc: &mut dyn RenderContext,
    c: &LegendBaseCommon,
    fonts: &LegendFonts,
    groups: &[(String, Vec<usize>)],
    series: &ElementCollection<dyn Series>,
    available: PlotterSize,
) -> LegendLayout {
    let orientation = actual_orientation(c.legend_position, c.legend_orientation);
    let p = c.legend_padding;
    let title_size = if c.legend_title.is_empty() { PlotterSize::EMPTY } else { crate::rendering::measure_math_text(rc, &c.legend_title, fonts.title_font.as_deref(), fonts.title_size, fonts.title_weight) };
    // Measure every text once.
    let mut measured: Vec<MeasuredGroup> = Vec::with_capacity(groups.len());
    for (name, members) in groups {
        let header = if name.is_empty() { PlotterSize::EMPTY } else { crate::rendering::measure_math_text(rc, name, fonts.group_font.as_deref(), fonts.group_size, fonts.group_weight) };
        let mut items = Vec::with_capacity(members.len());
        for &i in members {
            if let Some(s) = series.get(i) {
                let sc = s.common();
                let size = crate::rendering::measure_math_text(rc, &sc.title, fonts.item_font.as_deref(), fonts.item_size, fonts.item_weight);
                items.push((i, sc.title.clone(), size, sc.is_visible));
            }
        }
        measured.push((name.clone(), items, header));
    }
    let any_item = measured.iter().any(|(_, items, _)| !items.is_empty());
    let (entries, inner) = match orientation {
        LegendOrientation::Vertical => {
            let h = available.height - 2.0 * p - title_size.height;
            layout_vertical(c, &measured, h)
        }
        LegendOrientation::Horizontal => {
            let w = available.width - 2.0 * p;
            let (entries, inner) = layout_horizontal(c, &measured, w);
            let limit = c.legend_max_width;
            if !limit.is_nan() && inner.width.max(title_size.width + p) + 2.0 * p > limit {
                let (e2, i2) = layout_horizontal(c, &measured, limit - 2.0 * p);
                (e2, PlotterSize::new(limit - 2.0 * p, i2.height))
            } else {
                (entries, inner)
            }
        }
    };
    let inner_height = if any_item { inner.height } else { title_size.height };
    let mut width = inner.width.max(if title_size.width > 0.0 { title_size.width + p } else { 0.0 }) + 2.0 * p;
    let mut height = title_size.height + inner_height + 2.0 * p;
    if !any_item && title_size.width <= 0.0 {
        width = 0.0;
        height = 0.0;
    }
    if !c.legend_max_width.is_nan() {
        width = width.min(c.legend_max_width);
    }
    if !c.legend_max_height.is_nan() {
        height = height.min(c.legend_max_height);
    }
    if available.width.is_finite() {
        width = width.min(available.width.max(0.0));
    }
    if available.height.is_finite() {
        height = height.min(available.height.max(0.0));
    }
    LegendLayout { entries, size: PlotterSize::new(width.max(0.0), height.max(0.0)), title_size, orientation }
}

/// A group as measured: its name, its items (series, title, text size, visible) and its heading's size.
type MeasuredGroup = (String, Vec<(usize, String, PlotterSize, bool)>, PlotterSize);

fn layout_vertical(c: &LegendBaseCommon, groups: &[MeasuredGroup], available_height: f64) -> (Vec<LegendEntry>, PlotterSize) {
    let symbol = c.legend_symbol_length + c.legend_symbol_margin;
    let ls = c.legend_line_spacing;
    let mut entries: Vec<LegendEntry> = Vec::new();
    let mut col_x = 0.0;
    let mut y = 0.0f64;
    let mut col_w = 0.0f64;
    let mut col_start = 0usize;
    let mut max_h = 0.0f64;
    let mut any = false;
    let finish_column = |entries: &mut Vec<LegendEntry>, start: usize, w: f64| {
        for e in &mut entries[start..] {
            e.column_width = w;
        }
    };
    for (name, items, header) in groups {
        for (k, (series, text, size, visible)) in items.iter().enumerate() {
            let named = !name.is_empty();
            let header_h = if named && k == 0 { header.height } else { 0.0 };
            if y > 0.0 && y + header_h + size.height + ls > available_height {
                finish_column(&mut entries, col_start, col_w);
                col_x += col_w + c.legend_column_spacing;
                y = 0.0;
                col_w = 0.0;
                col_start = entries.len();
            }
            if named && (k == 0 || y == 0.0) {
                entries.push(LegendEntry { series: None, text: name.clone(), x: col_x, y, text_size: *header, column_width: 0.0, visible: true });
                y += header.height;
            }
            entries.push(LegendEntry { series: Some(*series), text: text.clone(), x: col_x, y, text_size: *size, column_width: 0.0, visible: *visible });
            any = true;
            col_w = col_w.max(symbol + size.width);
            y += size.height + ls;
            max_h = max_h.max(y);
        }
    }
    finish_column(&mut entries, col_start, col_w);
    let width = if any { col_x + col_w } else { 0.0 };
    (entries, PlotterSize::new(width, max_h))
}

fn layout_horizontal(c: &LegendBaseCommon, groups: &[MeasuredGroup], available_width: f64) -> (Vec<LegendEntry>, PlotterSize) {
    let symbol = c.legend_symbol_length + c.legend_symbol_margin;
    let spacing = c.legend_item_spacing;
    let ls = c.legend_line_spacing;
    let mut entries: Vec<LegendEntry> = Vec::new();
    let mut x = 0.0f64;
    let mut y = 0.0f64;
    let mut row_h = 0.0f64;
    let mut max_w = 0.0f64;
    let new_row = |x: &mut f64, y: &mut f64, row_h: &mut f64| {
        *y += *row_h + ls;
        *x = 0.0;
        *row_h = 0.0;
    };
    for (name, items, header) in groups {
        let mut after_header = false;
        if !name.is_empty() && !items.is_empty() {
            let hw = spacing + header.width;
            let first = items.first().map(|i| symbol + i.2.width).unwrap_or(0.0);
            if x > 0.0 && x + hw + first > available_width {
                new_row(&mut x, &mut y, &mut row_h);
            }
            entries.push(LegendEntry { series: None, text: name.clone(), x: x + spacing * 0.5, y, text_size: *header, column_width: header.width, visible: true });
            x += hw;
            row_h = row_h.max(header.height);
            max_w = max_w.max(x);
            after_header = true;
        }
        for (series, text, size, visible) in items {
            let iw = symbol + size.width;
            let mut gap = if x == 0.0 || after_header { 0.0 } else { spacing };
            if x > 0.0 && x + gap + iw > available_width {
                new_row(&mut x, &mut y, &mut row_h);
                gap = 0.0;
            }
            after_header = false;
            entries.push(LegendEntry { series: Some(*series), text: text.clone(), x: x + gap, y, text_size: *size, column_width: iw, visible: *visible });
            x += gap + iw;
            row_h = row_h.max(size.height);
            max_w = max_w.max(x);
        }
    }
    let height = if entries.is_empty() { 0.0 } else { y + row_h };
    (entries, PlotterSize::new(max_w, height))
}

/// Where a legend of a size sits (C# `GetLegendRectangle`), from the final plot area `pa` and
/// plot-and-axis area `paa` (observed): INSIDE, in the plot area less the margin, at the
/// position's corner, edge middle or centre; OUTSIDE on the left / right, `legend_margin` outside
/// the plot-and-axis area, at the top / middle / bottom of the plot area (of the plot-and-axis
/// area with `allow_use_full_extent`); OUTSIDE at the top / bottom, `legend_margin` outside the
/// plot-and-axis area, at the left / centre / right of the plot area (or of the plot-and-axis
/// area).
pub fn legend_rectangle(c: &LegendBaseCommon, size: PlotterSize, pa: PlotterRect, paa: PlotterRect) -> PlotterRect {
    use LegendPosition::*;
    let (w, h) = (size.width, size.height);
    let m = c.legend_margin;
    let along_x = |r: PlotterRect, left: bool, center: bool| if left { r.left } else if center { r.left + (r.width - w) * 0.5 } else { r.right() - w };
    let along_y = |r: PlotterRect, top: bool, middle: bool| if top { r.top } else if middle { r.top + (r.height - h) * 0.5 } else { r.bottom() - h };
    let pos = c.legend_position;
    match c.legend_placement {
        LegendPlacement::Inside => {
            let r = pa.deflate(crate::PlotterThickness::uniform(m));
            let (x, y) = match pos {
                TopLeft => (r.left, r.top),
                TopCenter => (along_x(r, false, true), r.top),
                TopRight => (r.right() - w, r.top),
                BottomLeft => (r.left, r.bottom() - h),
                BottomCenter => (along_x(r, false, true), r.bottom() - h),
                BottomRight => (r.right() - w, r.bottom() - h),
                LeftTop => (r.left, r.top),
                LeftMiddle => (r.left, along_y(r, false, true)),
                LeftBottom => (r.left, r.bottom() - h),
                RightTop => (r.right() - w, r.top),
                RightMiddle => (r.right() - w, along_y(r, false, true)),
                RightBottom => (r.right() - w, r.bottom() - h),
            };
            PlotterRect::new(x, y, w, h)
        }
        LegendPlacement::Outside => {
            let reference = if c.allow_use_full_extent { paa } else { pa };
            let (x, y) = match pos {
                TopLeft | TopCenter | TopRight => (along_x(reference, pos == TopLeft, pos == TopCenter), paa.top - m - h),
                BottomLeft | BottomCenter | BottomRight => (along_x(reference, pos == BottomLeft, pos == BottomCenter), paa.bottom() + m),
                LeftTop | LeftMiddle | LeftBottom => (paa.left - m - w, along_y(reference, pos == LeftTop, pos == LeftMiddle)),
                RightTop | RightMiddle | RightBottom => (paa.right() + m, along_y(reference, pos == RightTop, pos == RightMiddle)),
            };
            PlotterRect::new(x, y, w, h)
        }
    }
}
