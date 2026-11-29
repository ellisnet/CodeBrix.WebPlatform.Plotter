//! The model's interaction helpers (C# `ResetAllAxes`, `PanAllAxes`, `ZoomAllAxes`,
//! `GetAxesFromPoint`, `GetSeriesFromPoint`, `Model.HitTest`): what the controller calls.

use super::{ElementRef, HitTestArguments, HitTestResult, PlotModel};
use crate::ScreenPoint;

impl PlotModel {
    /// Returns every axis to its own range (C# `ResetAllAxes()`).
    pub fn reset_all_axes(&mut self) {
        for a in self.axes.iter_mut() {
            a.reset();
        }
    }

    /// Pans every horizontal axis by `dx` and every vertical one by `dy` screen units (C#
    /// `PanAllAxes(dx, dy)`).
    pub fn pan_all_axes(&mut self, dx: f64, dy: f64) {
        for a in self.axes.iter_mut() {
            if a.common().is_horizontal() {
                a.pan(dx);
            } else if a.common().is_vertical() || a.polar_axis_kind().is_some() {
                // A polar axis (position None / All) pans with `dy`, as observed in .NET.
                a.pan(dy);
            }
        }
    }

    /// Zooms every axis by a factor about its middle (C# `ZoomAllAxes(factor)`; above 1 zooms
    /// in).
    pub fn zoom_all_axes(&mut self, factor: f64) {
        for a in self.axes.iter_mut() {
            a.zoom_at_center(factor);
        }
    }

    /// The horizontal and the vertical XY axis under a screen point, after layout (C#
    /// `GetAxesFromPoint(pt, out xaxis, out yaxis)`), as indices into `axes` (observed rules):
    ///
    /// - INSIDE the plot area, for each orientation the axis whose screen range (its start /
    ///   end positions) covers the point's coordinate along it - the lowest tier first, then the
    ///   first in collection order;
    /// - OUTSIDE it, an axis is found only for the side the point is on: the axis on that side
    ///   whose tier band (between the plot area and the next tier) holds the point across and
    ///   whose screen range covers it along (a point left of the plot area finds a vertical axis
    ///   on the left, no horizontal one);
    /// - nowhere else: `None` (there is no fall-back to the default axes);
    /// - in a polar plot (the default x axis a magnitude axis): the default magnitude and angle
    ///   axes wherever the point is (observed).
    pub fn get_axes_from_point(&self, point: ScreenPoint) -> (Option<usize>, Option<usize>) {
        if let Some(axes) = self.polar_axes_from_point() {
            return axes;
        }
        let pa = self.computed.plot_area;
        let inside_x = point.x >= pa.left && point.x <= pa.right();
        let inside_y = point.y >= pa.top && point.y <= pa.bottom();
        let mut x: Option<(i32, usize)> = None;
        let mut y: Option<(i32, usize)> = None;
        let better = |best: Option<(i32, usize)>, tier: i32| best.is_none_or(|(t, _)| tier < t);
        for (i, a) in self.axes.iter().enumerate() {
            let c = a.common();
            if !a.is_xy_axis() {
                continue;
            }
            let (smin, smax) = (c.screen_min(), c.screen_max());
            let tier = c.position_tier;
            let shift = c.computed.position_tier_min_shift;
            let size = c.computed.position_tier_size;
            if c.is_horizontal() {
                let along = point.x >= smin.x.min(smax.x) && point.x <= smin.x.max(smax.x);
                let across = if inside_y {
                    true
                } else if c.position == crate::axes::AxisPosition::Top {
                    let edge = pa.top - shift;
                    point.y < pa.top && point.y <= edge && point.y >= edge - size
                } else {
                    let edge = pa.bottom() + shift;
                    point.y > pa.bottom() && point.y >= edge && point.y <= edge + size
                };
                if along && across && better(x, tier) {
                    x = Some((tier, i));
                }
            } else if c.is_vertical() {
                let along = point.y >= smin.y.min(smax.y) && point.y <= smin.y.max(smax.y);
                let across = if inside_x {
                    true
                } else if c.position == crate::axes::AxisPosition::Left {
                    let edge = pa.left - shift;
                    point.x < pa.left && point.x <= edge && point.x >= edge - size
                } else {
                    let edge = pa.right() + shift;
                    point.x > pa.right() && point.x >= edge && point.x <= edge + size
                };
                if along && across && better(y, tier) {
                    y = Some((tier, i));
                }
            }
        }
        (x.map(|(_, i)| i), y.map(|(_, i)| i))
    }

    /// The visible series nearest a screen point within `limit` screen units (C#
    /// `GetSeriesFromPoint(point, limit = 100)`), by the series' own `get_nearest_point`
    /// (interpolated; a series that has no point between its data points - a scatter series, a
    /// line with `can_tracker_interpolate_points` false - by its nearest data point). `None` when
    /// none is near.
    pub fn get_series_from_point(&self, point: ScreenPoint, limit: f64) -> Option<usize> {
        let ctx = self.context();
        let mut best: Option<(usize, f64)> = None;
        for (i, s) in self.series.iter().enumerate() {
            if !s.common().is_visible {
                continue;
            }
            if let Some(hit) = s.get_nearest_point(&ctx, point, true).or_else(|| s.get_nearest_point(&ctx, point, false)) {
                let d = hit.position.distance_to(point);
                if d < limit && best.is_none_or(|(_, bd)| d < bd) {
                    best = Some((i, d));
                }
            }
        }
        best.map(|(i, _)| i)
    }

    /// Every element hit at a point, topmost first (C# `Model.HitTest`): the reverse of the
    /// drawing order - legends (last first), annotations of the AboveSeries layer, axes of the
    /// AboveSeries layer, the visible series, annotations of the BelowSeries layer, axes of the
    /// BelowSeries layer, annotations of the BelowAxes layer; within each, the last element of
    /// the collection first. Valid after a render (elements answer from what they drew last).
    /// Observed .NET: annotations then series answer, axes and legends never (here a legend
    /// answers its items - see [`crate::legends::Legend`]).
    pub fn hit_test(&self, args: &HitTestArguments) -> Vec<HitTestResult> {
        use crate::annotations::AnnotationLayer;
        use crate::axes::AxisLayer;
        let ctx = self.context();
        let mut out = Vec::new();
        if self.is_legend_visible {
            for (i, l) in self.legends.iter().enumerate().rev() {
                if l.common().is_legend_visible {
                    if let Some(h) = l.hit_test(&ctx, args) {
                        out.push(HitTestResult::new(ElementRef::Legend(i), h));
                    }
                }
            }
        }
        let annotations = |layer: AnnotationLayer, out: &mut Vec<HitTestResult>| {
            for (i, a) in self.annotations.iter().enumerate().rev() {
                if a.common().layer == layer {
                    if let Some(h) = a.hit_test(&ctx, args) {
                        out.push(HitTestResult::new(ElementRef::Annotation(i), h));
                    }
                }
            }
        };
        let axes = |layer: AxisLayer, out: &mut Vec<HitTestResult>| {
            for (i, a) in self.axes.iter().enumerate().rev() {
                if a.common().layer == layer {
                    if let Some(h) = a.hit_test(&ctx, args) {
                        out.push(HitTestResult::new(ElementRef::Axis(i), h));
                    }
                }
            }
        };
        annotations(AnnotationLayer::AboveSeries, &mut out);
        axes(AxisLayer::AboveSeries, &mut out);
        for (i, s) in self.series.iter().enumerate().rev() {
            if s.common().is_visible {
                if let Some(h) = s.hit_test(&ctx, args) {
                    out.push(HitTestResult::new(ElementRef::Series(i), h));
                }
            }
        }
        annotations(AnnotationLayer::BelowSeries, &mut out);
        axes(AxisLayer::BelowSeries, &mut out);
        annotations(AnnotationLayer::BelowAxes, &mut out);
        out
    }

    /// The topmost element hit at a point (the first of [`hit_test`](Self::hit_test)).
    pub fn hit_test_first(&self, args: &HitTestArguments) -> Option<HitTestResult> {
        self.hit_test(args).into_iter().next()
    }

    /// Clears the selection of every axis, series, annotation and legend.
    pub fn clear_selection(&mut self) {
        for a in self.axes.iter_mut() {
            a.common_mut().element.clear_selection();
        }
        for s in self.series.iter_mut() {
            s.common_mut().element.clear_selection();
        }
        for a in self.annotations.iter_mut() {
            a.common_mut().element.clear_selection();
        }
        for l in self.legends.iter_mut() {
            l.common_mut().element.clear_selection();
        }
    }

    /// The shared members of the element a hit refers to (to read or change its selection:
    /// `model.element_mut(hit.element).map(|e| e.select())`).
    pub fn element_mut(&mut self, element: ElementRef) -> Option<&mut crate::model::PlotElementCommon> {
        Some(match element {
            ElementRef::Axis(i) => &mut self.axes.get_mut(i)?.common_mut().element,
            ElementRef::Series(i) => &mut self.series.get_mut(i)?.common_mut().element,
            ElementRef::Annotation(i) => &mut self.annotations.get_mut(i)?.common_mut().element,
            ElementRef::Legend(i) => &mut self.legends.get_mut(i)?.common_mut().element,
        })
    }

    /// The shared members of the element a hit refers to.
    pub fn element(&self, element: ElementRef) -> Option<&crate::model::PlotElementCommon> {
        Some(match element {
            ElementRef::Axis(i) => &self.axes.get(i)?.common().element,
            ElementRef::Series(i) => &self.series.get(i)?.common().element,
            ElementRef::Annotation(i) => &self.annotations.get(i)?.common().element,
            ElementRef::Legend(i) => &self.legends.get(i)?.common().element,
        })
    }
}
