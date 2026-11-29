//! Every model of the reference catalogue's group `rendering-extras`
//! (`CATALOGUE.md`), built with this crate's API exactly as the
//! catalogue defines it, rendered at 800 x 500 without an error, and the math-text model's draw
//! record against the one observed in .NET. `catalogue_model(id)` is what the demo can mirror.
//!
//! `xkcd-decorator`: the catalogue's .NET model asks for "Humor Sans"; here the decorator leaves
//! fonts as they are (no font is bundled, none falls back) - a demo that has a hand-written face
//! registered names it in `XkcdRenderingOptions::font_family`.

use super::*;
use crate::annotations::{ArrowAnnotation, TextAnnotation};
use crate::axes::{AxisPosition, LinearAxis};
use crate::legends::{Legend, LegendPlacement, LegendPosition};
use crate::series::LineSeries;
use crate::{DataPoint, PlotModel, PlotterColors, PlotterRect};

/// The ids of the group.
pub(crate) const CATALOGUE_IDS: [&str; 2] = ["xkcd-decorator", "math-text"];

fn model(title: &str) -> PlotModel {
    PlotModel { title: title.into(), background: PlotterColors::WHITE, default_font: "Roboto".into(), ..Default::default() }
}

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

/// The model of a catalogue id of the group, `None` for another id.
pub(crate) fn catalogue_model(id: &str) -> Option<PlotModel> {
    let m = match id {
        "xkcd-decorator" => {
            let mut m = model("Hand-drawn style");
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
            m
        }
        "math-text" => {
            let mut m = model("Math text: H_{2}O and x^{2}");
            m.axes.push(titled_axis(AxisPosition::Bottom, "x^{2}"));
            m.axes.push(titled_axis(AxisPosition::Left, "E_{kin} [kg m^{2} s^{-2}]"));
            m.series.push(line("y = x^{2}", (0..=20).map(|i| {
                let x = i as f64 / 2.0;
                DataPoint::new(x, x * x)
            })));
            let mut t = TextAnnotation::new("E = mc^{2}", DataPoint::new(3.0, 60.0));
            t.font_size = 18.0;
            m.annotations.push(t);
            m.legends.push(Legend::new(LegendPosition::TopLeft, LegendPlacement::Inside));
            m
        }
        _ => return None,
    };
    Some(m)
}

#[test]
fn every_model_of_the_group_renders_without_an_error() {
    for id in CATALOGUE_IDS {
        let mut m = catalogue_model(id).expect("an id of the group");
        let mut rc = RecordingRenderContext::new();
        m.render(&mut rc, PlotterRect::new(0.0, 0.0, 800.0, 500.0));
        assert!(m.get_last_plot_error().is_none(), "{id}: {:?}", m.get_last_plot_error());
        assert!(!rc.calls.is_empty(), "{id}");
    }
    assert!(catalogue_model("no-such-model").is_none());
}

/// The .NET draw record of the math-text model at 600 x 400 (`out_where.txt`, "FULL
/// math-catalogue"; text measured 0.6 x 1.2 of the size): every text call, in order.
const MATH_CATALOGUE_TEXTS: &[(&str, f64, f64, f64, f64)] = &[
    ("0", 64.15490196078431, 359.2, 12.0, 0.0),
    ("2", 167.25294117647059, 359.2, 12.0, 0.0),
    ("4", 270.3509803921568, 359.2, 12.0, 0.0),
    ("6", 373.4490196078431, 359.2, 12.0, 0.0),
    ("8", 476.54705882352937, 359.2, 12.0, 0.0),
    ("10", 579.6450980392157, 359.2, 12.0, 0.0),
    ("x", 317.068, 373.6, 12.0, 0.0),
    ("2", 324.268, 373.6, 7.4399999999999995, 0.0),
    ("0", 48.0, 345.20588235294116, 12.0, 0.0),
    ("50", 48.0, 195.5, 12.0, 0.0),
    ("100", 48.0, 45.79411764705885, 12.0, 0.0),
    ("E", 12.0, 246.892, 12.0, -90.0),
    ("kin", 19.19999999999999, 239.692, 7.4399999999999995, -90.0),
    (" [kg m", 12.0, 224.3, 12.0, -90.0),
    ("2", 12.0, 181.1, 7.4399999999999995, -90.0),
    (" s", 12.0, 174.636, 12.0, -90.0),
    ("-2", 12.0, 160.236, 7.4399999999999995, -90.0),
    ("]", 12.0, 149.308, 12.0, -90.0),
    ("E = mc", 184.0539607843137, 143.95882352941177, 18.0, 0.0),
    ("2", 248.8539607843137, 143.95882352941177, 11.16, 0.0),
    ("Math text: H", 212.60399999999993, 8.0, 18.0, 0.0),
    ("2", 342.20399999999995, 18.799999999999997, 11.16, 0.0),
    ("O and x", 350.9, 8.0, 18.0, 0.0),
    ("2", 426.5, 8.0, 11.16, 0.0),
    ("y = x", 97.0, 58.8, 12.0, 0.0),
    ("2", 133.0, 58.8, 7.4399999999999995, 0.0),
];

#[test]
fn the_math_text_model_draws_the_dotnet_text_record() {
    let mut m = catalogue_model("math-text").unwrap();
    let mut rc = RecordingRenderContext::new();
    m.render(&mut rc, PlotterRect::new(0.0, 0.0, 600.0, 400.0));
    let got: Vec<(String, f64, f64, f64, f64)> = rc
        .calls
        .iter()
        .filter_map(|c| match c {
            DrawCall::Text { text, position, font_size, rotation, .. } => Some((text.clone(), position.x, position.y, *font_size, *rotation)),
            _ => None,
        })
        .collect();
    assert_eq!(got.len(), MATH_CATALOGUE_TEXTS.len(), "{got:?}");
    for (g, e) in got.iter().zip(MATH_CATALOGUE_TEXTS) {
        assert_eq!(g.0, e.0);
        assert!((g.1 - e.1).abs() < 1e-9 && (g.2 - e.2).abs() < 1e-9 && (g.3 - e.3).abs() < 1e-9 && (g.4 - e.4).abs() < 1e-9, "{g:?} vs {e:?}");
    }
}
