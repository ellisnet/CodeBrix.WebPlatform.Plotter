//! Polar axes: defaults, transforms, the full-plot-area geometry, pan / zoom, the tracker and the
//! model's default axes, against the .NET library's observed numbers (`out_*.txt`).

use super::tests_observed_polar::{polar_basic, polar_full, polar_half, small};
use super::tests_observed_polar_data::OBSERVED_POLAR_TRANSFORMS;
use super::{AngleAxis, AngleAxisFullPlotArea, MagnitudeAxis, MagnitudeAxisFullPlotArea, PolarAxisKind};
use crate::axes::{Axis, AxisPosition, LinearAxis, TickStyle};
use crate::rendering::{DrawCall, RecordingRenderContext};
use crate::series::LineSeries;
use crate::{DataPoint, LineStyle, PlotModel, PlotType, PlotterRect, ScreenPoint};

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() <= 1e-9 * a.abs().max(b.abs()).max(1.0)
}

fn assert_point(ours: ScreenPoint, x: f64, y: f64, what: &str) {
    assert!(close(ours.x, x) && close(ours.y, y), "{what}: ours ({}, {}), .NET ({x}, {y})", ours.x, ours.y);
}

fn rendered(mut m: PlotModel, w: f64, h: f64) -> (PlotModel, RecordingRenderContext) {
    m.update(true);
    let mut rc = RecordingRenderContext::new();
    m.render(&mut rc, PlotterRect::new(0.0, 0.0, w, h));
    assert!(m.get_last_plot_error().is_none(), "{:?}", m.get_last_plot_error());
    (m, rc)
}

#[test]
fn the_polar_axes_have_the_dotnet_defaults() {
    // Observed: `new AngleAxis()` differs from `new LinearAxis()` in Position All, pan / zoom off,
    // solid gridlines, TickStyle None, StartAngle 0, EndAngle 360; the magnitude axis in Position
    // None, pan / zoom off, solid gridlines; the full-plot-area magnitude axis pans.
    for a in [AngleAxis::new().axis, AngleAxisFullPlotArea::new().axis] {
        assert_eq!(a.position, AxisPosition::All);
        assert!(!a.is_pan_enabled && !a.is_zoom_enabled);
        assert_eq!((a.major_gridline_style, a.minor_gridline_style, a.tick_style), (LineStyle::Solid, LineStyle::Solid, TickStyle::None));
    }
    let a = AngleAxis::new();
    assert_eq!((a.start_angle, a.end_angle), (0.0, 360.0));
    let r = MagnitudeAxis::new();
    assert_eq!(r.position, AxisPosition::None);
    assert!(!r.is_pan_enabled && !r.is_zoom_enabled);
    assert_eq!((r.major_gridline_style, r.minor_gridline_style, r.tick_style), (LineStyle::Solid, LineStyle::Solid, TickStyle::Outside));
    let f = MagnitudeAxisFullPlotArea::new();
    assert!(f.is_pan_enabled && !f.is_zoom_enabled);
    assert_eq!((f.midshift_h, f.midshift_v), (0.0, 0.0));
    assert!(!a.is_xy_axis() && !r.is_xy_axis());
    assert_eq!((a.polar_axis_kind(), r.polar_axis_kind()), (Some(PolarAxisKind::Angle), Some(PolarAxisKind::Magnitude)));
}

/// The numbers inside the first `(...)` after `key=`.
fn pair(line: &str, key: &str) -> (f64, f64) {
    let start = match line.find(&format!("{key}=(")) {
        Some(i) => i + key.len() + 2,
        None => line.find(&format!("{key}(")).expect("key") + key.len() + 1,
    };
    let (a, rest) = line[start..].split_once(',').expect("comma");
    let b = rest.split_once(')').expect("paren").0;
    (a.parse().expect("x"), b.parse().expect("y"))
}

fn number(line: &str, key: &str) -> f64 {
    let start = line.find(&format!("{key}=")).expect("key") + key.len() + 1;
    line[start..].split(' ').next().expect("value").parse().expect("number")
}

fn transform_model(name: &str) -> PlotModel {
    match name {
        "basic" => polar_basic(),
        "half" => polar_half(),
        "full" => polar_full(false),
        "shifted" => polar_full(true),
        "small" => small(|_, _| {}),
        "clockwise" => small(|a, _| {
            a.start_angle = 90.0;
            a.end_angle = -270.0;
        }),
        "mag from 1" => small(|_, r| r.minimum = 1.0),
        other => panic!("no model {other}"),
    }
}

#[test]
fn the_polar_transforms_are_the_dotnet_libraries() {
    for (title, lines) in OBSERVED_POLAR_TRANSFORMS {
        let name = &title[..title.rfind(" (").expect("size")];
        let (m, _) = rendered(transform_model(name), 400.0, 300.0);
        let (mi, ai) = (m.default_magnitude_axis_index().expect("magnitude"), m.default_angle_axis_index().expect("angle"));
        let (mag, ang) = (m.axes.get(mi).expect("m"), m.axes.get(ai).expect("a"));
        for l in lines.iter() {
            if l.starts_with("T(") {
                let (r, t) = pair(l, "T");
                let (sx, sy) = pair(l, "mag");
                let p = mag.transform_xy(r, t, ang);
                assert_point(p, sx, sy, &format!("{name} {l}"));
                assert!(close(mag.transform(r), number(l, "magT1")) && close(ang.transform(t), number(l, "angT1")), "{name} {l}");
                // The inverse gives the magnitude .NET gives and an angle VALUE that lands on the
                // same screen point (.NET answers radians; a deliberate difference).
                let back = mag.inverse_transform_xy(p.x, p.y, ang);
                assert!(close(back.x, pair(l, "back").0), "{name} {l}: r {}", back.x);
                if back.x.abs() > 1e-9 && (back.x - mag.common().offset()).abs() > 1e-9 {
                    assert_point(mag.transform_xy(back.x, back.y, ang), p.x, p.y, &format!("{name} round trip {l}"));
                    let lo = ang.common().actual_minimum();
                    let period = (360.0 / ang.common().scale()).abs();
                    assert!(back.y >= lo - 1e-9 && back.y < lo + period, "{name} {l}: angle {} outside the axis' turn", back.y);
                }
            } else if l.starts_with("I(") {
                let (sx, sy) = pair(l, "I");
                let (r, rad) = pair(l, "mag");
                let d = mag.inverse_transform_xy(sx, sy, ang);
                assert!(close(d.x, r), "{name} {l}: r {}", d.x);
                let diff = (d.y - rad * 180.0 / std::f64::consts::PI).rem_euclid(360.0);
                assert!(diff < 1e-7 || diff > 360.0 - 1e-7, "{name} {l}: angle {}", d.y);
                assert!(close(mag.inverse_transform(sx), number(l, "magI1")) && close(ang.inverse_transform(sx), number(l, "angI1")), "{name} {l}");
            }
        }
    }
}

#[test]
fn a_full_plot_area_polar_plot_reaches_the_edges_and_corners() {
    // Observed (polar-fullplotarea, 800x500): plot area L33.6 T54 W732.8 H419.6, centre
    // (400, 263.8), magnitude 0..5 at 41.96 per unit, labels 0..10 along the right; spokes end
    // at the plot area's edge.
    let (m, rc) = rendered(polar_full(false), 800.0, 500.0);
    let mag = m.default_magnitude_axis().expect("magnitude");
    let frame = mag.polar_frame().expect("frame");
    assert_point(frame.mid_point, 400.0, 263.8, "centre");
    assert!(close(mag.common().scale(), 41.96));
    let spokes: Vec<ScreenPoint> = rc.calls.iter().filter_map(|c| match c {
        DrawCall::Line { points, .. } if points.len() == 2 => Some(points[1]),
        _ => None,
    }).collect();
    for (x, y) in [(766.4, 165.62341589323668), (763.3842594279506, 54.0), (521.1280864759835, 54.0), (609.8000000000001, 54.0), (400.0, 54.0), (33.60000000000002, 361.9765841067632), (766.4, 263.8)] {
        assert!(spokes.iter().any(|p| close(p.x, x) && close(p.y, y)), "no spoke to ({x}, {y})");
    }
    let texts = rc.texts();
    for k in 0..=10 {
        assert!(texts.contains(&k.to_string().as_str()), "label {k}");
    }
    assert!(rc.calls.iter().any(|c| matches!(c, DrawCall::Text { text, position, .. } if text == "10" && close(position.x, 819.6) && close(position.y, 259.8))));
    assert!(rc.calls.iter().any(|c| matches!(c, DrawCall::PushClip(r) if close(r.left, 33.599999999999994) && close(r.width, 732.8))));
    // The shifted centre is held at the bottom left corner (midshift -0.6, 0.6 held to -0.5, 0.5).
    let (m, rc) = rendered(polar_full(true), 800.0, 500.0);
    let frame = m.default_magnitude_axis().expect("magnitude").polar_frame().expect("frame");
    assert_point(frame.mid_point, 33.599999999999994, 473.6, "shifted centre");
    assert!(rc.texts().contains(&"20"), "labels out to the far corner");
}

#[test]
fn polar_axes_pan_and_zoom_as_observed() {
    let enable = |m: &mut PlotModel| {
        for a in m.axes.iter_mut() {
            a.common_mut().is_pan_enabled = true;
            a.common_mut().is_zoom_enabled = true;
        }
    };
    let ranges = |m: &PlotModel| -> Vec<(f64, f64)> { m.axes.iter().map(|a| (a.common().actual_minimum(), a.common().actual_maximum())).collect() };
    let check = |m: &PlotModel, expected: [(f64, f64); 2], what: &str| {
        let r = ranges(m);
        assert!(r.iter().zip(expected).all(|(a, b)| close(a.0, b.0) && close(a.1, b.1)), "{what}: {r:?}");
    };
    // Disabled by default: nothing moves.
    let (mut m, _) = rendered(small(|_, _| {}), 400.0, 300.0);
    m.axes[1].pan_points(ScreenPoint::new(250.0, 150.0), ScreenPoint::new(270.0, 140.0));
    m.axes[0].zoom_at(2.0, 90.0);
    m.pan_all_axes(20.0, 10.0);
    check(&m, [(0.0, 360.0), (0.0, 4.0)], "disabled");
    // Enabled: the linear arithmetic along the screen's vertical.
    let (mut m, _) = rendered(small(|_, _| {}), 400.0, 300.0);
    enable(&mut m);
    m.axes[1].pan_points(ScreenPoint::new(250.0, 150.0), ScreenPoint::new(270.0, 140.0));
    m.axes[0].pan_points(ScreenPoint::new(250.0, 150.0), ScreenPoint::new(270.0, 140.0));
    check(&m, [(10.0, 370.0), (0.32362459546925565, 4.323624595469256)], "pan");
    let (mut m, _) = rendered(small(|_, _| {}), 400.0, 300.0);
    enable(&mut m);
    m.axes[1].zoom_at(2.0, 1.0);
    m.axes[0].zoom_at(2.0, 90.0);
    check(&m, [(45.0, 225.0), (0.5, 2.5)], "zoom at");
    assert!(close(m.axes[0].common().scale(), 2.0) && close(m.axes[0].common().offset(), 45.0));
    let (mut m, _) = rendered(small(|_, _| {}), 400.0, 300.0);
    enable(&mut m);
    m.pan_all_axes(20.0, 10.0);
    check(&m, [(-10.0, 350.0), (-0.32362459546925565, 3.676375404530744)], "pan all axes");
    m.reset_all_axes();
    check(&m, [(0.0, 360.0), (0.0, 4.0)], "reset");
}

#[test]
fn a_full_plot_area_magnitude_axis_pans_its_centre_and_zooms_about_its_minimum() {
    let model = || {
        let mut a = AngleAxisFullPlotArea::with_range(0.0, 360.0, 0.0, 360.0, 90.0);
        a.minor_step = 45.0;
        let mut r = MagnitudeAxisFullPlotArea::with_range(0.0, 4.0);
        r.major_step = 2.0;
        r.minor_step = 1.0;
        let mut m = PlotModel { plot_type: PlotType::Polar, ..Default::default() };
        m.axes.push(a);
        m.axes.push(r);
        m.series.push(LineSeries::from_points([DataPoint::new(1.0, 0.0), DataPoint::new(2.0, 45.0)]));
        m
    };
    let (mut m, _) = rendered(model(), 400.0, 300.0);
    m.axes[1].pan_points(ScreenPoint::new(250.0, 150.0), ScreenPoint::new(270.0, 140.0));
    let r = m.axes.get_as::<MagnitudeAxisFullPlotArea>(1).expect("full");
    assert!(close(r.midshift_h, 0.060096153846153855) && close(r.midshift_v, -0.040453074433656956));
    let (mag, ang) = (m.axes.get(1).expect("m"), m.axes.get(0).expect("a"));
    assert_point(mag.transform_xy(0.0, 0.0, ang), 220.0, 140.0, "the centre followed the pointer");
    // Zoom is off by default; on, it keeps the minimum (observed 0..4 by 2 -> 0..2, by 0.5 -> 0..8).
    m.axes[1].zoom_at(2.0, 1.0);
    assert_eq!(m.axes[1].common().actual_maximum(), 4.0);
    m.axes[1].common_mut().is_zoom_enabled = true;
    m.axes[1].zoom_at(2.0, 1.0);
    assert!(close(m.axes[1].common().actual_minimum(), 0.0) && close(m.axes[1].common().actual_maximum(), 2.0));
    m.axes[1].zoom_at(0.25, 3.0);
    assert!(close(m.axes[1].common().actual_maximum(), 8.0));
}

#[test]
fn in_a_polar_plot_every_point_belongs_to_the_polar_axes() {
    let (m, _) = rendered(small(|_, _| {}), 400.0, 300.0);
    for (x, y) in [(200.0, 150.0), (5.0, 5.0), (395.0, 150.0), (200.0, 295.0), (100.0, 150.0), (300.0, 50.0)] {
        assert_eq!(m.get_axes_from_point(ScreenPoint::new(x, y)), (Some(1), Some(0)), "({x}, {y})");
    }
}

#[test]
fn the_tracker_of_a_line_in_a_polar_plot() {
    // Observed: nearest data point (2, 45) at (243.699, 106.301) with text "\nX: 2\nY: 45"; the
    // interpolated one at (238.921, 122.613) index 0.6267 with magnitude 1.54017 - and an angle
    // that .NET writes in radians (0.613169) and this crate in the axis' degrees (35.132...).
    let (m, _) = rendered(small(|_, _| {}), 400.0, 300.0);
    let ctx = m.context();
    let s = m.series.get(0).expect("series");
    let hit = s.get_nearest_point(&ctx, ScreenPoint::new(230.0, 120.0), false).expect("hit");
    assert_point(hit.position, 243.69919907732864, 106.30080092267136, "nearest point");
    assert_eq!((hit.data_point, hit.text.as_str()), (DataPoint::new(2.0, 45.0), "\nX: 2\nY: 45"));
    let hit = s.get_nearest_point(&ctx, ScreenPoint::new(230.0, 120.0), true).expect("hit");
    assert_point(hit.position, 238.9214565854912, 122.613034135829, "nearest on the line");
    assert!(close(hit.index, 0.626715510636887) && close(hit.data_point.x, 1.5401694287490226));
    assert!(close(hit.data_point.y, 0.613169418890997 * 180.0 / std::f64::consts::PI));
    assert_eq!(m.get_series_from_point(ScreenPoint::new(230.0, 120.0), 100.0), Some(0));
}

#[test]
fn a_polar_plot_gets_the_polar_axes_it_lacks() {
    let points = || LineSeries::from_points([DataPoint::new(1.0, 0.0), DataPoint::new(2.0, 45.0), DataPoint::new(3.0, 90.0)]);
    let kinds = |m: &PlotModel| -> Vec<Option<PolarAxisKind>> { m.axes.iter().map(|a| a.polar_axis_kind()).collect() };
    let mut m = PlotModel { plot_type: PlotType::Polar, ..Default::default() };
    m.series.push(points());
    let (m, _) = rendered(m, 400.0, 300.0);
    assert_eq!(kinds(&m), [Some(PolarAxisKind::Magnitude), Some(PolarAxisKind::Angle)]);
    assert_eq!((m.default_x_axis_index(), m.default_y_axis_index()), (Some(0), Some(1)));
    let mut m = PlotModel { plot_type: PlotType::Polar, ..Default::default() };
    m.axes.push(AngleAxis::new());
    m.series.push(points());
    let (m, _) = rendered(m, 400.0, 300.0);
    assert_eq!(kinds(&m), [Some(PolarAxisKind::Angle), Some(PolarAxisKind::Magnitude)]);
    assert_eq!((m.default_magnitude_axis_index(), m.default_angle_axis_index()), (Some(1), Some(0)));
    // XY axes in a polar plot are used as they are (observed: nothing is added).
    let mut m = PlotModel { plot_type: PlotType::Polar, ..Default::default() };
    m.axes.push(LinearAxis::new(AxisPosition::Bottom));
    m.axes.push(LinearAxis::new(AxisPosition::Left));
    m.series.push(points());
    let (m, _) = rendered(m, 400.0, 300.0);
    assert_eq!(m.axes.len(), 2);
    assert!(m.default_angle_axis().is_none());
}

#[test]
fn an_angle_axis_given_as_the_x_axis_still_draws_magnitude_angle_points() {
    let (m, _) = rendered(small(|_, _| {}), 400.0, 300.0);
    let (ang, mag) = (m.axes.get(0).expect("a"), m.axes.get(1).expect("m"));
    assert_eq!(ang.transform_xy(2.0, 45.0, mag), mag.transform_xy(2.0, 45.0, ang));
    assert_eq!(ang.inverse_transform_xy(250.0, 100.0, mag), mag.inverse_transform_xy(250.0, 100.0, ang));
}

#[test]
fn fraction_labels_on_an_angle_axis() {
    let pi = std::f64::consts::PI;
    let mut a = AngleAxis::new();
    a.format_as_fractions = true;
    a.fraction_unit = pi;
    a.fraction_unit_symbol = "π".into();
    assert_eq!(a.format_value(0.75 * pi), "3π/4");
    assert_eq!(a.format_value(0.0), "0");
}
