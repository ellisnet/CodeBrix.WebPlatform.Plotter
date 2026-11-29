//! `HeatMapSeries`: a grid of values coloured through a colour axis (C# `HeatMapSeries`), as
//! observed in the .NET library (`out_heatmap.txt`,
//! `out_round2.txt`).

use std::any::Any;
use std::fmt;
use std::ops::{Deref, DerefMut};

use super::grid_common::{color_axis_of, color_axis_title, contrast_color, mapping_signature, no_color_axis, value_tracker_text, CellAxis, overlaps, relative_label_size};
use crate::axes::{Axis, ColorAxis};
use crate::model::{ElementHit, HitTestArguments, PlotContext, TrackerHitResult};
use crate::rendering::RenderContext;
use crate::series::{AxisRangeSink, Series, SeriesCommon};
use crate::utilities::{format_number, ValueGrid};
use crate::{DataPoint, HorizontalAlignment, PlotterColors, PlotterError, PlotterImage, PlotterRect, ScreenPoint, VerticalAlignment};

/// The tracker format of a heat map (C# `HeatMapSeries.DefaultTrackerFormatString`): title, x
/// axis title, x, y axis title, y, colour axis title (or "Value"), value.
pub const HEAT_MAP_SERIES_DEFAULT_TRACKER_FORMAT_STRING: &str = "{0}\n{1}: {2}\n{3}: {4}\n{5}: {6}";

/// The weight of the cell labels (observed 500 whatever the series' `font_weight`).
const LABEL_FONT_WEIGHT: f64 = 500.0;

/// What `x0` .. `y1` of a heat map mean (C# `HeatMapCoordinateDefinition`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum HeatMapCoordinateDefinition {
    /// The coordinates are the CENTRES of the first and last cells (C# `Center`, the default).
    #[default]
    Center = 0,
    /// The coordinates are the outer EDGES of the first and last cells (C# `Edge`).
    Edge = 1,
}

/// How a heat map is drawn (C# `HeatMapRenderMethod`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum HeatMapRenderMethod {
    /// One picture of the whole grid, one pixel per cell, drawn with `draw_image` (C# `Bitmap`,
    /// the default): fast for large grids; the picture is rebuilt only when the data or the colour
    /// mapping changed.
    #[default]
    Bitmap = 0,
    /// One rectangle per cell (C# `Rectangles`): for small grids and for vector output.
    Rectangles = 1,
}

/// A grid of values coloured through a colour axis (C# `HeatMapSeries`). `data[i, j]` is the
/// value at the i-th x and the j-th y; `x0` / `x1` place the first / last column and `y0` /
/// `y1` the first / last row, as cell centres or cell edges (`coordinate_definition`).
///
/// ```
/// use codebrix_plotter::axes::{AxisPosition, LinearAxis, LinearColorAxis};
/// use codebrix_plotter::series::{HeatMapSeries, HeatMapRenderMethod};
/// use codebrix_plotter::utilities::ValueGrid;
/// use codebrix_plotter::{PlotModel, PlotterPalettes};
///
/// let mut model = PlotModel::new();
/// model.axes.push(LinearAxis::new(AxisPosition::Bottom));
/// model.axes.push(LinearAxis::new(AxisPosition::Left));
/// model.axes.push(LinearColorAxis::new(AxisPosition::Right, PlotterPalettes::jet(200)));
/// let data = ValueGrid::from_fn(100, 80, |x, y| (x as f64 / 10.0).sin() * (y as f64 / 8.0).cos());
/// model.series.push(HeatMapSeries::new(0.0, 99.0, 0.0, 79.0, data));
/// model.update(true);
/// assert!(model.get_last_plot_error().is_none());
/// ```
///
/// COLOURS come from the colour axis named by `color_axis_key`, else the model's first colour
/// axis; a heat map without one is not drawn and reports an error (as .NET). NaN values take the
/// axis' invalid colour. Selection does not change the look (as observed).
///
/// LOGARITHMIC AXES (observed): the cells are equal in the axis' own space - on a logarithmic x
/// axis the centres `x0 .. x1` are spaced by equal RATIOS and a cell's edges lie halfway in
/// logarithm between centres (`x0 = 1, x1 = 100` over three columns: centres 1, 10, 100, edges
/// 0.316 .. 316); the picture is stretched over them, which is exact because the cells are equal
/// on screen. `min_x` .. `max_y` report the cells' linear extents; the axes receive the
/// logarithmic ones.
///
/// LABELS (`label_font_size` > 0): each cell's value in `label_format_string` (a .NET number
/// format such as "0.00"), centred in the cell, `label_font_size` times the cell's height on
/// screen, weight 500, in black or white for contrast with the cell.
///
/// DIFFERENCES FROM .NET (deliberate): the picture follows reversed axes and `x0 > x1` (.NET
/// draws it unmirrored while its rectangles are mirrored); NaN cells take the invalid colour
/// also when interpolating (.NET: gray); the label colour is chosen by contrast (see
/// `contrast_color` in the code: .NET uses the HSV value); with `Edge` coordinates the labels
/// and the tracker use the cells' centres (.NET puts them on the cell corners); a single
/// column or row has a defined width (one unit, or `x0`..`x1`) where .NET draws nothing; cells
/// entirely outside the plot area are not drawn as rectangles; an empty grid draws nothing and
/// reports nothing (.NET throws).
#[derive(Clone)]
pub struct HeatMapSeries {
    /// The members every series has (the series dereferences to them).
    pub series: SeriesCommon,
    /// The x coordinate of the first column (C# `X0`, 0).
    pub x0: f64,
    /// The x coordinate of the last column (C# `X1`, 0).
    pub x1: f64,
    /// The y coordinate of the first row (C# `Y0`, 0).
    pub y0: f64,
    /// The y coordinate of the last row (C# `Y1`, 0).
    pub y1: f64,
    /// The values, `[x index, y index]` (C# `Data`, a `double[,]`). After changing values in
    /// place, call [`invalidate`](Self::invalidate) or update the model with data.
    pub data: ValueGrid,
    /// True to interpolate between the cells when the picture is drawn and in the tracker (C#
    /// `Interpolate`, true).
    pub interpolate: bool,
    /// The key of the colour axis; empty for the model's first colour axis (C# `ColorAxisKey`).
    pub color_axis_key: String,
    /// Whether `x0` .. `y1` are cell centres or edges (C# `CoordinateDefinition`, Center).
    pub coordinate_definition: HeatMapCoordinateDefinition,
    /// Picture or rectangles (C# `RenderMethod`, Bitmap).
    pub render_method: HeatMapRenderMethod,
    /// The .NET number format of the cell labels (C# `LabelFormatString`, "0.00").
    pub label_format_string: String,
    /// The labels' font size as a fraction of the cell height on screen; 0 for no labels (C#
    /// `LabelFontSize`, 0).
    pub label_font_size: f64,
    /// What the series computed (read it through the getters).
    pub computed: HeatMapSeriesComputed,
}

/// What a heat map computes: its value range, its colour axis and the picture with the key it
/// was built for.
#[derive(Clone, Debug)]
pub struct HeatMapSeriesComputed {
    pub(crate) min_value: f64,
    pub(crate) max_value: f64,
    pub(crate) color_axis: Option<usize>,
    pub(crate) generation: u64,
    pub(crate) image: Option<(ImageKey, PlotterImage)>,
}

/// What a picture was built for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct ImageKey {
    generation: u64,
    mapping: u64,
    transposed: bool,
    flip_h: bool,
    top_first: bool,
}

impl Default for HeatMapSeriesComputed {
    fn default() -> HeatMapSeriesComputed {
        HeatMapSeriesComputed { min_value: 0.0, max_value: 0.0, color_axis: None, generation: 0, image: None }
    }
}

impl Default for HeatMapSeries {
    fn default() -> HeatMapSeries {
        HeatMapSeries {
            series: SeriesCommon { tracker_format_string: HEAT_MAP_SERIES_DEFAULT_TRACKER_FORMAT_STRING.into(), ..SeriesCommon::default() },
            x0: 0.0,
            x1: 0.0,
            y0: 0.0,
            y1: 0.0,
            data: ValueGrid::default(),
            interpolate: true,
            color_axis_key: String::new(),
            coordinate_definition: HeatMapCoordinateDefinition::Center,
            render_method: HeatMapRenderMethod::Bitmap,
            label_format_string: "0.00".into(),
            label_font_size: 0.0,
            computed: HeatMapSeriesComputed::default(),
        }
    }
}

impl fmt::Debug for HeatMapSeries {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("HeatMapSeries")
            .field("series", &self.series)
            .field("x0", &self.x0)
            .field("x1", &self.x1)
            .field("y0", &self.y0)
            .field("y1", &self.y1)
            .field("data", &(self.data.width(), self.data.height()))
            .field("interpolate", &self.interpolate)
            .field("color_axis_key", &self.color_axis_key)
            .field("coordinate_definition", &self.coordinate_definition)
            .field("render_method", &self.render_method)
            .finish_non_exhaustive()
    }
}

impl Deref for HeatMapSeries {
    type Target = SeriesCommon;
    fn deref(&self) -> &SeriesCommon {
        &self.series
    }
}

impl DerefMut for HeatMapSeries {
    fn deref_mut(&mut self) -> &mut SeriesCommon {
        &mut self.series
    }
}

/// The screen layout of the grid for one frame.
struct Layout {
    cx: CellAxis,
    cy: CellAxis,
    transposed: bool,
}

impl HeatMapSeries {
    /// A heat map of `data` from (`x0`, `y0`) to (`x1`, `y1`), everything else default.
    pub fn new(x0: f64, x1: f64, y0: f64, y1: f64, data: ValueGrid) -> HeatMapSeries {
        HeatMapSeries { x0, x1, y0, y1, data, ..Default::default() }
    }

    /// The smallest finite value of the data (C# `MinValue`), after `update`.
    pub fn min_value(&self) -> f64 {
        self.computed.min_value
    }

    /// The largest finite value of the data (C# `MaxValue`), after `update`.
    pub fn max_value(&self) -> f64 {
        self.computed.max_value
    }

    /// The colour axis used at the last render (index into `model.axes`) (C# `ColorAxis`).
    pub fn color_axis_index(&self) -> Option<usize> {
        self.computed.color_axis
    }

    /// Marks the picture out of date (C# `Invalidate()`): call it after changing `data` in place
    /// when the model is not updated with data; the next render rebuilds the picture.
    pub fn invalidate(&mut self) {
        self.computed.generation = self.computed.generation.wrapping_add(1);
    }

    /// The picture last drawn (one pixel per cell), if the render method is Bitmap.
    pub fn image(&self) -> Option<&PlotterImage> {
        self.computed.image.as_ref().map(|(_, i)| i)
    }

    fn edges(&self) -> bool {
        self.coordinate_definition == HeatMapCoordinateDefinition::Edge
    }

    fn cells(&self, x_log: bool, y_log: bool) -> Option<(CellAxis, CellAxis)> {
        let e = self.edges();
        Some((CellAxis::new(self.x0, self.x1, self.data.width(), e, x_log)?, CellAxis::new(self.y0, self.y1, self.data.height(), e, y_log)?))
    }

    fn layout(&self, x: &dyn Axis, y: &dyn Axis) -> Option<Layout> {
        let (cx, cy) = self.cells(x.is_logarithmic(), y.is_logarithmic())?;
        Some(Layout { cx, cy, transposed: x.common().is_vertical() })
    }

    /// The screen rectangle of cell `[i, j]`.
    fn cell_rect(&self, l: &Layout, x: &dyn Axis, y: &dyn Axis, i: usize, j: usize) -> PlotterRect {
        let p = x.transform_xy(l.cx.at(i as f64), l.cy.at(j as f64), y);
        let q = x.transform_xy(l.cx.at(i as f64 + 1.0), l.cy.at(j as f64 + 1.0), y);
        PlotterRect::create(p.x, p.y, q.x, q.y)
    }

    /// The bilinear value at a position in cell units (cell centres at k + 0.5), clamped to the
    /// grid.
    fn interpolated_value(&self, fi: f64, fj: f64) -> f64 {
        let (w, h) = (self.data.width(), self.data.height());
        let u = (fi - 0.5).clamp(0.0, (w - 1) as f64);
        let v = (fj - 0.5).clamp(0.0, (h - 1) as f64);
        let (i0, j0) = ((u.floor() as usize).min(w.saturating_sub(2)), (v.floor() as usize).min(h.saturating_sub(2)));
        let (i1, j1) = ((i0 + 1).min(w - 1), (j0 + 1).min(h - 1));
        let (s, t) = (u - i0 as f64, v - j0 as f64);
        let d = &self.data;
        let lerp = |a: f64, b: f64, f: f64| if f == 0.0 { a } else if f == 1.0 { b } else { a + (b - a) * f };
        lerp(lerp(d[(i0, j0)], d[(i1, j0)], s), lerp(d[(i0, j1)], d[(i1, j1)], s), t)
    }

    /// Rebuilds the picture when the data, the colour mapping or the orientation changed.
    fn refresh_image(&mut self, l: &Layout, x: &dyn Axis, y: &dyn Axis, axis: &dyn Axis, color: &dyn ColorAxis) {
        let (w, h) = (self.data.width(), self.data.height());
        let (nh, nv) = if l.transposed { (h, w) } else { (w, h) };
        let first = x.transform_xy(l.cx.at(0.0), l.cy.at(0.0), y);
        let last = x.transform_xy(l.cx.at(w as f64), l.cy.at(h as f64), y);
        let key = ImageKey {
            generation: self.computed.generation,
            mapping: mapping_signature(axis, color),
            transposed: l.transposed,
            flip_h: first.x > last.x,
            top_first: first.y < last.y,
        };
        if matches!(&self.computed.image, Some((k, img)) if *k == key && img.width() as usize == nh && img.height() as usize == nv) {
            return;
        }
        let mut pixels = Vec::with_capacity(nh * nv * 4);
        for row in 0..nv {
            let vi = if key.top_first { row } else { nv - 1 - row };
            for col in 0..nh {
                let hi = if key.flip_h { nh - 1 - col } else { col };
                let (i, j) = if l.transposed { (vi, hi) } else { (hi, vi) };
                pixels.extend_from_slice(&color.get_color(self.data[(i, j)]).to_rgba32());
            }
        }
        self.computed.image = PlotterImage::from_rgba(nh as u32, nv as u32, pixels).ok().map(|img| (key, img));
    }
}

impl Series for HeatMapSeries {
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

    /// The cells' extent (linear) and the value range; the data counts as changed (the picture
    /// is rebuilt).
    fn update_max_min(&mut self) {
        self.invalidate();
        let (lo, hi) = self.data.min_max();
        self.computed.min_value = lo;
        self.computed.max_value = hi;
        match self.cells(false, false) {
            Some((cx, cy)) => {
                let ((x0, x1), (y0, y1)) = (cx.extent(self.data.width()), cy.extent(self.data.height()));
                self.series.set_data_extent(x0, x1, y0, y1);
            }
            None => self.series.set_data_extent(f64::NAN, f64::NAN, f64::NAN, f64::NAN),
        }
    }

    /// The cells' extent in each axis' own space (logarithmic cells on a logarithmic axis) and
    /// the value range into the colour axis.
    fn update_axis_max_min(&self, sink: &mut AxisRangeSink<'_>) {
        let c = &self.series;
        let (xl, yl) = (sink.axis(c.x_axis_index()).is_some_and(|a| a.is_logarithmic()), sink.axis(c.y_axis_index()).is_some_and(|a| a.is_logarithmic()));
        if let Some((cx, cy)) = self.cells(xl, yl) {
            let ((x0, x1), (y0, y1)) = (cx.extent(self.data.width()), cy.extent(self.data.height()));
            sink.include_range(c.x_axis_index(), x0, x1);
            sink.include_range(c.y_axis_index(), y0, y1);
        }
        if let Ok(Some(ci)) = crate::axes::find_color_axis(sink.axes(), &self.color_axis_key) {
            sink.include_range(Some(ci), self.computed.min_value, self.computed.max_value);
        }
    }

    fn render(&mut self, rc: &mut dyn RenderContext, ctx: &PlotContext<'_>) -> Result<(), PlotterError> {
        let (Some(x), Some(y)) = (ctx.axis(self.series.x_axis_index()), ctx.axis(self.series.y_axis_index())) else {
            return Err(PlotterError::new("a heat map was rendered without its axes; call model.update(true) after changing the model"));
        };
        let (ci, axis, color) = color_axis_of(ctx, &self.color_axis_key)?.ok_or_else(|| no_color_axis("heat map"))?;
        self.computed.color_axis = Some(ci);
        if self.data.is_empty() {
            return Ok(());
        }
        let Some(l) = self.layout(x, y) else { return Ok(()) };
        let (w, h) = (self.data.width(), self.data.height());
        let mode = self.series.element.edge_rendering_mode;
        let clip = ctx.clipping_rect(self.series.x_axis_index(), self.series.y_axis_index());
        // The cells that can reach the clip (bounded work: a zoomed-in view of a large grid
        // visits the cells in view, not all of them; each is still checked against the clip).
        let (ci_range, cj_range) = if clip.is_some() { (visible_cells(&l.cx, w, x), visible_cells(&l.cy, h, y)) } else { (0..w, 0..h) };
        match self.render_method {
            HeatMapRenderMethod::Bitmap => {
                self.refresh_image(&l, x, y, axis, color);
                if let Some((_, img)) = &self.computed.image {
                    let p = x.transform_xy(l.cx.at(0.0), l.cy.at(0.0), y);
                    let q = x.transform_xy(l.cx.at(w as f64), l.cy.at(h as f64), y);
                    let r = PlotterRect::create(p.x, p.y, q.x, q.y);
                    rc.draw_image(img, 0.0, 0.0, img.width() as f64, img.height() as f64, r.left, r.top, r.width, r.height, 1.0, self.interpolate);
                }
            }
            HeatMapRenderMethod::Rectangles => {
                for i in ci_range.clone() {
                    for j in cj_range.clone() {
                        let r = self.cell_rect(&l, x, y, i, j);
                        if clip.is_some_and(|c| !overlaps(&c, &r)) {
                            continue;
                        }
                        rc.draw_rectangle(r, color.get_color(self.data[(i, j)]), PlotterColors::UNDEFINED, 0.0, mode);
                    }
                }
            }
        }
        let mut error = None;
        if self.label_font_size > 0.0 {
            let d = &ctx.defaults;
            let e = &self.series.element;
            for i in ci_range.clone() {
                for j in cj_range.clone() {
                    let r = self.cell_rect(&l, x, y, i, j);
                    if clip.is_some_and(|c| !overlaps(&c, &r)) {
                        continue;
                    }
                    let v = self.data[(i, j)];
                    let text = match format_number(v, &self.label_format_string) {
                        Ok(t) => t,
                        Err(err) => {
                            error.get_or_insert(err);
                            format_number(v, "").unwrap_or_default()
                        }
                    };
                    let size = relative_label_size(self.label_font_size, r.height, clip);
                    rc.draw_text(r.center(), &text, contrast_color(color.get_color(v)), e.actual_font(d), size, LABEL_FONT_WEIGHT, 0.0, HorizontalAlignment::Center, VerticalAlignment::Middle, None);
                }
            }
        }
        match error {
            Some(e) => Err(PlotterError::new(format!("heat map label_format_string: {}", e.message()))),
            None => Ok(()),
        }
    }

    /// The cell under a point (C# `GetNearestPoint`): with `interpolate` (and `interpolate` on the
    /// series) the point itself with the bilinear value there, else the cell's centre and value;
    /// `None` outside the cells. Item none, index -1, no cross-hair extents (as observed).
    fn get_nearest_point(&self, ctx: &PlotContext<'_>, point: ScreenPoint, interpolate: bool) -> Option<TrackerHitResult> {
        let c = &self.series;
        let (xi, yi) = (c.x_axis_index(), c.y_axis_index());
        let (x, y) = (ctx.axis(xi)?, ctx.axis(yi)?);
        if self.data.is_empty() {
            return None;
        }
        let l = self.layout(x, y)?;
        let (w, h) = (self.data.width() as f64, self.data.height() as f64);
        let dp = x.inverse_transform_xy(point.x, point.y, y);
        let (fi, fj) = (l.cx.fraction(dp.x), l.cy.fraction(dp.y));
        if !(fi >= 0.0 && fi <= w && fj >= 0.0 && fj <= h) {
            return None;
        }
        let (dp, value, position) = if interpolate && self.interpolate {
            (dp, self.interpolated_value(fi, fj), point)
        } else {
            let (i, j) = ((fi.floor() as usize).min(self.data.width() - 1), (fj.floor() as usize).min(self.data.height() - 1));
            let centre = DataPoint::new(l.cx.centre(i), l.cy.centre(j));
            (centre, self.data[(i, j)], x.transform_xy(centre.x, centre.y, y))
        };
        let color_axis = crate::axes::find_color_axis(ctx.axes, &self.color_axis_key).ok().flatten().and_then(|i| ctx.axis(Some(i)));
        let text = value_tracker_text(c, x, y, color_axis_title(color_axis), dp, value, &[]);
        Some(TrackerHitResult { series: None, data_point: dp, item: None, index: -1.0, position, text, line_extents: PlotterRect::default(), x_axis: xi, y_axis: yi })
    }

    /// A point inside the cells hits the heat map, at the point itself (as observed).
    fn hit_test(&self, ctx: &PlotContext<'_>, args: &HitTestArguments) -> Option<ElementHit> {
        self.get_nearest_point(ctx, args.point, true).map(|_| ElementHit { nearest_hit_point: args.point, item: None, index: -1.0 })
    }
}

/// True when two rectangles share some area or touch.
/// The cells along one direction that lie in the axis' visible range, one to spare at each end
/// (everything when that range cannot be placed in the cells).
fn visible_cells(cells: &CellAxis, n: usize, axis: &dyn Axis) -> std::ops::Range<usize> {
    let c = axis.common();
    let (a, b) = (cells.fraction(c.clip_minimum()), cells.fraction(c.clip_maximum()));
    if !(a.is_finite() && b.is_finite()) {
        return 0..n;
    }
    let lo = (a.min(b).floor() - 1.0).max(0.0);
    let hi = (a.max(b).ceil() + 1.0).min(n as f64);
    if lo < hi {
        lo as usize..hi as usize
    } else {
        0..0
    }
}

