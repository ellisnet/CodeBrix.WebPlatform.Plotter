//! `ContourSeries`: contour lines over a grid of values, with labels (C# `ContourSeries`), as
//! observed in the .NET library (`out_contour.txt`,
//! `out_round2.txt`). The lines come from this library's own tracer
//! ([`crate::utilities::calculate_contour_lines`]).

use std::any::Any;
use std::fmt;
use std::ops::{Deref, DerefMut};

use super::grid_common::value_tracker_text;
use crate::model::{ElementHit, HitTestArguments, PlotContext, TrackerHitResult};
use crate::rendering::clipping::clip_segment;
use crate::rendering::{reduce_points, RenderContext};
use crate::series::{DefaultValueCycle, Series, SeriesCommon};
use crate::utilities::{automatic_contour_levels, calculate_contour_lines, format_number, ContourLine, ValueGrid};
use crate::{DataPoint, HorizontalAlignment, LineJoin, LineStyle, PlotterColor, PlotterColors, PlotterError, PlotterRect, ScreenPoint, VerticalAlignment};

/// The tracker format of a contour series (C# `ContourSeries.DefaultTrackerFormatString`): title,
/// x axis title, x, y axis title, y, "Z", the contour level.
pub const CONTOUR_SERIES_DEFAULT_TRACKER_FORMAT_STRING: &str = "{0}\n{1}: {2}\n{3}: {4}\n{5}: {6}";

/// The name the tracker gives the contour level (`{5}`, observed "Z").
const LEVEL_NAME: &str = "Z";

/// How much wider than its text a label's background is (observed: 1.2 times the text's width,
/// as high as the text).
const LABEL_BACKGROUND_WIDTH_FACTOR: f64 = 1.2;

/// Contour lines of a grid of values (C# `ContourSeries`): `data[i, j]` lies at
/// (`column_coordinates[i]`, `row_coordinates[j]`) - observed in .NET: the COLUMN coordinates are
/// the x coordinates (one per first index), the ROW coordinates the y coordinates.
///
/// ```
/// use codebrix_plotter::series::ContourSeries;
/// use codebrix_plotter::utilities::ValueGrid;
/// use codebrix_plotter::PlotModel;
/// let xs: Vec<f64> = (0..61).map(|i| -3.0 + 0.1 * i as f64).collect();
/// let data = ValueGrid::from_fn(61, 61, |i, j| (xs[i] * xs[i] + xs[j] * xs[j]).sqrt());
/// let mut model = PlotModel::new();
/// model.series.push(ContourSeries::new(data, xs.clone(), xs.clone()));
/// model.update(true);
/// let contours = model.series.get_as::<ContourSeries>(0).unwrap();
/// assert_eq!(contours.actual_contour_levels()[1], 0.1); // automatic: a tenth of the power of ten of the range
/// ```
///
/// LEVELS: `contour_levels` when given (C#'s `ContourLevels`, any order), else the multiples of
/// `contour_level_step` between the data's smallest and largest value, else (NaN step) the
/// multiples of a tenth of the largest power of ten not above the data's range (observed). The
/// levels used are [`actual_contour_levels`](Self::actual_contour_levels) (C# leaves
/// `ContourLevels` unset in the automatic case). The lines are computed in `update` with data and
/// by [`calculate_contours`](Self::calculate_contours).
///
/// DRAWING (observed order): every line (`draw_line`, `stroke_thickness`, `line_style`, in the
/// level's colour - `contour_colors[level index % count]` when given, else `color`, Automatic
/// being the next colour of the model's cycle; the selection colour while selected), then every
/// label's background (`label_background`, a box 1.2 times as wide as the text and as high,
/// turned with it), then every label (the level in `label_format_string`, a .NET number format -
/// empty: the shortest form; the series' font, size, weight and text colour; centred on the
/// line, turned along it, kept upright). The lines are reduced on screen to
/// `minimum_segment_length`.
///
/// LABELS: every `label_step`-th level (by its index among the levels) is labelled; each line of
/// such a level gets one label at the middle of its length, or with `multi_label` one per
/// `label_spacing` units of its length (at least one), spread evenly - a spacing below the
/// label's own width counts as that width, and only the labels whose anchor can be seen are
/// placed (bounded work however long the line or small the spacing; .NET places them all).
///
/// DIFFERENCES FROM .NET (deliberate): the lines are this library's marching-squares lines
/// (see [`crate::utilities::calculate_contour_lines`]): they lie on the same contours, but the
/// points differ, every contour is one joined line, and a NaN value only stops the lines in the
/// cells around it (.NET drew no contour at all then); explicitly given levels are labelled too
/// (.NET labelled only automatic levels); label positions are the middles of the joined lines
/// (.NET labels the start of each piece it traced); a coordinate count that does not fit the
/// data is an error that says so (.NET: an index exception).
#[derive(Clone)]
pub struct ContourSeries {
    /// The members every series has (the series dereferences to them).
    pub series: SeriesCommon,
    /// The values, `[x index, y index]` (C# `Data`, a `double[,]`).
    pub data: ValueGrid,
    /// The x coordinate of each first index (C# `ColumnCoordinates`).
    pub column_coordinates: Vec<f64>,
    /// The y coordinate of each second index (C# `RowCoordinates`).
    pub row_coordinates: Vec<f64>,
    /// The levels; empty for automatic levels (C# `ContourLevels`, null).
    pub contour_levels: Vec<f64>,
    /// The step of the automatic levels; NaN for a power of ten (C# `ContourLevelStep`, NaN).
    pub contour_level_step: f64,
    /// The colours of the levels, cycled; empty for `color` (C# `ContourColors`, null).
    pub contour_colors: Vec<PlotterColor>,
    /// The lines' colour; Automatic for the next colour of the model's cycle (C# `Color`).
    pub color: PlotterColor,
    /// The lines' style; Automatic for the cycle's style (C# `LineStyle`, Solid).
    pub line_style: LineStyle,
    /// The lines' thickness (C# `StrokeThickness`, 1).
    pub stroke_thickness: f64,
    /// Points closer than this to the last one kept are dropped on screen (C#
    /// `MinimumSegmentLength`, 2).
    pub minimum_segment_length: f64,
    /// The .NET number format of the labels; empty for the shortest form (C#
    /// `LabelFormatString`, null).
    pub label_format_string: String,
    /// The labels' background; invisible for none (C# `LabelBackground`, #DCFFFFFF).
    pub label_background: PlotterColor,
    /// The distance between labels on one line with `multi_label` (C# `LabelSpacing`, 150).
    pub label_spacing: f64,
    /// Every how many levels a level is labelled; 0 for no labels (C# `LabelStep`, 1).
    pub label_step: i32,
    /// True for several labels per line, `label_spacing` apart (C# `MultiLabel`, false).
    pub multi_label: bool,
    /// What the series computed (read it through the getters).
    pub computed: ContourSeriesComputed,
}

/// What a contour series computes: its actual colour and style, the levels and lines, and its
/// drawing buffers.
#[derive(Clone, Debug, Default)]
pub struct ContourSeriesComputed {
    pub(crate) actual_color: PlotterColor,
    pub(crate) actual_line_style: LineStyle,
    pub(crate) levels: Vec<f64>,
    pub(crate) lines: Vec<ContourLine>,
    pub(crate) calculated: bool,
    pub(crate) error: Option<PlotterError>,
    screen: Vec<ScreenPoint>,
    reduced: Vec<Vec<ScreenPoint>>,
    labels: Vec<Label>,
    label_texts: Vec<String>,
}

/// A label to draw: where, turned how far, what, and its size.
#[derive(Clone, Debug)]
struct Label {
    at: ScreenPoint,
    angle: f64,
    /// The index of its text in the frame's label texts.
    text: usize,
    width: f64,
    height: f64,
}

impl Default for ContourSeries {
    fn default() -> ContourSeries {
        ContourSeries {
            series: SeriesCommon { tracker_format_string: CONTOUR_SERIES_DEFAULT_TRACKER_FORMAT_STRING.into(), ..SeriesCommon::default() },
            data: ValueGrid::default(),
            column_coordinates: Vec::new(),
            row_coordinates: Vec::new(),
            contour_levels: Vec::new(),
            contour_level_step: f64::NAN,
            contour_colors: Vec::new(),
            color: PlotterColors::AUTOMATIC,
            line_style: LineStyle::Solid,
            stroke_thickness: 1.0,
            minimum_segment_length: 2.0,
            label_format_string: String::new(),
            label_background: PlotterColor::from_argb(0xDC, 0xFF, 0xFF, 0xFF),
            label_spacing: 150.0,
            label_step: 1,
            multi_label: false,
            computed: ContourSeriesComputed::default(),
        }
    }
}

impl fmt::Debug for ContourSeries {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ContourSeries")
            .field("series", &self.series)
            .field("data", &(self.data.width(), self.data.height()))
            .field("contour_levels", &self.contour_levels)
            .field("contour_level_step", &self.contour_level_step)
            .field("color", &self.color)
            .finish_non_exhaustive()
    }
}

impl Deref for ContourSeries {
    type Target = SeriesCommon;
    fn deref(&self) -> &SeriesCommon {
        &self.series
    }
}

impl DerefMut for ContourSeries {
    fn deref_mut(&mut self) -> &mut SeriesCommon {
        &mut self.series
    }
}

/// The smallest and largest finite value of a list.
fn finite_range(v: &[f64]) -> (f64, f64) {
    v.iter().filter(|v| v.is_finite()).fold((f64::NAN, f64::NAN), |(lo, hi), &x| (if lo.is_nan() { x } else { lo.min(x) }, if hi.is_nan() { x } else { hi.max(x) }))
}

/// The smallest distance between labels on one line, in screen units (no C# counterpart): a
/// `label_spacing` below it - or below the label's own width - counts as it, so a tiny spacing
/// cannot ask for millions of labels piled on each other.
const MINIMUM_LABEL_SPACING: f64 = 1.0;

/// Calls `f(anchor, dx, dy)` for each of `count` labels spread evenly along the polyline `points`
/// of length `length` (label `n` at `(n + 0.5) * length / count` along it, on the first segment
/// that reaches that far; `dx, dy` that segment's direction) whose anchor lies inside `visible`.
/// One walk along the points: each segment is clipped to `visible` and only the labels on its
/// visible part are placed, so the work is the line's points plus the labels that can be seen.
fn for_each_label_position(points: &[ScreenPoint], count: f64, length: f64, visible: PlotterRect, f: &mut dyn FnMut(ScreenPoint, f64, f64)) {
    let per = length / count;
    let mut walked = 0.0;
    for w in points.windows(2) {
        let (dx, dy) = (w[1].x - w[0].x, w[1].y - w[0].y);
        let l = (dx * dx + dy * dy).sqrt();
        if l.is_nan() || l <= 0.0 {
            continue;
        }
        let (lo, hi) = (walked, walked + l);
        walked = hi;
        let Some((a, b)) = clip_segment(w[0], w[1], visible) else { continue };
        let (ta, tb) = (w[0].distance_to(a), w[0].distance_to(b));
        let (va, vb) = (lo + ta.min(tb), lo + ta.max(tb));
        // The labels whose position may fall in [va, vb] (one to spare each way for rounding).
        let n0 = ((va / per - 0.5).floor() - 1.0).max(0.0);
        let n1 = ((vb / per - 0.5).ceil() + 1.0).min(count - 1.0);
        if n0.is_nan() || n1.is_nan() || n0 > n1 {
            continue;
        }
        let mut n = n0;
        while n <= n1 {
            let s = (n + 0.5) * length / count;
            // This segment owns (lo, hi]; the label is placed when its anchor can be seen.
            if s > lo && s <= hi && s >= va && s <= vb {
                let t = (s - lo) / l;
                f(ScreenPoint::new(w[0].x + t * dx, w[0].y + t * dy), dx, dy);
            }
            n += 1.0;
        }
    }
}

impl ContourSeries {
    /// A contour series of `data` at the given coordinates, automatic levels.
    pub fn new(data: ValueGrid, column_coordinates: Vec<f64>, row_coordinates: Vec<f64>) -> ContourSeries {
        ContourSeries { data, column_coordinates, row_coordinates, ..Default::default() }
    }

    /// The colour of the lines without `contour_colors`, after `update` (C# `ActualColor`).
    pub fn actual_color(&self) -> PlotterColor {
        self.computed.actual_color
    }

    /// The levels the lines were computed for (the given ones, or the automatic ones).
    pub fn actual_contour_levels(&self) -> &[f64] {
        &self.computed.levels
    }

    /// The lines, in data coordinates, after `update` or [`calculate_contours`](Self::calculate_contours).
    pub fn contours(&self) -> &[ContourLine] {
        &self.computed.lines
    }

    /// Computes the levels and the lines from the data now (C# `CalculateContours()`); the
    /// model calls it in `update` with data. An error says what is wrong with the coordinates.
    pub fn calculate_contours(&mut self) -> Result<(), PlotterError> {
        self.computed.calculated = true;
        self.computed.levels = if self.contour_levels.is_empty() {
            let (lo, hi) = self.data.min_max();
            automatic_contour_levels(lo, hi, self.contour_level_step)
        } else {
            self.contour_levels.clone()
        };
        match calculate_contour_lines(&self.data, &self.column_coordinates, &self.row_coordinates, &self.computed.levels) {
            Ok(lines) => {
                self.computed.lines = lines;
                self.computed.error = None;
                Ok(())
            }
            Err(e) => {
                self.computed.lines.clear();
                self.computed.error = Some(e.clone());
                Err(e)
            }
        }
    }

    /// The colour of a level.
    fn level_color(&self, level_index: usize) -> PlotterColor {
        if self.contour_colors.is_empty() {
            self.computed.actual_color
        } else {
            self.contour_colors[level_index % self.contour_colors.len()]
        }
    }

    /// The label text of a level.
    fn label_text(&self, level: f64) -> Result<String, PlotterError> {
        format_number(level, &self.label_format_string)
    }
}

impl Series for ContourSeries {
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

    /// The extent of the coordinates; the lines are computed again.
    fn update_max_min(&mut self) {
        let (x0, x1) = finite_range(&self.column_coordinates);
        let (y0, y1) = finite_range(&self.row_coordinates);
        self.series.set_data_extent(x0, x1, y0, y1);
        let _ = self.calculate_contours();
    }

    fn set_default_values(&mut self, cycle: &mut DefaultValueCycle<'_>) {
        self.computed.actual_color = if self.color.is_automatic() { cycle.next_color() } else { self.color };
        self.computed.actual_line_style = if self.line_style == LineStyle::Automatic { cycle.current_line_style() } else { self.line_style };
    }

    fn render(&mut self, rc: &mut dyn RenderContext, ctx: &PlotContext<'_>) -> Result<(), PlotterError> {
        let (Some(x), Some(y)) = (ctx.axis(self.series.x_axis_index()), ctx.axis(self.series.y_axis_index())) else {
            return Err(PlotterError::new("a contour series was rendered without its axes; call model.update(true) after changing the model"));
        };
        if !self.computed.calculated {
            self.calculate_contours()?;
        }
        if let Some(e) = &self.computed.error {
            return Err(e.clone());
        }
        let d = &ctx.defaults;
        let mut screen = std::mem::take(&mut self.computed.screen);
        let mut reduced = std::mem::take(&mut self.computed.reduced);
        reduced.resize_with(self.computed.lines.len(), Vec::new);
        let dash = self.computed.actual_line_style.dash_array();
        let mode = self.series.element.edge_rendering_mode;
        for (k, line) in self.computed.lines.iter().enumerate() {
            screen.clear();
            screen.extend(line.points.iter().filter(|p| x.is_valid_value(p.x) && y.is_valid_value(p.y)).map(|p| x.transform_xy(p.x, p.y, y)));
            reduce_points(&screen, self.minimum_segment_length, &mut reduced[k]);
            if reduced[k].len() < 2 {
                continue;
            }
            let color = self.series.element.selectable_color(self.level_color(line.level_index), d);
            rc.draw_line(&reduced[k], color, self.stroke_thickness, mode, dash, LineJoin::Miter);
        }
        // The labels (bounded: only those whose anchor can be seen are placed, by one walk along
        // each line, so a line that reaches far off screen costs its points, not its length).
        let mut labels = std::mem::take(&mut self.computed.labels);
        let mut texts = std::mem::take(&mut self.computed.label_texts);
        labels.clear();
        texts.clear();
        let mut error = None;
        if self.label_step > 0 {
            let e = &self.series.element;
            let (font, size, weight) = (e.actual_font(d), e.actual_font_size(d), e.font_weight);
            let clip = self.clipping_rect(ctx).unwrap_or(ctx.plot_bounds);
            for (k, line) in self.computed.lines.iter().enumerate() {
                let pts = &reduced[k];
                if line.level_index % self.label_step as usize != 0 || pts.len() < 2 {
                    continue;
                }
                let length: f64 = pts.windows(2).map(|w| w[0].distance_to(w[1])).sum();
                if length.is_nan() || length <= 0.0 {
                    continue;
                }
                let text = self.label_text(line.level).unwrap_or_else(|err| {
                    error.get_or_insert(err);
                    format_number(line.level, "").unwrap_or_default()
                });
                let measured = rc.measure_text(&text, font, size, weight);
                // No closer than the label's own width (labels never pile up on each other) nor 1.
                let spacing = self.label_spacing.max(measured.width).max(MINIMUM_LABEL_SPACING);
                let count = if self.multi_label && self.label_spacing > 0.0 { (length / spacing).floor().max(1.0) } else { 1.0 };
                // A label whose anchor lies this far outside the clip cannot reach into it.
                let reach = measured.width.max(measured.height) * LABEL_BACKGROUND_WIDTH_FACTOR + 1.0;
                let visible = clip.inflate(reach, reach);
                let t = texts.len();
                for_each_label_position(pts, count, length, visible, &mut |at, dx, dy| {
                    let mut angle = dy.atan2(dx).to_degrees();
                    if angle > 90.0 {
                        angle -= 180.0;
                    } else if angle <= -90.0 {
                        angle += 180.0;
                    }
                    labels.push(Label { at, angle, text: t, width: measured.width, height: measured.height });
                });
                texts.push(text);
            }
            if self.label_background.is_visible() {
                for l in &labels {
                    let (c, s) = (l.angle.to_radians().cos(), l.angle.to_radians().sin());
                    let (hw, hh) = (l.width * LABEL_BACKGROUND_WIDTH_FACTOR * 0.5, l.height * 0.5);
                    let corner = |a: f64, b: f64| ScreenPoint::new(l.at.x + a * hw * c - b * hh * s, l.at.y + a * hw * s + b * hh * c);
                    let polygon = [corner(-1.0, -1.0), corner(1.0, -1.0), corner(1.0, 1.0), corner(-1.0, 1.0)];
                    rc.draw_polygon(&polygon, self.label_background, PlotterColors::UNDEFINED, 0.0, mode, None, LineJoin::Miter);
                }
            }
            let color = e.actual_text_color(d);
            for l in &labels {
                rc.draw_text(l.at, &texts[l.text], color, font, size, weight, l.angle, HorizontalAlignment::Center, VerticalAlignment::Middle, None);
            }
        }
        self.computed.labels = labels;
        self.computed.label_texts = texts;
        self.computed.screen = screen;
        self.computed.reduced = reduced;
        match error {
            Some(e) => Err(PlotterError::new(format!("contour series label_format_string: {}", e.message()))),
            None => Ok(()),
        }
    }

    /// The nearest point of any contour line (C# `GetNearestPoint`): with `interpolate` on the
    /// lines, else the nearest line point; the text names the level as `{6}` ("Z" as `{5}`).
    /// Item none; the index is the point's position along its line (fractional when
    /// interpolated).
    fn get_nearest_point(&self, ctx: &PlotContext<'_>, point: ScreenPoint, interpolate: bool) -> Option<TrackerHitResult> {
        let c = &self.series;
        let (xi, yi) = (c.x_axis_index(), c.y_axis_index());
        let (x, y) = (ctx.axis(xi)?, ctx.axis(yi)?);
        let mut best: Option<(f64, DataPoint, ScreenPoint, f64, f64)> = None; // distance², data point, screen point, index, level
        for line in &self.computed.lines {
            let mut previous: Option<(DataPoint, ScreenPoint)> = None;
            for (k, p) in line.points.iter().enumerate() {
                if !(x.is_valid_value(p.x) && y.is_valid_value(p.y)) {
                    previous = None;
                    continue;
                }
                let s = x.transform_xy(p.x, p.y, y);
                let mut consider = |d2: f64, dp: DataPoint, sp: ScreenPoint, index: f64| {
                    if d2.is_finite() && best.is_none_or(|b| d2 < b.0) {
                        best = Some((d2, dp, sp, index, line.level));
                    }
                };
                if interpolate {
                    if let Some((pd, ps)) = previous {
                        let (dx, dy) = (s.x - ps.x, s.y - ps.y);
                        let l2 = dx * dx + dy * dy;
                        let t = if l2 > 0.0 { (((point.x - ps.x) * dx + (point.y - ps.y) * dy) / l2).clamp(0.0, 1.0) } else { 0.0 };
                        let q = ScreenPoint::new(ps.x + t * dx, ps.y + t * dy);
                        let dq = DataPoint::new(pd.x + t * (p.x - pd.x), pd.y + t * (p.y - pd.y));
                        consider(q.distance_to_squared(point), dq, q, (k - 1) as f64 + t);
                    } else {
                        consider(s.distance_to_squared(point), *p, s, k as f64);
                    }
                } else {
                    consider(s.distance_to_squared(point), *p, s, k as f64);
                }
                previous = Some((*p, s));
            }
        }
        let (_, dp, position, index, level) = best?;
        let text = value_tracker_text(c, x, y, LEVEL_NAME, dp, level, &[]);
        Some(TrackerHitResult { series: None, data_point: dp, item: None, index, position, text, line_extents: PlotterRect::default(), x_axis: xi, y_axis: yi })
    }

    /// The nearest point ON a line within the tolerance (observed: interpolated).
    fn hit_test(&self, ctx: &PlotContext<'_>, args: &HitTestArguments) -> Option<ElementHit> {
        let hit = self.get_nearest_point(ctx, args.point, true)?;
        (hit.position.distance_to(args.point) <= args.tolerance).then_some(ElementHit { nearest_hit_point: hit.position, item: None, index: hit.index })
    }
}
