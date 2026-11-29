//! `RectangleSeries` and `RectangleItem`: rectangles in data space coloured by value through a
//! colour axis (C# `RectangleSeries`, `RectangleItem`), as observed in the .NET library on
//! (`out_rectangle.txt`).

use std::any::Any;
use std::fmt;
use std::ops::{Deref, DerefMut};

use super::grid_common::{color_axis_of, color_axis_title, no_color_axis, value_tracker_text, overlaps, relative_label_size};
use crate::model::{ElementHit, HitTestArguments, PlotContext, TrackerHitResult};
use crate::rendering::RenderContext;
use crate::series::{AxisRangeSink, Series, SeriesCommon};
use crate::utilities::format_number;
use crate::{DataPoint, EdgeRenderingMode, HorizontalAlignment, PlotterColors, PlotterError, PlotterRect, ScreenPoint, VerticalAlignment};

/// The tracker format of a rectangle series (C# `RectangleSeries.DefaultTrackerFormatString`):
/// title, x axis title, x, y axis title, y, colour axis title (or "Value"), value.
pub const RECTANGLE_SERIES_DEFAULT_TRACKER_FORMAT_STRING: &str = "{0}\n{1}: {2}\n{3}: {4}\n{5}: {6}";

/// A rectangle in data space with a value (C# `RectangleItem`): two opposite corners in any
/// order and the value the colour axis maps to its colour.
///
/// ```
/// use codebrix_plotter::series::RectangleItem;
/// use codebrix_plotter::DataPoint;
/// let r = RectangleItem::new(3.0, 1.0, 4.0, 2.0, 7.0);
/// assert_eq!((r.a, r.b), (DataPoint::new(3.0, 4.0), DataPoint::new(1.0, 2.0)));
/// assert!(r.contains(DataPoint::new(2.0, 3.0)) && r.contains(DataPoint::new(1.0, 2.0)));
/// assert!(!RectangleItem::UNDEFINED.is_defined());
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RectangleItem {
    /// The first corner (C# `A`).
    pub a: DataPoint,
    /// The opposite corner (C# `B`).
    pub b: DataPoint,
    /// The value (C# `Value`).
    pub value: f64,
}

impl RectangleItem {
    /// The undefined item: every member NaN (C# `RectangleItem.Undefined`).
    pub const UNDEFINED: RectangleItem = RectangleItem { a: DataPoint { x: f64::NAN, y: f64::NAN }, b: DataPoint { x: f64::NAN, y: f64::NAN }, value: f64::NAN };

    /// An item from x1 / x2 and y1 / y2 (C# `new RectangleItem(x1, x2, y1, y2, value)`): corners
    /// (x1, y1) and (x2, y2).
    pub fn new(x1: f64, x2: f64, y1: f64, y2: f64, value: f64) -> RectangleItem {
        RectangleItem { a: DataPoint::new(x1, y1), b: DataPoint::new(x2, y2), value }
    }

    /// An item from two corners (C# `new RectangleItem(a, b, value)`).
    pub fn from_points(a: DataPoint, b: DataPoint, value: f64) -> RectangleItem {
        RectangleItem { a, b, value }
    }

    /// True when a point lies inside or on the rectangle (C# `Contains`).
    pub fn contains(&self, p: DataPoint) -> bool {
        p.x >= self.a.x.min(self.b.x) && p.x <= self.a.x.max(self.b.x) && p.y >= self.a.y.min(self.b.y) && p.y <= self.a.y.max(self.b.y)
    }

    /// True when no member is NaN (C# `IsDefined()`; observed: a NaN value makes the item
    /// undefined too).
    pub fn is_defined(&self) -> bool {
        !(self.a.x.is_nan() || self.a.y.is_nan() || self.b.x.is_nan() || self.b.y.is_nan() || self.value.is_nan())
    }

    fn corners_finite(&self) -> bool {
        self.a.x.is_finite() && self.a.y.is_finite() && self.b.x.is_finite() && self.b.y.is_finite()
    }
}

/// Rectangles in data space coloured by value (C# `RectangleSeries`).
///
/// ```
/// use codebrix_plotter::axes::{AxisPosition, LinearColorAxis};
/// use codebrix_plotter::series::{RectangleItem, RectangleSeries};
/// use codebrix_plotter::{PlotModel, PlotterPalettes};
/// let mut model = PlotModel::new();
/// model.axes.push(LinearColorAxis::new(AxisPosition::Right, PlotterPalettes::plasma(256)));
/// model.series.push(RectangleSeries::from_items([RectangleItem::new(0.0, 0.9, 0.0, 0.9, 1.0), RectangleItem::new(1.0, 1.9, 0.0, 0.9, 2.0)]));
/// model.update(true);
/// assert!(model.get_last_plot_error().is_none());
/// ```
///
/// DRAWING (observed): each item in order, a filled rectangle in its value's colour (no
/// outline; `Automatic` edge rendering becomes `PreferSharpness`), followed by its label when
/// `label_font_size` > 0 (the value in `label_format_string`, a .NET number format, centred, in
/// the series' text colour and font weight). A NaN value takes the colour axis' invalid colour.
/// Without a colour axis the series is not drawn and an error is reported. Selection does not
/// change the look (as observed).
///
/// DIFFERENCES FROM .NET (deliberate): `label_font_size` is a fraction of the rectangle's
/// height on screen, as documented (.NET uses it as a font size in units, so 0.3 draws
/// invisibly small text); items with a corner that is not finite, or that an axis cannot show
/// (<= 0 on a logarithmic axis), are left out (.NET draws them with NaN or clamped
/// coordinates); NaN values do not make `min_value` NaN; the tracker reports the topmost item
/// under the point (.NET's tracker never answered for this series) and the series is hit
/// inside its rectangles.
#[derive(Clone)]
pub struct RectangleSeries {
    /// The members every series has (the series dereferences to them).
    pub series: SeriesCommon,
    /// The rectangles (C# `Items`; C#'s `ItemsSource` + `Mapping` are replaced by filling this).
    pub items: Vec<RectangleItem>,
    /// The key of the colour axis; empty for the model's first colour axis (C# `ColorAxisKey`).
    pub color_axis_key: String,
    /// The .NET number format of the labels (C# `LabelFormatString`, "0.00").
    pub label_format_string: String,
    /// The labels' font size as a fraction of the rectangle's height on screen; 0 for none (C#
    /// `LabelFontSize`, 0).
    pub label_font_size: f64,
    /// True to let the tracker report the point under the mouse instead of the rectangle's
    /// centre (C# `CanTrackerInterpolatePoints`, false).
    pub can_tracker_interpolate_points: bool,
    /// What the series computed (read it through the getters).
    pub computed: RectangleSeriesComputed,
}

/// What a rectangle series computes: its value range and its colour axis.
#[derive(Clone, Debug, Default)]
pub struct RectangleSeriesComputed {
    pub(crate) min_value: f64,
    pub(crate) max_value: f64,
    pub(crate) color_axis: Option<usize>,
}

impl Default for RectangleSeries {
    fn default() -> RectangleSeries {
        RectangleSeries {
            series: SeriesCommon { tracker_format_string: RECTANGLE_SERIES_DEFAULT_TRACKER_FORMAT_STRING.into(), ..SeriesCommon::default() },
            items: Vec::new(),
            color_axis_key: String::new(),
            label_format_string: "0.00".into(),
            label_font_size: 0.0,
            can_tracker_interpolate_points: false,
            computed: RectangleSeriesComputed { min_value: f64::NAN, max_value: f64::NAN, color_axis: None },
        }
    }
}

impl fmt::Debug for RectangleSeries {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("RectangleSeries").field("series", &self.series).field("items", &self.items.len()).field("color_axis_key", &self.color_axis_key).finish_non_exhaustive()
    }
}

impl Deref for RectangleSeries {
    type Target = SeriesCommon;
    fn deref(&self) -> &SeriesCommon {
        &self.series
    }
}

impl DerefMut for RectangleSeries {
    fn deref_mut(&mut self) -> &mut SeriesCommon {
        &mut self.series
    }
}

impl RectangleSeries {
    /// A rectangle series of items, everything else default.
    pub fn from_items(items: impl IntoIterator<Item = RectangleItem>) -> RectangleSeries {
        RectangleSeries { items: items.into_iter().collect(), ..Default::default() }
    }

    /// The smallest finite value of the items (C# `MinValue`), after `update`.
    pub fn min_value(&self) -> f64 {
        self.computed.min_value
    }

    /// The largest finite value of the items (C# `MaxValue`), after `update`.
    pub fn max_value(&self) -> f64 {
        self.computed.max_value
    }

    /// The colour axis used at the last render (index into `model.axes`) (C# `ColorAxis`).
    pub fn color_axis_index(&self) -> Option<usize> {
        self.computed.color_axis
    }
}

impl Series for RectangleSeries {
    fn common(&self) -> &SeriesCommon {
        &self.series
    }
    fn common_mut(&mut self) -> &mut SeriesCommon {
        &mut self.series
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }

    fn update_max_min(&mut self) {
        let corners: Vec<DataPoint> = self.items.iter().filter(|r| r.corners_finite()).flat_map(|r| [r.a, r.b]).collect();
        self.series.set_data_extent_from_points(corners.iter());
        let (mut lo, mut hi) = (f64::NAN, f64::NAN);
        for v in self.items.iter().map(|r| r.value).filter(|v| v.is_finite()) {
            lo = if lo.is_nan() { v } else { lo.min(v) };
            hi = if hi.is_nan() { v } else { hi.max(v) };
        }
        self.computed.min_value = lo;
        self.computed.max_value = hi;
    }

    /// The corners into the x and y axes (each axis keeps the values it can show) and the value
    /// range into the colour axis.
    fn update_axis_max_min(&self, sink: &mut AxisRangeSink<'_>) {
        let c = &self.series;
        for r in self.items.iter().filter(|r| r.corners_finite()) {
            for p in [r.a, r.b] {
                sink.include(c.x_axis_index(), p.x);
                sink.include(c.y_axis_index(), p.y);
            }
        }
        if let Ok(Some(ci)) = crate::axes::find_color_axis(sink.axes(), &self.color_axis_key) {
            sink.include_range(Some(ci), self.computed.min_value, self.computed.max_value);
        }
    }

    fn render(&mut self, rc: &mut dyn RenderContext, ctx: &PlotContext<'_>) -> Result<(), PlotterError> {
        let (Some(x), Some(y)) = (ctx.axis(self.series.x_axis_index()), ctx.axis(self.series.y_axis_index())) else {
            return Err(PlotterError::new("a rectangle series was rendered without its axes; call model.update(true) after changing the model"));
        };
        let (ci, _, color) = color_axis_of(ctx, &self.color_axis_key)?.ok_or_else(|| no_color_axis("rectangle series"))?;
        self.computed.color_axis = Some(ci);
        let mode = self.series.element.edge_rendering_mode.get_actual(EdgeRenderingMode::PreferSharpness);
        let d = &ctx.defaults;
        let e = &self.series.element;
        let mut error = None;
        // Bounded work: a rectangle outside the clip is not drawn and its label not formatted.
        let clip = ctx.clipping_rect(self.series.x_axis_index(), self.series.y_axis_index());
        for r in &self.items {
            if !(r.corners_finite() && x.is_valid_value(r.a.x) && x.is_valid_value(r.b.x) && y.is_valid_value(r.a.y) && y.is_valid_value(r.b.y)) {
                continue;
            }
            let (p, q) = (x.transform_xy(r.a.x, r.a.y, y), x.transform_xy(r.b.x, r.b.y, y));
            let rect = PlotterRect::create(p.x, p.y, q.x, q.y);
            if clip.is_some_and(|c| !overlaps(&c, &rect)) {
                continue;
            }
            rc.draw_rectangle(rect, color.get_color(r.value), PlotterColors::UNDEFINED, 0.0, mode);
            if self.label_font_size > 0.0 {
                let text = match format_number(r.value, &self.label_format_string) {
                    Ok(t) => t,
                    Err(err) => {
                        error.get_or_insert(err);
                        format_number(r.value, "").unwrap_or_default()
                    }
                };
                rc.draw_text(rect.center(), &text, e.actual_text_color(d), e.actual_font(d), relative_label_size(self.label_font_size, rect.height, clip), e.font_weight, 0.0, HorizontalAlignment::Center, VerticalAlignment::Middle, None);
            }
        }
        match error {
            Some(e) => Err(PlotterError::new(format!("rectangle series label_format_string: {}", e.message()))),
            None => Ok(()),
        }
    }

    /// The topmost (last) item whose rectangle holds the point: its centre, or with
    /// `interpolate` and `can_tracker_interpolate_points` the point itself; `None` elsewhere.
    fn get_nearest_point(&self, ctx: &PlotContext<'_>, point: ScreenPoint, interpolate: bool) -> Option<TrackerHitResult> {
        let c = &self.series;
        let (xi, yi) = (c.x_axis_index(), c.y_axis_index());
        let (x, y) = (ctx.axis(xi)?, ctx.axis(yi)?);
        let dp = x.inverse_transform_xy(point.x, point.y, y);
        // Only an item that is drawn answers (the render's own condition).
        let drawn = |r: &RectangleItem| r.corners_finite() && x.is_valid_value(r.a.x) && x.is_valid_value(r.b.x) && y.is_valid_value(r.a.y) && y.is_valid_value(r.b.y);
        let (index, r) = self.items.iter().enumerate().rev().find(|(_, r)| drawn(r) && r.contains(dp))?;
        let (dp, position) = if interpolate && self.can_tracker_interpolate_points {
            (dp, point)
        } else {
            let centre = DataPoint::new((r.a.x + r.b.x) * 0.5, (r.a.y + r.b.y) * 0.5);
            (centre, x.transform_xy(centre.x, centre.y, y))
        };
        let color_axis = crate::axes::find_color_axis(ctx.axes, &self.color_axis_key).ok().flatten().and_then(|i| ctx.axis(Some(i)));
        let text = value_tracker_text(c, x, y, color_axis_title(color_axis), dp, r.value, &[]);
        Some(TrackerHitResult { series: None, data_point: dp, item: Some(index), index: index as f64, position, text, line_extents: PlotterRect::default(), x_axis: xi, y_axis: yi })
    }

    /// A point inside a rectangle hits the series (the topmost item), at the point itself.
    fn hit_test(&self, ctx: &PlotContext<'_>, args: &HitTestArguments) -> Option<ElementHit> {
        let hit = self.get_nearest_point(ctx, args.point, false)?;
        Some(ElementHit { nearest_hit_point: args.point, item: hit.item, index: hit.index })
    }
}
