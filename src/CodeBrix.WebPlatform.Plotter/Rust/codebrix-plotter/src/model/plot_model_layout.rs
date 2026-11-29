//! `PlotModel::layout`: the title, the plot-and-axis area, the axis margins and tiers, the plot
//! area (C# `UpdatePlotArea` and friends), as observed in the .NET library
//! (`out_ranges.txt`, `out_iter.txt`; `OBSERVED.md`):
//!
//! - the plot-and-axis area is the bounds less `padding`, less (when there is a title or a
//!   subtitle) their heights and ONE `title_padding` at the top;
//! - an outside legend takes what its `reserve_space` asks for (per side the largest), measured
//!   in every pass against that pass's plot area;
//! - the plot area is the plot-and-axis area less the margins; a margin side that
//!   `plot_margins` fixes is that, an automatic one is what the axes need: on an axis' own side
//!   the sum of its tiers (each tier as wide as its widest axis) with `axis_tier_distance`
//!   between them, on the other sides the largest label overhang of any axis;
//! - the axes need their ticks, the ticks need the plot area: the model lays out, measures and
//!   lays out again until the margins stop changing (twice for most plots, as C# measures);
//! - a Cartesian plot then gives the default x and y axes the smaller of their two scales.

use super::{ElementCollection, ModelDefaults, PlotContext, PlotModel};
use crate::axes::Axis;
use crate::axes::AxisPosition;
use crate::rendering::RenderContext;
use crate::{PlotType, PlotterRect, PlotterSize, PlotterThickness, TitleHorizontalAlignment};

/// How many times the axes are measured at most (observed in .NET: an axis whose labels thin
/// out as the margins grow - a logarithmic axis at 0.75 ticks per decade - is measured ten
/// times, alternating, and the plot is drawn with the plot area of the LAST pass, the margins of
/// that last measurement left unapplied).
const MAX_LAYOUT_PASSES: usize = 10;

impl PlotModel {
    /// Lays the model out in a rectangle (C#'s layout inside `Render`): afterwards the areas,
    /// every axis' transform and ticks and the margins are valid. [`render`](Self::render) calls
    /// it; call it yourself to lay out without drawing (a hit test before the first frame, an
    /// export that measures first).
    pub fn layout(&mut self, rc: &mut dyn RenderContext, rect: PlotterRect) {
        if !self.computed.updated {
            self.update(true);
        }
        self.computed.plot_bounds = rect;
        let defaults = ModelDefaults {
            default_font: &self.default_font,
            default_font_size: self.default_font_size,
            text_color: self.text_color,
            selection_color: self.selection_color,
            edge_rendering_mode: self.edge_rendering_mode,
            plot_type: self.plot_type,
        };
        let title_size = self.measure_titles(rc);
        let title_h = title_size.height;
        let mut paa = rect.deflate(self.padding);
        if title_h > 0.0 {
            paa = PlotterRect::new(paa.left, paa.top + title_h + self.title_padding, paa.width, paa.height - title_h - self.title_padding);
        }
        let paa0 = paa;
        let mut reserved = PlotterThickness::ZERO;

        let fixed = self.plot_margins;
        let fixed_or_zero = |v: f64| if v.is_nan() { 0.0 } else { v };
        let mut margins = PlotterThickness::new(fixed_or_zero(fixed.left), fixed_or_zero(fixed.top), fixed_or_zero(fixed.right), fixed_or_zero(fixed.bottom));
        // The margins the last pass laid the plot area out with (= `margins` once they settle).
        let mut used_margins = margins;
        for _ in 0..MAX_LAYOUT_PASSES {
            // Outside legends measure against this pass's estimate of the plot area (observed:
            // a side legend's columns follow the plot area's height, a top legend's rows its width).
            let next_reserved = if self.is_legend_visible { reserve_legends(&mut self.legends, &self.axes, &self.series, rc, defaults, rect, paa0, paa.deflate(margins)) } else { PlotterThickness::ZERO };
            let legends_same = same_thickness(next_reserved, reserved);
            reserved = next_reserved;
            paa = paa0.deflate(reserved);
            let pa = paa.deflate(margins);
            used_margins = margins;
            for a in self.axes.iter_mut() {
                a.update_transform(pa);
                a.update_intervals(pa);
                a.measure(rc, &defaults);
            }
            let next = margins_from_axes(&mut self.axes, self.axis_tier_distance);
            let next = PlotterThickness::new(
                if fixed.left.is_nan() { next.left } else { fixed.left },
                if fixed.top.is_nan() { next.top } else { fixed.top },
                if fixed.right.is_nan() { next.right } else { fixed.right },
                if fixed.bottom.is_nan() { next.bottom } else { fixed.bottom },
            );
            let same = same_thickness(next, margins);
            margins = next;
            if same && legends_same {
                break;
            }
        }
        self.computed.plot_and_axis_area = paa;
        let margins = used_margins;
        let pa = paa.deflate(margins);
        for a in self.axes.iter_mut() {
            a.update_transform(pa);
            a.update_intervals(pa);
        }
        if self.plot_type == PlotType::Cartesian {
            self.equalize_scales(pa);
        }
        self.computed.actual_plot_margins = margins;
        self.computed.plot_area = pa;
        let (left, width) = match self.title_horizontal_alignment {
            TitleHorizontalAlignment::CenteredWithinPlotArea => (pa.left, pa.width),
            TitleHorizontalAlignment::CenteredWithinView => (rect.left, rect.width),
        };
        self.computed.title_area = PlotterRect::new(left, rect.top + self.padding.top, width, title_h + 2.0 * self.title_padding);
    }

    /// The combined size of the title and subtitle (0 high without them).
    pub(crate) fn measure_titles(&self, rc: &mut dyn RenderContext) -> PlotterSize {
        let font = |f: &str| -> Option<String> {
            if !f.is_empty() {
                Some(f.to_string())
            } else if !self.default_font.is_empty() {
                Some(self.default_font.clone())
            } else {
                None
            }
        };
        let t = if self.title.is_empty() { PlotterSize::EMPTY } else { rc.measure_text(&self.title, font(&self.title_font).as_deref(), self.title_font_size, self.title_font_weight) };
        let s = if self.subtitle.is_empty() { PlotterSize::EMPTY } else { rc.measure_text(&self.subtitle, font(&self.subtitle_font).as_deref(), self.subtitle_font_size, self.subtitle_font_weight) };
        PlotterSize::new(t.width.max(s.width), t.height + s.height)
    }

}

/// True when two thicknesses agree to 1e-9 on every side.
fn same_thickness(a: PlotterThickness, b: PlotterThickness) -> bool {
    (a.left - b.left).abs() < 1e-9 && (a.top - b.top).abs() < 1e-9 && (a.right - b.right).abs() < 1e-9 && (a.bottom - b.bottom).abs() < 1e-9
}

/// What the visible legends take from the plot-and-axis area `paa0`, per side the largest
/// reservation on that side (observed: two outside legends on one side share the space), each
/// legend measuring against the estimated plot area `estimate`.
#[allow(clippy::too_many_arguments)]
fn reserve_legends(
    legends: &mut ElementCollection<dyn crate::legends::LegendBase>,
    axes: &ElementCollection<dyn Axis>,
    series: &ElementCollection<dyn crate::series::Series>,
    rc: &mut dyn RenderContext,
    defaults: ModelDefaults<'_>,
    rect: PlotterRect,
    paa0: PlotterRect,
    estimate: PlotterRect,
) -> PlotterThickness {
    let mut t = PlotterThickness::ZERO;
    for l in legends.iter_mut() {
        if !l.common().is_legend_visible {
            continue;
        }
        let ctx = PlotContext { axes, plot_bounds: rect, plot_and_axis_area: paa0, plot_area: estimate, defaults };
        let r = l.reserve_space(rc, &ctx, series, estimate);
        t = PlotterThickness::new(t.left.max(r.left), t.top.max(r.top), t.right.max(r.right), t.bottom.max(r.bottom));
    }
    t
}

/// The margins the axes ask for, and every axis' tier shift and size.
fn margins_from_axes(axes: &mut ElementCollection<dyn Axis>, distance: f64) -> PlotterThickness {
    {
        let mut sides = [0.0f64; 4];
        let side_of = |p: AxisPosition| match p {
            AxisPosition::Left => Some(0usize),
            AxisPosition::Top => Some(1),
            AxisPosition::Right => Some(2),
            AxisPosition::Bottom => Some(3),
            _ => None,
        };
        let pick = |t: PlotterThickness, side: usize| [t.left, t.top, t.right, t.bottom][side];
        for (side, total) in sides.iter_mut().enumerate() {
            let mut tiers: Vec<(i32, f64)> = Vec::new();
            for a in axes.iter() {
                let c = a.common();
                if !c.is_axis_visible || !(a.is_xy_axis() || a.as_color_axis().is_some() || a.polar_axis_kind().is_some()) || side_of(c.position) != Some(side) {
                    continue;
                }
                let need = pick(c.desired_margin(), side);
                match tiers.iter_mut().find(|(t, _)| *t == c.position_tier) {
                    Some(entry) => entry.1 = entry.1.max(need),
                    None => tiers.push((c.position_tier, need)),
                }
            }
            tiers.sort_by_key(|(t, _)| *t);
            let mut shift_of_tier = Vec::with_capacity(tiers.len());
            let mut acc = 0.0;
            for (i, (t, size)) in tiers.iter().enumerate() {
                shift_of_tier.push((*t, acc, *size, if i == 0 { 0.0 } else { acc - distance }));
                acc += size;
                if i + 1 < tiers.len() {
                    acc += distance;
                }
            }
            *total = acc;
            for a in axes.iter_mut() {
                let c = a.common_mut();
                if side_of(c.position) != Some(side) {
                    continue;
                }
                c.computed.axis_tier_distance = distance;
                if let Some((_, shift, size, line_shift)) = shift_of_tier.iter().find(|(t, _, _, _)| *t == c.position_tier) {
                    c.computed.position_tier_min_shift = *shift;
                    c.computed.position_tier_size = *size;
                    c.computed.position_tier_line_shift = *line_shift;
                } else {
                    c.computed.position_tier_min_shift = 0.0;
                    c.computed.position_tier_size = 0.0;
                    c.computed.position_tier_line_shift = 0.0;
                }
            }
        }
        for a in axes.iter() {
            let c = a.common();
            if !c.is_axis_visible || !(a.is_xy_axis() || a.as_color_axis().is_some() || a.polar_axis_kind().is_some()) {
                continue;
            }
            let own = side_of(c.position);
            for (side, total) in sides.iter_mut().enumerate() {
                if Some(side) != own {
                    *total = total.max(pick(c.desired_margin(), side));
                }
            }
        }
        PlotterThickness::new(sides[0], sides[1], sides[2], sides[3])
    }
}

impl PlotModel {
    /// Gives the default x and y axes the smaller of their two scales, each keeping its middle
    /// (a Cartesian plot: a square in data units is a square on the screen; observed).
    fn equalize_scales(&mut self, pa: PlotterRect) {
        let (Some(xi), Some(yi)) = (self.computed.default_x_axis, self.computed.default_y_axis) else { return };
        let (sx, sy) = match (self.axes.get(xi), self.axes.get(yi)) {
            (Some(x), Some(y)) => (x.common().scale().abs(), y.common().scale().abs()),
            _ => return,
        };
        if !crate::foundation::is_positive(sx) || !crate::foundation::is_positive(sy) {
            return;
        }
        let s = sx.min(sy);
        for i in [xi, yi] {
            if let Some(a) = self.axes.get_mut(i) {
                let c = a.common_mut();
                if c.scale().abs() > s * (1.0 + 1e-12) {
                    let length = (c.computed.data_screen_max - c.computed.data_screen_min).abs();
                    let center = (c.actual_minimum() + c.actual_maximum()) * 0.5;
                    let half = length / s * 0.5;
                    c.set_actual_max_min(center - half, center + half);
                    a.update_transform(pa);
                    a.update_intervals(pa);
                }
            }
        }
    }
}
