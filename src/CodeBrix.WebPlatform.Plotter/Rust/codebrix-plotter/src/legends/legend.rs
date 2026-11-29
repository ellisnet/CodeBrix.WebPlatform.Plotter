//! `Legend`: the legend of the library (C# `Legend`).

use std::any::Any;
use std::ops::{Deref, DerefMut};

use super::legend_layout::{available_legend_size, legend_groups, legend_rectangle, measure_legend, LegendFonts, LegendLayout};
use super::{LegendBase, LegendBaseCommon, LegendOrientation, LegendPlacement, LegendPosition, LegendSymbolPlacement};
use crate::model::{ElementCollection, ElementHit, HitTestArguments, PlotContext};
use crate::rendering::RenderContext;
use crate::series::Series;
use crate::{EdgeRenderingMode, HorizontalAlignment, PlotterColor, PlotterError, PlotterRect, PlotterSize, PlotterThickness, ScreenPoint, VerticalAlignment};

/// A legend (C# `Legend`): a box listing series, each with its symbol (drawn by the series'
/// [`Series::render_legend`]) and its title.
///
/// ```
/// use codebrix_plotter::legends::{Legend, LegendBaseCommon, LegendPlacement, LegendPosition};
/// let legend = Legend {
///     legend: LegendBaseCommon {
///         legend_title: "Series".into(),
///         legend_position: LegendPosition::RightTop,
///         legend_placement: LegendPlacement::Outside,
///         ..Default::default()
///     },
///     ..Default::default()
/// };
/// # let _ = legend;
/// ```
///
/// WHICH SERIES: those with a title and `render_in_legend` whose `legend_key` equals this
/// legend's `key` (an empty key matches an empty key only, so with several legends every series
/// without a key is in every legend without a key), invisible ones too while
/// `show_invisible_series` is on (in `series_invisible_text_color`, without a symbol), in series
/// order or reversed (`legend_item_order`), grouped by `series_group_name` (groups in order of
/// first appearance; a named group gets a heading in the group-name font).
///
/// FONTS AND COLOURS (observed): items use `legend_font`, `legend_font_size`,
/// `legend_font_weight` and `legend_text_color`, falling back to the MODEL's default font, size
/// and text colour - the element's own `font` / `font_size` / `text_color` are not used; the
/// title and group headings fall back to the model's default font and to the item size.
///
/// PLACEMENT: inside, in a corner, edge middle or the centre of an edge of the plot area,
/// `legend_margin` in from it; outside, the model takes the legend's size plus `legend_margin`
/// from the plot-and-axis area on the legend's side (the largest legend on a side decides) and
/// the legend sits along the plot area (the plot-and-axis area with `allow_use_full_extent`). A
/// legend on the left or right side is always laid out vertically. Columns and rows: see
/// [`measure_legend`](super::legend_layout) - `legend_max_height` makes a vertical legend flow
/// into columns, `legend_max_width` makes a horizontal one wrap into rows.
///
/// HIT-TESTING (difference: the .NET legend answers no hit): a point on an item answers that
/// item, its `item` the series' index in `model.series`; elsewhere in the legend box it answers
/// the legend with no item.
#[derive(Clone, Debug)]
pub struct Legend {
    /// The members every legend has (the legend dereferences to them).
    pub legend: LegendBaseCommon,
    /// The font of group headings; empty for the model's default font (C# `GroupNameFont`).
    pub group_name_font: String,
    /// The size of group headings; NaN for the item size (C# `GroupNameFontSize`).
    pub group_name_font_size: f64,
    /// The weight of group headings (C# `GroupNameFontWeight`, 400).
    pub group_name_font_weight: f64,
    /// The text colour of an invisible series' item (C# `SeriesInvisibleTextColor`, #40000001).
    pub series_invisible_text_color: PlotterColor,
    /// What the legend measured (read through [`Legend::layout`]).
    pub computed: LegendLayoutComputed,
}

/// What a [`Legend`] measured in its last layout.
#[derive(Clone, Debug, Default)]
pub struct LegendLayoutComputed {
    pub(crate) layout: LegendLayout,
}

impl Default for Legend {
    fn default() -> Legend {
        Legend {
            legend: LegendBaseCommon::default(),
            group_name_font: String::new(),
            group_name_font_size: f64::NAN,
            group_name_font_weight: 400.0,
            series_invisible_text_color: PlotterColor::from_argb(0x40, 0, 0, 1),
            computed: LegendLayoutComputed::default(),
        }
    }
}

impl Deref for Legend {
    type Target = LegendBaseCommon;
    fn deref(&self) -> &LegendBaseCommon {
        &self.legend
    }
}

impl DerefMut for Legend {
    fn deref_mut(&mut self) -> &mut LegendBaseCommon {
        &mut self.legend
    }
}

impl Legend {
    /// A legend at a position and placement, everything else default.
    pub fn new(position: LegendPosition, placement: LegendPlacement) -> Legend {
        Legend { legend: LegendBaseCommon { legend_position: position, legend_placement: placement, ..Default::default() }, ..Default::default() }
    }

    /// The last layout: the entries (relative to the inner origin), the size, the orientation in
    /// force.
    pub fn layout(&self) -> &LegendLayout {
        &self.computed.layout
    }

    /// The legend's size for an available size (C# `GetLegendSize(rc, availableLegendArea)`):
    /// measures the items and keeps the layout.
    pub fn get_legend_size(&mut self, rc: &mut dyn RenderContext, ctx: &PlotContext<'_>, series: &ElementCollection<dyn Series>, available: PlotterSize) -> PlotterSize {
        let fonts = self.fonts(ctx);
        let groups = legend_groups(&self.legend, series);
        self.computed.layout = measure_legend(rc, &self.legend, &fonts, &groups, series, available);
        self.computed.layout.size
    }

    /// Where the legend of a size sits in a laid-out model (C# `GetLegendRectangle`).
    pub fn get_legend_rectangle(&self, size: PlotterSize, ctx: &PlotContext<'_>) -> PlotterRect {
        legend_rectangle(&self.legend, size, ctx.plot_area, ctx.plot_and_axis_area)
    }

    /// The series of the item under a screen point, after rendering (index into
    /// `model.series`).
    pub fn get_series_at(&self, point: ScreenPoint) -> Option<usize> {
        let area = self.legend.computed.legend_area;
        if !area.contains_point(point) {
            return None;
        }
        self.item_rectangles().into_iter().find(|(_, r)| r.contains_point(point)).map(|(s, _)| s)
    }

    /// The rectangles of the items, after rendering: (series index, rectangle).
    pub fn item_rectangles(&self) -> Vec<(usize, PlotterRect)> {
        let origin = self.inner_origin();
        let orientation = self.computed.layout.orientation;
        self.computed
            .layout
            .entries
            .iter()
            .filter_map(|e| {
                let s = e.series?;
                let w = match orientation {
                    LegendOrientation::Vertical => e.column_width,
                    LegendOrientation::Horizontal => self.legend.legend_symbol_length + self.legend.legend_symbol_margin + e.text_size.width,
                };
                Some((s, PlotterRect::new(origin.x + e.x, origin.y + e.y, w, e.text_size.height)))
            })
            .collect()
    }

    fn fonts(&self, ctx: &PlotContext<'_>) -> LegendFonts {
        LegendFonts::resolve(&self.legend, (&self.group_name_font, self.group_name_font_size, self.group_name_font_weight), &ctx.defaults)
    }

    fn inner_origin(&self) -> ScreenPoint {
        let a = self.legend.computed.legend_area;
        let p = self.legend.legend_padding;
        ScreenPoint::new(a.left + p, a.top + p + self.computed.layout.title_size.height)
    }
}

impl LegendBase for Legend {
    fn common(&self) -> &LegendBaseCommon {
        &self.legend
    }
    fn common_mut(&mut self) -> &mut LegendBaseCommon {
        &mut self.legend
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }

    /// An outside legend measures itself in the size [`available_legend_size`] gives for the
    /// estimated plot area `available` and returns its size plus `legend_margin` on its side;
    /// an inside or empty legend takes nothing.
    fn reserve_space(&mut self, rc: &mut dyn RenderContext, ctx: &PlotContext<'_>, series: &ElementCollection<dyn Series>, available: PlotterRect) -> PlotterThickness {
        if self.legend.legend_placement != LegendPlacement::Outside {
            return PlotterThickness::ZERO;
        }
        let avail = available_legend_size(&self.legend, available, ctx.plot_and_axis_area);
        let size = self.get_legend_size(rc, ctx, series, avail);
        if size.width <= 0.0 || size.height <= 0.0 {
            return PlotterThickness::ZERO;
        }
        let m = self.legend.legend_margin;
        match self.legend.legend_position {
            LegendPosition::LeftTop | LegendPosition::LeftMiddle | LegendPosition::LeftBottom => PlotterThickness::new(size.width + m, 0.0, 0.0, 0.0),
            LegendPosition::RightTop | LegendPosition::RightMiddle | LegendPosition::RightBottom => PlotterThickness::new(0.0, 0.0, size.width + m, 0.0),
            LegendPosition::TopLeft | LegendPosition::TopCenter | LegendPosition::TopRight => PlotterThickness::new(0.0, size.height + m, 0.0, 0.0),
            LegendPosition::BottomLeft | LegendPosition::BottomCenter | LegendPosition::BottomRight => PlotterThickness::new(0.0, 0.0, 0.0, size.height + m),
        }
    }

    /// Draws (observed order): the box (`legend_background`, `legend_border`,
    /// `legend_border_thickness`), the title at the top left inside the padding, then - clipped
    /// to the box - each entry: a group heading, or an item's text followed by its symbol (the
    /// series' `render_legend` into the symbol box: `legend_symbol_length` wide, the text's
    /// height high).
    fn render(&mut self, rc: &mut dyn RenderContext, ctx: &PlotContext<'_>, series: &ElementCollection<dyn Series>) -> Result<(), PlotterError> {
        if self.legend.legend_placement == LegendPlacement::Inside {
            let avail = available_legend_size(&self.legend, ctx.plot_area, ctx.plot_and_axis_area);
            self.get_legend_size(rc, ctx, series, avail);
        }
        let size = self.computed.layout.size;
        let area = self.get_legend_rectangle(size, ctx);
        self.legend.computed.legend_area = area;
        self.legend.computed.legend_size = size;
        let c = &self.legend;
        let fonts = self.fonts(ctx);
        let text_color = c.legend_text_color.get_actual_color(ctx.defaults.text_color);
        rc.set_tool_tip(&c.element.tool_tip);
        if size.width > 0.0 && size.height > 0.0 {
            rc.draw_rectangle(area, c.legend_background, c.legend_border, c.legend_border_thickness, EdgeRenderingMode::PreferSharpness);
        }
        let p = c.legend_padding;
        if !c.legend_title.is_empty() {
            let title_color = c.legend_title_color.get_actual_color(ctx.defaults.text_color);
            crate::rendering::draw_math_text(
                rc,
                ScreenPoint::new(area.left + p, area.top + p),
                &c.legend_title,
                title_color,
                fonts.title_font.as_deref(),
                fonts.title_size,
                fonts.title_weight,
                0.0,
                HorizontalAlignment::Left,
                VerticalAlignment::Top,
                None,
            );
        }
        rc.push_clip(area);
        let origin = self.inner_origin();
        let inner_right = area.right() - p;
        let (sl, sm) = (c.legend_symbol_length, c.legend_symbol_margin);
        let vertical = self.computed.layout.orientation == LegendOrientation::Vertical;
        for e in &self.computed.layout.entries {
            let x = origin.x + e.x;
            let y = origin.y + e.y;
            let Some(si) = e.series else {
                crate::rendering::draw_math_text(rc, ScreenPoint::new(x, y), &e.text, text_color, fonts.group_font.as_deref(), fonts.group_size, fonts.group_weight, 0.0, HorizontalAlignment::Left, VerticalAlignment::Top, None);
                continue;
            };
            let Some(s) = series.get(si) else { continue };
            let w = e.text_size.width;
            let (offset, align) = if vertical {
                let text_column = e.column_width - sl - sm;
                match c.legend_item_alignment {
                    HorizontalAlignment::Left => (0.0, HorizontalAlignment::Left),
                    HorizontalAlignment::Center => ((text_column - w) * 0.5, HorizontalAlignment::Center),
                    HorizontalAlignment::Right => (text_column - w, HorizontalAlignment::Right),
                }
            } else {
                (0.0, HorizontalAlignment::Left)
            };
            let (text_left, symbol_x) = match c.legend_symbol_placement {
                LegendSymbolPlacement::Left => (x + offset + sl + sm, x + offset),
                LegendSymbolPlacement::Right => (x + offset, x + offset + w + sm),
            };
            let anchor = match align {
                HorizontalAlignment::Left => text_left,
                HorizontalAlignment::Center => text_left + w * 0.5,
                HorizontalAlignment::Right => text_left + w,
            };
            let max = PlotterSize::new((inner_right - (x + sl + sm)).max(0.0), e.text_size.height);
            let color = if e.visible { text_color } else { self.series_invisible_text_color };
            rc.set_tool_tip(&s.common().element.tool_tip);
            crate::rendering::draw_math_text(rc, ScreenPoint::new(anchor, y), &e.text, color, fonts.item_font.as_deref(), fonts.item_size, fonts.item_weight, 0.0, align, VerticalAlignment::Top, Some(max));
            if e.visible {
                s.render_legend(rc, PlotterRect::new(symbol_x, y, sl, e.text_size.height), ctx);
            }
            rc.set_tool_tip("");
        }
        rc.pop_clip();
        Ok(())
    }

    fn hit_test(&self, _ctx: &PlotContext<'_>, args: &HitTestArguments) -> Option<ElementHit> {
        if !self.legend.computed.legend_area.contains_point(args.point) {
            return None;
        }
        let item = self.get_series_at(args.point);
        Some(ElementHit { nearest_hit_point: args.point, item, index: item.map(|i| i as f64).unwrap_or(0.0) })
    }
}
