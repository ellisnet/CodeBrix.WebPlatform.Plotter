//! The `Series` trait, the shared `SeriesCommon` members, and the two helpers the model hands a
//! series during `update`: the `AxisRangeSink` and the `DefaultValueCycle`.

use std::any::Any;
use std::ops::{Deref, DerefMut};

use crate::axes::Axis;
use crate::model::{ElementCollection, ElementDowncast, ElementHit, HitTestArguments, IntoElement, PlotContext, PlotElementCommon, TrackerHitResult};
use crate::rendering::RenderContext;
use crate::{LineStyle, PlotterColor, PlotterColors, PlotterError, PlotterRect, ScreenPoint};

/// The tracker format of XY series (C# `XYAxisSeries.DefaultTrackerFormatString`): series
/// title, x axis title, x value, y axis title, y value.
pub const DEFAULT_TRACKER_FORMAT_STRING: &str = "{0}\n{1}: {2}\n{3}: {4}";

/// The members every series has (C# `Series` and `XYAxisSeries`), as public fields with the C#
/// defaults. Each series type holds one as its `series` field and dereferences to it
/// (`line.title = "sin".into()`), and it dereferences in turn to the [`PlotElementCommon`]
/// members.
///
/// The XY members (`x_axis_key`, `y_axis_key`, the resolved axes, the data extent) are here for
/// every series, so that one level of nesting builds any series; a series that is not an XY
/// series (a pie) answers false to [`Series::is_xy_series`] and the model ignores them.
#[derive(Clone, Debug)]
pub struct SeriesCommon {
    /// The title shown in the legend (C# `Title`).
    pub title: String,
    /// False to hide the series (C# `IsVisible`, true).
    pub is_visible: bool,
    /// False to leave the series out of the legend (C# `RenderInLegend`, true).
    pub render_in_legend: bool,
    /// The key of the legend the series belongs to; empty for the first legend (C#
    /// `LegendKey`).
    pub legend_key: String,
    /// The group name shown in the legend (C# `SeriesGroupName`).
    pub series_group_name: String,
    /// The key of the tracker that shows this series (C# `TrackerKey`).
    pub tracker_key: String,
    /// The composite format of the tracker text (C# `TrackerFormatString`; XY series:
    /// `"{0}\n{1}: {2}\n{3}: {4}"`).
    pub tracker_format_string: String,
    /// The background of the series' clipping area; Undefined for none (C# `Background`).
    pub background: PlotterColor,
    /// The key of the x axis; empty for the model's default x axis (C# `XAxisKey`).
    pub x_axis_key: String,
    /// The key of the y axis; empty for the model's default y axis (C# `YAxisKey`).
    pub y_axis_key: String,
    /// The members every element has.
    pub element: PlotElementCommon,
    /// What the model computed (read it through the getters).
    pub computed: SeriesComputed,
}

/// What the model and the series compute in `update` (read through [`SeriesCommon`]'s
/// getters).
#[derive(Clone, Debug)]
pub struct SeriesComputed {
    pub(crate) x_axis: Option<usize>,
    pub(crate) y_axis: Option<usize>,
    pub(crate) min_x: f64,
    pub(crate) max_x: f64,
    pub(crate) min_y: f64,
    pub(crate) max_y: f64,
    /// The identity the plot animations give the series (`crate::animation`; 0 until they see it).
    pub(crate) animation_id: u64,
}

impl Default for SeriesComputed {
    fn default() -> SeriesComputed {
        SeriesComputed { x_axis: None, y_axis: None, min_x: f64::NAN, max_x: f64::NAN, min_y: f64::NAN, max_y: f64::NAN, animation_id: 0 }
    }
}

impl Default for SeriesCommon {
    fn default() -> SeriesCommon {
        SeriesCommon {
            title: String::new(),
            is_visible: true,
            render_in_legend: true,
            legend_key: String::new(),
            series_group_name: String::new(),
            tracker_key: String::new(),
            tracker_format_string: DEFAULT_TRACKER_FORMAT_STRING.to_string(),
            background: PlotterColors::UNDEFINED,
            x_axis_key: String::new(),
            y_axis_key: String::new(),
            element: PlotElementCommon::default(),
            computed: SeriesComputed::default(),
        }
    }
}

impl Deref for SeriesCommon {
    type Target = PlotElementCommon;
    fn deref(&self) -> &PlotElementCommon {
        &self.element
    }
}

impl DerefMut for SeriesCommon {
    fn deref_mut(&mut self) -> &mut PlotElementCommon {
        &mut self.element
    }
}

impl SeriesCommon {
    /// The resolved x axis (index into `model.axes`), after `update` (C# `XAxis`).
    pub fn x_axis_index(&self) -> Option<usize> {
        self.computed.x_axis
    }

    /// The resolved y axis (index into `model.axes`), after `update` (C# `YAxis`).
    pub fn y_axis_index(&self) -> Option<usize> {
        self.computed.y_axis
    }

    /// The smallest x of the data, NaN for none (C# `MinX`).
    pub fn min_x(&self) -> f64 {
        self.computed.min_x
    }

    /// The largest x of the data (C# `MaxX`).
    pub fn max_x(&self) -> f64 {
        self.computed.max_x
    }

    /// The smallest y of the data (C# `MinY`).
    pub fn min_y(&self) -> f64 {
        self.computed.min_y
    }

    /// The largest y of the data (C# `MaxY`).
    pub fn max_y(&self) -> f64 {
        self.computed.max_y
    }

    /// Sets the data extent (what a series' `update_max_min` computes; NaN for no data).
    pub fn set_data_extent(&mut self, min_x: f64, max_x: f64, min_y: f64, max_y: f64) {
        self.computed.min_x = min_x;
        self.computed.max_x = max_x;
        self.computed.min_y = min_y;
        self.computed.max_y = max_y;
    }

    /// Sets the data extent from points: the defined ones only (a point with a NaN coordinate or
    /// one the axis rejects counts as a break, not as data).
    pub fn set_data_extent_from_points<'a>(&mut self, points: impl IntoIterator<Item = &'a crate::DataPoint>) {
        self.set_data_extent_from_xy(points.into_iter().map(|p| (p.x, p.y)));
    }

    /// Sets the data extent from (x, y) pairs, as
    /// [`set_data_extent_from_points`](Self::set_data_extent_from_points) (for items that are not
    /// `DataPoint`s: no list of points is made).
    pub fn set_data_extent_from_xy(&mut self, points: impl IntoIterator<Item = (f64, f64)>) {
        let (mut min_x, mut max_x, mut min_y, mut max_y) = (f64::NAN, f64::NAN, f64::NAN, f64::NAN);
        for (x, y) in points {
            if !x.is_finite() || !y.is_finite() {
                continue;
            }
            min_x = if min_x.is_nan() { x } else { min_x.min(x) };
            max_x = if max_x.is_nan() { x } else { max_x.max(x) };
            min_y = if min_y.is_nan() { y } else { min_y.min(y) };
            max_y = if max_y.is_nan() { y } else { max_y.max(y) };
        }
        self.set_data_extent(min_x, max_x, min_y, max_y);
    }

    pub(crate) fn set_axes(&mut self, x: Option<usize>, y: Option<usize>) {
        self.computed.x_axis = x;
        self.computed.y_axis = y;
    }
}

/// Where a series puts its data range during `update(true)`: the model hands one to
/// [`Series::update_axis_max_min`], borrowing the axes mutably while the series is borrowed
/// immutably (the four collections are separate fields of the model, so this needs no shared
/// ownership). It is THE contract by which a series widens its axes (C#: the series calls
/// `Include` on its axes).
pub struct AxisRangeSink<'a> {
    axes: &'a mut ElementCollection<dyn Axis>,
}

impl<'a> AxisRangeSink<'a> {
    pub(crate) fn new(axes: &'a mut ElementCollection<dyn Axis>) -> AxisRangeSink<'a> {
        AxisRangeSink { axes }
    }

    /// Includes a value in an axis' data range (through the axis' own
    /// [`include`](Axis::include), which ignores values it cannot show). Nothing for `None`.
    pub fn include(&mut self, axis: Option<usize>, value: f64) {
        if let Some(a) = axis.and_then(|i| self.axes.get_mut(i)) {
            a.include(value);
        }
    }

    /// Includes the points that BOTH axes can show (C#: a point a logarithmic axis cannot show -
    /// x or y <= 0 - is not data, so it widens neither axis; observed: a log axis over x = -5, 0,
    /// 1, 100 shows 1..100). A series whose axes may reject values (a logarithmic axis, a
    /// filter) includes its points through this rather than its data extent.
    pub fn include_points<'p>(&mut self, x_axis: Option<usize>, y_axis: Option<usize>, points: impl IntoIterator<Item = &'p crate::DataPoint>) {
        self.include_xy(x_axis, y_axis, points.into_iter().map(|p| (p.x, p.y)));
    }

    /// [`include_points`](Self::include_points) for (x, y) pairs (a series whose items are not
    /// `DataPoint`s: scatter points, for example).
    pub fn include_xy(&mut self, x_axis: Option<usize>, y_axis: Option<usize>, points: impl IntoIterator<Item = (f64, f64)>) {
        let (Some(xi), Some(yi)) = (x_axis, y_axis) else { return };
        let (mut min_x, mut max_x, mut min_y, mut max_y) = (f64::NAN, f64::NAN, f64::NAN, f64::NAN);
        {
            let (Some(xa), Some(ya)) = (self.axes.get(xi), self.axes.get(yi)) else { return };
            // The axes' is_valid_value, without two virtual calls a point on linear axes.
            let projector = super::point_projector::PointProjector::new(xa, ya);
            if let Some(((x0, x1), (y0, y1))) = projector.plain_filter_ranges() {
                // Linear axes without a filter function: a valid value is finite, so f64::min / max
                // (NaN and a number give the number) is the same as the general loop below.
                for (x, y) in points {
                    if x.is_finite() && x > x0 && x < x1 && y.is_finite() && y > y0 && y < y1 {
                        min_x = min_x.min(x);
                        max_x = max_x.max(x);
                        min_y = min_y.min(y);
                        max_y = max_y.max(y);
                    }
                }
            } else {
                for (x, y) in points {
                    if projector.is_valid(x, y) {
                        min_x = if min_x.is_nan() { x } else { min_x.min(x) };
                        max_x = if max_x.is_nan() { x } else { max_x.max(x) };
                        min_y = if min_y.is_nan() { y } else { min_y.min(y) };
                        max_y = if max_y.is_nan() { y } else { max_y.max(y) };
                    }
                }
            }
        }
        self.include_range(x_axis, min_x, max_x);
        self.include_range(y_axis, min_y, max_y);
    }

    /// Includes the smallest and largest of the values the axis accepts (C#: a value a filter or
    /// a logarithmic axis rejects widens nothing). Nothing for `None` or no accepted value.
    pub fn include_values(&mut self, axis: Option<usize>, values: impl IntoIterator<Item = f64>) {
        let Some(a) = axis.and_then(|i| self.axes.get(i)) else { return };
        let (mut lo, mut hi) = (f64::NAN, f64::NAN);
        for v in values {
            if a.is_valid_value(v) {
                lo = if lo.is_nan() { v } else { lo.min(v) };
                hi = if hi.is_nan() { v } else { hi.max(v) };
            }
        }
        self.include_range(axis, lo, hi);
    }

    /// Includes both ends of a range (NaN ends are ignored).
    pub fn include_range(&mut self, axis: Option<usize>, minimum: f64, maximum: f64) {
        self.include(axis, minimum);
        self.include(axis, maximum);
    }

    /// An axis, to read (for a series whose range depends on its axes, e.g. a bar series'
    /// base value on a logarithmic axis).
    pub fn axis(&self, axis: Option<usize>) -> Option<&dyn Axis> {
        axis.and_then(|i| self.axes.get(i))
    }

    /// All the model's axes, to read (for a series that finds an axis by key of its own, e.g. a
    /// scatter series' colour axis through [`crate::axes::find_color_axis`]).
    pub fn axes(&self) -> &ElementCollection<dyn Axis> {
        self.axes
    }
}

/// The model's default colour cycle as a series takes from it in `update` (C#
/// `PlotModel.GetDefaultColor()` / `GetDefaultLineStyle()`): each automatic colour is the next of
/// the model's `default_colors`; each time the colours run out, the automatic line style moves on
/// to the next of [`LineStyle::DEFAULT_CYCLE`] (observed: series 12 to 22 of eleven colours are
/// dashed).
pub struct DefaultValueCycle<'a> {
    colors: &'a [PlotterColor],
    index: usize,
}

impl<'a> DefaultValueCycle<'a> {
    pub(crate) fn new(colors: &'a [PlotterColor]) -> DefaultValueCycle<'a> {
        DefaultValueCycle { colors, index: 0 }
    }

    /// The next colour of the cycle (black when the model has no default colours).
    pub fn next_color(&mut self) -> PlotterColor {
        let c = if self.colors.is_empty() { PlotterColors::BLACK } else { self.colors[self.index % self.colors.len()] };
        self.index += 1;
        c
    }

    /// The line style that goes with the colour taken last (C# `GetDefaultLineStyle()`).
    pub fn current_line_style(&self) -> LineStyle {
        let n = self.colors.len().max(1);
        let taken = self.index.saturating_sub(1);
        LineStyle::DEFAULT_CYCLE[(taken / n) % LineStyle::DEFAULT_CYCLE.len()]
    }

    /// How many colours were taken.
    pub fn taken(&self) -> usize {
        self.index
    }
}

/// A series (C# abstract class `Series` / `XYAxisSeries`). Implement it for a series of your own:
/// hold a [`SeriesCommon`], return it from `common` / `common_mut`, return `self` from `as_any` /
/// `as_any_mut`, and implement [`render`](Self::render); override the update steps for data of
/// your own.
///
/// THE UPDATE CONTRACT (the model calls these in this order):
/// 1. `update(true)` only: [`update_data`](Self::update_data) - read the application's data
///    into the form the series draws (C# `UpdateData`).
/// 2. the model resolves `x_axis_key` / `y_axis_key` to axis indices (an XY series).
/// 3. `update(true)` only: [`update_max_min`](Self::update_max_min) - compute the series' own
///    data extent into `common_mut().set_data_extent(..)` (C# `UpdateMaxMin`).
/// 4. `update(true)` only, visible series with resolved axes:
///    [`update_axis_max_min`](Self::update_axis_max_min) - include that extent into the axes
///    through the [`AxisRangeSink`] (C# `UpdateAxisMaxMin`).
/// 5. every `update`: [`set_default_values`](Self::set_default_values) - take automatic colours
///    and styles from the [`DefaultValueCycle`] (C# `SetDefaultValues`).
///
/// Then at render, visible series with resolved axes: the model pushes
/// [`clipping_rect`](Self::clipping_rect), calls [`render`](Self::render), pops the clip.
pub trait Series {
    /// The shared members.
    fn common(&self) -> &SeriesCommon;
    /// The shared members, mutable.
    fn common_mut(&mut self) -> &mut SeriesCommon;
    /// The series as `Any`, for typed access (`model.series.get_as::<LineSeries>(0)`).
    fn as_any(&self) -> &dyn Any;
    /// The series as `Any`, mutable.
    fn as_any_mut(&mut self) -> &mut dyn Any;

    /// True for a series on an x and a y axis (C# `XYAxisSeries`); false for one that needs no
    /// axes (a pie). The model resolves axes only for XY series and creates default axes only
    /// when an XY series needs them.
    fn is_xy_series(&self) -> bool {
        true
    }

    /// Step 1 of the update contract (C# `UpdateData`); nothing by default.
    fn update_data(&mut self) {}

    /// Step 3 of the update contract (C# `UpdateMaxMin`); nothing by default.
    fn update_max_min(&mut self) {}

    /// Step 4 of the update contract (C# `UpdateAxisMaxMin`): by default the series' data extent
    /// into its x and y axes.
    fn update_axis_max_min(&self, sink: &mut AxisRangeSink<'_>) {
        let c = self.common();
        sink.include_range(c.computed.x_axis, c.computed.min_x, c.computed.max_x);
        sink.include_range(c.computed.y_axis, c.computed.min_y, c.computed.max_y);
    }

    /// Step 5 of the update contract (C# `SetDefaultValues`); nothing by default.
    fn set_default_values(&mut self, _cycle: &mut DefaultValueCycle<'_>) {}

    /// True when the series takes automatic values from the cycle (the model skips invisible
    /// series when `assign_colors_to_invisible_series` is off); true by default.
    fn uses_default_values(&self) -> bool {
        true
    }

    /// The rectangle the series is clipped to while it renders (C# `GetClippingRect`): by default
    /// the rectangle between its x and y axes' screen ranges; `None` for no clip.
    fn clipping_rect(&self, ctx: &PlotContext<'_>) -> Option<PlotterRect> {
        let c = self.common();
        ctx.clipping_rect(c.computed.x_axis, c.computed.y_axis)
    }

    /// Draws the series (C# `Render(rc)`). Called only for a visible series whose axes the model
    /// resolved, inside its clip. A series keeps buffers of its own between frames so that
    /// drawing allocates nothing per point; an error is reported through the model's last plot
    /// error and the other elements are still drawn.
    fn render(&mut self, rc: &mut dyn RenderContext, ctx: &PlotContext<'_>) -> Result<(), PlotterError>;

    /// Draws the series' legend symbol in a box (C# `RenderLegend(rc, legendBox)`), called by a
    /// legend. Nothing by default.
    fn render_legend(&self, _rc: &mut dyn RenderContext, _legend_box: PlotterRect, _ctx: &PlotContext<'_>) {}

    /// The data point nearest a screen point (C# `GetNearestPoint(point, interpolate)`): with
    /// `interpolate` the nearest point ON the series' line, else the nearest data point; `None`
    /// when there is none. Every series of the library implements it; it fills the result's data point, position, item, index, axes, line extents and
    /// text (the tracker format string through [`crate::utilities::format_composite`]).
    fn get_nearest_point(&self, _ctx: &PlotContext<'_>, _point: ScreenPoint, _interpolate: bool) -> Option<TrackerHitResult> {
        None
    }

    /// Hit-tests the series (C# `Element.HitTest`). SEAM: the hit-testing phase implements it;
    /// for most series it is the nearest point within `args.tolerance`.
    fn hit_test(&self, ctx: &PlotContext<'_>, args: &HitTestArguments) -> Option<ElementHit> {
        let hit = self.get_nearest_point(ctx, args.point, false)?;
        if hit.position.distance_to(args.point) <= args.tolerance {
            Some(ElementHit { nearest_hit_point: hit.position, item: hit.item, index: hit.index })
        } else {
            None
        }
    }

    /// For a series laid out on the categories of a [`CategoryAxis`](crate::axes::CategoryAxis)
    /// as its y axis (the bar family, C# `IBarSeries`): its side of the bar layout and stacking
    /// manager. `None` by default. The model's bar layout step (between `update_max_min` and
    /// `update_axis_max_min`) reads every participant, lays out and stacks them per category axis
    /// and writes each one's [`BarLayout`](super::BarLayout) back.
    fn as_bar_layout_participant(&self) -> Option<&dyn super::BarLayoutParticipant> {
        None
    }

    /// The bar layout participation, mutable (the model writes the layout through it).
    fn as_bar_layout_participant_mut(&mut self) -> Option<&mut dyn super::BarLayoutParticipant> {
        None
    }

    /// THE ANIMATION HOOK (no C# counterpart, [`crate::animation`]): what the series
    /// draws, as numbers - its points, items or slices as lists of records, and single numbers
    /// such as a pie's angle span. Data transitions and entrances work through it: the model
    /// interpolates these numbers and hands them back through
    /// [`set_animated_values`](Self::set_animated_values) for the time of one drawing. `None`, the
    /// default, means "no transition": the series shows new data at once.
    fn animated_values(&self) -> Option<crate::animation::AnimatedValues> {
        None
    }

    /// [`animated_values`](Self::animated_values) written into `out`, REUSING its buffers: what
    /// the model calls at every frame of a transition (the series' own values, kept while it
    /// draws the interpolated ones). False when the series takes no part. The default moves a
    /// fresh `animated_values()` into `out` (one allocation a frame); the library's series
    /// override it so that a transition allocates nothing per frame
    /// ([`series_hooks::list_into`](crate::animation::series_hooks::list_into) helps a series of
    /// an application's own do the same).
    fn animated_values_into(&self, out: &mut crate::animation::AnimatedValues) -> bool {
        match self.animated_values() {
            Some(values) => {
                *out = values;
                true
            }
            None => false,
        }
    }

    /// Takes interpolated values in the shape [`animated_values`](Self::animated_values) gives
    /// (the model restores the series' own values the same way right after drawing). Write the
    /// numbers in place (records past the series' data are ignored); nothing by default.
    fn set_animated_values(&mut self, values: &crate::animation::AnimatedValues) {
        let _ = values;
    }

    /// Where the series' ENTRANCE starts for `values` (its own values now), in the same shape: a
    /// bar at its base, an area on its baseline, a pie of no angle, a marker of no size. `None`,
    /// the default, draws a path list on along its length (when `values` has one) or shows the
    /// series at once.
    fn entrance_values(&self, values: &crate::animation::AnimatedValues) -> Option<crate::animation::AnimatedValues> {
        let _ = values;
        None
    }
}

impl<'a> dyn Series + 'a {
    /// The series as its concrete type.
    pub fn downcast_ref<T: Series + 'static>(&self) -> Option<&T> {
        self.as_any().downcast_ref::<T>()
    }

    /// The series as its concrete type, mutable.
    pub fn downcast_mut<T: Series + 'static>(&mut self) -> Option<&mut T> {
        self.as_any_mut().downcast_mut::<T>()
    }
}

impl ElementDowncast for dyn Series {
    fn element_as_any(&self) -> &dyn Any {
        self.as_any()
    }
    fn element_as_any_mut(&mut self) -> &mut dyn Any {
        self.as_any_mut()
    }
}

impl<S: Series + 'static> IntoElement<dyn Series> for S {
    fn into_element(self) -> Box<dyn Series> {
        Box::new(self)
    }
}

impl IntoElement<dyn Series> for Box<dyn Series> {
    fn into_element(self) -> Box<dyn Series> {
        self
    }
}
