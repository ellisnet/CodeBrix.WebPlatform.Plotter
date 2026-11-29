//! What the controller tests share: a fake view that logs what the controller asks of it, the
//! model the observation program uses, and a polyline series with a screen-space nearest-point
//! search (so the tracker tests do not depend on a particular series' implementation).

use std::any::Any;

use crate::axes::{AxisPosition, LinearAxis};
use crate::rendering::{RecordingRenderContext, RenderContext};
use crate::series::{LineSeries, Series, SeriesCommon};
use crate::{
    CursorType, DataPoint, PlotContext, PlotModel, PlotView, PlotterError, PlotterMouseButton, PlotterMouseDownEventArgs, PlotterMouseEventArgs, PlotterMouseWheelEventArgs,
    PlotterModifierKeys, PlotterRect, ScreenPoint, SharedPlotModel, TrackerHitResult,
};

/// The view's size, as in the observation program.
pub(super) const WIDTH: f64 = 600.0;
pub(super) const HEIGHT: f64 = 400.0;

/// A view that draws at once on every invalidation (as the observation program's fake view
/// does) and logs every call in the observation program's words.
pub(super) struct FakeView {
    pub(super) model: SharedPlotModel,
    pub(super) log: Vec<String>,
    pub(super) tracker: Option<TrackerHitResult>,
    pub(super) zoom_rectangle: Option<PlotterRect>,
    pub(super) cursor: CursorType,
    pub(super) clipboard: String,
}

impl FakeView {
    pub(super) fn new(model: PlotModel) -> FakeView {
        let v = FakeView {
            model: SharedPlotModel::new(model),
            log: Vec::new(),
            tracker: None,
            zoom_rectangle: None,
            cursor: CursorType::Default,
            clipboard: String::new(),
        };
        v.draw(true);
        v.model.take_invalidation();
        v
    }

    pub(super) fn draw(&self, update_data: bool) {
        let mut m = self.model.borrow_mut();
        m.update(update_data);
        let mut rc = RecordingRenderContext::new();
        m.render(&mut rc as &mut dyn RenderContext, PlotterRect::new(0.0, 0.0, WIDTH, HEIGHT));
    }

    /// The log since the last call, joined as the observation program prints it.
    pub(super) fn take_log(&mut self) -> String {
        let s = self.log.join("; ");
        self.log.clear();
        s
    }

    /// Every axis' actual (minimum, maximum).
    pub(super) fn ranges(&self) -> Vec<(f64, f64)> {
        self.model.read(|m| m.axes.iter().map(|a| (a.common().actual_minimum(), a.common().actual_maximum())).collect())
    }
}

impl PlotView for FakeView {
    fn actual_model(&self) -> Option<SharedPlotModel> {
        Some(self.model.clone())
    }

    fn client_area(&self) -> PlotterRect {
        PlotterRect::new(0.0, 0.0, WIDTH, HEIGHT)
    }

    fn invalidate_plot(&mut self, update_data: bool) {
        self.log.push(format!("invalidate {}", if update_data { "True" } else { "False" }));
        self.model.invalidate_plot(update_data);
        self.draw(update_data);
        self.model.take_invalidation();
    }

    fn show_tracker(&mut self, h: TrackerHitResult) {
        self.log.push(format!("tracker dp=({},{}) pos=({},{}) index={}", h.data_point.x, h.data_point.y, h.position.x, h.position.y, h.index));
        self.tracker = Some(h);
    }

    fn hide_tracker(&mut self) {
        self.log.push("hidetracker".into());
        self.tracker = None;
    }

    fn show_zoom_rectangle(&mut self, r: PlotterRect) {
        self.log.push(format!("zoomrect [{},{},{},{}]", r.left, r.top, r.width, r.height));
        self.zoom_rectangle = Some(r);
    }

    fn hide_zoom_rectangle(&mut self) {
        self.log.push("hidezoom".into());
        self.zoom_rectangle = None;
    }

    fn set_cursor_type(&mut self, cursor_type: CursorType) {
        self.log.push(format!("cursor {cursor_type:?}"));
        self.cursor = cursor_type;
    }

    fn set_clipboard_text(&mut self, text: &str) {
        self.log.push("clipboard".into());
        self.clipboard = text.to_string();
    }
}

/// The observation program's points: x 0..=10, y = (x - 5)^2.
pub(super) fn parabola() -> Vec<DataPoint> {
    (0..=10).map(|i| DataPoint::new(i as f64, ((i - 5) * (i - 5)) as f64)).collect()
}

/// The observation program's model: a bottom and a left linear axis and one line series.
pub(super) fn line_model() -> PlotModel {
    let mut m = PlotModel::default();
    m.axes.push(LinearAxis::new(AxisPosition::Bottom));
    m.axes.push(LinearAxis::new(AxisPosition::Left));
    m.series.push(LineSeries::from_points(parabola()));
    m
}

/// The line model with FIXED plot margins, so the plot area does not move when the axis labels
/// change width (for tests that follow a data point on screen across several layouts).
pub(super) fn fixed_margin_model() -> PlotModel {
    let mut m = line_model();
    m.plot_margins = crate::PlotterThickness::new(40.0, 10.0, 10.0, 30.0);
    m
}

/// The same model with the tracker test series instead of the line series.
pub(super) fn polyline_model(series: Vec<Vec<DataPoint>>) -> PlotModel {
    let mut m = PlotModel::default();
    m.axes.push(LinearAxis::new(AxisPosition::Bottom));
    m.axes.push(LinearAxis::new(AxisPosition::Left));
    for points in series {
        m.series.push(PolylineSeries { series: SeriesCommon::default(), points });
    }
    m
}

/// A series drawn as a polyline whose nearest point is searched in screen space: the nearest
/// data point, or (interpolated) the nearest point on a segment with its data point interpolated
/// linearly - the .NET line series' observed answers.
#[derive(Clone, Debug)]
pub(super) struct PolylineSeries {
    pub(super) series: SeriesCommon,
    pub(super) points: Vec<DataPoint>,
}

impl Series for PolylineSeries {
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
        let PolylineSeries { series, points } = self;
        series.set_data_extent_from_points(points.iter());
    }
    fn render(&mut self, _rc: &mut dyn RenderContext, _ctx: &PlotContext<'_>) -> Result<(), PlotterError> {
        Ok(())
    }
    fn get_nearest_point(&self, ctx: &PlotContext<'_>, point: ScreenPoint, interpolate: bool) -> Option<TrackerHitResult> {
        let c = self.common();
        let x = ctx.axis(c.x_axis_index())?;
        let y = ctx.axis(c.y_axis_index())?;
        let screen: Vec<ScreenPoint> = self.points.iter().map(|p| x.transform_xy(p.x, p.y, y)).collect();
        let mut best: Option<(f64, DataPoint, ScreenPoint, f64)> = None;
        if interpolate {
            for i in 0..screen.len().saturating_sub(1) {
                let (a, b) = (screen[i], screen[i + 1]);
                let (dx, dy) = (b.x - a.x, b.y - a.y);
                let l2 = dx * dx + dy * dy;
                let t = if l2 > 0.0 { (((point.x - a.x) * dx + (point.y - a.y) * dy) / l2).clamp(0.0, 1.0) } else { 0.0 };
                let sp = ScreenPoint::new(a.x + t * dx, a.y + t * dy);
                let d = sp.distance_to(point);
                if best.is_none_or(|b| d < b.0) {
                    let (p0, p1) = (self.points[i], self.points[i + 1]);
                    best = Some((d, DataPoint::new(p0.x + t * (p1.x - p0.x), p0.y + t * (p1.y - p0.y)), sp, i as f64 + t));
                }
            }
        } else {
            for (i, sp) in screen.iter().enumerate() {
                let d = sp.distance_to(point);
                if best.is_none_or(|b| d < b.0) {
                    best = Some((d, self.points[i], *sp, i as f64));
                }
            }
        }
        best.map(|(_, dp, sp, index)| TrackerHitResult {
            data_point: dp,
            position: sp,
            index,
            item: Some(index.round() as usize),
            x_axis: c.x_axis_index(),
            y_axis: c.y_axis_index(),
            ..Default::default()
        })
    }
}

/// Asserts that a value is the observed one (to 1e-9 of its size).
pub(super) fn assert_close(actual: f64, expected: f64, what: &str) {
    let tol = 1e-9 * expected.abs().max(1.0);
    assert!((actual - expected).abs() <= tol, "{what}: {actual} is not {expected}");
}

/// Asserts every axis' range against the observed ones.
pub(super) fn assert_ranges(view: &FakeView, expected: &[(f64, f64)], what: &str) {
    let r = view.ranges();
    assert_eq!(r.len(), expected.len(), "{what}: axis count");
    for (i, (a, e)) in r.iter().zip(expected).enumerate() {
        assert_close(a.0, e.0, &format!("{what}: axis {i} minimum"));
        assert_close(a.1, e.1, &format!("{what}: axis {i} maximum"));
    }
}

/// The starting ranges of the observation program's model in 600 x 400.
pub(super) const START: [(f64, f64); 2] = [(-0.1, 10.1), (-0.25, 25.25)];

pub(super) fn p(x: f64, y: f64) -> ScreenPoint {
    ScreenPoint::new(x, y)
}

pub(super) fn down(x: f64, y: f64, button: PlotterMouseButton, modifiers: PlotterModifierKeys, clicks: u32) -> PlotterMouseDownEventArgs {
    PlotterMouseDownEventArgs::new(p(x, y), button, clicks, modifiers)
}

pub(super) fn left(x: f64, y: f64) -> PlotterMouseDownEventArgs {
    down(x, y, PlotterMouseButton::Left, PlotterModifierKeys::NONE, 1)
}

pub(super) fn mv(x: f64, y: f64) -> PlotterMouseEventArgs {
    PlotterMouseEventArgs::new(p(x, y), PlotterModifierKeys::NONE)
}

pub(super) fn wheel(x: f64, y: f64, delta: i32, modifiers: PlotterModifierKeys) -> PlotterMouseWheelEventArgs {
    PlotterMouseWheelEventArgs::new(p(x, y), delta, modifiers)
}
