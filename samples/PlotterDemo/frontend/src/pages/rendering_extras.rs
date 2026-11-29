//! Catalogue group `rendering-extras`: the hand-drawn decorator and math text (sub- and superscripts written with
//! braces: `x^{2}`, `H_{2}O`).

use codebrix_plotter::annotations::{ArrowAnnotation, TextAnnotation};
use codebrix_plotter::axes::{AxisPosition, LinearAxis};
use codebrix_plotter::legends::{Legend, LegendPlacement, LegendPosition};
use codebrix_plotter::rendering::XkcdRenderingOptions;
use codebrix_plotter::series::LineSeries;
use codebrix_plotter::{DataPoint, PlotModel};

use super::{as_in_the_catalogue, GalleryPage, PlotEntry};

/// The page.
pub const PAGE: GalleryPage = GalleryPage {
    slug: "rendering-extras",
    title: "Hand-drawn style, math text",
    description: "The hand-drawn rendering decorator, and math text (sub- and superscripts) in titles, axis titles, legend entries and annotations.",
    plots: &[
        PlotEntry {
            id: "xkcd-decorator",
            description: "The hand-drawn decorator (its defaults) over a simple plot with an annotation. (The .NET model asks for the \"Humor Sans\" font, which the reference pictures drew in Roboto; here the decorator leaves the fonts as they are: Roboto. The wobble is pseudo-random: only the style compares.)",
            build: xkcd_decorator,
        },
        PlotEntry { id: "math-text", description: "Sub/superscript notation (x^{2}, H_{2}O) in the title, axis titles, a series title and a text annotation.", build: math_text },
    ],
};

fn titled_axis(position: AxisPosition, title: &str) -> LinearAxis {
    let mut a = LinearAxis::new(position);
    a.title = title.into();
    a
}

fn line(title: &str, points: impl IntoIterator<Item = DataPoint>) -> LineSeries {
    let mut s = LineSeries::from_points(points);
    s.title = title.into();
    s
}

fn xkcd_decorator() -> PlotModel {
    let mut m = PlotModel { title: "Hand-drawn style".into(), ..Default::default() };
    m.use_hand_drawn_style(XkcdRenderingOptions::default());
    m.axes.push(titled_axis(AxisPosition::Bottom, "time"));
    m.axes.push(titled_axis(AxisPosition::Left, "interest"));
    let mut plan = line("plan", (0..=20).map(|i| DataPoint::new(i as f64, 10.0 - 0.3 * i as f64)));
    plan.stroke_thickness = 2.0;
    m.series.push(plan);
    let mut reality = line("reality", (0..=20).map(|i| DataPoint::new(i as f64, 10.0 * (-(i as f64) / 4.0).exp())));
    reality.stroke_thickness = 2.0;
    m.series.push(reality);
    let mut arrow = ArrowAnnotation::new(DataPoint::new(12.0, 8.0), DataPoint::new(8.0, 3.0));
    arrow.text = "the drop".into();
    m.annotations.push(arrow);
    m.legends.push(Legend::new(LegendPosition::TopRight, LegendPlacement::Inside));
    as_in_the_catalogue(m)
}

fn math_text() -> PlotModel {
    let mut m = PlotModel { title: "Math text: H_{2}O and x^{2}".into(), ..Default::default() };
    m.axes.push(titled_axis(AxisPosition::Bottom, "x^{2}"));
    m.axes.push(titled_axis(AxisPosition::Left, "E_{kin} [kg m^{2} s^{-2}]"));
    m.series.push(line(
        "y = x^{2}",
        (0..=20).map(|i| {
            let x = i as f64 / 2.0;
            DataPoint::new(x, x * x)
        }),
    ));
    let mut t = TextAnnotation::new("E = mc^{2}", DataPoint::new(3.0, 60.0));
    t.font_size = 18.0;
    m.annotations.push(t);
    m.legends.push(Legend::new(LegendPosition::TopLeft, LegendPlacement::Inside));
    as_in_the_catalogue(m)
}
