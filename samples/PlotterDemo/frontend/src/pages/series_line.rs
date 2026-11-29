//! Catalogue group `series-line`: line series.

use std::rc::Rc;

use codebrix_plotter::axes::{AxisCommon, AxisPosition, LinearAxis};
use codebrix_plotter::legends::{Legend, LegendPlacement, LegendPosition};
use codebrix_plotter::series::{CanonicalSpline, Decimator, InterpolationAlgorithmRef, InterpolationAlgorithms, LineLegendPosition, LineSeries, SeriesCommon};
use codebrix_plotter::{DataPoint, LineJoin, LineStyle, MarkerType, PlotModel, PlotterColors, ScreenPoint};

use super::{as_in_the_catalogue, pts, GalleryPage, Lcg, PlotEntry};

/// The page.
pub const PAGE: GalleryPage = GalleryPage {
    slug: "series-line",
    title: "Line series",
    description: "Line series: markers, styles, dashes, broken lines, smoothing, labels, the colour cycle, the decimator, titles at the line ends, thickness and joins.",
    plots: &[
        PlotEntry { id: "line-plain", description: "One line series with default settings over literal data.", build: line_plain },
        PlotEntry {
            id: "line-markers",
            description: "Eight series, one per marker type including a custom outline; marker size 6; legend outside right. (The .NET pictures show no Cross, Plus and Star markers here: their stroke is undefined there by default; this library draws them in the series colour.)",
            build: line_markers,
        },
        PlotEntry { id: "line-markers-stroked", description: "As line-markers but with a black marker stroke of 1.5, so the stroke-only markers show.", build: line_markers_stroked },
        PlotEntry { id: "line-marker-styling", description: "Marker fill, stroke, stroke thickness and size set explicitly.", build: line_marker_styling },
        PlotEntry { id: "line-styles", description: "Ten series, one per line style, plus one custom dash array; stroke thickness 2; legend outside right.", build: line_styles },
        PlotEntry { id: "line-broken", description: "Undefined points break a line; one series draws the gap with the broken-line settings.", build: line_broken },
        PlotEntry { id: "line-smoothing", description: "The same coarse points raw and smoothed by each interpolation algorithm (offset upwards).", build: line_smoothing },
        PlotEntry { id: "line-labels", description: "Point labels with the label format \"{1:0.0}\" and circle markers.", build: line_labels },
        PlotEntry { id: "line-colour-cycle", description: "Fourteen series with automatic colours (the default colour cycle and its wrap).", build: line_colour_cycle },
        PlotEntry { id: "line-decimator", description: "100 000 points with the decimator (one segment per pixel column).", build: line_decimator },
        PlotEntry { id: "line-legend-end", description: "Line legend position End: series titles drawn at the end of each line (no legend box).", build: line_legend_end },
        PlotEntry { id: "line-thickness-join", description: "A zig-zag drawn at stroke thickness 2, 6 and 10 with the line joins Miter, Round and Bevel.", build: line_thickness_join },
    ],
};

const PLAIN_Y: [f64; 10] = [4.0, 7.0, 3.0, 8.0, 6.0, 9.0, 5.0, 7.0, 2.0, 6.0];
const SPLINE_Y: [f64; 8] = [0.0, 3.0, 1.0, 4.0, 2.0, 5.0, 1.0, 3.0];
const MARKER_TYPES: [MarkerType; 8] = [MarkerType::Circle, MarkerType::Square, MarkerType::Diamond, MarkerType::Triangle, MarkerType::Cross, MarkerType::Plus, MarkerType::Star, MarkerType::Custom];

fn xy(title: &str) -> PlotModel {
    let mut m = PlotModel { title: title.into(), ..Default::default() };
    m.axes.push(LinearAxis::new(AxisPosition::Bottom));
    m.axes.push(LinearAxis::new(AxisPosition::Left));
    m
}

fn padded(position: AxisPosition, minimum_padding: f64, maximum_padding: f64) -> LinearAxis {
    LinearAxis { axis: AxisCommon { position, minimum_padding, maximum_padding, ..Default::default() }, ..Default::default() }
}

fn titled(title: &str) -> SeriesCommon {
    SeriesCommon { title: title.into(), ..Default::default() }
}

fn outside_right() -> Legend {
    Legend::new(LegendPosition::RightTop, LegendPlacement::Outside)
}

fn line_plain() -> PlotModel {
    let mut m = xy("Line series");
    m.series.push(LineSeries { series: titled("Data"), points: pts((0..10).map(|i| (i as f64, PLAIN_Y[i]))), ..Default::default() });
    as_in_the_catalogue(m)
}

fn marker_model(title: &str, stroked: bool) -> PlotModel {
    let mut m = xy(title);
    for (k, t) in MARKER_TYPES.iter().enumerate() {
        let mut s = LineSeries { series: titled(&format!("{t:?}")), marker_type: *t, marker_size: 6.0, points: pts((0..=10).map(|i| (i as f64, k as f64 + 0.3 * (i as f64).sin()))), ..Default::default() };
        if stroked {
            s.marker_stroke = PlotterColors::BLACK;
            s.marker_stroke_thickness = 1.5;
        }
        if *t == MarkerType::Custom {
            s.marker_outline = [(-1.0, 1.0), (1.0, 1.0), (1.0, -0.2), (0.0, -1.0), (-1.0, -0.2)].iter().map(|&(x, y)| ScreenPoint::new(x, y)).collect();
        }
        m.series.push(s);
    }
    m.legends.push(outside_right());
    as_in_the_catalogue(m)
}

fn line_markers() -> PlotModel {
    marker_model("Marker types", false)
}

fn line_markers_stroked() -> PlotModel {
    marker_model("Marker types, stroked", true)
}

fn line_marker_styling() -> PlotModel {
    let mut m = xy("Marker styling");
    let p = |f: fn(f64) -> f64| pts((0..=8).map(move |i| (i as f64, f(i as f64))));
    m.series.push(LineSeries {
        series: titled("Circle"),
        color: PlotterColors::STEEL_BLUE,
        marker_type: MarkerType::Circle,
        marker_size: 8.0,
        marker_fill: PlotterColors::WHITE,
        marker_stroke: PlotterColors::STEEL_BLUE,
        marker_stroke_thickness: 2.0,
        points: p(|i| 1.0 + (i / 2.0).sin()),
        ..Default::default()
    });
    m.series.push(LineSeries {
        series: titled("Square"),
        color: PlotterColors::DARK_ORANGE,
        marker_type: MarkerType::Square,
        marker_size: 5.0,
        marker_fill: PlotterColors::DARK_ORANGE,
        marker_stroke: PlotterColors::BLACK,
        marker_stroke_thickness: 1.0,
        points: p(|i| 3.0 + (i / 2.0).cos()),
        ..Default::default()
    });
    m.series.push(LineSeries { series: titled("Diamond, no line"), line_style: LineStyle::None, marker_type: MarkerType::Diamond, marker_size: 7.0, marker_fill: PlotterColors::SEA_GREEN, points: p(|i| 5.0 + 0.5 * i.sin()), ..Default::default() });
    m.legends.push(Legend::new(LegendPosition::TopLeft, LegendPlacement::Inside));
    as_in_the_catalogue(m)
}

fn line_styles() -> PlotModel {
    let mut m = PlotModel { title: "Line styles".into(), ..Default::default() };
    m.axes.push(LinearAxis { axis: AxisCommon { position: AxisPosition::Bottom, minimum: 0.0, maximum: 10.0, ..Default::default() }, ..Default::default() });
    m.axes.push(LinearAxis { axis: AxisCommon { position: AxisPosition::Left, minimum: -1.0, maximum: 11.0, is_axis_visible: false, ..Default::default() }, ..Default::default() });
    let styles = [LineStyle::Solid, LineStyle::Dash, LineStyle::Dot, LineStyle::DashDot, LineStyle::DashDashDot, LineStyle::DashDotDot, LineStyle::DashDashDotDot, LineStyle::LongDash, LineStyle::LongDashDot, LineStyle::LongDashDotDot];
    for (k, style) in styles.iter().enumerate() {
        let y = 10.0 - k as f64;
        m.series.push(LineSeries { series: titled(&format!("{style:?}")), line_style: *style, stroke_thickness: 2.0, color: PlotterColors::BLACK, points: pts([(0.0, y), (10.0, y)]), ..Default::default() });
    }
    m.series.push(LineSeries { series: titled("Dashes [8,3,2,3]"), dashes: Some(vec![8.0, 3.0, 2.0, 3.0]), stroke_thickness: 2.0, color: PlotterColors::CRIMSON, points: pts([(0.0, -0.5), (10.0, -0.5)]), ..Default::default() });
    m.legends.push(outside_right());
    as_in_the_catalogue(m)
}

fn line_broken() -> PlotModel {
    let mut m = xy("Broken lines");
    let gap = |i: i32, f: fn(f64) -> f64| if [8, 9, 20].contains(&i) { DataPoint::UNDEFINED } else { DataPoint::new(i as f64, f(i as f64)) };
    m.series.push(LineSeries { series: titled("gaps"), marker_type: MarkerType::Circle, marker_size: 3.0, points: (0..=30).map(|i| gap(i, |x| (x / 4.0).sin() + 2.0)).collect(), ..Default::default() });
    m.series.push(LineSeries {
        series: titled("gaps bridged"),
        marker_type: MarkerType::Circle,
        marker_size: 3.0,
        broken_line_color: PlotterColors::GRAY,
        broken_line_style: LineStyle::Dot,
        broken_line_thickness: 1.0,
        points: (0..=30).map(|i| gap(i, |x| (x / 4.0).cos())).collect(),
        ..Default::default()
    });
    m.legends.push(Legend::new(LegendPosition::TopRight, LegendPlacement::Inside));
    as_in_the_catalogue(m)
}

fn line_smoothing() -> PlotModel {
    let mut m = xy("Smoothing");
    let algorithms: [(&str, Option<InterpolationAlgorithmRef>); 6] = [
        ("Raw", None),
        ("CanonicalSpline", Some(InterpolationAlgorithms::canonical_spline())),
        ("CatmullRomSpline", Some(InterpolationAlgorithms::catmull_rom_spline())),
        ("UniformCatmullRomSpline", Some(InterpolationAlgorithms::uniform_catmull_rom_spline())),
        ("ChordalCatmullRomSpline", Some(InterpolationAlgorithms::chordal_catmull_rom_spline())),
        ("CanonicalSpline(0.2)", Some(Rc::new(CanonicalSpline::new(0.2)))),
    ];
    for (k, (title, algorithm)) in algorithms.into_iter().enumerate() {
        m.series.push(LineSeries {
            series: titled(title),
            interpolation_algorithm: algorithm,
            marker_type: MarkerType::Circle,
            marker_size: 3.0,
            points: pts((0..8).map(|i| (i as f64, SPLINE_Y[i] + 6.0 * k as f64))),
            ..Default::default()
        });
    }
    m.legends.push(outside_right());
    as_in_the_catalogue(m)
}

fn line_labels() -> PlotModel {
    let mut m = PlotModel { title: "Point labels".into(), ..Default::default() };
    m.axes.push(padded(AxisPosition::Bottom, 0.05, 0.05));
    m.axes.push(padded(AxisPosition::Left, 0.05, 0.1));
    m.series.push(LineSeries { label_format_string: "{1:0.0}".into(), marker_type: MarkerType::Circle, marker_size: 4.0, points: pts((0..10).map(|i| (i as f64, PLAIN_Y[i] / 2.0))), ..Default::default() });
    as_in_the_catalogue(m)
}

fn line_colour_cycle() -> PlotModel {
    let mut m = xy("Default colour cycle");
    for k in 0..14 {
        m.series.push(LineSeries { series: titled(&format!("S{}", k + 1)), stroke_thickness: 3.0, points: pts((0..=20).map(|i| (i as f64, k as f64 + 0.4 * (i as f64 / 3.0 + k as f64).sin()))), ..Default::default() });
    }
    m.legends.push(outside_right());
    as_in_the_catalogue(m)
}

fn line_decimator() -> PlotModel {
    let mut m = xy("Decimator");
    m.subtitle = "100 000 points".into();
    let mut rng = Lcg(7);
    let points = (0..100_000)
        .map(|i| {
            let x = 0.001 * i as f64;
            DataPoint::new(x, x.sin() + 0.3 * (37.0 * x).sin() + 0.1 * rng.n())
        })
        .collect();
    m.series.push(LineSeries { decimator: Some(Rc::new(Decimator::decimate)), stroke_thickness: 1.0, points, ..Default::default() });
    as_in_the_catalogue(m)
}

fn line_legend_end() -> PlotModel {
    let mut m = PlotModel { title: "Line legend at the end".into(), ..Default::default() };
    m.axes.push(LinearAxis { axis: AxisCommon { position: AxisPosition::Bottom, maximum_padding: 0.15, ..Default::default() }, ..Default::default() });
    m.axes.push(LinearAxis::new(AxisPosition::Left));
    for (k, title) in ["first", "second", "third"].into_iter().enumerate() {
        m.series.push(LineSeries { series: titled(title), line_legend_position: LineLegendPosition::End, points: pts((0..=20).map(|i| (i as f64, (k as f64 + 1.0) * (i as f64).sqrt()))), ..Default::default() });
    }
    as_in_the_catalogue(m)
}

fn line_thickness_join() -> PlotModel {
    let mut m = PlotModel { title: "Stroke thickness and line join".into(), ..Default::default() };
    m.axes.push(padded(AxisPosition::Bottom, 0.05, 0.05));
    m.axes.push(padded(AxisPosition::Left, 0.1, 0.1));
    for (k, (join, width, title)) in [(LineJoin::Miter, 2.0, "Miter 2"), (LineJoin::Round, 6.0, "Round 6"), (LineJoin::Bevel, 10.0, "Bevel 10")].into_iter().enumerate() {
        m.series.push(LineSeries { series: titled(title), line_join: join, stroke_thickness: width, points: pts((0..=6).map(|i| (i as f64, 4.0 * k as f64 + if i % 2 == 0 { 0.0 } else { 2.0 }))), ..Default::default() });
    }
    m.legends.push(outside_right());
    as_in_the_catalogue(m)
}
