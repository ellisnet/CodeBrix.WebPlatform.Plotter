//! Every model of the reference catalogue's groups `series-line`, `series-area` and
//! `series-scatter` (`CATALOGUE.md`), built with this crate's
//! API exactly as the catalogue defines it, rendered at 800 x 500 without an error. (The
//! pictures are compared by eye with the .NET reference pictures; nothing here is an image
//! oracle.) `catalogue_model(id)` is what the demo can mirror.

use std::rc::Rc;

use super::*;
use crate::axes::{AxisCommon, AxisPosition, LinearAxis, LinearColorAxis};
use crate::legends::{Legend, LegendPlacement, LegendPosition};
use crate::rendering::{DrawCall, RecordingRenderContext};
use crate::{DataPoint, LineJoin, LineStyle, MarkerType, PlotModel, PlotterColor, PlotterColors, PlotterPalettes, PlotterRect, ScreenPoint};

/// The catalogue's pseudo-random source: a 32-bit linear congruential generator.
struct Lcg(u32);

impl Lcg {
    fn u(&mut self) -> f64 {
        self.0 = self.0.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        self.0 as f64 / 4_294_967_296.0
    }
    fn n(&mut self) -> f64 {
        (0..12).map(|_| self.u()).sum::<f64>() - 6.0
    }
}

fn model(title: &str) -> PlotModel {
    PlotModel { title: title.into(), background: PlotterColors::WHITE, default_font: "Roboto".into(), ..Default::default() }
}

fn axis(position: AxisPosition, set: impl FnOnce(&mut AxisCommon)) -> LinearAxis {
    let mut a = LinearAxis::new(position);
    set(&mut a.axis);
    a
}

fn xy(m: &mut PlotModel) {
    m.axes.push(LinearAxis::new(AxisPosition::Bottom));
    m.axes.push(LinearAxis::new(AxisPosition::Left));
}

fn titled(title: &str) -> SeriesCommon {
    SeriesCommon { title: title.into(), ..Default::default() }
}

fn pts(v: impl IntoIterator<Item = (f64, f64)>) -> Vec<DataPoint> {
    v.into_iter().map(|(x, y)| DataPoint::new(x, y)).collect()
}

const OUTLINE: [(f64, f64); 5] = [(-1.0, 1.0), (1.0, 1.0), (1.0, -0.2), (0.0, -1.0), (-1.0, -0.2)];
const TYPES: [MarkerType; 8] = [MarkerType::Circle, MarkerType::Square, MarkerType::Diamond, MarkerType::Triangle, MarkerType::Cross, MarkerType::Plus, MarkerType::Star, MarkerType::Custom];

fn outline() -> Vec<ScreenPoint> {
    OUTLINE.iter().map(|&(x, y)| ScreenPoint::new(x, y)).collect()
}

/// The models of the three groups, by catalogue id.
pub(crate) fn catalogue_model(id: &str) -> Option<PlotModel> {
    let legend = |position, placement| Legend::new(position, placement);
    let m = match id {
        "line-plain" => {
            let mut m = model("Line series");
            xy(&mut m);
            let y = [4.0, 7.0, 3.0, 8.0, 6.0, 9.0, 5.0, 7.0, 2.0, 6.0];
            m.series.push(LineSeries { series: titled("Data"), points: pts((0..10).map(|i| (i as f64, y[i]))), ..Default::default() });
            m
        }
        "line-markers" | "line-markers-stroked" => {
            let stroked = id.ends_with("stroked");
            let mut m = model(if stroked { "Marker types, stroked" } else { "Marker types" });
            xy(&mut m);
            for (k, t) in TYPES.iter().enumerate() {
                let mut s = LineSeries { series: titled(&format!("{t:?}")), marker_type: *t, marker_size: 6.0, points: pts((0..=10).map(|i| (i as f64, k as f64 + 0.3 * (i as f64).sin()))), ..Default::default() };
                if *t == MarkerType::Custom {
                    s.marker_outline = outline();
                }
                if stroked {
                    s.marker_stroke = PlotterColors::BLACK;
                    s.marker_stroke_thickness = 1.5;
                }
                m.series.push(s);
            }
            m.legends.push(legend(LegendPosition::RightTop, LegendPlacement::Outside));
            m
        }
        "line-marker-styling" => {
            let mut m = model("Marker styling");
            xy(&mut m);
            let p = |f: fn(f64) -> f64| pts((0..=8).map(move |i| (i as f64, f(i as f64))));
            m.series.push(LineSeries { series: titled("Circle"), color: PlotterColors::STEEL_BLUE, marker_type: MarkerType::Circle, marker_size: 8.0, marker_fill: PlotterColors::WHITE, marker_stroke: PlotterColors::STEEL_BLUE, marker_stroke_thickness: 2.0, points: p(|i| 1.0 + (i / 2.0).sin()), ..Default::default() });
            m.series.push(LineSeries { series: titled("Square"), color: PlotterColors::DARK_ORANGE, marker_type: MarkerType::Square, marker_size: 5.0, marker_fill: PlotterColors::DARK_ORANGE, marker_stroke: PlotterColors::BLACK, marker_stroke_thickness: 1.0, points: p(|i| 3.0 + (i / 2.0).cos()), ..Default::default() });
            m.series.push(LineSeries { series: titled("Diamond, no line"), line_style: LineStyle::None, marker_type: MarkerType::Diamond, marker_size: 7.0, marker_fill: PlotterColors::SEA_GREEN, points: p(|i| 5.0 + 0.5 * i.sin()), ..Default::default() });
            m.legends.push(legend(LegendPosition::TopLeft, LegendPlacement::Inside));
            m
        }
        "line-styles" => {
            let mut m = model("Line styles");
            m.axes.push(axis(AxisPosition::Bottom, |a| {
                a.minimum = 0.0;
                a.maximum = 10.0;
            }));
            m.axes.push(axis(AxisPosition::Left, |a| {
                a.minimum = -1.0;
                a.maximum = 11.0;
                a.is_axis_visible = false;
            }));
            let styles = [LineStyle::Solid, LineStyle::Dash, LineStyle::Dot, LineStyle::DashDot, LineStyle::DashDashDot, LineStyle::DashDotDot, LineStyle::DashDashDotDot, LineStyle::LongDash, LineStyle::LongDashDot, LineStyle::LongDashDotDot];
            for (k, s) in styles.iter().enumerate() {
                let y = 10.0 - k as f64;
                m.series.push(LineSeries { series: titled(&format!("{s:?}")), line_style: *s, stroke_thickness: 2.0, color: PlotterColors::BLACK, points: pts([(0.0, y), (10.0, y)]), ..Default::default() });
            }
            m.series.push(LineSeries { series: titled("Dashes [8,3,2,3]"), dashes: Some(vec![8.0, 3.0, 2.0, 3.0]), stroke_thickness: 2.0, color: PlotterColors::CRIMSON, points: pts([(0.0, -0.5), (10.0, -0.5)]), ..Default::default() });
            m.legends.push(legend(LegendPosition::RightTop, LegendPlacement::Outside));
            m
        }
        "line-broken" => {
            let mut m = model("Broken lines");
            xy(&mut m);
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
            m.legends.push(legend(LegendPosition::TopRight, LegendPlacement::Inside));
            m
        }
        "line-smoothing" => {
            let mut m = model("Smoothing");
            xy(&mut m);
            let y = [0.0, 3.0, 1.0, 4.0, 2.0, 5.0, 1.0, 3.0];
            let algorithms: [(&str, Option<InterpolationAlgorithmRef>); 6] = [
                ("Raw", None),
                ("CanonicalSpline", Some(InterpolationAlgorithms::canonical_spline())),
                ("CatmullRomSpline", Some(InterpolationAlgorithms::catmull_rom_spline())),
                ("UniformCatmullRomSpline", Some(InterpolationAlgorithms::uniform_catmull_rom_spline())),
                ("ChordalCatmullRomSpline", Some(InterpolationAlgorithms::chordal_catmull_rom_spline())),
                ("CanonicalSpline(0.2)", Some(Rc::new(CanonicalSpline::new(0.2)))),
            ];
            for (k, (title, a)) in algorithms.into_iter().enumerate() {
                m.series.push(LineSeries { series: titled(title), interpolation_algorithm: a, marker_type: MarkerType::Circle, marker_size: 3.0, points: pts((0..8).map(|i| (i as f64, y[i] + 6.0 * k as f64))), ..Default::default() });
            }
            m.legends.push(legend(LegendPosition::RightTop, LegendPlacement::Outside));
            m
        }
        "line-labels" => {
            let mut m = model("Point labels");
            m.axes.push(axis(AxisPosition::Bottom, |a| {
                a.maximum_padding = 0.05;
                a.minimum_padding = 0.05;
            }));
            m.axes.push(axis(AxisPosition::Left, |a| {
                a.maximum_padding = 0.1;
                a.minimum_padding = 0.05;
            }));
            let y = [4.0, 7.0, 3.0, 8.0, 6.0, 9.0, 5.0, 7.0, 2.0, 6.0];
            m.series.push(LineSeries { label_format_string: "{1:0.0}".into(), marker_type: MarkerType::Circle, marker_size: 4.0, points: pts((0..10).map(|i| (i as f64, y[i] / 2.0))), ..Default::default() });
            m
        }
        "line-colour-cycle" => {
            let mut m = model("Default colour cycle");
            xy(&mut m);
            for k in 0..14 {
                m.series.push(LineSeries { series: titled(&format!("S{}", k + 1)), stroke_thickness: 3.0, points: pts((0..=20).map(|i| (i as f64, k as f64 + 0.4 * (i as f64 / 3.0 + k as f64).sin()))), ..Default::default() });
            }
            m.legends.push(legend(LegendPosition::RightTop, LegendPlacement::Outside));
            m
        }
        "line-decimator" => {
            let mut m = model("Decimator");
            m.subtitle = "100 000 points".into();
            xy(&mut m);
            let mut rng = Lcg(7);
            let points = (0..100_000)
                .map(|i| {
                    let x = 0.001 * i as f64;
                    DataPoint::new(x, x.sin() + 0.3 * (37.0 * x).sin() + 0.1 * rng.n())
                })
                .collect();
            m.series.push(LineSeries { decimator: Some(Rc::new(Decimator::decimate)), stroke_thickness: 1.0, points, ..Default::default() });
            m
        }
        "line-legend-end" => {
            let mut m = model("Line legend at the end");
            m.axes.push(axis(AxisPosition::Bottom, |a| a.maximum_padding = 0.15));
            m.axes.push(LinearAxis::new(AxisPosition::Left));
            for (k, t) in ["first", "second", "third"].iter().enumerate() {
                m.series.push(LineSeries { series: titled(t), line_legend_position: LineLegendPosition::End, points: pts((0..=20).map(|i| (i as f64, (k + 1) as f64 * (i as f64).sqrt()))), ..Default::default() });
            }
            m
        }
        "line-thickness-join" => {
            let mut m = model("Stroke thickness and line join");
            m.axes.push(axis(AxisPosition::Bottom, |a| {
                a.minimum_padding = 0.05;
                a.maximum_padding = 0.05;
            }));
            m.axes.push(axis(AxisPosition::Left, |a| {
                a.minimum_padding = 0.1;
                a.maximum_padding = 0.1;
            }));
            for (k, (j, w, t)) in [(LineJoin::Miter, 2.0, "Miter 2"), (LineJoin::Round, 6.0, "Round 6"), (LineJoin::Bevel, 10.0, "Bevel 10")].into_iter().enumerate() {
                m.series.push(LineSeries { series: titled(t), line_join: j, stroke_thickness: w, points: pts((0..=6).map(|i| (i as f64, 4.0 * k as f64 + if i % 2 == 0 { 0.0 } else { 2.0 }))), ..Default::default() });
            }
            m.legends.push(legend(LegendPosition::RightTop, LegendPlacement::Outside));
            m
        }
        "area-plain" => {
            let mut m = model("Area series");
            xy(&mut m);
            let a = [2.0, 3.0, 4.0, 3.0, 5.0, 6.0, 5.0, 7.0];
            m.series.push(AreaSeries { series: titled("area"), points: pts((0..8).map(|i| (i as f64, a[i]))), ..Default::default() });
            m
        }
        "area-between" => {
            let mut m = model("Area between two lines");
            xy(&mut m);
            m.series.push(AreaSeries {
                series: titled("band"),
                color: PlotterColors::STEEL_BLUE,
                color2: PlotterColors::DARK_ORANGE,
                fill: PlotterColor::from_argb(80, 70, 130, 180),
                points: pts((0..=40).map(|i| {
                    let x = 0.25 * i as f64;
                    (x, x.sin() + 1.5)
                })),
                points2: pts((0..=40).map(|i| {
                    let x = 0.25 * i as f64;
                    (x, x.sin() - 0.5 + 0.1 * x)
                })),
                ..Default::default()
            });
            m
        }
        "area-stacked" => {
            let mut m = model("Stacked areas");
            m.axes.push(LinearAxis::new(AxisPosition::Bottom));
            m.axes.push(axis(AxisPosition::Left, |a| a.minimum_padding = 0.0));
            let (a, b, c) = ([2.0, 3.0, 4.0, 3.0, 5.0, 6.0, 5.0, 7.0], [1.0, 2.0, 2.0, 3.0, 2.0, 3.0, 4.0, 3.0], [3.0, 2.0, 3.0, 4.0, 4.0, 3.0, 2.0, 3.0]);
            let col = |f: &dyn Fn(usize) -> f64| pts((0..8).map(|i| (i as f64, f(i))));
            m.series.push(AreaSeries { series: titled("A"), points: col(&|i| a[i]), points2: col(&|_| 0.0), ..Default::default() });
            m.series.push(AreaSeries { series: titled("A+B"), points: col(&|i| a[i] + b[i]), points2: col(&|i| a[i]), ..Default::default() });
            m.series.push(AreaSeries { series: titled("A+B+C"), points: col(&|i| a[i] + b[i] + c[i]), points2: col(&|i| a[i] + b[i]), ..Default::default() });
            m.legends.push(legend(LegendPosition::TopLeft, LegendPlacement::Inside));
            m
        }
        "area-markers" => {
            let mut m = model("Area with markers");
            xy(&mut m);
            let c = [3.0, 2.0, 3.0, 4.0, 4.0, 3.0, 2.0, 3.0];
            m.series.push(AreaSeries {
                marker_type: MarkerType::Circle,
                marker_size: 4.0,
                stroke_thickness: 2.0,
                color: PlotterColors::STEEL_BLUE,
                fill: PlotterColor::from_argb(64, 70, 130, 180),
                points: pts((0..8).map(|i| (i as f64, c[i]))),
                ..Default::default()
            });
            m
        }
        "scatter-markers" => {
            let mut m = model("Scatter marker types and sizes");
            xy(&mut m);
            let mut rng = Lcg(11);
            for (k, t) in TYPES[..7].iter().enumerate() {
                let points = (0..12)
                    .map(|_| {
                        let x = 10.0 * rng.u();
                        ScatterPoint::new(x, k as f64 + rng.u())
                    })
                    .collect();
                m.series.push(ScatterSeries { series: titled(&format!("{t:?}")), marker_type: *t, marker_size: 3.0 + k as f64, marker_stroke: PlotterColors::BLACK, marker_stroke_thickness: 1.0, points, ..Default::default() });
            }
            m.legends.push(legend(LegendPosition::RightTop, LegendPlacement::Outside));
            m
        }
        "scatter-coloraxis" => {
            let mut m = model("Scatter with a colour axis");
            xy(&mut m);
            let mut c = LinearColorAxis::new(AxisPosition::Right, PlotterPalettes::jet(64));
            c.key = "c".into();
            c.title = "value".into();
            m.axes.push(c);
            let mut rng = Lcg(21);
            let points = (0..200)
                .map(|_| {
                    let x = 2.0 * rng.u() - 1.0;
                    let y = 2.0 * rng.u() - 1.0;
                    ScatterPoint::new(x, y).with_value(x * x + y * y)
                })
                .collect();
            m.series.push(ScatterSeries { marker_type: MarkerType::Circle, marker_size: 5.0, color_axis_key: "c".into(), points, ..Default::default() });
            m
        }
        "scatter-sized" => {
            let mut m = model("Per-point marker size");
            m.axes.push(axis(AxisPosition::Bottom, |a| {
                a.minimum_padding = 0.1;
                a.maximum_padding = 0.1;
            }));
            m.axes.push(axis(AxisPosition::Left, |a| {
                a.minimum_padding = 0.1;
                a.maximum_padding = 0.1;
            }));
            let mut rng = Lcg(31);
            let points = (0..30)
                .map(|_| {
                    let x = 10.0 * rng.u();
                    let y = 10.0 * rng.u();
                    let s = 3.0 + 17.0 * rng.u();
                    ScatterPoint::new(x, y).with_size(s)
                })
                .collect();
            m.series.push(ScatterSeries { marker_type: MarkerType::Circle, marker_fill: PlotterColor::from_argb(120, 70, 130, 180), marker_stroke: PlotterColors::STEEL_BLUE, marker_stroke_thickness: 1.0, points, ..Default::default() });
            m
        }
        _ => return None,
    };
    Some(m)
}

const IDS: [&str; 19] = [
    "line-plain",
    "line-markers",
    "line-markers-stroked",
    "line-marker-styling",
    "line-styles",
    "line-broken",
    "line-smoothing",
    "line-labels",
    "line-colour-cycle",
    "line-decimator",
    "line-legend-end",
    "line-thickness-join",
    "area-plain",
    "area-between",
    "area-stacked",
    "area-markers",
    "scatter-markers",
    "scatter-coloraxis",
    "scatter-sized",
];

#[test]
fn every_catalogue_model_of_the_point_series_renders_without_an_error() {
    for id in IDS {
        let mut m = catalogue_model(id).unwrap_or_else(|| panic!("no model {id}"));
        m.update(true);
        let mut rc = RecordingRenderContext::new();
        m.render(&mut rc, PlotterRect::new(0.0, 0.0, 800.0, 500.0));
        assert!(m.get_last_plot_error().is_none(), "{id}: {:?}", m.get_last_plot_error());
        let series_calls = rc.calls.iter().filter(|c| matches!(c, DrawCall::Line { .. } | DrawCall::Polygon { .. } | DrawCall::Ellipses { .. } | DrawCall::Rectangles { .. } | DrawCall::Polygons { .. } | DrawCall::LineSegments { .. })).count();
        assert!(series_calls > 0, "{id} drew nothing");
    }
}

#[test]
fn the_catalogue_scatter_with_a_colour_axis_matches_the_observed_ranges() {
    // OBSERVED.md, scatter-coloraxis (real Roboto there; the ranges do not depend on text).
    let mut m = catalogue_model("scatter-coloraxis").unwrap();
    m.update(true);
    let c = m.axes[2].common();
    assert!((c.data_minimum() - 0.007586254625117281).abs() < 1e-12 && (c.data_maximum() - 1.7558425534490336).abs() < 1e-12);
    assert!((c.actual_minimum() - -0.009896308363121883).abs() < 1e-12 && (c.actual_maximum() - 1.7733251164372728).abs() < 1e-12);
    let x = m.axes[0].common();
    assert!((x.data_minimum() - -0.9990623518824577).abs() < 1e-12 && (x.data_maximum() - 0.9971295222640038).abs() < 1e-12);
    assert_eq!(super::tests_format::hex(m.series.get_as::<ScatterSeries>(0).unwrap().actual_marker_fill_color()), "#FF4E9A06");
}

#[test]
fn the_catalogue_line_markers_resolve_the_observed_colours() {
    let mut m = catalogue_model("line-markers").unwrap();
    m.update(true);
    let want = ["#FF4E9A06", "#FFC88D00", "#FFCC0000", "#FF204A87", "#FFFF0000", "#FFFFA500", "#FFFFFF00", "#FF008000"];
    for (i, w) in want.iter().enumerate() {
        let s = m.series.get_as::<LineSeries>(i).unwrap();
        assert_eq!((super::tests_format::hex(s.actual_color()), super::tests_format::hex(s.actual_marker_fill())), (w.to_string(), w.to_string()));
    }
}
