//! The test frontend of the real-Materialize tests: it names codebrix-plotter, so that the wasm32
//! check compiles the crate, its browser part and every crate it names for the browser (the
//! Animation and WebGpu crates, dioxus, web-sys with the clipboard declarations, colorous, png and
//! time with its `formatting` feature). It is checked for this machine too, as an application is
//! whose pages are prepared as HTML when it is built: so NOTHING here stands behind a
//! `target_arch`. It is checked, never run. It names a representative part
//! of the crate's public API - the model, each axis family (incl. polar and colour axes), one
//! series of every family (line, bar, statistical, grid, financial), every annotation, a legend,
//! the controller, the render contexts and exporters, the clipping and tracking helpers for
//! custom elements, math text, the hand-drawn decorator, the plot animations (options, the model's
//! animation clock, the series hooks), the
//! large-data fast path, the helper utilities and the browser view (incl. a plot layer on an
//! application's own canvas) - so that a change that breaks a public name breaks this check. A new
//! part of the crate's public API gets a use here.

use codebrix_plotter::animation::series_hooks::{list_into, shape_into};
use codebrix_plotter::animation::{AnimatedValues, AnimationCurve, AnimationViewId, EasingKind, EntranceOptions, PlotAnimationOptions};
use codebrix_plotter::annotations::{
    ArrowAnnotation, EllipseAnnotation, FunctionAnnotation, FunctionAnnotationType, ImageAnnotation, LineAnnotation, PointAnnotation, PolygonAnnotation, PolylineAnnotation, RectangleAnnotation,
    TextAnnotation,
};
use codebrix_plotter::axes::{
    defaults, AngleAxis, AngleAxisFullPlotArea, Axis, AxisPosition, CategoryAxis, CategoryColorAxis, DateTimeAxis, LinearAxis, LinearColorAxis, LogarithmicAxis, LogarithmicColorAxis, MagnitudeAxis,
    MagnitudeAxisFullPlotArea, RangeColorAxis, TimeSpanAxis,
};
use codebrix_plotter::browser::{export_png, export_svg, last_clipboard_error, offer_download, offer_text_download, PlotCanvas, PlotCanvasProps, PlotCanvasSettings, PlotLayer};
use codebrix_plotter::legends::Legend;
use codebrix_plotter::rendering::clipping::{dash_period, inflated_clip, ClipBuffers};
use codebrix_plotter::rendering::{draw_math_text, measure_math_text, CoverageBackground, PngExporter, RecordingRenderContext, RenderContext, SvgExporter, SvgRenderContext, SvgTextMode, TextRendering, WebGpuRenderContext, XkcdRenderingDecorator, XkcdRenderingOptions};
use codebrix_plotter::series::tracking::{defined_extent, nearest_by_x, nearest_point_by_x, point_extent_and_monotonic, DefinedExtent, PointExtent};
use codebrix_plotter::series::{
    AreaSeries, BarSeries, BoxPlotItem, BoxPlotSeries, CandleStickSeries, ContourSeries, ErrorBarItem, ErrorBarSeries, ExtrapolationLineSeries, FunctionSeries, HeatMapSeries, HighLowItem,
    HighLowSeries, HistogramItem, HistogramSeries, IntervalBarItem, IntervalBarSeries, LineSeries, LinearBarSeries, OhlcvItem, PieSeries, RectangleBarItem, RectangleBarSeries, RectangleItem,
    RectangleSeries, ScatterErrorPoint, ScatterErrorSeries, ScatterPoint, ScatterSeries, StairStepSeries, StemSeries, ThreeColorLineSeries, TornadoBarSeries, TwoColorAreaSeries,
    TwoColorLineSeries, VectorItem, VectorSeries, VolumeSeries,
};
use codebrix_plotter::utilities::{format_number, ArrayBuilder, FractionHelper, ScreenPointHelper, ValueGrid};
use codebrix_plotter::{DataPoint, DataVector, PlotCommands, PlotController, PlotModel, PlotType, PlotterColors, PlotterPalettes, PlotterRect, ScreenPoint, SharedPlotModel};

/// A model with one element of each family, laid out and drawn into a recording context.
fn build() -> PlotModel {
    let mut model = PlotModel { title: "Materialize".into(), ..Default::default() };
    let mut x = LinearAxis::new(AxisPosition::Bottom);
    x.format_as_fractions = true;
    x.fraction_unit = std::f64::consts::PI;
    model.axes.push(x);
    let mut y = LogarithmicAxis::new(AxisPosition::Left);
    y.use_super_exponential_format = true;
    model.axes.push(y);
    model.axes.push(LinearColorAxis::new(AxisPosition::Right, PlotterPalettes::viridis(16)));
    let _other_axes = (CategoryAxis::new(AxisPosition::Left), DateTimeAxis::new(AxisPosition::Top), TimeSpanAxis::new(AxisPosition::Top));
    let xs = ArrayBuilder::create_vector(1.0, 10.0, 10);
    model.series.push(LineSeries::from_points(xs.iter().map(|&v| DataPoint::new(v, v * v))));
    model.series.push(AreaSeries::from_points(xs.iter().map(|&v| DataPoint::new(v, v + 1.0))));
    model.series.push(ScatterSeries::from_points(xs.iter().map(|&v| ScatterPoint::new(v, 2.0 * v))));
    let _other_series = (BarSeries::from_values([1.0, 2.0]), PieSeries::from_slices([("a", 1.0), ("b", 2.0)]));
    model.legends.push(Legend::default());
    let mut note = TextAnnotation::default();
    note.text = "note".into();
    model.annotations.push(note);
    model.annotations.push(LineAnnotation::default());
    model.update(true);
    let mut rc = RecordingRenderContext::new();
    model.render(&mut rc, PlotterRect::new(0.0, 0.0, 640.0, 400.0));
    let _ = rc.measure_text(&format_number(0.5, "0.00").unwrap_or_default(), None, 12.0, 400.0);
    let _ = FractionHelper::convert_to_fraction_string(1.5, 1.0, "", 1e-6, "");
    let _ = ScreenPointHelper::get_centroid(&[]);
    let _ = defaults::label_alignment(AxisPosition::Bottom, 45.0);
    let _ = model.axes.get(0).map(|a: &dyn Axis| a.transform(1.0));
    // The large-data fast path of a linear (date, time-span) axis and the one-pass extent.
    let _: Option<(f64, f64)> = model.axes.get(0).and_then(|a: &dyn Axis| a.linear_transform());
    let _: PointExtent = point_extent_and_monotonic(&[DataPoint::new(0.0, 1.0)]);
    // The plot animations' options (off by default) and the model's animation clock.
    let _animation_types: Option<(PlotAnimationOptions, AnimationCurve, EntranceOptions, EasingKind)> = None;
    let view = AnimationViewId::new();
    model.take_animation_clock(view, 0.0);
    let _ = (model.advance_animation_clock(view, 0.5), model.animation_clock_driver(), model.animation_generation());
    model.release_animation_clock(view);
    let _ = model.without_animations(|m| m.is_animating());
    let _ = model.with_drawn_values(|m| m.series.len());
    // A series' own values for its transitions, without allocating per frame.
    let mut values = AnimatedValues::default();
    let _ = model.series.get(0).map(|s| s.animated_values_into(&mut values));
    shape_into(&mut values, &[1.0], 0);
    if let Some(list) = values.lists.first_mut() {
        list_into(&[1.0, 2.0], |v: &f64| [*v], list);
    }
    let _ = PlotterColors::STEEL_BLUE;
    other_families(&mut model);
    model
}

/// One series of every other family, the remaining annotations, the polar and colour axes, and
/// the helpers for custom elements, exporters, math text and the decorator.
fn other_families(model: &mut PlotModel) {
    let pts = || (0..5).map(|i| DataPoint::new(i as f64, i as f64));
    let _line_family = (
        TwoColorLineSeries::from_points(pts()),
        TwoColorAreaSeries::from_points(pts()),
        ThreeColorLineSeries::from_points(pts()),
        ExtrapolationLineSeries::from_points(pts()),
        StairStepSeries::from_points(pts()),
        StemSeries::from_points(pts()),
        FunctionSeries::new(f64::sin, 0.0, 1.0, 0.1, "sin"),
        LinearBarSeries::from_points(pts()),
    );
    let _bar_family = (
        ErrorBarSeries::from_items([ErrorBarItem::new(1.0, 0.1)]),
        IntervalBarSeries::from_items([IntervalBarItem::new(0.0, 1.0)]),
        RectangleBarSeries::from_items([RectangleBarItem::new(0.0, 0.0, 1.0, 1.0)]),
        TornadoBarSeries::from_pairs([(-1.0, 1.0)]),
    );
    let _statistical = (
        BoxPlotSeries::from_items([BoxPlotItem::new(0.0, 1.0, 2.0, 3.0, 4.0, 5.0)]),
        HistogramSeries::from_items([HistogramItem::new(0.0, 1.0, 0.5, 2)]),
        ScatterErrorSeries::from_points([ScatterErrorPoint::new(1.0, 1.0, 0.1, 0.2)]),
    );
    let grid = ValueGrid::from_fn(2, 2, |i, j| (i + j) as f64);
    let _grid_family = (
        HeatMapSeries::new(0.0, 1.0, 0.0, 1.0, grid.clone()),
        ContourSeries::new(grid, vec![0.0, 1.0], vec![0.0, 1.0]),
        RectangleSeries::from_items([RectangleItem::new(0.0, 1.0, 0.0, 1.0, 0.5)]),
        VectorSeries::from_items([VectorItem::new(DataPoint::new(0.0, 0.0), DataVector::new(1.0, 1.0), 1.0)]),
    );
    let _financial = (
        HighLowSeries::from_items([HighLowItem::new(0.0, 2.0, 1.0, 1.5, 1.8)]),
        CandleStickSeries::from_items([HighLowItem::high_low(1.0, 2.0, 1.0)]),
        VolumeSeries::from_items([OhlcvItem::new(0.0, 1.0, 2.0, 0.5, 1.5, 10.0, 5.0)]),
    );
    let _annotations = (
        ArrowAnnotation::new(DataPoint::new(0.0, 0.0), DataPoint::new(1.0, 1.0)),
        EllipseAnnotation::new(0.0, 0.0, 1.0, 1.0),
        FunctionAnnotation::new(FunctionAnnotationType::EquationX, |x| x * x),
        ImageAnnotation::default(),
        PointAnnotation::new(1.0, 1.0),
        PolygonAnnotation::from_points(pts()),
        PolylineAnnotation::from_points(pts()),
        RectangleAnnotation::new(0.0, 1.0, 0.0, 1.0),
    );
    let mut ranges = RangeColorAxis::new(AxisPosition::Right);
    ranges.add_range(0.0, 1.0, PlotterColors::RED);
    let _colour_axes = (LogarithmicColorAxis::new(AxisPosition::Right, PlotterPalettes::jet(5)), CategoryColorAxis::new(AxisPosition::Right, ["a", "b"], PlotterPalettes::hot(2)), ranges);
    let mut polar = PlotModel { plot_type: PlotType::Polar, ..Default::default() };
    polar.axes.push(AngleAxis::new());
    polar.axes.push(MagnitudeAxis::new());
    let _full_area = (AngleAxisFullPlotArea::new(), MagnitudeAxisFullPlotArea::new());
    polar.use_hand_drawn_style(XkcdRenderingOptions::default());
    let _decorator: Option<XkcdRenderingDecorator<'static>> = None;
    let _caps = (XkcdRenderingDecorator::MAX_SKETCH_SAMPLES_PER_SHAPE, XkcdRenderingDecorator::MAX_SKETCH_SAMPLES_PER_FRAME);
    // The helpers a custom series or annotation uses.
    let xs = [0.0, 1.0, 2.0];
    let _ = nearest_by_x(xs.len(), |i| xs[i], 1.2, |i| (xs[i] - 1.2f64).abs(), |i| Some((xs[i] - 1.2f64).abs()));
    let extent: DefinedExtent = defined_extent(&xs, |x| *x);
    let _ = (extent.range(xs.len()), nearest_point_by_x as fn(usize, fn(usize) -> DataPoint, &dyn Axis, &dyn Axis, ScreenPoint) -> Option<(usize, f64)>);
    let mut clip = ClipBuffers::new();
    let _ = clip.clip_polyline_dashed(&[ScreenPoint::new(0.0, 0.0), ScreenPoint::new(1.0e9, 0.0)], inflated_clip(PlotterRect::new(0.0, 0.0, 10.0, 10.0), PlotterRect::new(0.0, 0.0, 10.0, 10.0), 1.0), dash_period(Some(&[4.0, 2.0]), 1.0));
    // Exporters, math text.
    let svg = SvgExporter::new(320.0, 200.0);
    let _ = svg.export_to_string(model);
    let _svg_context: Option<(SvgRenderContext, SvgTextMode)> = None;
    let _png = PngExporter::new(320.0, 200.0);
    // Text: coverage text by default, outlines on request.
    let _outlined = PngExporter { text_rendering: TextRendering::Outlines, ..PngExporter::new(320.0, 200.0) };
    let _backdrop = PngExporter::text_backdrop_for(codebrix_plotter::PlotterColors::WHITE);
    let _context_text = |webgpu: &mut WebGpuRenderContext| {
        webgpu.set_text_rendering(TextRendering::Coverage(CoverageBackground::FromTint));
        (webgpu.text_rendering(), webgpu.stats().coverage_texts)
    };
    let mut rc = RecordingRenderContext::new();
    let _ = measure_math_text(&mut rc, "x^{2}", None, 12.0, 400.0);
    let _math = draw_math_text;
    let _browser = (export_svg, export_png, offer_download, offer_text_download, last_clipboard_error);
}

/// What a Dioxus `#[component]` property needs (`PartialEq + Clone + 'static`): a shared model
/// handle is one (equal by identity), so `#[component] fn Chart(model: SharedPlotModel)` compiles.
fn component_property<T: PartialEq + Clone + 'static>(_: &T) {}

/// A plot layer on an application's own canvas: the canvas properties, the tracker callback, the
/// reduced-motion override, the renderer's stats and the element's event helpers.
fn own_canvas(layer: &PlotLayer) {
    let settings: PlotCanvasSettings = layer.canvas_settings();
    let _ = (settings.interactive, settings.suppress_context_menu, settings.idle_when_paused);
    let _ = layer.keeps_button_from_browser(codebrix_plotter::PlotterMouseButton::XButton1);
    layer.set_tracker_callback(None);
    layer.set_reduced_motion_override(None);
    layer.set_text_rendering(TextRendering::Outlines);
    let _ = layer.text_rendering();
    let _ = layer.last_render_stats().map(|s| (s.coverage_glyphs, s.coverage_fallbacks, s.glyphs_rasterized, s.glyph_upload_bytes));
    let _: AnimationViewId = layer.animation_view_id();
    let _helpers = (PlotLayer::handle_context_menu, PlotLayer::handle_extra_button);
}

fn main() {
    // The platform's shared crate, as every frontend has it.
    let _registered = codebrix_webplatform::timeline::clock_provider().is_some();
    let shared = SharedPlotModel::new(build());
    let mut controller = PlotController::new();
    controller.bind_key_down(codebrix_plotter::PlotterKey::Home, PlotCommands::reset());
    let _view_types: Option<(PlotCanvasProps, PlotLayer)> = None;
    let _text_props = |p: &PlotCanvasProps| p.text_rendering;
    let _what_stands_there_before_the_canvas = |p: &PlotCanvasProps| p.pending.is_some();
    component_property(&shared);
    let _own_canvas: fn(&PlotLayer) = own_canvas;
    let _component = PlotCanvas;
    let _ = (shared, controller);
}
