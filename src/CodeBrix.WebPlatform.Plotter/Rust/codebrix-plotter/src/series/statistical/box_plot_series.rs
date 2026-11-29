//! `BoxPlotSeries` and `BoxPlotItem` (C# `BoxPlotSeries`, `BoxPlotItem`): box-and-whisker plots
//! at x positions. Observed in the .NET library (the observation program, sections
//! bs4defaults, bs4draw, bs4track, bs4legend, bs4probe); the drawing is in
//! `box_plot_render.rs`.

use std::any::Any;
use std::fmt;
use std::ops::{Deref, DerefMut};

use crate::axes::Axis;
use crate::model::{ElementTag, PlotContext, TrackerHitResult};
use crate::rendering::{MarkerBuffers, RenderContext};
use crate::series::{Series, SeriesCommon};
use crate::{LineStyle, MarkerType, PlotterColor, PlotterColors, PlotterError, PlotterRect, ScreenPoint};

/// The tracker format of a box plot series for a box (C# `BoxPlotSeries.DefaultTrackerFormatString`):
/// title, x axis title, x, upper whisker, third quartile, median, first quartile, lower whisker,
/// mean.
pub const BOX_PLOT_SERIES_DEFAULT_TRACKER_FORMAT_STRING: &str =
    "{0}\n{1}: {2}\nUpper Whisker: {3:N2}\nThird Quartil: {4:N2}\nMedian: {5:N2}\nFirst Quartil: {6:N2}\nLower Whisker: {7:N2}\nMean: {8:N2}";

/// The tracker format of a box plot series for an outlier (C# `OutlierTrackerFormatString`):
/// title, x axis title, x, the outlier.
pub const BOX_PLOT_SERIES_DEFAULT_OUTLIER_TRACKER_FORMAT_STRING: &str = "{0}\n{1}: {2}\nY: {3:0.00}";

/// One box (C# `BoxPlotItem`): the five values of a box and whiskers at an x position, an
/// optional mean and the outliers.
#[derive(Clone, Debug)]
pub struct BoxPlotItem {
    /// The x position (C# `X`).
    pub x: f64,
    /// The lower end of the lower whisker (C# `LowerWhisker`).
    pub lower_whisker: f64,
    /// The bottom of the box, usually the first quartile (C# `BoxBottom`).
    pub box_bottom: f64,
    /// The median (C# `Median`).
    pub median: f64,
    /// The top of the box, usually the third quartile (C# `BoxTop`).
    pub box_top: f64,
    /// The upper end of the upper whisker (C# `UpperWhisker`).
    pub upper_whisker: f64,
    /// The mean; NaN (the default) for none (C# `Mean`).
    pub mean: f64,
    /// The outliers, drawn as markers (C# `Outliers`).
    pub outliers: Vec<f64>,
    /// The application's own value (C# `Tag`).
    pub tag: Option<ElementTag>,
}

impl BoxPlotItem {
    /// A box (C# `new BoxPlotItem(x, lowerWhisker, boxBottom, median, boxTop, upperWhisker)`).
    pub fn new(x: f64, lower_whisker: f64, box_bottom: f64, median: f64, box_top: f64, upper_whisker: f64) -> BoxPlotItem {
        BoxPlotItem { x, lower_whisker, box_bottom, median, box_top, upper_whisker, mean: f64::NAN, outliers: Vec::new(), tag: None }
    }

    /// The box with a mean.
    pub fn with_mean(mut self, mean: f64) -> BoxPlotItem {
        self.mean = mean;
        self
    }

    /// The box with outliers.
    pub fn with_outliers(mut self, outliers: impl IntoIterator<Item = f64>) -> BoxPlotItem {
        self.outliers = outliers.into_iter().collect();
        self
    }

    /// The values (C# `Values`, observed): the lower whisker, box bottom, median, box top, upper
    /// whisker, then the mean (when it is a number), then the outliers.
    pub fn values(&self) -> Vec<f64> {
        let mut v = vec![self.lower_whisker, self.box_bottom, self.median, self.box_top, self.upper_whisker];
        if !self.mean.is_nan() {
            v.push(self.mean);
        }
        v.extend_from_slice(&self.outliers);
        v
    }
}

impl fmt::Display for BoxPlotItem {
    /// `x lower bottom median mean top upper ` (C# `ToString()`, observed "1 2 3 4 NaN 5 6 ").
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} {} {} {} {} {} {} ", self.x, self.lower_whisker, self.box_bottom, self.median, self.mean, self.box_top, self.upper_whisker)
    }
}

/// Box plots (C# `BoxPlotSeries`).
///
/// ```
/// use codebrix_plotter::series::{BoxPlotItem, BoxPlotSeries};
/// use codebrix_plotter::PlotModel;
///
/// let mut model = PlotModel::new();
/// model.series.push(BoxPlotSeries::from_items([
///     BoxPlotItem::new(0.0, 2.0, 4.0, 5.0, 6.5, 8.0).with_outliers([10.0, 0.5]),
///     BoxPlotItem::new(1.0, 3.0, 4.5, 5.5, 7.0, 9.0).with_mean(5.6),
/// ]));
/// model.update(true);
/// assert_eq!((model.series[0].common().min_y(), model.series[0].common().max_y()), (0.5, 10.0));
/// ```
///
/// THE DEFAULT FILL is Automatic, which here (as observed in .NET) means NO fill: a box plot takes
/// no colour from the model's cycle.
#[derive(Clone, Debug)]
pub struct BoxPlotSeries {
    /// The members every series has (the series dereferences to them). The tracker format
    /// defaults to [`BOX_PLOT_SERIES_DEFAULT_TRACKER_FORMAT_STRING`].
    pub series: SeriesCommon,
    /// The boxes (C# `Items`).
    pub items: Vec<BoxPlotItem>,
    /// The width of a box in x data units (C# `BoxWidth`, 0.3).
    pub box_width: f64,
    /// The width of the whisker caps, relative to the box width; 0 for no caps (C#
    /// `WhiskerWidth`, 0.5).
    pub whisker_width: f64,
    /// The thickness of the box, whiskers and outlier outlines (C# `StrokeThickness`, 1).
    pub stroke_thickness: f64,
    /// The median dot's size (its radius) (C# `MedianPointSize`, 2).
    pub median_point_size: f64,
    /// The median line's thickness, in multiples of `stroke_thickness` (C# `MedianThickness`, 2).
    pub median_thickness: f64,
    /// The mean dot's size (its radius) (C# `MeanPointSize`, 2).
    pub mean_point_size: f64,
    /// The mean line's thickness, in multiples of `stroke_thickness` (C# `MeanThickness`, 2).
    pub mean_thickness: f64,
    /// The outlier markers' size (C# `OutlierSize`, 2).
    pub outlier_size: f64,
    /// False to draw only the whiskers and the median (C# `ShowBox`, true).
    pub show_box: bool,
    /// True to draw the median as a dot rather than a line (C# `ShowMedianAsDot`, false).
    pub show_median_as_dot: bool,
    /// True to draw the mean as a dot rather than a dashed line (C# `ShowMeanAsDot`, false).
    pub show_mean_as_dot: bool,
    /// The box fill; Automatic for none (C# `Fill`).
    pub fill: PlotterColor,
    /// The colour of the box, whiskers, median, mean and outlier outlines (C# `Stroke`, black).
    pub stroke: PlotterColor,
    /// The whiskers' line style (C# `LineStyle`, Solid).
    pub line_style: LineStyle,
    /// The outliers' marker (C# `OutlierType`, Circle).
    pub outlier_type: MarkerType,
    /// The outline of a Custom outlier marker (C# `OutlierOutline`).
    pub outlier_outline: Vec<ScreenPoint>,
    /// The tracker format for an outlier (C# `OutlierTrackerFormatString`,
    /// [`BOX_PLOT_SERIES_DEFAULT_OUTLIER_TRACKER_FORMAT_STRING`]): `{0}` the title, `{1}` the x
    /// axis' title (else "X"), `{2}` x, `{3}` the outlier.
    pub outlier_tracker_format_string: String,
    /// What the series computed (its drawing buffers).
    pub computed: BoxPlotSeriesComputed,
}

/// What a box plot series keeps between frames (its drawing buffers).
#[derive(Clone, Debug, Default)]
pub struct BoxPlotSeriesComputed {
    pub(crate) outliers: Vec<ScreenPoint>,
    pub(crate) markers: MarkerBuffers,
}

impl Default for BoxPlotSeries {
    fn default() -> BoxPlotSeries {
        BoxPlotSeries {
            series: SeriesCommon { tracker_format_string: BOX_PLOT_SERIES_DEFAULT_TRACKER_FORMAT_STRING.to_string(), ..SeriesCommon::default() },
            items: Vec::new(),
            box_width: 0.3,
            whisker_width: 0.5,
            stroke_thickness: 1.0,
            median_point_size: 2.0,
            median_thickness: 2.0,
            mean_point_size: 2.0,
            mean_thickness: 2.0,
            outlier_size: 2.0,
            show_box: true,
            show_median_as_dot: false,
            show_mean_as_dot: false,
            fill: PlotterColors::AUTOMATIC,
            stroke: PlotterColors::BLACK,
            line_style: LineStyle::Solid,
            outlier_type: MarkerType::Circle,
            outlier_outline: Vec::new(),
            outlier_tracker_format_string: BOX_PLOT_SERIES_DEFAULT_OUTLIER_TRACKER_FORMAT_STRING.to_string(),
            computed: BoxPlotSeriesComputed::default(),
        }
    }
}

impl Deref for BoxPlotSeries {
    type Target = SeriesCommon;
    fn deref(&self) -> &SeriesCommon {
        &self.series
    }
}

impl DerefMut for BoxPlotSeries {
    fn deref_mut(&mut self) -> &mut SeriesCommon {
        &mut self.series
    }
}

impl BoxPlotSeries {
    /// A box plot series of items, everything else default.
    pub fn from_items(items: impl IntoIterator<Item = BoxPlotItem>) -> BoxPlotSeries {
        BoxPlotSeries { items: items.into_iter().collect(), ..Default::default() }
    }

    /// True when every value of the item (its x, the five box values, the mean when it is set,
    /// the outliers) is a number its axis can show (C# `IsValidPoint(item, xaxis, yaxis)`,
    /// observed: a NaN outlier makes the item invalid; a negative value on a logarithmic axis
    /// does). Invalid items are not drawn, tracked or measured.
    pub fn is_valid_point(&self, item: &BoxPlotItem, x_axis: &dyn Axis, y_axis: &dyn Axis) -> bool {
        let ok_y = |v: f64| !v.is_nan() && y_axis.is_valid_value(v);
        !item.x.is_nan() && x_axis.is_valid_value(item.x) && [item.lower_whisker, item.box_bottom, item.median, item.box_top, item.upper_whisker].into_iter().all(ok_y) && (item.mean.is_nan() || ok_y(item.mean)) && item.outliers.iter().all(|&o| ok_y(o))
    }

    /// True when every value of the item is a number (the update-time check, before the axes
    /// are known).
    fn is_defined(item: &BoxPlotItem) -> bool {
        item.x.is_finite() && item.values().iter().all(|v| v.is_finite())
    }

    /// The fill drawn (Automatic: none).
    pub(crate) fn actual_fill(&self) -> PlotterColor {
        if self.fill.is_automatic() {
            PlotterColors::UNDEFINED
        } else {
            self.fill
        }
    }
}

impl Series for BoxPlotSeries {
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

    /// The data extent: the boxes' x positions and all their values (mean and outliers
    /// included); items with a value that is not a number are left out.
    fn update_max_min(&mut self) {
        let defined = || self.items.iter().filter(|it| Self::is_defined(it));
        let min_x = defined().map(|it| it.x).fold(f64::NAN, f64::min);
        let max_x = defined().map(|it| it.x).fold(f64::NAN, f64::max);
        let min_y = defined().flat_map(|it| it.values()).fold(f64::NAN, f64::min);
        let max_y = defined().flat_map(|it| it.values()).fold(f64::NAN, f64::max);
        self.series.set_data_extent(min_x, max_x, min_y, max_y);
    }

    /// A box plot takes no colour from the model's cycle (observed).
    fn uses_default_values(&self) -> bool {
        false
    }

    fn render(&mut self, rc: &mut dyn RenderContext, ctx: &PlotContext<'_>) -> Result<(), PlotterError> {
        self.render_boxes(rc, ctx)
    }

    fn render_legend(&self, rc: &mut dyn RenderContext, legend_box: PlotterRect, ctx: &PlotContext<'_>) {
        self.render_box_legend(rc, legend_box, ctx);
    }

    fn get_nearest_point(&self, ctx: &PlotContext<'_>, point: ScreenPoint, _interpolate: bool) -> Option<TrackerHitResult> {
        self.nearest_box_point(ctx, point)
    }
}
