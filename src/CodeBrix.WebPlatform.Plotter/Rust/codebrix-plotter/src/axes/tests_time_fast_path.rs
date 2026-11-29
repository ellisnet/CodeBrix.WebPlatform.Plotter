//! The large-data fast path on the date / time and time-span axes: both are the base
//! linear axis in every per-point member, so they answer `Axis::linear_transform` - and a model
//! drawn on them gives the SAME draw calls and ranges, to the last bit, as on a wrapper of the same
//! axis that does not offer the fast path (every member handed on, `linear_transform` left `None`).

use std::any::Any;

use super::color_axis_bar::delegate_axis_members;
use super::{Axis, AxisPosition, DateTimeAxis, TimeSpanAxis};
use crate::rendering::{DrawCall, RecordingRenderContext};
use crate::series::LineSeries;
use crate::{DataPoint, PlotModel, PlotterRect};

/// An axis handed on member for member, without `linear_transform` (the general path).
struct Slow<A: Axis> {
    inner: A,
}

impl<A: Axis + 'static> Axis for Slow<A> {
    delegate_axis_members!(inner);
    fn as_any(&self) -> &dyn Any {
        self
    }
    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }
}

/// A sorted series with gaps, spikes and an undefined point, on day / second numbers.
fn points(scale: f64) -> Vec<DataPoint> {
    (0..5_000)
        .map(|i| {
            let x = 45_000.0 + i as f64 * scale;
            let y = (i as f64 * 0.013).sin() * 30.0 + if i % 211 == 0 { 1.0e6 } else { 0.0 };
            if i % 397 == 5 {
                DataPoint::new(x, f64::NAN)
            } else {
                DataPoint::new(x, y)
            }
        })
        .collect()
}

fn draw(model: &mut PlotModel) -> (Vec<DrawCall>, Vec<(f64, f64)>) {
    model.update(true);
    let mut rc = RecordingRenderContext::new();
    model.render(&mut rc, PlotterRect::new(0.0, 0.0, 640.0, 400.0));
    let ranges = model.axes.iter().map(|a| (a.common().actual_minimum(), a.common().actual_maximum())).collect();
    (rc.calls, ranges)
}

fn compare(fast: &mut PlotModel, slow: &mut PlotModel) {
    let (fc, fr) = draw(fast);
    let (sc, sr) = draw(slow);
    assert_eq!(fr.iter().map(|r| (r.0.to_bits(), r.1.to_bits())).collect::<Vec<_>>(), sr.iter().map(|r| (r.0.to_bits(), r.1.to_bits())).collect::<Vec<_>>());
    assert_eq!(fc.len(), sc.len());
    assert_eq!(format!("{fc:?}"), format!("{sc:?}"));
}

#[test]
fn a_date_time_axis_takes_the_fast_path_with_the_same_drawing_to_the_last_bit() {
    for (xs, ys) in [(AxisPosition::Bottom, AxisPosition::Left), (AxisPosition::Left, AxisPosition::Bottom)] {
        let build = |slow: bool| {
            let mut m = PlotModel::new();
            let (mut x, mut y) = (DateTimeAxis::new(xs), DateTimeAxis::new(ys));
            x.axis.key = "x".into();
            y.axis.key = "y".into();
            if slow {
                m.axes.push(Slow { inner: x });
                m.axes.push(Slow { inner: y });
            } else {
                m.axes.push(x);
                m.axes.push(y);
            }
            let mut s = LineSeries::from_points(points(0.01));
            s.x_axis_key = "x".into();
            s.y_axis_key = "y".into();
            m.series.push(s);
            m
        };
        let (mut fast, mut slow) = (build(false), build(true));
        compare(&mut fast, &mut slow);
        let a = &fast.axes[0];
        let (scale, offset) = a.linear_transform().expect("the date / time axis answers the fast path");
        assert_eq!((scale.to_bits(), offset.to_bits()), (a.common().scale().to_bits(), a.common().offset().to_bits()));
        assert!(slow.axes[0].linear_transform().is_none());
    }
}

#[test]
fn a_time_span_axis_takes_the_fast_path_with_the_same_drawing_to_the_last_bit() {
    let build = |slow: bool| {
        let mut m = PlotModel::new();
        let (mut x, y) = (TimeSpanAxis::new(AxisPosition::Bottom), TimeSpanAxis::new(AxisPosition::Left));
        x.zoom_range(45_010.0, 45_030.0);
        if slow {
            m.axes.push(Slow { inner: x });
            m.axes.push(Slow { inner: y });
        } else {
            m.axes.push(x);
            m.axes.push(y);
        }
        m.series.push(LineSeries::from_points(points(7.5)));
        m
    };
    let (mut fast, mut slow) = (build(false), build(true));
    compare(&mut fast, &mut slow);
    assert!(fast.axes[1].linear_transform().is_some());
}
