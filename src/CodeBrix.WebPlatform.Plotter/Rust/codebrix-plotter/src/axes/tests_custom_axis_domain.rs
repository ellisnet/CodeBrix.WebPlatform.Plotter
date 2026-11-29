//! An axis of an application's own at the edge of its domain: the trait's
//! default pan and zoom through the axis' own transform never take an end to a value the axis
//! cannot show, never swap the ends, and never zoom while panning - also with an inverse that is
//! not monotonic (a square root's inverse that squares a negative root back to a positive value).

use std::any::Any;

use super::{defaults, Axis, AxisCommon, AxisPosition, LinearAxis};
use crate::rendering::RecordingRenderContext;
use crate::series::LineSeries;
use crate::{DataPoint, PlotModel, PlotterRect, ScreenPoint};

/// A square-root axis; `monotonic` false is the old documented example (its inverse squares a
/// negative square root back to a positive value).
struct SqrtAxis {
    axis: AxisCommon,
    monotonic: bool,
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
        let u = if self.monotonic { x.signum() * x.abs().sqrt() } else { x.max(0.0).sqrt() };
        (u - self.axis.offset()) * self.axis.scale()
    }
    fn inverse_transform(&self, sx: f64) -> f64 {
        let u = sx / self.axis.scale() + self.axis.offset();
        if self.monotonic {
            u * u.abs()
        } else {
            u.powi(2)
        }
    }
}

fn model(monotonic: bool) -> PlotModel {
    let mut model = PlotModel::new();
    model.axes.push(LinearAxis::new(AxisPosition::Bottom));
    model.axes.push(SqrtAxis { axis: AxisCommon::at(AxisPosition::Left), monotonic });
    model.series.push(LineSeries::from_points((0..=10).map(|i| DataPoint::new(i as f64, (i * i) as f64))));
    model.update(true);
    let mut rc = RecordingRenderContext::new();
    model.render(&mut rc, PlotterRect::new(0.0, 0.0, 400.0, 300.0));
    model
}

/// The axis' range in square-root space (what its screen length shows).
fn root_width(a: &dyn Axis) -> f64 {
    let c = a.common();
    c.actual_maximum().max(0.0).sqrt() - c.actual_minimum().max(0.0).sqrt()
}

#[test]
fn panning_a_custom_axis_past_the_edge_of_its_domain_stops_there_and_never_zooms() {
    for monotonic in [false, true] {
        let mut model = model(monotonic);
        let y = &mut model.axes[1];
        // Down first (higher values), so that the whole range is inside the domain.
        y.pan_points(ScreenPoint::new(200.0, 150.0), ScreenPoint::new(200.0, 200.0));
        let width = root_width(&*y);
        for step in 0..8 {
            let before = (y.common().actual_minimum(), y.common().actual_maximum());
            // Drag the content UP by 40 px: lower values, the bottom end towards and past 0.
            y.pan_points(ScreenPoint::new(200.0, 150.0), ScreenPoint::new(200.0, 110.0));
            let after = (y.common().actual_minimum(), y.common().actual_maximum());
            println!("monotonic {monotonic}, step {step}: {before:?} -> {after:?}");
            assert!(after.0 >= -1e-9 && after.0 < after.1, "step {step}: {after:?}");
            assert!((root_width(&*y) - width).abs() < 1e-6 * width, "step {step}: the pan zoomed ({} -> {})", width, root_width(&*y));
        }
        // At the edge now: the bottom end is 0 (within a hair) and a further pan changes nothing.
        let at_edge = (y.common().actual_minimum(), y.common().actual_maximum());
        assert!(at_edge.0.abs() < 1e-6, "{at_edge:?}");
        y.pan_points(ScreenPoint::new(200.0, 150.0), ScreenPoint::new(200.0, 110.0));
        assert_eq!((y.common().actual_minimum(), y.common().actual_maximum()), at_edge);
        // Zooming out about the bottom keeps the bottom inside the domain and shows more above.
        y.zoom_at(0.5, at_edge.0);
        let zoomed = (y.common().actual_minimum(), y.common().actual_maximum());
        println!("zoom out about the bottom: {at_edge:?} -> {zoomed:?}");
        assert!(zoomed.0 >= -1e-9 && zoomed.1 > at_edge.1 * 1.5, "{zoomed:?}");
        // Zooming out about the middle: the bottom stops at the edge, the top still moves out.
        let before = zoomed;
        y.zoom_at_center(0.5);
        let after = (y.common().actual_minimum(), y.common().actual_maximum());
        assert!(after.0 >= -1e-9 && after.1 > before.1, "{before:?} -> {after:?}");
    }
}

#[test]
fn a_pan_within_the_domain_is_exactly_what_it_was() {
    // Nothing near the edge: the content follows the pointer exactly, both directions.
    let mut model = model(true);
    let y = &mut model.axes[1];
    y.zoom_range(25.0, 81.0);
    let grabbed = y.inverse_transform(150.0);
    y.pan_points(ScreenPoint::new(200.0, 150.0), ScreenPoint::new(200.0, 170.0));
    assert!((y.transform(grabbed) - 170.0).abs() < 1e-6);
    y.pan_points(ScreenPoint::new(200.0, 170.0), ScreenPoint::new(200.0, 130.0));
    assert!((y.transform(grabbed) - 130.0).abs() < 1e-6);
}
