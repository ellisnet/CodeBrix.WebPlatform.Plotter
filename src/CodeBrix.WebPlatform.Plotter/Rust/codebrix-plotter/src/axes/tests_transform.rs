//! Transforms, pan and zoom against the .NET library (observed,
//! `out_pz2.txt`, `out_panzoom.txt`): a model of x 0..10, y 0..100 rendered at
//! 600 x 400 (x actual -0.1..10.1, y -1..101).

use super::*;
use crate::rendering::RecordingRenderContext;
use crate::series::LineSeries;
use crate::{DataPoint, PlotModel, PlotterRect, ScreenPoint};

fn fresh(cx: impl FnOnce(&mut LinearAxis)) -> PlotModel {
    let mut m = PlotModel::new();
    let mut x = LinearAxis::new(AxisPosition::Bottom);
    cx(&mut x);
    m.axes.push(x);
    m.axes.push(LinearAxis::new(AxisPosition::Left));
    m.series.push(LineSeries::from_points([DataPoint::new(0.0, 0.0), DataPoint::new(10.0, 100.0)]));
    m.update(true);
    relayout(&mut m);
    m
}

fn relayout(m: &mut PlotModel) {
    m.render(&mut RecordingRenderContext::new(), PlotterRect::new(0.0, 0.0, 600.0, 400.0));
}

fn range(m: &PlotModel, i: usize) -> (f64, f64) {
    let c = m.axes[i].common();
    (c.actual_minimum(), c.actual_maximum())
}

fn assert_range(label: &str, got: (f64, f64), want: (f64, f64)) {
    let ok = |a: f64, b: f64| (a - b).abs() <= 1e-12 * a.abs().max(b.abs()).max(1.0);
    assert!(ok(got.0, want.0) && ok(got.1, want.1), "{label}: got {got:?}, .NET {want:?}");
}

#[test]
fn transforms_match_the_observed_values() {
    let m = fresh(|_| {});
    let (x, y) = (&m.axes[0], &m.axes[1]);
    assert!((x.transform(5.0) - 312.7).abs() < 1e-9);
    assert!((x.inverse_transform(300.0) - 4.7619625137816985).abs() < 1e-9);
    assert!((y.transform(50.0) - 190.90000000000003).abs() < 1e-9);
    assert!((y.inverse_transform(100.0) - 76.38531587933979).abs() < 1e-9);
    let p = x.transform_xy(5.0, 50.0, y);
    assert!((p.x - 312.7).abs() < 1e-9 && (p.y - 190.90000000000003).abs() < 1e-9);
    let d = x.inverse_transform_xy(312.7, 190.9, y);
    assert!((d.x - 5.0).abs() < 1e-9 && (d.y - 50.0).abs() < 1e-9);
    let r = fresh(|x| {
        x.start_position = 1.0;
        x.end_position = 0.0;
    });
    assert!((r.axes[0].transform(5.0) - 312.7000000000001).abs() < 1e-9);
    assert!((r.axes[0].transform(0.0) - 579.464705882353).abs() < 1e-9);
    assert!(r.axes[0].common().scale() < 0.0);
}

#[test]
fn zooms_match_the_observed_ranges() {
    type Op = fn(&mut PlotModel);
    let rows: [(&str, Op, (f64, f64)); 6] = [
        ("ZoomAtCenter(2)", |m| m.axes[0].zoom_at_center(2.0), (2.45, 7.55)),
        ("ZoomAtCenter(0.5)", |m| m.axes[0].zoom_at_center(0.5), (-5.199999999999999, 15.2)),
        ("ZoomAt(2, 3)", |m| m.axes[0].zoom_at(2.0, 3.0), (1.45, 6.55)),
        ("ZoomAt(0.25, 8)", |m| m.axes[0].zoom_at(0.25, 8.0), (-24.4, 16.4)),
        ("Zoom(100)", |m| m.axes[0].zoom(100.0), (2.2790000000000004, 7.721)),
        ("Zoom(6, 2)", |m| m.axes[0].zoom_range(6.0, 2.0), (2.0, 6.0)),
    ];
    for (label, op, want) in rows {
        let mut m = fresh(|_| {});
        op(&mut m);
        assert_range(label, range(&m, 0), want);
        m.update(false);
        relayout(&mut m);
        assert_range(&format!("{label} after update(false)"), range(&m, 0), want);
    }
    // After a zoom the transform is consistent at once (C# leaves the offset stale until the next
    // layout; here it is recomputed).
    let mut m = fresh(|_| {});
    m.axes[0].zoom_at_center(2.0);
    assert!((m.axes[0].transform(2.45) - m.axes[0].common().screen_min().x).abs() < 1e-9);
    relayout(&mut m);
    assert!((m.axes[0].common().scale() - 107.41176470588235).abs() < 1e-9);
    assert!((m.axes[0].common().offset() - 2.0720153340635274).abs() < 1e-9);
}

#[test]
fn pans_match_the_observed_ranges() {
    let mut m = fresh(|_| {});
    m.axes[0].pan_points(ScreenPoint::new(100.0, 10.0), ScreenPoint::new(160.0, 90.0));
    assert_range("Pan(points)", range(&m, 0), (-1.2245865490628447, 8.975413450937156));
    let mut m = fresh(|_| {});
    m.axes[0].pan(50.0);
    m.axes[0].reset();
    assert_range("Pan then Reset", range(&m, 0), (-0.1, 10.1));
    let mut m = fresh(|x| {
        x.start_position = 1.0;
        x.end_position = 0.0;
    });
    m.axes[0].pan(50.0);
    assert_range("reversed Pan(50)", range(&m, 0), (0.8371554575523705, 11.03715545755237));
}

#[test]
fn a_pan_survives_updates_until_reset() {
    let mut m = fresh(|_| {});
    {
        let x = m.axes.get_as_mut::<LinearAxis>(0).unwrap();
        x.minimum = 2.0;
        x.maximum = 6.0;
        x.pan(50.0);
    }
    m.update(true);
    assert_range("explicit ends then Pan(50), update(true)", range(&m, 0), (-1.0371554575523705, 9.16284454244763));
    m.axes[0].reset();
    m.update(true);
    assert_range("reset, update(true)", range(&m, 0), (2.0, 6.0));
}

#[test]
fn limits_bound_pans_and_zooms_as_observed() {
    let abs = |x: &mut LinearAxis| {
        x.absolute_minimum = -1.0;
        x.absolute_maximum = 12.0;
    };
    type Op = fn(&mut PlotModel);
    let rows: [(&str, Op, (f64, f64)); 4] = [
        ("ZoomAtCenter(0.1)", |m| m.axes[0].zoom_at_center(0.1), (-1.0, 12.0)),
        ("ZoomAt(0.5, 11)", |m| m.axes[0].zoom_at(0.5, 11.0), (-1.0, 9.2)),
        ("Zoom(-5, 20)", |m| m.axes[0].zoom_range(-5.0, 20.0), (-1.0, 12.0)),
        ("Pan(-500)", |m| m.axes[0].pan(-500.0), (1.8000000000000007, 12.0)),
    ];
    for (label, op, want) in rows {
        let mut m = fresh(abs);
        op(&mut m);
        assert_range(&format!("abs -1..12 {label}"), range(&m, 0), want);
    }
    let min_range = |x: &mut LinearAxis| x.minimum_range = 4.0;
    let rows: [(&str, Op, (f64, f64)); 3] = [
        ("ZoomAtCenter(10)", |m| m.axes[0].zoom_at_center(10.0), (3.0, 7.0)),
        ("ZoomAt(10, 9)", |m| m.axes[0].zoom_at(10.0, 9.0), (6.6, 10.6)),
        ("Zoom(1, 2)", |m| m.axes[0].zoom_range(1.0, 2.0), (-0.5, 3.5)),
    ];
    for (label, op, want) in rows {
        let mut m = fresh(min_range);
        op(&mut m);
        assert_range(&format!("minrange 4 {label}"), range(&m, 0), want);
    }
    let mut m = fresh(|x| x.maximum_range = 8.0);
    assert_range("maxrange 8", range(&m, 0), (1.0, 9.0));
    m.axes[0].zoom_at_center(0.1);
    assert_range("maxrange 8 ZoomAtCenter(0.1)", range(&m, 0), (1.0, 9.0));
    m.axes[0].zoom_range(0.0, 100.0);
    assert_range("maxrange 8 Zoom(0, 100)", range(&m, 0), (46.0, 54.0));
}

#[test]
fn disabled_pan_and_zoom_do_nothing() {
    let mut m = fresh(|x| x.is_zoom_enabled = false);
    m.axes[0].zoom_at_center(2.0);
    m.axes[0].zoom_range(1.0, 2.0);
    m.axes[0].zoom_at(2.0, 1.0);
    assert_range("zoom disabled", range(&m, 0), (-0.1, 10.1));
    m.axes[0].pan(30.0);
    assert_range("zoom disabled, pan", range(&m, 0), (-0.6622932745314223, 9.537706725468578));
    let mut m = fresh(|x| x.is_pan_enabled = false);
    m.axes[0].pan(30.0);
    assert_range("pan disabled", range(&m, 0), (-0.1, 10.1));
    m.axes[0].zoom_at_center(2.0);
    assert_range("pan disabled, zoom", range(&m, 0), (2.45, 7.55));
}

#[test]
fn whole_model_pan_zoom_and_reset() {
    let mut m = fresh(|_| {});
    m.zoom_all_axes(2.0);
    assert_range("ZoomAllAxes x", range(&m, 0), (2.45, 7.55));
    assert_range("ZoomAllAxes y", range(&m, 1), (24.5, 75.5));
    let mut m = fresh(|_| {});
    m.pan_all_axes(20.0, -10.0);
    assert_range("PanAllAxes x", range(&m, 0), (-0.4748621830209482, 9.725137816979052));
    assert_range("PanAllAxes y", range(&m, 1), (-3.902675014228799, 98.0973249857712));
    m.reset_all_axes();
    m.update(false);
    assert_range("ResetAllAxes", range(&m, 0), (-0.1, 10.1));
}

#[test]
fn meaningless_zooms_are_ignored() {
    // C# shows ranges of 100 from the value for these; this crate leaves the range alone.
    for op in [|a: &mut dyn Axis| a.zoom(-100.0), |a: &mut dyn Axis| a.zoom_range(3.0, 3.0), |a: &mut dyn Axis| a.zoom_at(0.0, 3.0), |a: &mut dyn Axis| a.zoom_at(f64::NAN, 3.0), |a: &mut dyn Axis| a.pan(f64::NAN)] {
        let mut m = fresh(|_| {});
        op(&mut m.axes[0]);
        assert_range("ignored", range(&m, 0), (-0.1, 10.1));
    }
}
