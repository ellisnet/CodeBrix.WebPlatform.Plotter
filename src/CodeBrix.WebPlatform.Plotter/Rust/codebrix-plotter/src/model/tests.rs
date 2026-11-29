//! Model tests: defaults, collections, keys, default axes, the colour cycle, selection.

use super::*;
use crate::axes::{Axis, AxisCommon, AxisPosition, LinearAxis};
use crate::series::{LineSeries, Series, SeriesCommon};
use crate::{DataPoint, EdgeRenderingMode, PlotType, PlotterColor, PlotterColors, PlotterThickness, ScreenPoint, SelectionMode};

#[test]
fn a_new_model_has_the_dotnet_defaults() {
    let m = PlotModel::new();
    assert_eq!(m.default_font_size, 12.0);
    assert_eq!((m.title_font_size, m.title_font_weight, m.subtitle_font_size, m.subtitle_font_weight), (18.0, 700.0, 14.0, 400.0));
    assert_eq!(m.title_padding, 6.0);
    assert_eq!(m.title_clipping_length, 0.9);
    assert!(m.clip_title && m.is_legend_visible && m.assign_colors_to_invisible_series);
    assert_eq!(m.padding, PlotterThickness::uniform(8.0));
    assert!(m.plot_margins.left.is_nan() && m.plot_margins.bottom.is_nan());
    assert_eq!(m.plot_area_border_thickness, PlotterThickness::uniform(1.0));
    assert_eq!(m.axis_tier_distance, 4.0);
    assert!(m.background.is_undefined() && m.plot_area_background.is_undefined());
    assert_eq!(m.plot_area_border_color, PlotterColors::BLACK);
    assert_eq!(m.text_color, PlotterColors::BLACK);
    assert!(m.title_color.is_automatic() && m.subtitle_color.is_automatic());
    assert_eq!(m.selection_color, PlotterColors::YELLOW);
    assert_eq!(m.plot_type, PlotType::XY);
    assert_eq!(m.edge_rendering_mode, EdgeRenderingMode::Automatic);
    let hex: Vec<String> = m.default_colors.iter().map(|c| format!("#{:08X}", c.to_uint())).collect();
    assert_eq!(hex, ["#FF4E9A06", "#FFC88D00", "#FFCC0000", "#FF204A87", "#FFFF0000", "#FFFFA500", "#FFFFFF00", "#FF008000", "#FF0000FF", "#FF4B0082", "#FFEE82EE"]);
}

#[test]
fn a_new_linear_axis_has_the_dotnet_defaults() {
    let a = LinearAxis::default();
    assert_eq!(a.position, AxisPosition::Left);
    assert!(a.minimum.is_nan() && a.maximum.is_nan() && a.major_step.is_nan() && a.minor_step.is_nan());
    assert_eq!((a.absolute_minimum, a.absolute_maximum), (f64::MIN, f64::MAX));
    assert_eq!((a.minimum_range, a.maximum_range), (0.0, f64::INFINITY));
    assert_eq!((a.minimum_padding, a.maximum_padding), (0.01, 0.01));
    assert_eq!((a.minimum_major_interval_count, a.maximum_major_interval_count), (2.0, f64::MAX));
    assert_eq!(a.interval_length, 60.0);
    assert_eq!((a.major_tick_size, a.minor_tick_size), (7.0, 4.0));
    assert_eq!((a.axis_tick_to_label_distance, a.axis_title_distance, a.axis_distance), (4.0, 4.0, 0.0));
    assert_eq!(a.major_gridline_color, PlotterColor::from_argb(0x40, 0, 0, 0));
    assert_eq!(a.minor_gridline_color, PlotterColor::from_argb(0x20, 0, 0, 0));
    assert!(a.minor_tickline_color.is_automatic() && a.title_color.is_automatic());
    assert_eq!(a.title_format_string, "{0} [{1}]");
    assert_eq!((a.title_position, a.title_clipping_length, a.title_font_weight), (0.5, 0.9, 400.0));
    assert_eq!((a.start_position, a.end_position), (0.0, 1.0));
    assert!(!a.is_reversed() && a.is_axis_visible && a.is_pan_enabled && a.is_zoom_enabled && a.clip_title);
    assert_eq!(a.fraction_unit, 1.0);
    assert!(a.font_size.is_nan());
    assert_eq!(a.font_weight, 400.0);
    assert_eq!(a.selection_mode, SelectionMode::All);
    assert!(a.data_minimum().is_nan());
}

#[test]
fn a_new_line_series_has_the_dotnet_defaults() {
    let s = LineSeries::default();
    assert!(s.color.is_automatic());
    assert_eq!((s.stroke_thickness, s.minimum_segment_length), (2.0, 2.0));
    assert_eq!(s.line_style, crate::LineStyle::Automatic);
    assert_eq!(s.line_join, crate::LineJoin::Bevel);
    assert!(s.is_visible && s.render_in_legend);
    assert_eq!(s.tracker_format_string, "{0}\n{1}: {2}\n{3}: {4}");
    assert!(s.min_x().is_nan());
}

#[test]
fn default_axes_are_created_and_found() {
    let mut m = PlotModel::new();
    m.series.push(LineSeries::from_points([DataPoint::new(1.0, 2.0), DataPoint::new(3.0, 5.0)]));
    m.update(true);
    assert_eq!(m.axes.len(), 2);
    assert_eq!(m.default_x_axis().unwrap().common().position, AxisPosition::Bottom);
    assert_eq!(m.default_y_axis().unwrap().common().position, AxisPosition::Left);
    assert_eq!(m.series[0].common().x_axis_index(), Some(0));
    assert_eq!((m.axes[0].common().actual_minimum(), m.axes[0].common().actual_maximum()), (0.98, 3.02));
    // A model of axes only, or of nothing, gets no default axes.
    let mut empty = PlotModel::new();
    empty.update(true);
    assert!(empty.axes.is_empty());
}

#[test]
fn keys_resolve_and_the_first_axis_of_each_orientation_is_the_default() {
    let mut m = PlotModel::new();
    for (p, k) in [(AxisPosition::Left, "L"), (AxisPosition::Right, "R"), (AxisPosition::Top, "T"), (AxisPosition::Bottom, "B")] {
        m.axes.push(LinearAxis { axis: AxisCommon { position: p, key: k.into(), ..Default::default() }, ..Default::default() });
    }
    m.series.push(LineSeries::from_points([DataPoint::new(1.0, 2.0)]));
    m.series.push(LineSeries { series: SeriesCommon { x_axis_key: "B".into(), y_axis_key: "R".into(), ..Default::default() }, ..Default::default() });
    m.update(true);
    assert_eq!(m.default_x_axis().unwrap().common().key, "T", "observed: the first horizontal axis");
    assert_eq!(m.default_y_axis().unwrap().common().key, "L");
    assert_eq!((m.series[1].common().x_axis_index(), m.series[1].common().y_axis_index()), (Some(3), Some(1)));
    assert_eq!(m.get_axis("R").unwrap().common().position, AxisPosition::Right);
    assert!(m.get_axis_as::<LinearAxis>("B").is_some());
    m.get_axis_as_mut::<LinearAxis>("B").unwrap().title = "bottom".into();
    assert_eq!(m.get_axis_mut("B").unwrap().common().title, "bottom");
    let e = m.get_axis("zz").err().unwrap();
    assert!(e.message().contains("\"zz\""), "{e}");
    assert!(m.get_legend("x").is_none());
}

#[test]
fn collections_are_easy_to_fill_and_to_read_typed() {
    let mut m = PlotModel::new();
    let i = m.axes.push(LinearAxis::new(AxisPosition::Bottom));
    assert_eq!(i, 0);
    let boxed: Box<dyn Axis> = Box::new(LinearAxis::new(AxisPosition::Left));
    m.axes.push(boxed);
    m.axes.insert(0, LinearAxis::new(AxisPosition::Top));
    assert_eq!(m.axes.len(), 3);
    assert_eq!(m.axes[0].common().position, AxisPosition::Top);
    assert!(m.axes.get_as::<LinearAxis>(1).is_some());
    assert!(m.axes.get_as::<LinearAxis>(7).is_none());
    assert_eq!(m.axes.position_of::<LinearAxis>(), Some(0));
    assert!(m.axes[2].downcast_ref::<LinearAxis>().is_some());
    m.axes.get_as_mut::<LinearAxis>(2).unwrap().minimum = 3.0;
    assert_eq!(m.axes[2].common().minimum, 3.0);
    assert!(m.axes.remove(0).is_some());
    assert!(m.axes.remove(9).is_none());
    assert_eq!(m.axes.iter().count(), 2);
    assert_eq!(m.axes.iter().next_back().unwrap().common().position, AxisPosition::Left);
    for a in m.axes.iter_mut() {
        a.common_mut().title = "t".into();
    }
    assert!(m.axes.iter().all(|a| a.common().title == "t"));
    m.axes.clear();
    assert!(m.axes.is_empty());
    assert!(format!("{m:?}").contains("PlotModel"));
}

#[test]
fn the_colour_cycle_matches_the_dotnet_library() {
    let mut m = PlotModel::new();
    for i in 0..4 {
        let mut s = LineSeries::from_points([DataPoint::new(i as f64, i as f64)]);
        s.is_visible = i != 1;
        m.series.push(s);
    }
    m.series.push(LineSeries { color: PlotterColors::BLACK, points: vec![DataPoint::new(0.0, 0.0)], ..Default::default() });
    m.series.push(LineSeries::from_points([DataPoint::new(0.0, 0.0)]));
    let colours = |m: &PlotModel| m.series.iter().map(|s| format!("#{:08X}", s.downcast_ref::<LineSeries>().unwrap().actual_color().to_uint())).collect::<Vec<_>>();
    m.update(true);
    // Observed: the invisible second series takes a colour; the fixed black one does not.
    assert_eq!(colours(&m), ["#FF4E9A06", "#FFC88D00", "#FFCC0000", "#FF204A87", "#FF000000", "#FFFF0000"]);
    m.update(true);
    assert_eq!(colours(&m), ["#FF4E9A06", "#FFC88D00", "#FFCC0000", "#FF204A87", "#FF000000", "#FFFF0000"]);
    m.assign_colors_to_invisible_series = false;
    m.update(true);
    assert_eq!(colours(&m), ["#FF4E9A06", "#FFC88D00", "#FFC88D00", "#FFCC0000", "#FF000000", "#FF204A87"]);
    m.update(false);
    assert_eq!(colours(&m), ["#FF4E9A06", "#FFC88D00", "#FFC88D00", "#FFCC0000", "#FF000000", "#FF204A87"]);
}

#[test]
fn get_default_color_cycles_and_the_style_follows() {
    let mut m = PlotModel::new();
    let first: Vec<PlotterColor> = (0..12).map(|_| m.get_default_color()).collect();
    assert_eq!(first[11], first[0]);
    assert_eq!(m.get_default_line_style(), crate::LineStyle::Dash);
}

#[test]
fn selection_follows_the_selection_mode() {
    let mut s = LineSeries::default();
    assert!(!s.is_selected());
    s.select_item(3);
    assert!(s.is_selected() && s.is_item_selected(99), "mode All selects everything");
    s.clear_selection();
    s.selection_mode = SelectionMode::Single;
    s.select_item(1);
    s.select_item(2);
    assert_eq!(s.get_selected_items(), vec![2]);
    s.selection_mode = SelectionMode::Multiple;
    s.select_item(4);
    assert_eq!(s.get_selected_items(), vec![2, 4]);
    s.unselect_item(2);
    assert_eq!(s.get_selected_items(), vec![4]);
    s.unselect();
    assert!(!s.is_selected());
    let mut sel = Selection::everything();
    assert!(sel.is_everything_selected() && sel.is_item_selected(5, Some(1)));
    sel.clear();
    sel.select(1, Some(7));
    assert!(sel.is_item_selected(1, Some(7)) && !sel.is_item_selected(1, None));
    assert_eq!(sel.get_selected_items_with(Some(7)), vec![1]);
}

#[test]
fn hit_testing_and_queries_have_their_places() {
    let mut m = PlotModel::new();
    m.series.push(LineSeries::from_points([DataPoint::new(0.0, 0.0), DataPoint::new(1.0, 1.0)]));
    m.update(true);
    m.render(&mut crate::rendering::RecordingRenderContext::new(), crate::PlotterRect::new(0.0, 0.0, 300.0, 200.0));
    let p = m.plot_area().center();
    assert!(m.hit_test(&HitTestArguments::new(p, 10.0)).iter().all(|h| h.element == ElementRef::Series(0)), "only the series can be hit here");
    assert!(matches!(m.get_series_from_point(p, 100.0), None | Some(0)));
    assert_eq!(m.get_axes_from_point(p), (Some(0), Some(1)));
    assert_eq!(m.get_axes_from_point(ScreenPoint::new(p.x, m.plot_area().bottom() + 10.0)).0, Some(0));
    let ctx = m.context();
    assert!(ctx.clipping_rect(Some(0), Some(1)).is_some());
    assert!(ctx.axis(Some(9)).is_none());
    assert_eq!(m.width(), 300.0);
    assert_eq!(m.height(), 200.0);
}

#[test]
fn a_polar_plot_without_polar_axes_gets_a_magnitude_and_an_angle_axis() {
    // The default polar axes are created, as in .NET (a magnitude axis, then an angle axis).
    let mut m = PlotModel { plot_type: PlotType::Polar, ..Default::default() };
    m.series.push(LineSeries::from_points([DataPoint::new(1.0, 0.0)]));
    m.update(true);
    assert!(m.get_last_plot_error().is_none());
    assert_eq!((m.default_magnitude_axis_index(), m.default_angle_axis_index()), (Some(0), Some(1)));
}

#[test]
fn an_untranslatable_label_format_is_reported_and_the_plot_still_drawn() {
    let mut m = PlotModel::new();
    m.axes.push(LinearAxis { axis: AxisCommon { position: AxisPosition::Bottom, key: "x".into(), string_format: "C2".into(), ..Default::default() }, ..Default::default() });
    m.series.push(LineSeries::from_points([DataPoint::new(0.0, 0.0), DataPoint::new(1.0, 1.0)]));
    m.update(true);
    let e = m.get_last_plot_error().unwrap().message().to_string();
    assert!(e.contains("axis \"x\"") && e.contains("cannot be translated"), "{e}");
    let mut rc = crate::rendering::RecordingRenderContext::new();
    m.render(&mut rc, crate::PlotterRect::new(0.0, 0.0, 300.0, 200.0));
    assert_eq!(rc.lines().len(), 1);
    assert!(rc.texts().contains(&"0.5"), "the labels fall back to the shortest form: {:?}", rc.texts());
    // A label formatter wins over the format string.
    m.axes.get_as_mut::<LinearAxis>(0).unwrap().label_formatter = Some(std::rc::Rc::new(|v| format!("<{v}>")));
    m.update(false);
    assert!(m.get_last_plot_error().is_none());
    assert_eq!(m.axes[0].format_value(2.5), "<2.5>");
}

#[test]
fn errors_display_their_message() {
    let e = PlotterError::new("x");
    assert_eq!(e.to_string(), "x");
    let _: &dyn std::error::Error = &e;
    let s: &dyn Series = &LineSeries::default();
    assert!(s.is_xy_series());
}
