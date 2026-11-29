//! Catalogue group `series-line-family`: the rest of the line family - two- and three-colour lines, the two-colour
//! area, extrapolation intervals, stair steps, stems, linear bars and function series.

use codebrix_plotter::axes::{AxisPosition, LinearAxis};
use codebrix_plotter::legends::{Legend, LegendPlacement, LegendPosition};
use codebrix_plotter::series::{ExtrapolationLineSeries, FunctionSeries, LinearBarSeries, StairStepSeries, StemSeries, ThreeColorLineSeries, TwoColorAreaSeries, TwoColorLineSeries};
use codebrix_plotter::{DataPoint, DataRange, LineStyle, MarkerType, PlotModel, PlotterColor, PlotterColors};

use super::{as_in_the_catalogue, GalleryPage, PlotEntry};

/// The page.
pub const PAGE: GalleryPage = GalleryPage {
    slug: "series-line-family",
    title: "Line family",
    description: "The rest of the line family: two- and three-colour lines, the two-colour area, extrapolation, stair steps, stems, linear bars and function series.",
    plots: &[
        PlotEntry { id: "twocolor-line", description: "TwoColorLineSeries: red above Limit=0, blue dashed below.", build: twocolor_line },
        PlotEntry { id: "twocolor-area", description: "TwoColorAreaSeries: area above Limit=0 tomato, below light blue.", build: twocolor_area },
        PlotEntry { id: "threecolor-line", description: "ThreeColorLineSeries: blue below LimitLo=-0.5, red above LimitHi=0.5, black between.", build: threecolor_line },
        PlotEntry { id: "extrapolation-line", description: "ExtrapolationLineSeries: x in [0,2] and [8,10] drawn as dashed grey extrapolation.", build: extrapolation_line },
        PlotEntry { id: "stairstep", description: "StairStepSeries with markers.", build: stairstep },
        PlotEntry { id: "stairstep-styled", description: "StairStepSeries with thin dotted verticals (VerticalStrokeThickness, VerticalLineStyle).", build: stairstep_styled },
        PlotEntry { id: "stem", description: "StemSeries from Base=0 with circle markers (a sampled damped cosine).", build: stem },
        PlotEntry { id: "linearbar", description: "LinearBarSeries on a numeric x axis with negative bars in another colour.", build: linearbar },
        PlotEntry { id: "function-series", description: "FunctionSeries: sin and cos sampled with dx=0.05, plus a parametric circle by count n=200.", build: function_series },
    ],
};

/// A model with a title, a Bottom and a Left linear axis; the Left one with extra gridlines.
fn xy(title: &str, extra_y: &[f64]) -> PlotModel {
    let mut m = PlotModel { title: title.into(), ..Default::default() };
    m.axes.push(LinearAxis::new(AxisPosition::Bottom));
    let mut y = LinearAxis::new(AxisPosition::Left);
    y.extra_gridlines = extra_y.to_vec();
    m.axes.push(y);
    m
}

/// `for i in 0..=n: x = step*i; y = f(x)`.
fn sampled(n: usize, step: f64, f: impl Fn(f64) -> f64) -> Vec<DataPoint> {
    (0..=n)
        .map(|i| {
            let x = step * i as f64;
            DataPoint::new(x, f(x))
        })
        .collect()
}

/// The stair-step models' points.
fn steps() -> Vec<DataPoint> {
    super::pts([(0.0, 1.0), (1.0, 3.0), (2.0, 2.0), (3.0, 5.0), (4.0, 4.0), (5.0, 6.0), (6.0, 3.0), (7.0, 4.0)])
}

fn twocolor_line() -> PlotModel {
    let mut m = xy("Two-colour line", &[0.0]);
    let mut s = TwoColorLineSeries::from_points(sampled(100, 0.1, |x| x.sin() + 0.3 * (3.0 * x).sin()));
    s.limit = 0.0;
    s.color = PlotterColors::RED;
    s.color2 = PlotterColors::BLUE;
    s.line_style2 = LineStyle::Dash;
    s.stroke_thickness = 2.0;
    m.series.push(s);
    as_in_the_catalogue(m)
}

fn twocolor_area() -> PlotModel {
    let mut m = xy("Two-colour area", &[]);
    let mut s = TwoColorAreaSeries::from_points(sampled(100, 0.1, |x| x.sin() * (-x / 10.0).exp()));
    s.limit = 0.0;
    s.color = PlotterColors::TOMATO;
    s.color2 = PlotterColors::LIGHT_BLUE;
    s.fill = PlotterColor::from_argb(120, 255, 99, 71);
    s.fill2 = PlotterColor::from_argb(120, 173, 216, 230);
    m.series.push(s);
    as_in_the_catalogue(m)
}

fn threecolor_line() -> PlotModel {
    let mut m = xy("Three-colour line", &[-0.5, 0.5]);
    let mut s = ThreeColorLineSeries::from_points(sampled(100, 0.1, f64::sin));
    s.limit_lo = -0.5;
    s.limit_hi = 0.5;
    s.color_lo = PlotterColors::BLUE;
    s.color_hi = PlotterColors::RED;
    s.color = PlotterColors::BLACK;
    s.line_style_lo = LineStyle::Dot;
    s.stroke_thickness = 2.0;
    m.series.push(s);
    as_in_the_catalogue(m)
}

fn extrapolation_line() -> PlotModel {
    let mut m = xy("Extrapolation intervals", &[]);
    let mut s = ExtrapolationLineSeries::from_points(sampled(100, 0.1, |x| 0.1 * x * x - x + 3.0));
    s.color = PlotterColors::BLACK;
    s.extrapolation_color = PlotterColors::GRAY;
    s.extrapolation_line_style = LineStyle::Dash;
    s.stroke_thickness = 2.0;
    s.intervals = vec![DataRange::new(0.0, 2.0), DataRange::new(8.0, 10.0)];
    m.series.push(s);
    as_in_the_catalogue(m)
}

fn stairstep() -> PlotModel {
    let mut m = xy("Stair step", &[]);
    let mut s = StairStepSeries::from_points(steps());
    s.marker_type = MarkerType::Circle;
    s.marker_size = 3.0;
    m.series.push(s);
    as_in_the_catalogue(m)
}

fn stairstep_styled() -> PlotModel {
    let mut m = xy("Stair step, styled verticals", &[]);
    let mut s = StairStepSeries::from_points(steps());
    s.color = PlotterColors::STEEL_BLUE;
    s.stroke_thickness = 3.0;
    s.vertical_stroke_thickness = 1.0;
    s.vertical_line_style = LineStyle::Dot;
    m.series.push(s);
    as_in_the_catalogue(m)
}

fn stem() -> PlotModel {
    let mut m = xy("Stem", &[0.0]);
    let mut s = StemSeries::from_points((0..=30).map(|i| {
        let i = i as f64;
        DataPoint::new(i, (-i / 10.0).exp() * (i / 2.0).cos())
    }));
    s.base = 0.0;
    s.marker_type = MarkerType::Circle;
    s.marker_size = 4.0;
    s.color = PlotterColors::TEAL;
    m.series.push(s);
    as_in_the_catalogue(m)
}

fn linearbar() -> PlotModel {
    let mut m = xy("Linear bar series", &[]);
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
    as_in_the_catalogue(m)
}

fn function_series() -> PlotModel {
    let mut m = xy("Function series", &[]);
    m.series.push(FunctionSeries::new(f64::sin, -10.0, 10.0, 0.05, "sin(x)"));
    let mut cos = FunctionSeries::new(f64::cos, -10.0, 10.0, 0.05, "cos(x)");
    cos.color = PlotterColors::INDIAN_RED;
    cos.line_style = LineStyle::Dash;
    m.series.push(cos);
    m.series.push(FunctionSeries::parametric_with_count(|t| 3.0 * t.cos(), |t| 3.0 * t.sin(), 0.0, 2.0 * std::f64::consts::PI, 200, "circle r=3"));
    m.legends.push(Legend::new(LegendPosition::RightTop, LegendPlacement::Outside));
    as_in_the_catalogue(m)
}
