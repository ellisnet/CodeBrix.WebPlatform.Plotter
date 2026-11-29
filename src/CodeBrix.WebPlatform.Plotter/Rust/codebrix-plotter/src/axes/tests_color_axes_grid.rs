//! The logarithmic, category and range colour axes: defaults (observed `new X()`,
//! `out_defaults.txt`), palette indices and colours against the observed .NET
//! tables (`out_coloraxes.txt`), the colour bars, and the model's default colour axis. Their
//! drawing beside a heat map is compared call for call in `series/grid/tests_observed.rs`.

use super::*;
use crate::rendering::{DrawCall, RecordingRenderContext};
use crate::series::HeatMapSeries;
use crate::utilities::ValueGrid;
use crate::{PlotModel, PlotterColor, PlotterColors, PlotterPalette, PlotterPalettes, PlotterRect};

fn with_heat_map<A: Axis + 'static>(axis: A, data: ValueGrid) -> PlotModel {
    let mut m = PlotModel::new();
    m.axes.push(LinearAxis::new(AxisPosition::Bottom));
    m.axes.push(LinearAxis::new(AxisPosition::Left));
    m.axes.push(axis);
    let mut s = HeatMapSeries::new(0.0, 2.0, 0.0, 1.0, data);
    s.interpolate = false;
    m.series.push(s);
    m.update(true);
    m.render(&mut RecordingRenderContext::new(), PlotterRect::new(0.0, 0.0, 300.0, 200.0));
    assert!(m.get_last_plot_error().is_none(), "{:?}", m.get_last_plot_error());
    m
}

fn decades() -> ValueGrid {
    ValueGrid::from_fn(3, 2, |i, j| 10f64.powi((i + j) as i32))
}

#[test]
fn new_colour_axes_have_the_observed_defaults() {
    let l = LogarithmicColorAxis::default();
    assert_eq!((l.position, l.axis_distance, l.is_pan_enabled, l.is_zoom_enabled, l.filter_min_value), (AxisPosition::None, 20.0, false, false, 0.0));
    assert_eq!((l.base, l.power_padding, l.render_as_image), (10.0, true, false));
    assert_eq!((l.palette.clone(), l.high_color, l.low_color, l.invalid_number_color), (PlotterPalettes::viridis(256), PlotterColors::UNDEFINED, PlotterColors::UNDEFINED, PlotterColor::from_rgb(0x80, 0x80, 0x80)));
    assert!(l.is_logarithmic() && !l.is_xy_axis() && l.as_color_axis().is_some());
    let c = CategoryColorAxis::default();
    assert_eq!((c.position, c.axis_distance, c.is_pan_enabled, c.is_zoom_enabled, c.major_step, c.minimum_padding, c.maximum_padding), (AxisPosition::Bottom, 0.0, true, true, 1.0, 0.0, 0.0));
    assert!(c.palette.colors.is_empty() && c.invalid_category_color == PlotterColors::UNDEFINED);
    assert!(!c.is_xy_axis() && c.as_color_axis().is_some() && c.as_category_axis().is_some());
    let r = RangeColorAxis::default();
    assert_eq!((r.position, r.axis_distance, r.is_pan_enabled, r.is_zoom_enabled, r.minimum_padding), (AxisPosition::None, 20.0, false, false, 0.01));
    assert_eq!((r.high_color, r.low_color, r.invalid_number_color), (PlotterColors::UNDEFINED, PlotterColors::UNDEFINED, PlotterColor::from_rgb(0x80, 0x80, 0x80)));
    assert!(r.ranges.is_empty() && !r.is_xy_axis() && r.as_color_axis().is_some());
}

/// Observed (`COLORAXES log jet5 1..1000` / `log jet5 low high`): value -> palette index.
const LOG_VALUES: [f64; 16] = [-1.0, 0.0, 0.5, 1.0, 3.98, 3.99, 4.0, 10.0, 15.84, 15.85, 100.0, 999.0, 1000.0, 1001.0, 2000.0, f64::NAN];
const LOG_PLAIN: [i32; 16] = [1, 1, 1, 1, 1, 2, 2, 2, 2, 3, 4, 5, 5, 5, 5, i32::MIN];
const LOG_LOW_HIGH: [i32; 16] = [0, 0, 0, 1, 1, 2, 2, 2, 2, 3, 4, 5, 5, 6, 6, i32::MIN];

#[test]
fn the_logarithmic_colour_axis_maps_values_as_observed() {
    for (low_high, want) in [(false, LOG_PLAIN), (true, LOG_LOW_HIGH)] {
        let mut a = LogarithmicColorAxis::new(AxisPosition::Right, PlotterPalettes::jet(5));
        a.minimum = 1.0;
        a.maximum = 1000.0;
        if low_high {
            a.low_color = PlotterColors::BLACK;
            a.high_color = PlotterColors::WHITE;
            a.invalid_number_color = PlotterColors::PINK;
        }
        let m = with_heat_map(a, decades());
        let a = m.axes.get_as::<LogarithmicColorAxis>(2).unwrap();
        let got: Vec<i32> = LOG_VALUES.iter().map(|v| a.get_palette_index(*v)).collect();
        assert_eq!(got, want.to_vec(), "low/high {low_high}");
        // DIFFERENCE FROM .NET: +infinity takes the last colour without a high colour (.NET: the first).
        assert_eq!(a.get_palette_index(f64::INFINITY), if low_high { 6 } else { 5 });
        assert_eq!(a.get_color(f64::NAN), if low_high { PlotterColors::PINK } else { PlotterColor::from_rgb(0x80, 0x80, 0x80) });
        assert_eq!(a.get_color(1.0), PlotterColor::from_uint32(0xFF00_008B));
        // DIFFERENCE FROM .NET: the band ends on the logarithmic scale (.NET: linear ones).
        assert!((a.get_low_value(1) - 1000f64.powf(0.2)).abs() < 1e-9 && (a.get_high_value(4) - 1000.0).abs() < 1e-9);
    }
}

#[test]
fn the_logarithmic_colour_bar_has_bands_of_equal_ratio() {
    let mut a = LogarithmicColorAxis::new(AxisPosition::Right, PlotterPalettes::jet(5));
    a.minimum = 1.0;
    a.maximum = 1000.0;
    a.low_color = PlotterColors::BLACK;
    let mut m = with_heat_map(a, decades());
    let mut rc = RecordingRenderContext::new();
    m.render(&mut rc, PlotterRect::new(0.0, 0.0, 300.0, 200.0));
    let bands: Vec<(PlotterRect, PlotterColor)> = rc.calls.iter().filter_map(|c| match c {
        DrawCall::Rectangle { rectangle, fill, .. } if rectangle.width == 5.0 => Some((*rectangle, *fill)),
        _ => None,
    }).collect();
    assert_eq!(bands.len(), 6, "five bands and the low block");
    for b in &bands[..5] {
        assert!((b.0.height - (bands[0].0.height)).abs() < 1e-9, "equal on screen (observed 30.78 each)");
    }
    assert_eq!(bands.iter().map(|b| b.1).collect::<Vec<_>>(), [PlotterPalettes::jet(5).colors, vec![PlotterColors::BLACK]].concat());
    assert_eq!(bands[5].0.height, 10.5);
    // As one picture.
    let mut a = LogarithmicColorAxis::new(AxisPosition::Right, PlotterPalettes::jet(4));
    a.render_as_image = true;
    let mut m = with_heat_map(a, decades());
    let mut rc = RecordingRenderContext::new();
    m.render(&mut rc, PlotterRect::new(0.0, 0.0, 300.0, 200.0));
    assert!(rc.calls.iter().any(|c| matches!(c, DrawCall::Image { image_size: (1, 4), interpolate: true, .. })));
}

#[test]
fn the_category_colour_axis_maps_values_as_observed() {
    let mut a = CategoryColorAxis::new(AxisPosition::Right, ["a", "b", "c"], PlotterPalette::new([PlotterColors::RED, PlotterColors::GREEN]));
    a.invalid_category_color = PlotterColors::PINK;
    let values = [-1.0, -0.6, -0.5, -0.4, 0.0, 0.4, 0.5, 0.6, 1.0, 1.5, 2.0, 2.4, 2.5, 3.0, 4.0];
    let want = [-1, 0, 0, 0, 0, 0, 0, 0, 1, 1, 2, 2, 2, 3, 4];
    assert_eq!(values.iter().map(|v| a.get_palette_index(*v)).collect::<Vec<_>>(), want.to_vec());
    assert_eq!((a.get_color(0.3), a.get_color(1.2), a.get_color(2.0), a.get_color(-1.0)), (PlotterColors::RED, PlotterColors::GREEN, PlotterColors::PINK, PlotterColors::PINK));
    // DIFFERENCE FROM .NET: NaN is invalid (.NET: category 0).
    assert_eq!(a.get_color(f64::NAN), PlotterColors::PINK);
    // Bands: the last colour reaches to the axis' maximum (observed 2 colours, 3 labels: 0.5 .. 2.5).
    assert_eq!((a.get_low_value(1, &[0.0, 1.0, 2.0]), a.get_high_value(0, &[0.0, 1.0, 2.0])), (0.5, 0.5));
}

#[test]
fn the_range_colour_axis_maps_values_as_observed() {
    let three = |a: &mut RangeColorAxis| {
        a.add_range(-5.0, 0.0, PlotterColors::BLUE);
        a.add_range(0.0, 5.0, PlotterColors::GREEN);
        a.add_range(5.0, 10.0, PlotterColors::RED);
    };
    let values = [-10.0, -5.0, -4.9, 0.0, 0.1, 2.5, 3.0, 5.0, 6.0, 7.9, 8.0, 10.0, 11.0, f64::NAN, f64::NEG_INFINITY];
    let m = i32::MIN;
    let mut a = RangeColorAxis::new(AxisPosition::Right);
    three(&mut a);
    assert_eq!(values.iter().map(|v| a.get_palette_index(*v)).collect::<Vec<_>>(), vec![m, 0, 0, 1, 1, 1, 1, 2, 2, 2, 2, m, m, m, m]);
    a.low_color = PlotterColors::BLACK;
    a.high_color = PlotterColors::MAGENTA;
    // Observed with low / high: -10 -> -1, 11 -> 3, -infinity -> -1; 10 (the top bound) was
    // invalid in .NET - DIFFERENCE: here the high colour.
    assert_eq!(values.iter().map(|v| a.get_palette_index(*v)).collect::<Vec<_>>(), vec![-1, 0, 0, 1, 1, 1, 1, 2, 2, 2, 2, 3, 3, m, -1]);
    assert_eq!((a.get_color_by_index(-1), a.get_color_by_index(3), a.get_color_by_index(1), a.get_color_by_index(7)), (PlotterColors::BLACK, PlotterColors::MAGENTA, PlotterColors::GREEN, a.invalid_number_color));
    // Gaps and overlaps: the first range that holds the value.
    let mut g = RangeColorAxis::new(AxisPosition::Right);
    g.add_range(0.0, 2.0, PlotterColors::BLUE);
    g.add_range(3.0, 6.0, PlotterColors::GREEN);
    g.add_range(5.0, 8.0, PlotterColors::RED);
    assert_eq!(values.iter().map(|v| g.get_palette_index(*v)).collect::<Vec<_>>(), vec![m, m, m, 0, 0, m, 1, 1, 2, 2, m, m, m, m, m]);
    g.clear_ranges();
    assert_eq!(g.get_palette_index(1.0), m);
}

#[test]
fn the_default_colour_axis_is_the_first_one() {
    let mut m = PlotModel::new();
    assert!(m.default_color_axis().is_none());
    m.axes.push(LinearAxis::new(AxisPosition::Bottom));
    let mut one = LinearColorAxis::new(AxisPosition::Right, PlotterPalettes::jet(4));
    one.key = "one".into();
    m.axes.push(one);
    let mut two = RangeColorAxis::new(AxisPosition::Right);
    two.key = "two".into();
    m.axes.push(two);
    assert_eq!(m.default_color_axis_index(), Some(1));
    m.axes.remove(1);
    assert_eq!(m.default_color_axis().map(|a| a.common().key.as_str()), Some("two"));
}

#[test]
fn the_mapping_keys_change_with_the_colours() {
    let mut a = LogarithmicColorAxis::default();
    let k = a.mapping_key();
    a.palette = PlotterPalettes::hot(5);
    assert_ne!(a.mapping_key(), k);
    let mut r = RangeColorAxis::default();
    r.add_range(0.0, 1.0, PlotterColors::RED);
    let k = r.mapping_key();
    r.ranges[0].upper_bound = 2.0;
    assert_ne!(r.mapping_key(), k);
    let mut c = CategoryColorAxis::default();
    let k = c.mapping_key();
    c.invalid_category_color = PlotterColors::PINK;
    assert_ne!(c.mapping_key(), k);
    assert!(LinearColorAxis::default().mapping_key().is_none());
}
