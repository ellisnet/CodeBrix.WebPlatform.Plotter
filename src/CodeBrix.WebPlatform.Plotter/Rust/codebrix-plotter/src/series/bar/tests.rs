//! Category axis and bar series tests: defaults, the category labels and ticks, the layout and
//! stacking manager, the tracker, the hit test, the legend symbol, errors - against the .NET
//! library where it was observed (`out_bar3*.txt`) - and every model of
//! the reference catalogue's groups `axes-category` and `series-bar`, built with this API.

use super::tests_observed::bar_model_named;
use super::*;
use crate::axes::{Axis, AxisCommon, AxisPosition, CategoryAxis, LinearAxis};
use crate::legends::{Legend, LegendOrientation, LegendPlacement, LegendPosition};
use crate::rendering::{DrawCall, RecordingRenderContext};
use crate::series::{Series, SeriesCommon};
use crate::{HitTestArguments, LineStyle, PlotModel, PlotterColors, PlotterRect, ScreenPoint};

fn render(m: &mut PlotModel, w: f64, h: f64) -> RecordingRenderContext {
    let mut rc = RecordingRenderContext::new();
    m.render(&mut rc, PlotterRect::new(0.0, 0.0, w, h));
    rc
}

fn rectangles(rc: &RecordingRenderContext) -> Vec<PlotterRect> {
    rc.calls
        .iter()
        .filter_map(|c| match c {
            DrawCall::Rectangle { rectangle, stroke, .. } if *stroke != PlotterColors::UNDEFINED && rectangle.width < 400.0 => Some(*rectangle),
            _ => None,
        })
        .collect()
}

fn named(name: &str) -> PlotModel {
    let mut m = bar_model_named(name).expect("a model of the table");
    m.update(true);
    m
}

#[test]
fn a_new_category_axis_has_the_dotnet_defaults() {
    let a = CategoryAxis::default();
    assert_eq!(a.position, AxisPosition::Bottom);
    assert_eq!(a.major_step, 1.0);
    assert!(a.minor_step.is_nan());
    assert_eq!((a.minimum_padding, a.maximum_padding), (0.0, 0.0));
    assert_eq!(a.gap_width, 1.0);
    assert!(!a.is_tick_centered);
    assert!(a.labels.is_empty());
    assert_eq!(a.title_format_string, "{0} [{1}]");
}

#[test]
fn a_new_bar_series_has_the_dotnet_defaults() {
    let s = BarSeries::default();
    assert_eq!(s.bar_width, 1.0);
    assert!(s.fill_color.is_automatic());
    assert!(s.negative_fill_color.is_undefined());
    assert_eq!(s.stroke_color, PlotterColors::BLACK);
    assert_eq!((s.stroke_thickness, s.base_value, s.label_margin, s.label_angle), (0.0, 0.0, 2.0, 0.0));
    assert!(s.base_line.is_nan() && s.actual_base_line().is_nan());
    assert!(!s.is_stacked && !s.overlaps_stack && s.stack_group.is_empty());
    assert_eq!(s.label_placement, LabelPlacement::Outside);
    assert!(s.label_format_string.is_empty());
    assert!(s.label_color.is_undefined());
    assert_eq!(s.tracker_format_string, "{0}\n{1}: {2}");
    let item = BarItem::default();
    assert!(item.value.is_nan());
    assert_eq!(item.category_index, -1);
    assert!(item.color.is_automatic());
    assert_eq!([LabelPlacement::Outside as i32, LabelPlacement::Inside as i32, LabelPlacement::Middle as i32, LabelPlacement::Base as i32], [0, 1, 2, 3]);
}

#[test]
fn a_value_has_the_label_of_the_category_it_truncates_to() {
    let mut m = named("category axis alone (3 labels, no series)");
    render(&mut m, 600.0, 400.0);
    let a = m.axes.get_as::<CategoryAxis>(0).expect("category axis");
    // (value, label) observed: CategoryAxis.FormatValue / GetValue - except NaN, which .NET answers
    // with "A" (the first label) and this library with none (deliberate).
    let observed: [(f64, &str); 16] = [(-1.0, ""), (-0.6, "A"), (-0.5, "A"), (-0.4, "A"), (0.0, "A"), (0.4, "A"), (0.5, "A"), (0.6, "A"), (1.0, "B"), (1.5, "B"), (2.0, "C"), (2.4, "C"), (2.5, "C"), (3.0, ""), (10.0, ""), (f64::NAN, "")];
    for (x, want) in observed {
        assert_eq!(a.format_value(x), want, "FormatValue({x})");
        assert_eq!(a.get_value(x).map(|c| c.into_owned()).unwrap_or_default(), want);
    }
    assert_eq!(a.category_count(), 3);
    assert_eq!(a.actual_labels(), ["A", "B", "C"]);
    assert_eq!((a.actual_minimum(), a.actual_maximum(), a.actual_major_step(), a.actual_minor_step()), (-0.5, 2.5, 1.0, 1.0));
}

#[test]
fn the_ticks_sit_between_the_categories_and_the_labels_on_them() {
    let ticks = |m: &PlotModel| {
        let a = m.axes.get(0).expect("axis");
        let (mut l, mut t, mut n) = (Vec::new(), Vec::new(), Vec::new());
        a.get_tick_values(&mut l, &mut t, &mut n);
        (l, t, n)
    };
    // (model, label values, tick values) observed.
    let cases: [(&str, &[f64], &[f64]); 5] = [
        ("columns one series", &[0.0, 1.0, 2.0, 3.0], &[-0.5, 0.5, 1.5, 2.5, 3.5]),
        ("tick centered gridlines", &[0.0, 1.0, 2.0, 3.0], &[0.0, 1.0, 2.0, 3.0]),
        ("category major step 2", &[0.0, 2.0, 4.0], &[-0.5, 1.5, 3.5]),
        ("category explicit min max", &[1.0, 2.0], &[0.5, 1.5, 2.5]),
        ("category with padding", &[0.0, 1.0, 2.0], &[-0.5, 0.5, 1.5, 2.5]),
    ];
    for (name, labels, tick_values) in cases {
        let mut m = named(name);
        render(&mut m, 600.0, 400.0);
        let (l, t, n) = ticks(&m);
        assert_eq!(l, labels, "{name} labels");
        assert_eq!(t, tick_values, "{name} ticks");
        assert!(n.is_empty(), "{name}: no minor ticks");
    }
}

#[test]
fn without_labels_the_categories_are_numbered() {
    // (model, actual labels, data range) observed.
    for (name, labels, range) in [("no labels", vec!["1", "2", "3"], (-0.5, 2.5)), ("bar no category axis", vec!["1", "2"], (-0.5, 1.5)), ("E5 category no labels line", vec!["1", "2", "3"], (-0.5, 2.0)), ("E6 category no labels no series", vec!["1"], (-0.5, 0.5))] {
        let mut m = named(name);
        render(&mut m, 600.0, 400.0);
        let a = m.axes.iter().find_map(|a| a.as_category_axis()).expect("a category axis");
        assert_eq!(a.actual_labels(), labels, "{name}");
        assert_eq!((a.data_minimum(), a.data_maximum()), range, "{name}");
    }
}

#[test]
fn a_bar_series_without_axes_gets_a_category_axis_on_the_left() {
    let mut m = PlotModel::new();
    m.series.push(BarSeries::from_values([4.0, 7.0]));
    m.update(true);
    assert_eq!(m.axes.len(), 2);
    assert!(m.axes.get_as::<LinearAxis>(0).is_some_and(|a| a.position == AxisPosition::Bottom));
    assert!(m.axes.get_as::<CategoryAxis>(1).is_some_and(|a| a.position == AxisPosition::Left));
    assert!(m.get_last_plot_error().is_none());
}

#[test]
fn a_bar_series_without_a_category_axis_is_an_update_error() {
    let mut m = PlotModel::new();
    m.axes.push(LinearAxis::new(AxisPosition::Bottom));
    m.axes.push(LinearAxis::new(AxisPosition::Left));
    m.series.push(BarSeries::from_values([4.0, 7.0]));
    m.update(true);
    let e = m.get_last_plot_error().expect("an error").message().to_string();
    assert!(e.contains("CategoryAxis"), "{e}");
    let rc = render(&mut m, 600.0, 400.0);
    assert_eq!(rc.texts().first(), Some(&"Plotter error"));
}

#[test]
fn a_label_format_with_a_missing_argument_is_reported_and_the_bars_are_drawn() {
    for format in ["{0}|{1}", "{1}", "{2}"] {
        let mut m = named("columns one series");
        m.series.get_as_mut::<BarSeries>(0).expect("bars").label_format_string = format.into();
        m.update(true);
        let rc = render(&mut m, 600.0, 400.0);
        assert_eq!(rectangles(&rc).len(), 4, "{format}");
        assert!(m.get_last_plot_error().is_some_and(|e| e.message().contains(format)), "{format}");
    }
}

#[test]
fn the_value_axis_takes_in_zero_the_values_and_the_stacks() {
    // (model, series, MinX, MaxX, ActualBaseLine) observed.
    let cases: [(&str, usize, f64, f64, f64); 10] = [
        ("stacked mixed signs", 2, -7.0, 9.0, 0.0),
        ("columns one series", 0, 0.0, 165.0, 0.0),
        ("negative fill", 0, -5.0, 6.0, 0.0),
        ("E1 all negative", 0, -7.0, 0.0, 0.0),
        ("E2 base value 50 values above", 0, 0.0, 70.0, 0.0),
        ("E3 base line 30 values above", 0, 0.0, 70.0, 30.0),
        ("stacked three", 2, 0.0, 20.0, 0.0),
        ("E4 stacked base 10 small values", 1, 10.0, 24.0, 0.0),
        ("E7 stacked uneven presence", 1, 0.0, 8.0, 0.0),
        ("E19 stacked labels outside negative", 1, -8.0, 0.0, 0.0),
    ];
    for (name, index, min_x, max_x, base_line) in cases {
        let m = named(name);
        let s = m.series.get_as::<BarSeries>(index).expect("bars");
        assert_eq!((s.min_x(), s.max_x(), s.actual_base_line()), (min_x, max_x, base_line), "{name}");
        assert!(s.min_y().is_nan() && s.max_y().is_nan());
    }
    let invisible = named("invisible series in group");
    assert!(invisible.series.get_as::<BarSeries>(1).expect("bars").actual_base_line().is_nan(), "an invisible series is not laid out");
}

#[test]
fn stacks_of_different_base_values_stay_inside_the_value_axis() {
    // DIFFERENCE: .NET gives these series the extents [10,15], [2,10], [-1,10] (its own base
    // plus the stack sums) and its value axis ends at 15 although the second bar reaches 18.
    // The bars are where .NET draws them; here the value axis takes them all in.
    let mut m = {
        let mut m = PlotModel::new();
        let mut c = CategoryAxis::with_labels(AxisPosition::Bottom, ["A"]);
        c.key = "c".into();
        m.axes.push(c);
        m.axes.push(LinearAxis { axis: AxisCommon { position: AxisPosition::Left, key: "v".into(), ..Default::default() }, ..Default::default() });
        for (v, base) in [(5.0, 10.0), (3.0, 2.0), (-3.0, 2.0)] {
            m.series.push(BarSeries { series: SeriesCommon { x_axis_key: "v".into(), y_axis_key: "c".into(), ..Default::default() }, items: vec![BarItem::new(v)], is_stacked: true, base_value: base, ..Default::default() });
        }
        m
    };
    m.update(true);
    render(&mut m, 600.0, 400.0);
    let bars: Vec<(f64, f64)> = (0..3)
        .map(|i| {
            let s = m.series.get_as::<BarSeries>(i).expect("bars");
            let p = s.layout().placement(0).expect("placement");
            (p.stack_base, p.stack_base + s.items[0].value)
        })
        .collect();
    assert_eq!(bars, [(10.0, 15.0), (15.0, 18.0), (2.0, -1.0)]);
    let v = m.axes.get(1).expect("value axis").common();
    assert!(v.data_minimum() <= -1.0 && v.data_maximum() >= 18.0, "{} {}", v.data_minimum(), v.data_maximum());
}

#[test]
fn a_missing_value_keeps_the_categories_of_the_bars_after_it() {
    // DIFFERENCE: .NET draws the 5 of [4, NaN, 5] in the second category.
    let mut m = named("NaN item");
    let rc = render(&mut m, 600.0, 400.0);
    let r = rectangles(&rc);
    assert_eq!(r.len(), 2);
    let c = m.axes.get(0).expect("category axis");
    assert!((r[1].center().x - c.transform(2.0)).abs() < 1e-9);
}

#[test]
fn the_layout_places_slots_per_category_and_centres_what_is_there() {
    // Category units observed (rects.py summaries).
    let place = |name: &str, series: usize, item: usize| {
        let m = named(name);
        let p = *m.series.get_as::<BarSeries>(series).expect("bars").layout().placement(item).expect("placement");
        (p.position, p.width)
    };
    let close = |a: (f64, f64), b: (f64, f64)| (a.0 - b.0).abs() < 1e-12 && (a.1 - b.1).abs() < 1e-12;
    assert!(close(place("columns one series", 0, 0), (-0.25, 0.5)));
    assert!(close(place("grouped three", 1, 2), (2.0 - 1.0 / 12.0, 1.0 / 6.0)));
    assert!(close(place("bar widths 0.5 and 2", 1, 0), (-0.15, 0.4)));
    assert!(close(place("bar width stacked mix", 0, 0), (-0.125, 0.5 / 6.0)));
    assert!(close(place("gap width 0.2", 0, 0), (-1.0 / 1.2 / 2.0, 1.0 / 1.2 / 2.0)));
    assert!(close(place("uneven series lengths", 0, 2), (1.875, 0.25)), "alone in its category: centred");
    assert!(close(place("E9 NaN in second series", 0, 1), (0.75, 0.25)), "a NaN item still takes its slot");
    assert!(close(place("E7 stacked uneven presence", 2, 2), (1.875, 0.25)));
    let explicit = named("explicit category indices");
    let s = explicit.series.get_as::<BarSeries>(0).expect("bars");
    let categories: Vec<Option<usize>> = s.layout().placements().iter().map(|p| p.category).collect();
    assert_eq!(categories, [Some(2), Some(1), Some(0), Some(3)], "-1 is the item's own position");
    let fewer = named("fewer labels than items");
    assert_eq!(fewer.series.get_as::<BarSeries>(0).expect("bars").layout().placement(3).expect("p").category, None, "beyond the labels: not drawn");
}

#[test]
fn the_tracker_hits_the_bar_under_the_point() {
    let mut m = named("track columns");
    render(&mut m, 600.0, 400.0);
    let ctx = m.context();
    let (s0, s1) = (m.series.get(0).expect("s0"), m.series.get(1).expect("s1"));
    // Points and results observed (out_bar3track.txt).
    let hit = s0.get_nearest_point(&ctx, ScreenPoint::new(107.27499999999999, 206.5595365418895), false).expect("a hit");
    assert_eq!(hit.text, "2026\nNorth: 150");
    assert_eq!((hit.data_point.x, hit.data_point.y, hit.index, hit.item), (0.0, 150.0, 0.0, Some(0)));
    assert_eq!(hit.position, ScreenPoint::new(107.27499999999999, 206.5595365418895));
    assert_eq!((hit.x_axis, hit.y_axis), (Some(1), Some(0)));
    assert_eq!(hit.line_extents, PlotterRect::default());
    assert!(s1.get_nearest_point(&ctx, ScreenPoint::new(107.27499999999999, 206.5595365418895), false).is_none());
    let south = s0.get_nearest_point(&ctx, ScreenPoint::new(285.075, 279.63737373737376), true).expect("a hit");
    assert_eq!((south.text.as_str(), south.index), ("2026\nSouth: 88", 1.0));
    assert!(s0.get_nearest_point(&ctx, ScreenPoint::new(129.5, 206.5595365418895), false).is_some(), "on the edge");
    for p in [(76.16, 154.3610814022579), (107.27499999999999, 29.084789067142015), (218.39999999999998, 321.3961378490791), (49.49, 361.0669637551991), (1018.4999999999999, 258.7579916815211)] {
        assert!(s0.get_nearest_point(&ctx, ScreenPoint::new(p.0, p.1), false).is_none(), "{p:?}");
    }
    let h = s0.hit_test(&ctx, &HitTestArguments::new(ScreenPoint::new(285.075, 279.63737373737376), 5.0)).expect("a hit");
    assert_eq!((h.index, h.item), (1.0, Some(1)));
    let hits = m.hit_test(&HitTestArguments::new(ScreenPoint::new(107.27499999999999, 206.5595365418895), 5.0));
    assert_eq!(hits.len(), 1);
    assert_eq!(m.get_series_from_point(ScreenPoint::new(107.27499999999999, 206.5595365418895), 100.0), Some(0));
}

#[test]
fn the_tracker_of_stacked_bars_reports_the_bars_own_value() {
    let mut m = named("track stacked");
    render(&mut m, 600.0, 400.0);
    let ctx = m.context();
    let b = m.series.get(1).expect("b").get_nearest_point(&ctx, ScreenPoint::new(172.15, 175.24046345811053), false).expect("a hit");
    assert_eq!((b.text.as_str(), b.data_point.x, b.data_point.y), ("b\nA: 3", 0.0, 3.0));
    assert!(m.series.get(0).expect("a").get_nearest_point(&ctx, ScreenPoint::new(172.15, 175.24046345811053), false).is_none());
    assert_eq!(m.series.get(1).expect("b").get_nearest_point(&ctx, ScreenPoint::new(449.65000000000003, 49.96417112299464), false).map(|h| h.text), Some("b\nB: 4".to_string()));
    assert_eq!(m.get_series_from_point(ScreenPoint::new(172.15, 175.24046345811053), 100.0), Some(1));
}

#[test]
fn the_tracker_skips_missing_values_and_knows_the_base_value() {
    let mut m = named("E24 track NaN");
    render(&mut m, 600.0, 400.0);
    let ctx = m.context();
    let s = m.series.get(0).expect("s");
    assert!(s.get_nearest_point(&ctx, ScreenPoint::new(447.84999999999997, 363.1549019607843), false).is_none());
    assert_eq!(s.get_nearest_point(&ctx, ScreenPoint::new(237.02499999999998, 18.645098039215636), false).map(|h| h.text), Some("\nA: 4".to_string()));
    assert!(s.get_nearest_point(&ctx, ScreenPoint::new(96.47500000000001, 363.1549019607843), false).is_some());
    let mut m = named("E25 track base value");
    render(&mut m, 600.0, 400.0);
    let ctx = m.context();
    let s = m.series.get(0).expect("s");
    assert_eq!(s.get_nearest_point(&ctx, ScreenPoint::new(449.65000000000003, 101.99424414927257), false).map(|h| h.text), Some("bv\nB: 45".to_string()));
    assert!(s.get_nearest_point(&ctx, ScreenPoint::new(449.65000000000003, 196.45660974067044), false).is_none());
}

#[test]
fn a_tracker_format_with_a_missing_argument_says_so_in_the_text() {
    // C# throws a FormatException out of GetNearestPoint; here the hit carries the error.
    let mut m = named("track horizontal");
    render(&mut m, 600.0, 400.0);
    let ctx = m.context();
    let hit = m.series.get(0).expect("s").get_nearest_point(&ctx, ScreenPoint::new(408.18382352941165, 278.75000000000006), false).expect("a hit");
    assert!(hit.text.contains("cannot be used"), "{}", hit.text);
}

#[test]
fn the_legend_symbol_is_a_square_in_the_fill_and_stroke() {
    let mut m = named("columns one series");
    {
        let s = m.series.get_as_mut::<BarSeries>(0).expect("bars");
        s.stroke_color = PlotterColors::RED;
        s.stroke_thickness = 2.0;
    }
    m.update(true);
    let mut rc = RecordingRenderContext::new();
    let ctx = m.context();
    m.series.get(0).expect("bars").render_legend(&mut rc, PlotterRect::new(10.0, 20.0, 30.0, 15.0), &ctx);
    // Observed: Rectangle [L19 T21.5 W12 H12] fill=series stroke=#FFFF0000 t=2 Automatic.
    assert_eq!(rc.calls, vec![DrawCall::Rectangle { rectangle: PlotterRect::new(19.0, 21.5, 12.0, 12.0), fill: crate::DEFAULT_COLORS[0], stroke: PlotterColors::RED, thickness: 2.0, edge_rendering_mode: crate::EdgeRenderingMode::Automatic }]);
}

#[test]
fn update_false_keeps_the_layout() {
    let mut m = named("stacked three");
    let before = m.series.get_as::<BarSeries>(2).expect("bars").layout().placements().to_vec();
    m.update(false);
    assert_eq!(m.series.get_as::<BarSeries>(2).expect("bars").layout().placements(), before.as_slice());
    m.axes.get_as_mut::<CategoryAxis>(0).expect("category").gap_width = 0.0;
    m.update(false);
    assert_eq!(m.series.get_as::<BarSeries>(2).expect("bars").layout().placement(0).expect("p").width, 1.0, "gap width 0: the stack's slot fills the category");
}

// ----- the reference catalogue (CATALOGUE.md), groups axes-category and series-bar -----

fn catalogue_columns(labels: &[&str], cat: impl FnOnce(&mut CategoryAxis), value: impl FnOnce(&mut LinearAxis), series: Vec<BarSeries>) -> PlotModel {
    let mut m = PlotModel::new();
    let mut c = CategoryAxis::with_labels(AxisPosition::Bottom, labels.iter().copied());
    c.key = "c".into();
    cat(&mut c);
    let mut v = LinearAxis { axis: AxisCommon { position: AxisPosition::Left, key: "v".into(), minimum_padding: 0.0, maximum_padding: 0.06, ..Default::default() }, ..Default::default() };
    value(&mut v);
    m.axes.push(c);
    m.axes.push(v);
    for mut s in series {
        s.x_axis_key = "v".into();
        s.y_axis_key = "c".into();
        m.series.push(s);
    }
    m
}

fn draw_catalogue(id: &str, mut m: PlotModel) {
    m.background = PlotterColors::WHITE;
    m.update(true);
    let rc = render(&mut m, 800.0, 500.0);
    assert!(m.get_last_plot_error().is_none(), "{id}: {:?}", m.get_last_plot_error());
    assert!(!rectangles(&rc).is_empty(), "{id}: bars drawn");
}

#[test]
fn the_catalogue_category_axis_models_build_and_render() {
    let mut m = catalogue_columns(&["Jan", "Feb", "Mar", "Apr", "May", "Jun"], |_| {}, |v| v.absolute_minimum = 0.0, vec![BarSeries::from_values([12.0, 19.0, 7.0, 15.0, 22.0, 9.0])]);
    m.title = "Category axis".into();
    draw_catalogue("category-columns", m);
    let mut m = catalogue_columns(&["Category alpha", "Category beta", "Category gamma", "Category delta", "Category epsilon"], |c| c.angle = -45.0, |_| {}, vec![BarSeries { fill_color: PlotterColors::STEEL_BLUE, ..BarSeries::from_values([5.0, 8.0, 3.0, 6.0, 9.0]) }]);
    m.title = "Angled category labels".into();
    draw_catalogue("category-angled-labels", m);
    let mut m = catalogue_columns(
        &["A", "B", "C", "D"],
        |c| {
            c.gap_width = 0.2;
            c.is_tick_centered = true;
            c.major_gridline_style = LineStyle::Solid;
        },
        |_| {},
        vec![BarSeries::from_values([4.0, 7.0, 5.0, 6.0])],
    );
    m.title = "GapWidth 0.2, ticks centred".into();
    draw_catalogue("category-gap-tick", m);
}

#[test]
fn the_catalogue_bar_series_models_build_and_render() {
    let four = ["North", "South", "East", "West"];
    let quarters = ["Q1", "Q2", "Q3", "Q4"];
    let mut m = catalogue_columns(&four, |_| {}, |v| v.absolute_minimum = 0.0, vec![BarSeries { series: SeriesCommon { title: "2026".into(), ..Default::default() }, fill_color: PlotterColors::STEEL_BLUE, ..BarSeries::from_values([150.0, 88.0, 165.0, 102.0]) }]);
    m.title = "Columns".into();
    draw_catalogue("bar-columns", m);

    let mut m = PlotModel { title: "Horizontal bars".into(), ..Default::default() };
    m.axes.push(CategoryAxis::with_labels(AxisPosition::Left, four));
    m.axes.push(LinearAxis { axis: AxisCommon { position: AxisPosition::Bottom, minimum_padding: 0.0, maximum_padding: 0.06, extra_gridlines: vec![0.0], ..Default::default() }, ..Default::default() });
    m.series.push(BarSeries { series: SeriesCommon { title: "2025".into(), ..Default::default() }, ..BarSeries::from_values([120.0, 95.0, 140.0, 70.0]) });
    m.series.push(BarSeries { series: SeriesCommon { title: "2026".into(), ..Default::default() }, ..BarSeries::from_values([150.0, 88.0, 165.0, 102.0]) });
    m.legends.push(Legend::new(LegendPosition::BottomRight, LegendPlacement::Inside));
    draw_catalogue("bar-horizontal", m);

    let titled = |t: &str, v: [f64; 4]| BarSeries { series: SeriesCommon { title: t.into(), ..Default::default() }, ..BarSeries::from_values(v) };
    let mut m = catalogue_columns(&quarters, |_| {}, |_| {}, vec![titled("Alpha", [5.0, 7.0, 6.0, 8.0]), titled("Beta", [3.0, 4.0, 6.0, 5.0]), titled("Gamma", [6.0, 5.0, 4.0, 7.0])]);
    m.title = "Grouped columns".into();
    let mut l = Legend::new(LegendPosition::TopCenter, LegendPlacement::Outside);
    l.legend_orientation = LegendOrientation::Horizontal;
    m.legends.push(l);
    draw_catalogue("bar-grouped", m);

    let stacked = |t: &str, v: [f64; 4]| BarSeries { is_stacked: true, stack_group: "s".into(), ..titled(t, v) };
    let mut m = catalogue_columns(&quarters, |_| {}, |_| {}, vec![stacked("Alpha", [5.0, 7.0, 6.0, 8.0]), stacked("Beta", [3.0, 4.0, 6.0, 5.0]), stacked("Gamma", [6.0, 5.0, 4.0, 7.0])]);
    m.title = "Stacked columns".into();
    m.legends.push(Legend::new(LegendPosition::RightTop, LegendPlacement::Outside));
    draw_catalogue("bar-stacked", m);

    let mut m = catalogue_columns(
        &["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug"],
        |_| {},
        |v| {
            v.minimum_padding = 0.01;
            v.maximum_padding = 0.01;
            v.extra_gridlines = vec![0.0];
            v.major_gridline_style = LineStyle::Dot;
        },
        vec![BarSeries { fill_color: PlotterColors::SEA_GREEN, negative_fill_color: PlotterColors::INDIAN_RED, ..BarSeries::from_values([4.0, -2.0, 6.0, -5.0, 3.0, 1.0, -1.0, 5.0]) }],
    );
    m.title = "Negative values".into();
    draw_catalogue("bar-negative", m);

    let mut m = PlotModel { title: "Bar labels".into(), ..Default::default() };
    m.axes.push(CategoryAxis::with_labels(AxisPosition::Left, ["A", "B", "C"]));
    m.axes.push(LinearAxis { axis: AxisCommon { position: AxisPosition::Bottom, minimum_padding: 0.0, maximum_padding: 0.12, ..Default::default() }, ..Default::default() });
    for (k, p) in [LabelPlacement::Outside, LabelPlacement::Inside, LabelPlacement::Middle, LabelPlacement::Base].into_iter().enumerate() {
        let k = k as f64;
        m.series.push(BarSeries { series: SeriesCommon { title: format!("{p:?}"), ..Default::default() }, label_placement: p, label_format_string: "{0:0}".into(), ..BarSeries::from_values([20.0 + 10.0 * k, 35.0 + 5.0 * k, 50.0 - 5.0 * k]) });
    }
    m.legends.push(Legend::new(LegendPosition::RightTop, LegendPlacement::Outside));
    draw_catalogue("bar-labels", m);

    let mut m = catalogue_columns(
        &["A", "B", "C", "D", "E"],
        |_| {},
        |v| {
            v.minimum_padding = 0.01;
            v.maximum_padding = 0.01;
            v.extra_gridlines = vec![50.0];
        },
        vec![BarSeries { base_value: 50.0, fill_color: PlotterColors::GOLDENROD, stroke_color: PlotterColors::BLACK, stroke_thickness: 1.0, ..BarSeries::from_values([62.0, 45.0, 71.0, 38.0, 55.0]) }],
    );
    m.title = "BaseValue = 50".into();
    draw_catalogue("bar-basevalue", m);
}

#[test]
fn a_custom_bar_family_series_plugs_into_the_layout_manager() {
    // The seam for a bar-family series: a series of its own implementing the participant
    // trait is laid out beside a BarSeries in the slots of one category axis.
    use std::any::Any;
    #[derive(Default)]
    struct Marks {
        series: SeriesCommon,
        values: Vec<f64>,
        layout: BarLayout,
    }
    impl BarLayoutParticipant for Marks {
        fn bar_width(&self) -> f64 {
            1.0
        }
        fn bar_items(&self, out: &mut Vec<BarItemRequest>) {
            out.extend(self.values.iter().map(|&v| BarItemRequest { category_index: -1, stack_value: v }));
        }
        fn bar_layout_mut(&mut self) -> &mut BarLayout {
            &mut self.layout
        }
    }
    impl Series for Marks {
        fn common(&self) -> &SeriesCommon {
            &self.series
        }
        fn common_mut(&mut self) -> &mut SeriesCommon {
            &mut self.series
        }
        fn as_any(&self) -> &dyn Any {
            self
        }
        fn as_any_mut(&mut self) -> &mut dyn Any {
            self
        }
        fn as_bar_layout_participant(&self) -> Option<&dyn BarLayoutParticipant> {
            Some(self)
        }
        fn as_bar_layout_participant_mut(&mut self) -> Option<&mut dyn BarLayoutParticipant> {
            Some(self)
        }
        fn render(&mut self, _rc: &mut dyn crate::rendering::RenderContext, _ctx: &crate::PlotContext<'_>) -> Result<(), crate::PlotterError> {
            Ok(())
        }
    }
    let mut m = PlotModel::new();
    m.axes.push(CategoryAxis::with_labels(AxisPosition::Left, ["A", "B"]));
    m.axes.push(LinearAxis::new(AxisPosition::Bottom));
    m.series.push(BarSeries::from_values([1.0, 2.0]));
    m.series.push(Marks { values: vec![3.0, 4.0], ..Default::default() });
    m.update(true);
    assert!(m.get_last_plot_error().is_none());
    let marks = m.series.get_as::<Marks>(1).expect("marks");
    assert_eq!(marks.layout.placement(1).map(|p| (p.position, p.width)), Some((1.0, 0.25)));
    assert_eq!(m.series.get_as::<BarSeries>(0).expect("bars").layout().placement(1).map(|p| (p.position, p.width)), Some((0.75, 0.25)));
}
