//! An axis of an application's own that overrides only `transform`, `inverse_transform` and
//! `update_transform` (a square-root axis, as the demo's custom axis and the `axes::defaults`
//! example), driven through the `PlotController` - pan by drag, wheel zoom, reset - with the
//! trait's DEFAULT pan / zoom / reset bodies (`AxisCommon::set_view_range`, and the defaults
//! going through the axis' own transform).

use std::any::Any;

use super::{defaults, Axis, AxisCommon, AxisPosition, LinearAxis};
use crate::rendering::{RecordingRenderContext, RenderContext};
use crate::series::LineSeries;
use crate::{
    CursorType, DataPoint, PlotController, PlotModel, PlotView, PlotterKey, PlotterKeyEventArgs, PlotterModifierKeys, PlotterMouseButton, PlotterMouseDownEventArgs, PlotterMouseEventArgs,
    PlotterMouseWheelEventArgs, PlotterRect, ScreenPoint, SharedPlotModel, TrackerHitResult,
};

/// screen = (sqrt(value) - offset) * scale.
#[derive(Debug)]
struct SqrtAxis {
    axis: AxisCommon,
}

impl Axis for SqrtAxis {
    fn common(&self) -> &AxisCommon {
        &self.axis
    }
    fn common_mut(&mut self) -> &mut AxisCommon {
        &mut self.axis
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }
    fn is_valid_value(&self, v: f64) -> bool {
        v >= 0.0 && self.axis.is_valid_value_default(v)
    }
    fn update_transform(&mut self, plot_area: PlotterRect) {
        let c = &mut self.axis;
        defaults::update_transform(c, plot_area);
        let (lo, hi) = (c.actual_minimum().max(0.0).sqrt(), c.actual_maximum().max(0.0).sqrt());
        let (da, db) = c.data_screen_range();
        let scale = (db - da) / (hi - lo);
        c.set_scale_and_offset(scale, lo - da / scale);
        let (min, max) = (c.actual_minimum(), c.actual_maximum());
        c.set_clip_range(min, max);
    }
    fn transform(&self, x: f64) -> f64 {
        (x.max(0.0).sqrt() - self.axis.offset()) * self.axis.scale()
    }
    fn inverse_transform(&self, sx: f64) -> f64 {
        (sx / self.axis.scale() + self.axis.offset()).powi(2)
    }
}

/// A view that draws at once on every invalidation (the controller tests' fake view, cut down).
struct View {
    model: SharedPlotModel,
}

impl View {
    fn draw(&self) {
        let mut m = self.model.borrow_mut();
        m.update(false);
        let mut rc = RecordingRenderContext::new();
        m.render(&mut rc as &mut dyn RenderContext, PlotterRect::new(0.0, 0.0, 600.0, 400.0));
    }
    fn y(&self) -> (f64, f64, f64, f64) {
        self.model.read(|m| {
            let a = &m.axes[1];
            (a.common().actual_minimum(), a.common().actual_maximum(), a.transform(25.0), a.inverse_transform(200.0))
        })
    }
    fn screen_of(&self, v: f64) -> f64 {
        self.model.read(|m| m.axes[1].transform(v))
    }
    fn value_at(&self, s: f64) -> f64 {
        self.model.read(|m| m.axes[1].inverse_transform(s))
    }
}

impl PlotView for View {
    fn actual_model(&self) -> Option<SharedPlotModel> {
        Some(self.model.clone())
    }
    fn client_area(&self) -> PlotterRect {
        PlotterRect::new(0.0, 0.0, 600.0, 400.0)
    }
    fn invalidate_plot(&mut self, update_data: bool) {
        self.model.invalidate_plot(update_data);
        self.draw();
        self.model.take_invalidation();
    }
    fn show_tracker(&mut self, _h: TrackerHitResult) {}
    fn hide_tracker(&mut self) {}
    fn show_zoom_rectangle(&mut self, _r: PlotterRect) {}
    fn hide_zoom_rectangle(&mut self) {}
    fn set_cursor_type(&mut self, _cursor_type: CursorType) {}
    fn set_clipboard_text(&mut self, _text: &str) {}
}

fn view() -> View {
    let mut m = PlotModel::new();
    m.axes.push(LinearAxis::new(AxisPosition::Bottom));
    m.axes.push(SqrtAxis { axis: AxisCommon::at(AxisPosition::Left) });
    m.series.push(LineSeries::from_points((0..=10).map(|i| DataPoint::new(i as f64, (i * i) as f64))));
    let v = View { model: SharedPlotModel::new(m) };
    v.model.borrow_mut().update(true);
    v.draw();
    v
}

fn close(a: f64, b: f64, what: &str) {
    assert!((a - b).abs() < 1e-6 * (1.0 + b.abs()), "{what}: {a} against {b}");
}

#[test]
fn a_custom_axis_with_its_own_transform_pans_zooms_and_resets_under_the_controller() {
    let mut c = PlotController::new();
    let mut v = view();
    let start = v.y();
    // The default placement put it in the plot area; its own scale is not the linear one.
    assert!(v.model.read(|m| m.axes[1].common().last_plot_area().is_some()));
    // DRAG (the web default pans with the left button) DOWN: the value under the pointer
    // follows it (down, so that the view stays where a square root is defined).
    let grabbed = v.value_at(200.0);
    assert!(c.handle_mouse_down(&mut v, &mut PlotterMouseDownEventArgs::new(ScreenPoint::new(300.0, 200.0), PlotterMouseButton::Left, 1, PlotterModifierKeys::NONE)));
    c.handle_mouse_move(&mut v, &mut PlotterMouseEventArgs::new(ScreenPoint::new(300.0, 250.0), PlotterModifierKeys::NONE));
    c.handle_mouse_up(&mut v, &mut PlotterMouseEventArgs::new(ScreenPoint::new(300.0, 250.0), PlotterModifierKeys::NONE));
    close(v.screen_of(grabbed), 250.0, "the grabbed value under the pointer after the pan");
    assert_ne!(v.y(), start);
    // WHEEL: the value under the pointer stays where it is.
    let under = v.value_at(120.0);
    let before = v.y();
    assert!(c.handle_mouse_wheel(&mut v, &mut PlotterMouseWheelEventArgs::new(ScreenPoint::new(300.0, 120.0), 120, PlotterModifierKeys::NONE)));
    close(v.screen_of(under), 120.0, "the value under the wheel");
    let (lo, hi, _, _) = v.y();
    assert!(hi - lo < before.1 - before.0, "zoomed in: {lo}..{hi}");
    // RESET (A): its own range AND its own scale again.
    assert!(c.handle_key_down(&mut v, &mut PlotterKeyEventArgs::new(PlotterKey::A, PlotterModifierKeys::NONE)));
    let after = v.y();
    for (a, b, what) in [(after.0, start.0, "min"), (after.1, start.1, "max"), (after.2, start.2, "transform(25)"), (after.3, start.3, "inverse(200)")] {
        close(a, b, what);
    }
}

#[test]
fn set_view_range_sets_the_view_without_the_zoom_gate_and_reset_forgets_it() {
    let mut a = SqrtAxis { axis: AxisCommon::at(AxisPosition::Left) };
    a.axis.is_zoom_enabled = false;
    a.update_actual_max_min();
    a.update_transform(PlotterRect::new(0.0, 0.0, 600.0, 400.0));
    assert!(a.axis.set_view_range(16.0, 4.0));
    assert_eq!(a.axis.view_range(), Some((4.0, 16.0)));
    assert_eq!((a.axis.actual_minimum(), a.axis.actual_maximum()), (4.0, 16.0));
    assert!(!a.axis.set_view_range(1.0, 1.0), "no width: refused");
    assert!(!a.axis.set_view_range(f64::NAN, 1.0));
    // The default zoom stays gated; reset places the axis with its own scale again.
    a.zoom_at(2.0, 9.0);
    assert_eq!(a.axis.view_range(), Some((4.0, 16.0)));
    a.update_transform(a.axis.last_plot_area().unwrap());
    a.reset();
    assert_eq!(a.axis.view_range(), None);
    let (da, db) = a.axis.data_screen_range();
    close(a.transform(a.axis.actual_minimum()), da, "own scale after reset (min)");
    close(a.transform(a.axis.actual_maximum()), db, "own scale after reset (max)");
}

