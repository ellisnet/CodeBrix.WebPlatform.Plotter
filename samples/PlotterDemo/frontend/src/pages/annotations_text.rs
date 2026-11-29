//! Catalogue group `annotations-text`: text annotations.

use codebrix_plotter::annotations::TextAnnotation;
use codebrix_plotter::axes::{AxisCommon, AxisPosition, LinearAxis};
use codebrix_plotter::series::{ScatterPoint, ScatterSeries};
use codebrix_plotter::{DataPoint, HorizontalAlignment, LineStyle, MarkerType, PlotModel, PlotterColor, PlotterColors, PlotterThickness, ScreenVector, VerticalAlignment};

use super::{as_in_the_catalogue, GalleryPage, PlotEntry};

/// The page.
pub const PAGE: GalleryPage = GalleryPage {
    slug: "annotations-text",
    title: "Text annotations",
    description: "Text annotations: the nine alignments, rotation, stroke, padding, offset, font size, colour and weight.",
    plots: &[
        PlotEntry { id: "text-alignments", description: "Nine text annotations, one per horizontal x vertical alignment, each anchored on a cross marker.", build: text_alignments },
        PlotEntry { id: "text-styled", description: "Text annotations with rotation, stroke, padding, offset, font size, colour and bold weight.", build: text_styled },
    ],
};

/// Two linear axes from 0 to `max` with the given major gridline style.
pub fn boxed(title: &str, max: f64, grid: LineStyle) -> PlotModel {
    let mut m = PlotModel { title: title.into(), ..Default::default() };
    for position in [AxisPosition::Bottom, AxisPosition::Left] {
        m.axes.push(LinearAxis { axis: AxisCommon { position, minimum: 0.0, maximum: max, major_gridline_style: grid, ..Default::default() }, ..Default::default() });
    }
    m
}

fn text_alignments() -> PlotModel {
    let mut m = boxed("Text annotation alignments", 4.0, LineStyle::Dot);
    let mut anchors = ScatterSeries::from_points((0..3).flat_map(|v| (0..3).map(move |h| ScatterPoint::new(1.0 + h as f64, 3.0 - v as f64))));
    anchors.marker_type = MarkerType::Cross;
    anchors.marker_size = 6.0;
    anchors.marker_stroke = PlotterColors::RED;
    anchors.marker_stroke_thickness = 1.0;
    m.series.push(anchors);
    for (v, va) in [VerticalAlignment::Top, VerticalAlignment::Middle, VerticalAlignment::Bottom].into_iter().enumerate() {
        for (h, ha) in [HorizontalAlignment::Left, HorizontalAlignment::Center, HorizontalAlignment::Right].into_iter().enumerate() {
            let mut a = TextAnnotation::new(format!("{ha:?}/{va:?}"), DataPoint::new(1.0 + h as f64, 3.0 - v as f64));
            a.text_horizontal_alignment = ha;
            a.text_vertical_alignment = va;
            a.background = PlotterColor::from_argb(60, 255, 215, 0);
            m.annotations.push(a);
        }
    }
    as_in_the_catalogue(m)
}

fn text_styled() -> PlotModel {
    let mut m = boxed("Styled text annotations", 10.0, LineStyle::None);
    let mut a = TextAnnotation::new("Rotated 30", DataPoint::new(2.0, 8.0));
    a.text_rotation = 30.0;
    m.annotations.push(a);
    let mut a = TextAnnotation::new("Rotated -90", DataPoint::new(9.0, 5.0));
    a.text_rotation = -90.0;
    a.font_size = 16.0;
    m.annotations.push(a);
    let mut a = TextAnnotation::new("Boxed with padding", DataPoint::new(5.0, 5.0));
    a.stroke = PlotterColors::BLACK;
    a.stroke_thickness = 1.0;
    a.background = PlotterColors::LIGHT_YELLOW;
    a.padding = PlotterThickness::new(8.0, 4.0, 8.0, 4.0);
    m.annotations.push(a);
    let mut a = TextAnnotation::new("Bold red 18", DataPoint::new(3.0, 2.0));
    a.text_color = PlotterColors::RED;
    a.font_size = 18.0;
    a.font_weight = 700.0;
    m.annotations.push(a);
    let mut a = TextAnnotation::new("Offset (20,-20)", DataPoint::new(6.0, 2.0));
    a.offset = ScreenVector::new(20.0, -20.0);
    a.text_horizontal_alignment = HorizontalAlignment::Left;
    a.text_vertical_alignment = VerticalAlignment::Bottom;
    m.annotations.push(a);
    let mut a = TextAnnotation::new("Two\nlines", DataPoint::new(8.0, 8.0));
    a.background = PlotterColors::LAVENDER;
    m.annotations.push(a);
    as_in_the_catalogue(m)
}
