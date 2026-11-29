//! Unit tests of the grid and field series: defaults (observed `new X()`,
//! `out_defaults.txt`), extents, trackers and hit tests against the observed .NET
//! results (`out_heatmap.txt`, `out_vector.txt`, `out_contour.txt`), the picture cache, labels,
//! and the deliberate differences.

use super::tests_observed::PixelRecorder;
use super::*;
use crate::axes::{AxisCommon, AxisPosition, LinearAxis, LinearColorAxis, LogarithmicAxis};
use crate::model::HitTestArguments;
use crate::rendering::{DrawCall, RecordingRenderContext};
use crate::series::{LineSeries, Series};
use crate::utilities::ValueGrid;
use crate::{DataPoint, DataVector, LineJoin, LineStyle, PlotModel, PlotterColor, PlotterColors, PlotterPalettes, PlotterRect, ScreenPoint};

fn titled_xy() -> PlotModel {
    let mut m = PlotModel::new();
    m.axes.push(LinearAxis { axis: AxisCommon { position: AxisPosition::Bottom, title: "X axis".into(), ..Default::default() }, ..Default::default() });
    m.axes.push(LinearAxis { axis: AxisCommon { position: AxisPosition::Left, title: "Y axis".into(), ..Default::default() }, ..Default::default() });
    let mut c = LinearColorAxis::new(AxisPosition::Right, PlotterPalettes::jet(5));
    c.title = "colour".into();
    m.axes.push(c);
    m
}

fn small() -> ValueGrid {
    ValueGrid::from_fn(3, 2, |i, j| (i + 10 * j) as f64)
}

fn prepared(mut m: PlotModel) -> PlotModel {
    m.update(true);
    m.render(&mut RecordingRenderContext::new(), PlotterRect::new(0.0, 0.0, 300.0, 200.0));
    assert!(m.get_last_plot_error().is_none(), "{:?}", m.get_last_plot_error());
    m
}

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() <= 1e-9 * a.abs().max(b.abs()).max(1.0)
}

#[test]
fn new_series_have_the_observed_defaults() {
    let h = HeatMapSeries::default();
    assert_eq!((h.x0, h.x1, h.y0, h.y1, h.interpolate), (0.0, 0.0, 0.0, 0.0, true));
    assert_eq!((h.coordinate_definition, h.render_method), (HeatMapCoordinateDefinition::Center, HeatMapRenderMethod::Bitmap));
    assert_eq!((h.label_format_string.as_str(), h.label_font_size), ("0.00", 0.0));
    assert_eq!(h.tracker_format_string, "{0}\n{1}: {2}\n{3}: {4}\n{5}: {6}");
    let c = ContourSeries::default();
    assert!(c.color.is_automatic() && c.contour_levels.is_empty() && c.contour_level_step.is_nan() && c.contour_colors.is_empty());
    assert_eq!((c.line_style, c.stroke_thickness, c.minimum_segment_length), (LineStyle::Solid, 1.0, 2.0));
    assert_eq!((c.label_background, c.label_spacing, c.label_step, c.multi_label, c.label_format_string.as_str()), (PlotterColor::from_uint32(0xDCFF_FFFF), 150.0, 1, false, ""));
    assert_eq!(c.tracker_format_string, CONTOUR_SERIES_DEFAULT_TRACKER_FORMAT_STRING);
    let r = RectangleSeries::default();
    assert_eq!((r.label_format_string.as_str(), r.label_font_size, r.can_tracker_interpolate_points), ("0.00", 0.0, false));
    assert_eq!(r.tracker_format_string, "{0}\n{1}: {2}\n{3}: {4}\n{5}: {6}");
    let v = VectorSeries::default();
    assert!(v.color.is_automatic());
    assert_eq!((v.stroke_thickness, v.minimum_segment_length, v.arrow_head_length, v.arrow_head_width, v.arrow_head_position), (2.0, 2.0, 3.0, 2.0, 1.0));
    assert_eq!((v.arrow_veeness, v.arrow_start_position, v.arrow_label_position, v.start_point), (0.0, 0.0, 0.0, DataPoint::new(0.0, 0.0)));
    assert_eq!((v.line_style, v.line_join, v.label_format_string.as_str(), v.label_font_size), (LineStyle::Solid, LineJoin::Miter, "0.00", 0.0));
    assert_eq!(v.tracker_format_string, "{0}\n{1}: {2}\n{3}: {4}\n{5}: {6}\nΔ{1}: {7}\nΔ{3}: {8}");
    assert_eq!(DEFAULT_COLOR_AXIS_TITLE, "Value");
}

#[test]
fn items_are_defined_as_observed() {
    let r = RectangleItem::new(3.0, 1.0, 4.0, 2.0, 7.0);
    assert!(r.is_defined() && r.contains(DataPoint::new(3.0, 4.0)) && !r.contains(DataPoint::new(0.0, 3.0)));
    assert!(!RectangleItem::new(0.0, 1.0, 0.0, 1.0, f64::NAN).is_defined());
    assert!(!RectangleItem::new(f64::NAN, 1.0, 0.0, 1.0, 2.0).is_defined());
    let v = VectorItem::new(DataPoint::new(1.0, 2.0), DataVector::new(3.0, 4.0), 5.0);
    assert!(v.is_defined() && !VectorItem::UNDEFINED.is_defined());
    assert!(!VectorItem::new(DataPoint::new(1.0, 2.0), DataVector::new(3.0, 4.0), f64::NAN).is_defined());
}

#[test]
fn the_heat_map_extent_follows_the_coordinate_definition_and_log_axes() {
    let mut m = titled_xy();
    m.series.push(HeatMapSeries::new(0.0, 2.0, 0.0, 1.0, small()));
    m.update(true);
    let s = m.series.get_as::<HeatMapSeries>(0).unwrap();
    assert_eq!((s.min_x(), s.max_x(), s.min_y(), s.max_y(), s.min_value(), s.max_value()), (-0.5, 2.5, -0.5, 1.5, 0.0, 12.0));
    m.series.get_as_mut::<HeatMapSeries>(0).unwrap().coordinate_definition = HeatMapCoordinateDefinition::Edge;
    m.update(true);
    let s = m.series.get_as::<HeatMapSeries>(0).unwrap();
    assert_eq!((s.min_x(), s.max_x(), s.min_y(), s.max_y()), (0.0, 2.0, 0.0, 1.0));
    // Observed: on a logarithmic x axis X0 = 1, X1 = 100 over three columns span 0.316 .. 316.
    let mut m = PlotModel::new();
    m.axes.push(LogarithmicAxis::new(AxisPosition::Bottom));
    m.axes.push(LinearAxis::new(AxisPosition::Left));
    m.axes.push(LinearColorAxis::new(AxisPosition::Right, PlotterPalettes::jet(5)));
    m.series.push(HeatMapSeries::new(1.0, 100.0, 1.0, 1000.0, ValueGrid::from_fn(3, 4, |i, j| (i + 3 * j) as f64)));
    m.update(true);
    let x = m.axes[0].common();
    assert!(close(x.data_minimum(), 0.3162277660168379) && close(x.data_maximum(), 316.22776601683796));
    let y = m.axes[1].common();
    assert_eq!((y.data_minimum(), y.data_maximum()), (-165.5, 1166.5));
}

#[test]
fn the_heat_map_tracker_answers_as_observed() {
    let mut m = titled_xy();
    m.series.push(HeatMapSeries { series: SeriesCommonTitle::titled("H"), ..HeatMapSeries::new(0.0, 2.0, 0.0, 1.0, small()) });
    let mut m = prepared(m);
    let ctx = m.context();
    let s = &m.series[0];
    let hit = |p: (f64, f64), i: bool| s.get_nearest_point(&ctx, ScreenPoint::new(p.0, p.1), i);
    let a = hit((60.0, 100.0), false).unwrap();
    assert_eq!((a.data_point, a.item, a.index), (DataPoint::new(0.0, 0.0), None, -1.0));
    assert!(close(a.position.x, 76.39999999999999) && close(a.position.y, 114.29803921568625));
    assert_eq!(a.text, "H\nX axis: 0\nY axis: 0\ncolour: 0");
    assert_eq!(a.line_extents, PlotterRect::default());
    let b = hit((60.0, 100.0), true).unwrap();
    assert_eq!(b.position, ScreenPoint::new(60.0, 100.0));
    assert!(close(b.data_point.x, -0.2733333333333332) && close(b.data_point.y, 0.21930827067669134));
    let v: f64 = b.text.rsplit(": ").next().unwrap().parse().unwrap();
    assert!(close(v, 2.1930827067669134), "{}", b.text);
    let c = hit((150.0, 60.0), true).unwrap();
    assert!(close(c.data_point.x, 1.2266666666666666) && close(c.data_point.y, 0.8328421052631575));
    let value: f64 = c.text.rsplit(": ").next().unwrap().parse().unwrap();
    assert!(close(value, 9.55508771929824));
    assert_eq!(hit((150.0, 60.0), false).unwrap().text, "H\nX axis: 1\nY axis: 1\ncolour: 11");
    for p in [(149.0, 151.0), (10.0, 10.0), (290.0, 190.0), (-50.0, 100.0)] {
        assert!(hit(p, false).is_none() && hit(p, true).is_none(), "{p:?}");
    }
    // Hit test: inside the cells, at the point itself.
    let h = s.hit_test(&ctx, &HitTestArguments::new(ScreenPoint::new(60.0, 100.0), 10.0)).unwrap();
    assert_eq!((h.nearest_hit_point, h.item, h.index), (ScreenPoint::new(60.0, 100.0), None, -1.0));
    assert!(s.hit_test(&ctx, &HitTestArguments::new(ScreenPoint::new(10.0, 10.0), 10.0)).is_none());
    // Formats.
    m.series.get_as_mut::<HeatMapSeries>(0).unwrap().tracker_format_string = "{6:0.000} at {2:0.0},{4:0.0}".into();
    let ctx = m.context();
    let s = &m.series[0];
    assert_eq!(s.get_nearest_point(&ctx, ScreenPoint::new(150.0, 60.0), false).unwrap().text, "11.000 at 1.0,1.0");
    assert_eq!(s.get_nearest_point(&ctx, ScreenPoint::new(150.0, 60.0), true).unwrap().text, "9.555 at 1.2,0.8");
    // Untitled axes: "X", "Y", "Value".
    let mut m = PlotModel::new();
    m.axes.push(LinearAxis::new(AxisPosition::Bottom));
    m.axes.push(LinearAxis::new(AxisPosition::Left));
    m.axes.push(LinearColorAxis::new(AxisPosition::Right, PlotterPalettes::jet(5)));
    m.series.push(HeatMapSeries::new(0.0, 2.0, 0.0, 1.0, small()));
    let m = prepared(m);
    assert_eq!(m.series[0].get_nearest_point(&m.context(), ScreenPoint::new(150.0, 60.0), false).unwrap().text, "\nX: 1\nY: 1\nValue: 11");
}

/// A series title in a struct literal.
struct SeriesCommonTitle;

impl SeriesCommonTitle {
    fn titled(title: &str) -> crate::series::SeriesCommon {
        crate::series::SeriesCommon { title: title.into(), tracker_format_string: HEAT_MAP_SERIES_DEFAULT_TRACKER_FORMAT_STRING.into(), ..Default::default() }
    }
}

#[test]
fn with_edge_coordinates_the_tracker_snaps_to_the_cell_centres() {
    // DIFFERENCE FROM .NET (which reported (1, 1) for the cell [1, 1] of edge coordinates 0..2 x 0..1).
    let mut m = titled_xy();
    m.series.push(HeatMapSeries { coordinate_definition: HeatMapCoordinateDefinition::Edge, ..HeatMapSeries::new(0.0, 2.0, 0.0, 1.0, small()) });
    let m = prepared(m);
    let r = m.series[0].get_nearest_point(&m.context(), ScreenPoint::new(150.0, 60.0), false).unwrap();
    assert_eq!(r.data_point, DataPoint::new(1.0, 0.75));
    assert!(r.text.ends_with("colour: 11"));
}

fn picture(m: &mut PlotModel) -> (Vec<String>, Vec<crate::PlotterImage>) {
    let mut rc = PixelRecorder::default();
    m.render(&mut rc, PlotterRect::new(0.0, 0.0, 300.0, 200.0));
    (super::tests_observed::lines_of(&rc), rc.images)
}

#[test]
fn the_picture_follows_reversed_axes_and_reversed_coordinates() {
    // Cells i = 0, 1, 2 have values 0, 1, 2 (dark blue) and 10, 11, 12 (dark red) above.
    for (reverse_axis, reverse_x) in [(true, false), (false, true), (true, true)] {
        let mut m = titled_xy();
        if reverse_axis {
            let c = m.axes[0].common_mut();
            c.start_position = 1.0;
            c.end_position = 0.0;
        }
        let mut s = HeatMapSeries::new(0.0, 2.0, 0.0, 1.0, ValueGrid::from_fn(3, 2, |i, j| if j == 0 { i as f64 * 6.0 } else { 12.0 - i as f64 * 6.0 }));
        if reverse_x {
            s.x0 = 2.0;
            s.x1 = 0.0;
        }
        s.interpolate = false;
        m.series.push(s);
        m.update(true);
        let (_, images) = picture(&mut m);
        let img = &images[0];
        let left_bottom = &img.pixels()[(img.width() as usize) * 4..(img.width() as usize) * 4 + 4];
        // Column 0 on screen is the data's i = 2 exactly when one (not both) is reversed.
        let flipped = reverse_axis != reverse_x;
        let want = if flipped { PlotterColors::DARK_RED } else { PlotterColors::DARK_BLUE };
        assert_eq!(left_bottom, &want.to_rgba32(), "axis reversed {reverse_axis}, x0 > x1 {reverse_x}");
    }
}

#[test]
fn the_picture_is_rebuilt_only_when_the_data_or_the_colours_change() {
    let mut m = titled_xy();
    m.series.push(HeatMapSeries { interpolate: false, ..HeatMapSeries::new(0.0, 2.0, 0.0, 1.0, small()) });
    m.update(true);
    let (_, first) = picture(&mut m);
    let (_, second) = picture(&mut m);
    assert!(first[0].shares_pixels_with(&second[0]), "drawn again from the same picture");
    // A pan (update without data) keeps the picture.
    m.axes[0].pan(20.0);
    m.update(false);
    let (_, panned) = picture(&mut m);
    assert!(panned[0].shares_pixels_with(&first[0]));
    // Changing values in place: not seen until invalidate (or update with data), as observed.
    m.series.get_as_mut::<HeatMapSeries>(0).unwrap().data[(0, 0)] = 20.0;
    let (_, same) = picture(&mut m);
    assert!(same[0].shares_pixels_with(&first[0]));
    m.series.get_as_mut::<HeatMapSeries>(0).unwrap().invalidate();
    let (_, rebuilt) = picture(&mut m);
    assert!(!rebuilt[0].shares_pixels_with(&first[0]));
    // A palette change rebuilds it at the next render (observed in .NET even without an update).
    m.axes.get_as_mut::<LinearColorAxis>(2).unwrap().palette = PlotterPalettes::hot(5);
    let (_, recoloured) = picture(&mut m);
    assert!(!recoloured[0].shares_pixels_with(&rebuilt[0]));
    assert_eq!(&recoloured[0].pixels()[0..4], &PlotterPalettes::hot(5).colors[4].to_rgba32(), "the top left is the value 10 (now the highest band)");
}

#[test]
fn nan_cells_take_the_invalid_colour_also_when_interpolating() {
    let mut m = titled_xy();
    m.axes.get_as_mut::<LinearColorAxis>(2).unwrap().invalid_number_color = PlotterColors::PINK;
    m.series.push(HeatMapSeries::new(0.0, 2.0, 0.0, 1.0, ValueGrid::from_fn(3, 2, |i, j| if i == 1 && j == 0 { f64::NAN } else { (i + 10 * j) as f64 })));
    m.update(true);
    let (lines, _) = picture(&mut m);
    let px = lines.iter().find(|l| l.starts_with("Pixels")).unwrap();
    assert_eq!(px, "Pixels [3,2] #FF8B0000 #FF00008B / #FF8B0000 #FFFFC0CB / #FF8B0000 #FF00008B");
}

#[test]
fn heat_map_labels_use_the_series_font_and_report_a_bad_format() {
    let mut m = titled_xy();
    let mut s = HeatMapSeries { label_font_size: 0.25, ..HeatMapSeries::new(0.0, 2.0, 0.0, 1.0, small()) };
    s.font = "Mono".into();
    s.font_weight = 700.0;
    m.series.push(s);
    m.update(true);
    let mut rc = RecordingRenderContext::new();
    m.render(&mut rc, PlotterRect::new(0.0, 0.0, 300.0, 200.0));
    let labels: Vec<_> = rc.calls.iter().filter_map(|c| match c {
        DrawCall::Text { text, font_family, font_weight, .. } if text.contains('.') => Some((text.clone(), font_family.clone(), *font_weight)),
        _ => None,
    }).collect();
    assert_eq!(labels.len(), 6);
    assert!(labels.iter().all(|(_, f, w)| f.as_deref() == Some("Mono") && *w == 500.0));
    m.series.get_as_mut::<HeatMapSeries>(0).unwrap().label_format_string = "{0}".into();
    let mut rc = RecordingRenderContext::new();
    m.render(&mut rc, PlotterRect::new(0.0, 0.0, 300.0, 200.0));
    assert!(m.get_last_plot_error().is_some_and(|e| e.message().contains("label_format_string")));
    assert!(rc.calls.iter().filter(|c| matches!(c, DrawCall::Text { rotation, .. } if *rotation == 0.0)).count() > 6, "the labels are still drawn");
}

#[test]
fn a_series_without_a_colour_axis_reports_an_error_and_odd_grids_draw_sensibly() {
    for s in [Box::new(HeatMapSeries::new(0.0, 2.0, 0.0, 1.0, small())) as Box<dyn Series>, Box::new(RectangleSeries::from_items([RectangleItem::new(0.0, 1.0, 0.0, 1.0, 1.0)]))] {
        let mut m = PlotModel::new();
        m.series.push(s);
        m.update(true);
        m.render(&mut RecordingRenderContext::new(), PlotterRect::new(0.0, 0.0, 300.0, 200.0));
        assert!(m.get_last_plot_error().is_some_and(|e| e.message().contains("no colour axis")));
    }
    // One cell: one unit wide (DIFFERENCE: .NET gives NaN); an empty grid: nothing, no error.
    let mut m = titled_xy();
    m.series.push(HeatMapSeries::new(4.0, 4.0, 2.0, 2.0, ValueGrid::from_fn(1, 1, |_, _| 4.0)));
    m.series.push(HeatMapSeries::new(0.0, 1.0, 0.0, 1.0, ValueGrid::default()));
    m.update(true);
    let s = m.series.get_as::<HeatMapSeries>(0).unwrap();
    assert_eq!((s.min_x(), s.max_x(), s.min_y(), s.max_y()), (3.5, 4.5, 1.5, 2.5));
    m.render(&mut RecordingRenderContext::new(), PlotterRect::new(0.0, 0.0, 300.0, 200.0));
    assert!(m.get_last_plot_error().is_none());
}

#[test]
fn rectangle_labels_are_relative_to_the_rectangle_and_the_tracker_finds_the_item() {
    let mut m = titled_xy();
    let mut s = RectangleSeries::from_items([RectangleItem::new(0.0, 1.0, 0.0, 1.0, 1.0), RectangleItem::new(0.5, 1.5, 0.5, 1.5, 3.0)]);
    s.label_font_size = 0.3;
    s.title = "R".into();
    m.series.push(s);
    let m = prepared(m);
    let mut rc = RecordingRenderContext::new();
    let mut m = m;
    m.render(&mut rc, PlotterRect::new(0.0, 0.0, 300.0, 200.0));
    let (rect, size) = rc.calls.iter().zip(rc.calls.iter().skip(1)).find_map(|(a, b)| match (a, b) {
        (DrawCall::Rectangle { rectangle, .. }, DrawCall::Text { font_size, text, .. }) if text == "1.00" => Some((*rectangle, *font_size)),
        _ => None,
    }).expect("a rectangle followed by its label");
    assert!(close(size, 0.3 * rect.height));
    let ctx = m.context();
    let s = &m.series[0];
    let centre = m.axes[0].transform_xy(1.2, 1.2, &m.axes[1]);
    let hit = s.get_nearest_point(&ctx, centre, false).unwrap();
    assert_eq!((hit.item, hit.data_point), (Some(1), DataPoint::new(1.0, 1.0)));
    assert_eq!(hit.text, "R\nX axis: 1\nY axis: 1\ncolour: 3");
    let low = m.axes[0].transform_xy(0.2, 0.2, &m.axes[1]);
    assert_eq!(s.get_nearest_point(&ctx, low, false).unwrap().item, Some(0));
    assert_eq!(s.hit_test(&ctx, &HitTestArguments::new(low, 1.0)).unwrap().item, Some(0));
    let outside = m.axes[0].transform_xy(1.4, 0.2, &m.axes[1]);
    assert!(s.get_nearest_point(&ctx, outside, false).is_none());
}

#[test]
fn rectangles_an_axis_cannot_show_are_left_out() {
    let mut m = PlotModel::new();
    m.axes.push(LinearAxis::new(AxisPosition::Bottom));
    m.axes.push(LogarithmicAxis::new(AxisPosition::Left));
    m.axes.push(LinearColorAxis::new(AxisPosition::Right, PlotterPalettes::jet(5)));
    m.series.push(RectangleSeries::from_items([RectangleItem::new(0.0, 1.0, 1.0, 10.0, 1.0), RectangleItem::new(1.0, 2.0, 0.0, 100.0, 2.0)]));
    m.update(true);
    let mut rc = RecordingRenderContext::new();
    m.render(&mut rc, PlotterRect::new(0.0, 0.0, 300.0, 200.0));
    let series_rects = rc.calls.iter().filter(|c| matches!(c, DrawCall::Rectangle { edge_rendering_mode, .. } if *edge_rendering_mode == crate::EdgeRenderingMode::PreferSharpness)).count();
    assert_eq!(series_rects, 1 + 1, "one item and the plot-area border");
}

#[test]
fn the_vector_tracker_answers_as_observed() {
    let mut m = titled_xy();
    let mut s = VectorSeries::from_items([
        VectorItem::new(DataPoint::new(0.0, 0.0), DataVector::new(1.0, 0.0), 1.0),
        VectorItem::new(DataPoint::new(1.0, 1.0), DataVector::new(0.5, 1.0), 3.0),
        VectorItem::new(DataPoint::new(3.0, 0.5), DataVector::new(-1.0, 0.5), 5.0),
    ]);
    s.title = "V".into();
    m.series.push(s);
    let mut m = prepared(m);
    let ctx = m.context();
    let s = &m.series[0];
    let a = s.get_nearest_point(&ctx, ScreenPoint::new(60.0, 150.0), true).unwrap();
    assert_eq!(a.data_point, DataPoint::new(0.0, 0.0));
    assert!(close(a.position.x, 46.470588235294116) && close(a.position.y, 146.8960784313725));
    assert_eq!(a.text, "V\nX axis: 0\nY axis: 0\ncolour: 1\nΔX axis: 1\nΔY axis: 0");
    let b = s.get_nearest_point(&ctx, ScreenPoint::new(150.0, 100.0), false).unwrap();
    assert!(close(b.position.x, 108.82352941176471) && close(b.position.y, 81.69999999999996));
    assert_eq!(b.text, "V\nX axis: 1\nY axis: 1\ncolour: 3\nΔX axis: 0.5\nΔY axis: 1");
    assert_eq!(s.get_nearest_point(&ctx, ScreenPoint::new(200.0, 160.0), false).unwrap().data_point, DataPoint::new(3.0, 0.5));
    // Observed: no hit within 10 units of these points.
    for p in [(60.0, 150.0), (150.0, 100.0), (270.0, 20.0)] {
        assert!(s.hit_test(&ctx, &HitTestArguments::new(ScreenPoint::new(p.0, p.1), 10.0)).is_none());
    }
    m.series.get_as_mut::<VectorSeries>(0).unwrap().tracker_format_string = "{0}|{1}|{2}|{3}|{4}|{5}|{6}|{7}|{8}".into();
    assert_eq!(m.series[0].get_nearest_point(&m.context(), ScreenPoint::new(60.0, 150.0), false).unwrap().text, "V|X axis|0|Y axis|0|colour|1|1|0");
}

#[test]
fn vector_and_contour_series_take_one_automatic_colour_each() {
    // Observed: three vector series then a line: the line gets the fourth colour (#204A87);
    // three contour series get #4E9A06, #C88D00, #CC0000.
    let mut m = PlotModel::new();
    for _ in 0..3 {
        m.series.push(VectorSeries::from_items([VectorItem::new(DataPoint::new(0.0, 0.0), DataVector::new(1.0, 1.0), 1.0)]));
    }
    m.series.push(LineSeries::from_points([DataPoint::new(0.0, 0.0), DataPoint::new(1.0, 1.0)]));
    m.update(true);
    assert_eq!(m.series.get_as::<LineSeries>(3).unwrap().actual_color(), PlotterColor::from_uint32(0xFF20_4A87));
    let xs = vec![0.0, 1.0, 2.0];
    let mut m = PlotModel::new();
    for _ in 0..3 {
        m.series.push(ContourSeries { contour_levels: vec![1.0], ..ContourSeries::new(ValueGrid::from_fn(3, 3, |i, j| (i + j) as f64), xs.clone(), xs.clone()) });
    }
    m.update(true);
    let colors: Vec<u32> = (0..3).map(|i| m.series.get_as::<ContourSeries>(i).unwrap().actual_color().to_uint()).collect();
    assert_eq!(colors, vec![0xFF4E_9A06, 0xFFC8_8D00, 0xFFCC_0000]);
}

fn circle_contours(set: impl FnOnce(&mut ContourSeries)) -> (PlotModel, RecordingRenderContext) {
    let mut m = PlotModel::new();
    m.axes.push(LinearAxis::new(AxisPosition::Bottom));
    m.axes.push(LinearAxis::new(AxisPosition::Left));
    let xs: Vec<f64> = (0..13).map(|i| -3.0 + 0.5 * i as f64).collect();
    let mut s = ContourSeries::new(ValueGrid::from_fn(13, 13, |i, j| xs[i] * xs[i] + 0.5 * xs[j] * xs[j]), xs.clone(), xs);
    set(&mut s);
    m.series.push(s);
    m.update(true);
    let mut rc = RecordingRenderContext::new();
    m.render(&mut rc, PlotterRect::new(0.0, 0.0, 400.0, 400.0));
    assert!(m.get_last_plot_error().is_none(), "{:?}", m.get_last_plot_error());
    (m, rc)
}

fn contour_texts(rc: &RecordingRenderContext) -> Vec<(String, f64, PlotterColor, f64)> {
    rc.calls.iter().filter_map(|c| match c {
        DrawCall::Text { text, rotation, fill, font_size, horizontal_alignment: crate::HorizontalAlignment::Center, vertical_alignment: crate::VerticalAlignment::Middle, .. } => Some((text.clone(), *rotation, *fill, *font_size)),
        _ => None,
    }).collect()
}

#[test]
fn contour_lines_labels_and_backgrounds_are_drawn_in_the_observed_order() {
    let (m, rc) = circle_contours(|s| s.contour_levels = vec![1.0, 2.0, 4.0]);
    let s = m.series.get_as::<ContourSeries>(0).unwrap();
    assert_eq!(s.contours().len(), 3, "one closed line per level");
    let kinds: Vec<char> = rc.calls.iter().filter_map(|c| match c {
        DrawCall::Line { stroke, .. } if *stroke == s.actual_color() => Some('L'),
        DrawCall::Polygon { fill, .. } if *fill == s.label_background => Some('B'),
        DrawCall::Text { horizontal_alignment: crate::HorizontalAlignment::Center, vertical_alignment: crate::VerticalAlignment::Middle, .. } => Some('T'),
        _ => None,
    }).collect();
    assert_eq!(kinds.iter().collect::<String>(), "LLLBBBTTT");
    let texts = contour_texts(&rc);
    assert_eq!(texts.iter().map(|t| t.0.as_str()).collect::<Vec<_>>(), vec!["1", "2", "4"]);
    assert!(texts.iter().all(|t| t.1 > -90.0 && t.1 <= 90.0 && t.2 == PlotterColors::BLACK && t.3 == 12.0));
    // The background is 1.2 times the text's width (0.6 x 12 per character here) and as high.
    let poly = rc.calls.iter().find_map(|c| match c {
        DrawCall::Polygon { points, .. } => Some(points.clone()),
        _ => None,
    }).unwrap();
    let (w, h) = (poly[0].distance_to(poly[1]), poly[1].distance_to(poly[2]));
    assert!(close(w, 7.2 * 1.2) && close(h, 14.4), "{w} x {h}");
}

#[test]
fn contour_label_options_work() {
    // Automatic levels over 0 .. 13.5: steps of 1; every second level labelled.
    let (m, rc) = circle_contours(|s| s.label_step = 2);
    let s = m.series.get_as::<ContourSeries>(0).unwrap();
    assert_eq!(s.actual_contour_levels().first(), Some(&0.0));
    assert!(contour_texts(&rc).iter().all(|t| t.0.parse::<i32>().unwrap() % 2 == 0));
    // Several labels per line, a format, a colour, a size; no background.
    let (_, rc) = circle_contours(|s| {
        s.contour_levels = vec![5.0];
        s.multi_label = true;
        s.label_spacing = 60.0;
        s.label_format_string = "0.0".into();
        s.text_color = PlotterColors::RED;
        s.font_size = 10.0;
        s.label_background = PlotterColors::UNDEFINED;
    });
    let texts = contour_texts(&rc);
    assert!(texts.len() > 2 && texts.iter().all(|t| t.0 == "5.0" && t.2 == PlotterColors::RED && t.3 == 10.0));
    assert!(!rc.calls.iter().any(|c| matches!(c, DrawCall::Polygon { .. })));
    // No labels at all.
    let (_, rc) = circle_contours(|s| s.label_step = 0);
    assert!(contour_texts(&rc).is_empty());
}

#[test]
fn contour_colours_styles_and_selection() {
    let (m, rc) = circle_contours(|s| {
        s.contour_levels = vec![1.0, 2.0, 4.0];
        s.contour_colors = vec![PlotterColors::RED, PlotterColors::BLUE];
        s.line_style = LineStyle::Dash;
        s.stroke_thickness = 2.0;
    });
    let lines: Vec<_> = rc.calls.iter().filter_map(|c| match c {
        DrawCall::Line { stroke, thickness, dash_array, .. } if *thickness == 2.0 => Some((*stroke, dash_array.clone())),
        _ => None,
    }).collect();
    assert_eq!(lines.iter().map(|l| l.0).collect::<Vec<_>>(), vec![PlotterColors::RED, PlotterColors::BLUE, PlotterColors::RED], "colours cycle");
    assert!(lines.iter().all(|l| l.1.as_deref() == Some(&[4.0, 1.0][..])));
    drop(m);
    let (_, rc) = circle_contours(|s| {
        s.contour_levels = vec![5.0];
        s.select();
    });
    assert!(rc.calls.iter().any(|c| matches!(c, DrawCall::Line { stroke, .. } if *stroke == PlotterColors::YELLOW)), "observed: the selection colour");
}

#[test]
fn the_contour_tracker_names_the_level() {
    let (mut m, _) = circle_contours(|s| {
        s.contour_levels = vec![1.0, 2.0, 4.0];
        s.title = "C".into();
    });
    let ctx = m.context();
    let s = &m.series[0];
    let x = &m.axes[0];
    // A point on the level-2 ellipse x^2 + 0.5 y^2 = 2 at y = 0: x = sqrt(2).
    let on = x.transform_xy(2f64.sqrt(), 0.0, &m.axes[1]);
    let r = s.get_nearest_point(&ctx, on, true).unwrap();
    assert!(r.position.distance_to(on) < 1.0, "{:?}", r.position);
    assert!(r.text.starts_with("C\nX: ") && r.text.ends_with("\nZ: 2"), "{}", r.text);
    assert!(r.item.is_none() && r.index >= 0.0);
    assert!(s.hit_test(&ctx, &HitTestArguments::new(on, 3.0)).is_some());
    let far = ScreenPoint::new(on.x, on.y - 1000.0);
    assert!(s.hit_test(&ctx, &HitTestArguments::new(far, 3.0)).is_none());
    // The coordinates must fit the data.
    m.series.get_as_mut::<ContourSeries>(0).unwrap().row_coordinates.pop();
    assert!(m.series.get_as_mut::<ContourSeries>(0).unwrap().calculate_contours().is_err());
    m.update(true);
    m.render(&mut RecordingRenderContext::new(), PlotterRect::new(0.0, 0.0, 400.0, 400.0));
    assert!(m.get_last_plot_error().is_some_and(|e| e.message().contains("13 x 13 grid")));
}

#[test]
fn vector_arrows_follow_the_head_and_start_options() {
    // Observed geometry (VECTOR plain / head 5 2 veeness 1 / start position 0.5) is in the
    // draw-record table; here the rules on a simple arrow: from (0, 0) to (1, 0).
    let mut m = PlotModel::new();
    m.axes.push(LinearAxis { axis: AxisCommon { position: AxisPosition::Bottom, minimum: -1.0, maximum: 2.0, ..Default::default() }, ..Default::default() });
    m.axes.push(LinearAxis { axis: AxisCommon { position: AxisPosition::Left, minimum: -1.0, maximum: 1.0, ..Default::default() }, ..Default::default() });
    m.series.push(VectorSeries { arrow_head_position: 0.0, label_font_size: 9.0, arrow_label_position: 1.0, color: PlotterColors::RED, ..VectorSeries::from_items([VectorItem::new(DataPoint::new(0.0, 0.0), DataVector::new(1.0, 0.0), 1.0)]) });
    m.update(true);
    let mut rc = RecordingRenderContext::new();
    m.render(&mut rc, PlotterRect::new(0.0, 0.0, 300.0, 200.0));
    let x = &m.axes[0];
    let end = x.transform_xy(1.0, 0.0, &m.axes[1]);
    let (shaft, head, label) = {
        let mut it = rc.calls.iter().skip_while(|c| !matches!(c, DrawCall::Line { stroke, .. } if *stroke == PlotterColors::RED));
        (it.next().cloned(), it.next().cloned(), it.next().cloned())
    };
    let Some(DrawCall::Line { points, thickness, .. }) = shaft else { panic!("shaft") };
    assert_eq!((points[1], thickness), (end, 2.0), "position 0: the shaft ends at the vector's end");
    let Some(DrawCall::Polygon { points: head, fill, .. }) = head else { panic!("head") };
    assert_eq!(fill, PlotterColors::RED);
    assert!(close(head[1].x, end.x + 6.0) && close(head[1].y, end.y), "the tip one head length (3 x 2) beyond");
    assert!(close(head[0].y, end.y + 4.0) && close(head[2].y, end.y - 4.0), "half width 2 x 2");
    let Some(DrawCall::Text { position, text, font_size, .. }) = label else { panic!("label") };
    assert_eq!((position, text.as_str(), font_size), (end, "1.00", 9.0));
}
