//! The linear colour axis' defaults (observed `new LinearColorAxis()`, `OBSERVED.md`),
//! the colour-axis seam and the colour bar as a picture. Its layout and drawing against .NET
//! draw records are tested with the scatter series (`series/tests_scatter.rs`).

use super::*;
use crate::rendering::{DrawCall, RecordingRenderContext};
use crate::series::{ScatterPoint, ScatterSeries};
use crate::{PlotModel, PlotterColor, PlotterColors, PlotterPalettes, PlotterRect};

#[test]
fn a_new_linear_colour_axis_has_the_observed_defaults() {
    let a = LinearColorAxis::default();
    assert_eq!(a.position, AxisPosition::None);
    assert_eq!((a.axis_distance, a.is_pan_enabled, a.is_zoom_enabled), (20.0, false, false));
    assert_eq!((a.minimum_padding, a.maximum_padding, a.major_tick_size, a.tick_style), (0.01, 0.01, 7.0, TickStyle::Outside));
    assert_eq!(a.palette, PlotterPalettes::viridis(256));
    assert_eq!((a.high_color, a.low_color, a.invalid_number_color), (PlotterColors::UNDEFINED, PlotterColors::UNDEFINED, PlotterColor::from_rgb(0x80, 0x80, 0x80)));
    assert!(!a.render_as_image && !a.is_xy_axis() && a.as_color_axis().is_some());
    assert!(LinearAxis::new(AxisPosition::Left).as_color_axis().is_none());
}

#[test]
fn a_series_finds_its_colour_axis_by_key_or_takes_the_first() {
    let mut m = PlotModel::new();
    m.axes.push(LinearAxis::new(AxisPosition::Bottom));
    let mut a = LinearColorAxis::new(AxisPosition::Right, PlotterPalettes::jet(4));
    a.key = "a".into();
    m.axes.push(a);
    let mut b = LinearColorAxis::new(AxisPosition::Top, PlotterPalettes::hot(4));
    b.key = "b".into();
    m.axes.push(b);
    assert_eq!(find_color_axis(&m.axes, "").unwrap(), Some(1));
    assert_eq!(find_color_axis(&m.axes, "b").unwrap(), Some(2));
    assert!(find_color_axis(&m.axes, "x").unwrap_err().message().contains("\"x\""));
    let only_linear = PlotModel::new();
    assert_eq!(find_color_axis(&only_linear.axes, "").unwrap(), None);
}

#[test]
fn the_colour_bar_as_a_picture_has_the_highest_value_at_the_top() {
    let mut m = PlotModel::new();
    let mut a = LinearColorAxis::new(AxisPosition::Right, crate::PlotterPalette::new([PlotterColors::RED, PlotterColors::GREEN, PlotterColors::BLUE]));
    a.render_as_image = true;
    m.axes.push(a);
    m.series.push(ScatterSeries::from_points([ScatterPoint::new(0.0, 0.0).with_value(1.0), ScatterPoint::new(1.0, 1.0).with_value(2.0)]));
    m.update(true);
    let mut rc = RecordingRenderContext::new();
    m.render(&mut rc, PlotterRect::new(0.0, 0.0, 300.0, 200.0));
    let image = rc.calls.iter().find_map(|c| match c {
        DrawCall::Image { image_size, destination, interpolate, .. } => Some((*image_size, *destination, *interpolate)),
        _ => None,
    });
    let (size, dest, interpolate) = image.expect("one picture");
    assert_eq!(size, (1, 3));
    assert!(interpolate && (dest[2] - 5.0).abs() < 1e-12);
    let a = m.axes.get_as::<LinearColorAxis>(0).unwrap();
    let (_, _, _, img) = a.computed.image.as_ref().unwrap();
    assert_eq!(&img.pixels()[0..4], &PlotterColors::BLUE.to_rgba32(), "row 0 is the top: the highest value");
    assert_eq!(&img.pixels()[8..12], &PlotterColors::RED.to_rgba32());
}
