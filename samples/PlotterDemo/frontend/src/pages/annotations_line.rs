//! Catalogue group `annotations-line`: line annotations.

use codebrix_plotter::annotations::{AnnotationTextOrientation, LineAnnotation};
use codebrix_plotter::axes::{AxisPosition, LinearAxis};
use codebrix_plotter::series::LineSeries;
use codebrix_plotter::{DataPoint, HorizontalAlignment, LineStyle, PlotModel, PlotterColors, PlotterThickness};

use super::annotations_text::boxed;
use super::{as_in_the_catalogue, GalleryPage, PlotEntry};

/// The page.
pub const PAGE: GalleryPage = GalleryPage {
    slug: "annotations-line",
    title: "Line annotations",
    description: "Line annotations: horizontal, vertical and sloped lines, limits, text orientation, bordered text.",
    plots: &[
        PlotEntry { id: "lineannot-horizontal-vertical", description: "A horizontal and a vertical line annotation with text, over a sine line.", build: lineannot_horizontal_vertical },
        PlotEntry { id: "lineannot-sloped", description: "Sloped line annotations (linear equations) with text along the line and horizontal text.", build: lineannot_sloped },
        PlotEntry { id: "lineannot-limits-text", description: "Line annotations limited by minimum / maximum x and y, vertical text, bordered text and alignment.", build: lineannot_limits_text },
    ],
};

fn lineannot_horizontal_vertical() -> PlotModel {
    let mut m = PlotModel { title: "Horizontal and vertical line annotations".into(), ..Default::default() };
    m.axes.push(LinearAxis::new(AxisPosition::Bottom));
    m.axes.push(LinearAxis::new(AxisPosition::Left));
    m.series.push(LineSeries::from_points((0..=100).map(|i| {
        let x = 0.1 * i as f64;
        DataPoint::new(x, x.sin())
    })));
    let mut a = LineAnnotation::horizontal(0.5);
    a.color = PlotterColors::RED;
    a.line_style = LineStyle::Dash;
    a.text = "y = 0.5".into();
    m.annotations.push(a);
    let mut a = LineAnnotation::vertical(4.0);
    a.color = PlotterColors::BLUE;
    a.stroke_thickness = 2.0;
    a.text = "x = 4".into();
    m.annotations.push(a);
    as_in_the_catalogue(m)
}

fn lineannot_sloped() -> PlotModel {
    let mut m = boxed("Sloped line annotations", 10.0, LineStyle::None);
    let mut a = LineAnnotation::linear(0.5, 1.0);
    a.color = PlotterColors::DARK_GREEN;
    a.text = "y = 0.5x + 1 (along line)".into();
    a.text_orientation = AnnotationTextOrientation::AlongLine;
    m.annotations.push(a);
    let mut a = LineAnnotation::linear(-1.0, 9.0);
    a.color = PlotterColors::PURPLE;
    a.line_style = LineStyle::DashDot;
    a.text = "y = -x + 9".into();
    a.text_orientation = AnnotationTextOrientation::Horizontal;
    a.text_line_position = 0.3;
    m.annotations.push(a);
    as_in_the_catalogue(m)
}

fn lineannot_limits_text() -> PlotModel {
    let mut m = boxed("Limited line annotations", 10.0, LineStyle::None);
    let mut a = LineAnnotation::horizontal(7.0);
    a.minimum_x = 2.0;
    a.maximum_x = 8.0;
    a.color = PlotterColors::BLACK;
    a.stroke_thickness = 3.0;
    a.text = "limited 2..8".into();
    a.text_horizontal_alignment = HorizontalAlignment::Center;
    m.annotations.push(a);
    let mut a = LineAnnotation::vertical(5.0);
    a.minimum_y = 1.0;
    a.maximum_y = 6.0;
    a.color = PlotterColors::TEAL;
    a.text = "vertical text".into();
    a.text_orientation = AnnotationTextOrientation::Vertical;
    m.annotations.push(a);
    let mut a = LineAnnotation::horizontal(2.0);
    a.color = PlotterColors::ORANGE_RED;
    a.text = "bordered".into();
    a.text_horizontal_alignment = HorizontalAlignment::Left;
    a.border_background = PlotterColors::WHITE;
    a.border_stroke = PlotterColors::ORANGE_RED;
    a.border_stroke_thickness = 1.0;
    a.border_padding = PlotterThickness::new(4.0, 2.0, 4.0, 2.0);
    m.annotations.push(a);
    as_in_the_catalogue(m)
}
