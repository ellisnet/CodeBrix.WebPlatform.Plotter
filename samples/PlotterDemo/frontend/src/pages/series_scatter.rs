//! Catalogue group `series-scatter`: scatter series (the data from the catalogue's pseudo-random source, [`Lcg`]).

use codebrix_plotter::axes::{AxisCommon, AxisPosition, LinearAxis, LinearColorAxis};
use codebrix_plotter::legends::{Legend, LegendPlacement, LegendPosition};
use codebrix_plotter::series::{ScatterPoint, ScatterSeries, SeriesCommon};
use codebrix_plotter::{MarkerType, PlotModel, PlotterColor, PlotterColors, PlotterPalettes};

use super::{as_in_the_catalogue, GalleryPage, Lcg, PlotEntry};

/// The page.
pub const PAGE: GalleryPage = GalleryPage {
    slug: "series-scatter",
    title: "Scatter series",
    description: "Scatter series: marker types and sizes, colours from a colour axis, per-point sizes.",
    plots: &[
        PlotEntry { id: "scatter-markers", description: "Seven scatter series, one per marker type, sizes 3..9, a black marker stroke so the stroke-only types show; LCG data.", build: scatter_markers },
        PlotEntry { id: "scatter-coloraxis", description: "Scatter points coloured by value through a linear colour axis (Jet, 64 colours) on the right.", build: scatter_coloraxis },
        PlotEntry { id: "scatter-sized", description: "Bubble-style scatter: per-point size, translucent fill and a stroke.", build: scatter_sized },
    ],
};

fn xy(title: &str, padding: Option<f64>) -> PlotModel {
    let mut m = PlotModel { title: title.into(), ..Default::default() };
    for position in [AxisPosition::Bottom, AxisPosition::Left] {
        let mut a = LinearAxis { axis: AxisCommon { position, ..Default::default() }, ..Default::default() };
        if let Some(p) = padding {
            a.minimum_padding = p;
            a.maximum_padding = p;
        }
        m.axes.push(a);
    }
    m
}

fn scatter_markers() -> PlotModel {
    let mut m = xy("Scatter marker types and sizes", None);
    let mut rng = Lcg(11);
    let types = [MarkerType::Circle, MarkerType::Square, MarkerType::Diamond, MarkerType::Triangle, MarkerType::Cross, MarkerType::Plus, MarkerType::Star];
    for (k, t) in types.iter().enumerate() {
        let points = (0..12)
            .map(|_| {
                let x = 10.0 * rng.u();
                let y = k as f64 + rng.u();
                ScatterPoint::new(x, y)
            })
            .collect();
        m.series.push(ScatterSeries {
            series: SeriesCommon { title: format!("{t:?}"), ..Default::default() },
            marker_type: *t,
            marker_size: 3.0 + k as f64,
            marker_stroke: PlotterColors::BLACK,
            marker_stroke_thickness: 1.0,
            points,
            ..Default::default()
        });
    }
    m.legends.push(Legend::new(LegendPosition::RightTop, LegendPlacement::Outside));
    as_in_the_catalogue(m)
}

fn scatter_coloraxis() -> PlotModel {
    let mut m = xy("Scatter with a colour axis", None);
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
    as_in_the_catalogue(m)
}

fn scatter_sized() -> PlotModel {
    let mut m = xy("Per-point marker size", Some(0.1));
    let mut rng = Lcg(31);
    let points = (0..30)
        .map(|_| {
            let x = 10.0 * rng.u();
            let y = 10.0 * rng.u();
            let size = 3.0 + 17.0 * rng.u();
            ScatterPoint::new(x, y).with_size(size)
        })
        .collect();
    m.series.push(ScatterSeries { marker_type: MarkerType::Circle, marker_fill: PlotterColor::from_argb(120, 70, 130, 180), marker_stroke: PlotterColors::STEEL_BLUE, marker_stroke_thickness: 1.0, points, ..Default::default() });
    as_in_the_catalogue(m)
}
