//! Every model of the reference catalogue's group `series-line-family`
//! (`CATALOGUE.md`), built with this crate's API exactly as
//! the catalogue defines it, rendered at 800 x 500 without an error. (The pictures are compared
//! by eye with the .NET reference pictures; nothing here is an image oracle.)
//! `catalogue_model(id)` is what the demo can mirror.

use super::*;
use crate::axes::{AxisPosition, LinearAxis};
use crate::legends::{Legend, LegendPlacement, LegendPosition};
use crate::rendering::{DrawCall, RecordingRenderContext};
use crate::{DataPoint, DataRange, LineStyle, MarkerType, PlotModel, PlotterColor, PlotterColors, PlotterRect};

/// The ids of the group.
pub(crate) const CATALOGUE_IDS: [&str; 9] = ["twocolor-line", "twocolor-area", "threecolor-line", "extrapolation-line", "stairstep", "stairstep-styled", "stem", "linearbar", "function-series"];

fn model(title: &str) -> PlotModel {
    PlotModel { title: title.into(), background: PlotterColors::WHITE, default_font: "Roboto".into(), ..Default::default() }
}

/// A Bottom and a Left linear axis; the Left one with extra gridlines.
fn xy(m: &mut PlotModel, extra_y: &[f64]) {
    m.axes.push(LinearAxis::new(AxisPosition::Bottom));
    let mut y = LinearAxis::new(AxisPosition::Left);
    y.extra_gridlines = extra_y.to_vec();
    m.axes.push(y);
}

fn sampled(n: usize, f: impl Fn(f64) -> f64, step: f64) -> Vec<DataPoint> {
    (0..=n).map(|i| {
        let x = step * i as f64;
        DataPoint::new(x, f(x))
    })
    .collect()
}

const STEPS: [(f64, f64); 8] = [(0.0, 1.0), (1.0, 3.0), (2.0, 2.0), (3.0, 5.0), (4.0, 4.0), (5.0, 6.0), (6.0, 3.0), (7.0, 4.0)];

/// The model of a catalogue id of the group, `None` for another id.
pub(crate) fn catalogue_model(id: &str) -> Option<PlotModel> {
    let m = match id {
        "twocolor-line" => {
            let mut m = model("Two-colour line");
            xy(&mut m, &[0.0]);
            let mut s = TwoColorLineSeries::from_points(sampled(100, |x| x.sin() + 0.3 * (3.0 * x).sin(), 0.1));
            s.limit = 0.0;
            s.color = PlotterColors::RED;
            s.color2 = PlotterColors::BLUE;
            s.line_style2 = LineStyle::Dash;
            s.stroke_thickness = 2.0;
            m.series.push(s);
            m
        }
        "twocolor-area" => {
            let mut m = model("Two-colour area");
            xy(&mut m, &[]);
            let mut s = TwoColorAreaSeries::from_points(sampled(100, |x| x.sin() * (-x / 10.0).exp(), 0.1));
            s.limit = 0.0;
            s.color = PlotterColors::TOMATO;
            s.color2 = PlotterColors::LIGHT_BLUE;
            s.fill = PlotterColor::from_argb(120, 255, 99, 71);
            s.fill2 = PlotterColor::from_argb(120, 173, 216, 230);
            m.series.push(s);
            m
        }
        "threecolor-line" => {
            let mut m = model("Three-colour line");
            xy(&mut m, &[-0.5, 0.5]);
            let mut s = ThreeColorLineSeries::from_points(sampled(100, f64::sin, 0.1));
            s.limit_lo = -0.5;
            s.limit_hi = 0.5;
            s.color_lo = PlotterColors::BLUE;
            s.color_hi = PlotterColors::RED;
            s.color = PlotterColors::BLACK;
            s.line_style_lo = LineStyle::Dot;
            s.stroke_thickness = 2.0;
            m.series.push(s);
            m
        }
        "extrapolation-line" => {
            let mut m = model("Extrapolation intervals");
            xy(&mut m, &[]);
            let mut s = ExtrapolationLineSeries::from_points(sampled(100, |x| 0.1 * x * x - x + 3.0, 0.1));
            s.color = PlotterColors::BLACK;
            s.extrapolation_color = PlotterColors::GRAY;
            s.extrapolation_line_style = LineStyle::Dash;
            s.stroke_thickness = 2.0;
            s.intervals = vec![DataRange::new(0.0, 2.0), DataRange::new(8.0, 10.0)];
            m.series.push(s);
            m
        }
        "stairstep" => {
            let mut m = model("Stair step");
            xy(&mut m, &[]);
            let mut s = StairStepSeries::from_points(STEPS.map(|(x, y)| DataPoint::new(x, y)));
            s.marker_type = MarkerType::Circle;
            s.marker_size = 3.0;
            m.series.push(s);
            m
        }
        "stairstep-styled" => {
            let mut m = model("Stair step, styled verticals");
            xy(&mut m, &[]);
            let mut s = StairStepSeries::from_points(STEPS.map(|(x, y)| DataPoint::new(x, y)));
            s.color = PlotterColors::STEEL_BLUE;
            s.stroke_thickness = 3.0;
            s.vertical_stroke_thickness = 1.0;
            s.vertical_line_style = LineStyle::Dot;
            m.series.push(s);
            m
        }
        "stem" => {
            let mut m = model("Stem");
            xy(&mut m, &[0.0]);
            let mut s = StemSeries::from_points((0..=30).map(|i| {
                let i = i as f64;
                DataPoint::new(i, (-i / 10.0).exp() * (i / 2.0).cos())
            }));
            s.base = 0.0;
            s.marker_type = MarkerType::Circle;
            s.marker_size = 4.0;
            s.color = PlotterColors::TEAL;
            m.series.push(s);
            m
        }
        "linearbar" => {
            let mut m = model("Linear bar series");
            xy(&mut m, &[]);
            m.series.push(LinearBarSeries {
                points: (0..40).map(|i| DataPoint::new(i as f64, (i as f64 / 4.0).sin() + 0.2)).collect(),
                bar_width: 8.0,
                fill_color: PlotterColor::from_argb(200, 70, 130, 180),
                stroke_color: PlotterColors::STEEL_BLUE,
                stroke_thickness: 1.0,
                negative_fill_color: PlotterColor::from_argb(200, 205, 92, 92),
                negative_stroke_color: PlotterColors::INDIAN_RED,
                ..Default::default()
            });
            m
        }
        "function-series" => {
            let mut m = model("Function series");
            xy(&mut m, &[]);
            m.series.push(FunctionSeries::new(f64::sin, -10.0, 10.0, 0.05, "sin(x)"));
            let mut cos = FunctionSeries::new(f64::cos, -10.0, 10.0, 0.05, "cos(x)");
            cos.color = PlotterColors::INDIAN_RED;
            cos.line_style = LineStyle::Dash;
            m.series.push(cos);
            m.series.push(FunctionSeries::parametric_with_count(|t| 3.0 * t.cos(), |t| 3.0 * t.sin(), 0.0, 2.0 * std::f64::consts::PI, 200, "circle r=3"));
            m.legends.push(Legend::new(LegendPosition::RightTop, LegendPlacement::Outside));
            m
        }
        _ => return None,
    };
    Some(m)
}

#[test]
fn every_catalogue_model_of_the_line_family_renders_without_an_error() {
    for id in CATALOGUE_IDS {
        let mut m = catalogue_model(id).unwrap_or_else(|| panic!("no model {id}"));
        m.update(true);
        let mut rc = RecordingRenderContext::new();
        m.render(&mut rc, PlotterRect::new(0.0, 0.0, 800.0, 500.0));
        assert!(m.get_last_plot_error().is_none(), "{id}: {:?}", m.get_last_plot_error());
        let drawn = rc.calls.iter().filter(|c| matches!(c, DrawCall::Line { .. } | DrawCall::Polygon { .. } | DrawCall::Ellipses { .. } | DrawCall::LineSegments { .. } | DrawCall::Rectangle { .. })).count();
        assert!(drawn > 0, "{id} drew nothing");
    }
    assert!(catalogue_model("line-plain").is_none());
}

#[test]
fn the_function_series_catalogue_model_samples_as_dotnet() {
    let m = catalogue_model("function-series").unwrap();
    let n: Vec<usize> = (0..3).map(|i| m.series[i].downcast_ref::<FunctionSeries>().unwrap().points.len()).collect();
    assert_eq!(n, vec![401, 401, 200]);
}
