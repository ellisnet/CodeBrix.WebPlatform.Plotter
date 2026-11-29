//! Range resolution against the .NET library (observed, `out_zero.txt`).

use super::*;
use crate::rendering::RecordingRenderContext;
use crate::series::LineSeries;
use crate::{DataPoint, PlotModel, PlotterRect};

/// A model with a bottom and a left linear axis and one line, the y axis set up by `cy`.
fn model_y(ys: [f64; 2], cy: impl FnOnce(&mut LinearAxis)) -> PlotModel {
    let mut m = PlotModel::new();
    m.axes.push(LinearAxis::new(AxisPosition::Bottom));
    let mut y = LinearAxis::new(AxisPosition::Left);
    cy(&mut y);
    m.axes.push(y);
    m.series.push(LineSeries::from_points([DataPoint::new(0.0, ys[0]), DataPoint::new(1.0, ys[1])]));
    m
}

fn y_range(m: &PlotModel) -> (f64, f64) {
    let c = m.axes[1].common();
    (c.actual_minimum(), c.actual_maximum())
}

fn assert_range(label: &str, got: (f64, f64), want: (f64, f64)) {
    let ok = |a: f64, b: f64| (a - b).abs() <= 1e-12 * a.abs().max(b.abs()).max(1.0);
    assert!(ok(got.0, want.0) && ok(got.1, want.1), "{label}: got {got:?}, .NET {want:?}");
}

#[test]
fn a_single_value_expands_as_observed() {
    let rows: [(f64, f64, f64, (f64, f64)); 8] = [
        (5.0, 0.0, 0.0, (2.5, 7.5)),
        (5.0, 0.1, 0.0, (2.0, 7.5)),
        (5.0, 0.0, 0.1, (2.5, 7.75)),
        (5.0, 0.1, 0.1, (2.0227272727272725, 7.75)),
        (0.0, 0.0, 0.0, (-0.5, 0.5)),
        (-4.0, 0.0, 0.0, (-4.5, -3.5)),
        (-4.0, 0.01, 0.01, (-4.509950495049505, -3.495)),
        (100.0, 0.0, 0.0, (50.0, 150.0)),
    ];
    for (v, pmin, pmax, want) in rows {
        let mut m = model_y([v, v], |y| {
            y.minimum_padding = pmin;
            y.maximum_padding = pmax;
        });
        m.update(true);
        assert_range(&format!("v={v} pmin={pmin} pmax={pmax}"), y_range(&m), want);
        m.update(true);
        assert_range("a second update changes nothing", y_range(&m), want);
    }
}

#[test]
fn explicit_ends_and_limits_resolve_as_observed() {
    type Setup = fn(&mut LinearAxis);
    let rows: [(&str, Setup, (f64, f64)); 12] = [
        ("min 5 max 5", |y| {
            y.minimum = 5.0;
            y.maximum = 5.0;
        }, (5.0, 105.0)),
        ("max 5", |y| y.maximum = 5.0, (0.9603960396039604, 5.0)),
        ("min 5", |y| y.minimum = 5.0, (3.505, 103.505)),
        ("min 10 max 0", |y| {
            y.minimum = 10.0;
            y.maximum = 0.0;
        }, (5.0, 105.0)),
        ("min 3", |y| y.minimum = 3.0, (2.505, 102.505)),
        ("max 0.5", |y| y.maximum = 0.5, (0.7524752475247525, 100.75247524752476)),
        ("minrange 4 min 0", |y| {
            y.minimum_range = 4.0;
            y.minimum = 0.0;
        }, (-0.9950000000000001, 3.005)),
        ("minrange 4 absmin 0.5", |y| {
            y.minimum_range = 4.0;
            y.absolute_minimum = 0.5;
        }, (0.5, 4.5)),
        ("abs 1.5..1.8", |y| {
            y.absolute_minimum = 1.5;
            y.absolute_maximum = 1.8;
        }, (1.5, 1.8)),
        ("maxrange 0.5 max 10", |y| {
            y.maximum_range = 0.5;
            y.maximum = 10.0;
        }, (5.205445544554456, 5.705445544554456)),
        ("maxrange 0.5 min -10", |y| {
            y.maximum_range = 0.5;
            y.minimum = -10.0;
        }, (-4.245, -3.745)),
        ("min 0 max 1 absmin 0.5", |y| {
            y.minimum = 0.0;
            y.maximum = 1.0;
            y.absolute_minimum = 0.5;
        }, (0.5, 1.0)),
    ];
    for (label, setup, want) in rows {
        let mut m = model_y([1.0, 2.0], setup);
        m.update(true);
        assert_range(label, y_range(&m), want);
    }
}

#[test]
fn no_data_gives_zero_to_a_hundred() {
    let mut m = PlotModel::new();
    m.axes.push(LinearAxis::new(AxisPosition::Bottom));
    m.update(true);
    let c = m.axes[0].common();
    assert_eq!((c.actual_minimum(), c.actual_maximum()), (0.0, 100.0));
    assert!(c.data_minimum().is_nan());
}

/// The screen numbers of the margin cases, after a render at 600 x 400.
fn rendered(setup: fn(&mut LinearAxis)) -> PlotModel {
    let mut m = model_y([1.0, 2.0], setup);
    m.update(true);
    m.render(&mut RecordingRenderContext::new(), PlotterRect::new(0.0, 0.0, 600.0, 400.0));
    m
}

#[test]
fn margins_and_data_margins_move_the_ends_as_observed() {
    let close = |a: f64, b: f64| (a - b).abs() < 1e-9;
    let m = rendered(|y| {
        y.minimum_data_margin = 30.0;
        y.maximum_data_margin = 30.0;
    });
    let y = &m.axes[1];
    assert!(close(y.transform(1.0), 333.7431372549021) && close(y.transform(2.0), 48.056862745098016), "{} {}", y.transform(1.0), y.transform(2.0));
    assert!(close(y.common().scale(), -285.68627450980404));
    assert!(close(y.common().screen_min().y, 15.199999999999989) && close(y.common().screen_max().y, 366.6));

    let m = rendered(|y| {
        y.minimum_margin = 30.0;
        y.maximum_margin = 30.0;
    });
    let y = &m.axes[1];
    assert!(close(y.transform(1.0), 333.6725490196078), "{}", y.transform(1.0));
    assert!(close(y.common().screen_min().y, 38.0) && close(y.common().screen_max().y, 336.6));
    assert!(close(m.plot_area().top, 8.0), "a maximum margin larger than the label overhang needs no plot margin");

    let m = rendered(|y| {
        y.minimum_data_margin = 30.0;
        y.minimum_margin = 10.0;
    });
    assert!(close(m.axes[1].transform(1.0), 323.5470588235294));
    assert!(close(m.axes[1].common().screen_max().y, 356.6));

    let m = rendered(|y| {
        y.start_position = 1.0;
        y.end_position = 0.0;
        y.minimum_data_margin = 30.0;
    });
    assert!(m.axes[1].common().is_reversed());
    assert!(close(m.axes[1].transform(1.0), 48.35098039215682) && close(m.axes[1].transform(2.0), 363.4490196078432));

    let m = rendered(|y| {
        y.start_position = 0.2;
        y.end_position = 0.7;
    });
    let c = m.axes[1].common();
    assert_eq!(c.actual_major_step(), 0.5);
    assert!(close(c.screen_min().y, 115.58000000000001) && close(c.screen_max().y, 294.88));
    assert!(close(m.axes[1].transform(1.0), 293.1221568627451));
}

#[test]
fn include_ignores_invalid_values_and_the_filter() {
    let mut a = LinearAxis::new(AxisPosition::Left);
    a.include(f64::NAN);
    a.include(f64::INFINITY);
    assert!(a.data_minimum().is_nan());
    a.include(3.0);
    a.include(-1.0);
    assert_eq!((a.data_minimum(), a.data_maximum()), (-1.0, 3.0));
    a.filter_max_value = 2.0;
    a.include(10.0);
    assert_eq!(a.data_maximum(), 3.0);
    a.filter_function = Some(std::rc::Rc::new(|v| v != 0.5));
    assert!(!a.is_valid_value(0.5) && a.is_valid_value(0.25) && !a.is_valid_value(2.5));
    assert!(LinearAxis::default().is_valid_value(1e308));
    a.reset_data_max_min();
    assert!(a.data_maximum().is_nan());
}
