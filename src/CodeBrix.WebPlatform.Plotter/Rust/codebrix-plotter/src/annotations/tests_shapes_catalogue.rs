//! Every model of the reference catalogue's group `annotations-shapes`
//! (`CATALOGUE.md`), built with this crate's API exactly as
//! the catalogue defines it, rendered at 800 x 500 without an error. The
//! pictures are compared by eye with the .NET reference pictures; nothing here is an image
//! oracle. `catalogue_model(id)` is what the demo can mirror.

use super::tests_shapes::make_image;
use super::*;
use crate::axes::{AxisPosition, LinearAxis};
use crate::rendering::{DrawCall, RecordingRenderContext};
use crate::series::{InterpolationAlgorithms, LineSeries};
use crate::{DataPoint, LineStyle, MarkerType, PlotLength, PlotLengthUnit, PlotModel, PlotterColor, PlotterColors, PlotterRect, PlotterThickness, ScreenVector};

/// The ids of the group, in catalogue order.
pub(crate) const ANNOTATIONS_SHAPES_IDS: [&str; 8] = ["annot-arrow", "annot-function", "annot-polyline-polygon", "annot-rectangle-ellipse", "annot-point", "annot-image", "annot-layers", "annot-clipping"];

fn model(title: &str) -> PlotModel {
    PlotModel { title: title.into(), background: PlotterColors::WHITE, default_font: "Roboto".into(), ..Default::default() }
}

/// The catalogue's `Box(title)`: axes 0..10 with dotted major gridlines.
fn boxed(title: &str) -> PlotModel {
    let mut m = model(title);
    for p in [AxisPosition::Bottom, AxisPosition::Left] {
        let mut a = LinearAxis::new(p);
        (a.minimum, a.maximum, a.major_gridline_style) = (0.0, 10.0, LineStyle::Dot);
        m.axes.push(a);
    }
    m
}

fn dp(x: f64, y: f64) -> DataPoint {
    DataPoint::new(x, y)
}

/// The models of the group, by catalogue id.
pub(crate) fn catalogue_model(id: &str) -> Option<PlotModel> {
    let m = match id {
        "annot-arrow" => {
            let mut m = boxed("Arrow annotations");
            let mut a = ArrowAnnotation::new(dp(1.0, 1.0), dp(4.0, 4.0));
            a.text = "default arrow".into();
            m.annotations.push(a);
            let mut a = ArrowAnnotation::new(dp(9.0, 2.0), dp(6.0, 5.0));
            (a.color, a.stroke_thickness, a.head_length, a.head_width, a.veeness) = (PlotterColors::RED, 2.0, 12.0, 6.0, 4.0);
            a.text = "red, wide head".into();
            a.text_position = dp(9.0, 2.0);
            m.annotations.push(a);
            let mut a = ArrowAnnotation::by_direction(dp(5.0, 8.0), ScreenVector::new(-60.0, 40.0));
            (a.color, a.line_style) = (PlotterColors::BLUE, LineStyle::Dash);
            a.text = "by direction".into();
            m.annotations.push(a);
            m
        }
        "annot-function" => {
            let mut m = boxed("Function annotations");
            let mut a = FunctionAnnotation::new(FunctionAnnotationType::EquationY, |v| 5.0 + 3.0 * v.sin());
            (a.color, a.stroke_thickness) = (PlotterColors::GREEN, 2.0);
            a.text = "x = 5 + 3 sin y".into();
            m.annotations.push(a);
            let mut a = FunctionAnnotation::new(FunctionAnnotationType::EquationX, |v| 2.0 + 0.08 * v * v);
            (a.color, a.line_style) = (PlotterColors::PURPLE, LineStyle::Dash);
            a.text = "y = 2 + 0.08 x^2".into();
            m.annotations.push(a);
            m
        }
        "annot-polyline-polygon" => {
            let mut m = boxed("Polyline and polygon annotations");
            let mut a = PolylineAnnotation::from_points([dp(1.0, 2.0), dp(2.0, 5.0), dp(3.0, 3.0), dp(4.0, 6.0), dp(5.0, 4.0)]);
            a.interpolation_algorithm = Some(InterpolationAlgorithms::canonical_spline());
            (a.color, a.stroke_thickness) = (PlotterColors::DARK_ORANGE, 2.0);
            a.text = "smoothed polyline".into();
            m.annotations.push(a);
            let mut a = PolygonAnnotation::from_points([dp(6.0, 1.0), dp(9.0, 2.0), dp(8.5, 5.0), dp(7.0, 6.0), dp(5.5, 3.5)]);
            (a.fill, a.stroke, a.stroke_thickness) = (PlotterColor::from_argb(80, 70, 130, 180), PlotterColors::STEEL_BLUE, 2.0);
            a.text = "polygon".into();
            m.annotations.push(a);
            m
        }
        "annot-rectangle-ellipse" => {
            let mut m = boxed("Rectangle and ellipse annotations");
            let mut a = RectangleAnnotation::new(1.0, 2.5, f64::NEG_INFINITY, f64::INFINITY);
            a.fill = PlotterColor::from_argb(60, 255, 165, 0);
            a.text = "band (x only)".into();
            a.text_rotation = -90.0;
            m.annotations.push(a);
            let mut a = RectangleAnnotation::new(4.0, 8.0, 6.0, 9.0);
            (a.fill, a.stroke, a.stroke_thickness) = (PlotterColors::LIGHT_GREEN, PlotterColors::DARK_GREEN, 1.0);
            a.text = "box".into();
            m.annotations.push(a);
            let mut a = EllipseAnnotation::new(6.0, 3.0, 4.0, 2.5);
            (a.fill, a.stroke, a.stroke_thickness) = (PlotterColor::from_argb(90, 147, 112, 219), PlotterColors::PURPLE, 1.0);
            a.text = "ellipse".into();
            m.annotations.push(a);
            m
        }
        "annot-point" => {
            let mut m = boxed("Point annotations");
            let shapes = [("Circle", MarkerType::Circle), ("Square", MarkerType::Square), ("Diamond", MarkerType::Diamond), ("Triangle", MarkerType::Triangle), ("Cross", MarkerType::Cross), ("Plus", MarkerType::Plus), ("Star", MarkerType::Star)];
            for (k, (name, shape)) in shapes.into_iter().enumerate() {
                let mut a = PointAnnotation::new(1.0 + 1.3 * k as f64, 5.0 + 2.0 * (k as f64).sin());
                (a.marker_type, a.size, a.fill, a.stroke, a.stroke_thickness) = (shape, 6.0, PlotterColors::STEEL_BLUE, PlotterColors::BLACK, 1.0);
                a.text = name.into();
                m.annotations.push(a);
            }
            m
        }
        "annot-image" => {
            let mut m = boxed("Image annotations");
            let image = make_image(32, 32);
            let mut a = ImageAnnotation::new(image.clone(), PlotLength::new(2.0, PlotLengthUnit::Data), PlotLength::new(5.0, PlotLengthUnit::Data));
            (a.width, a.height) = (PlotLength::new(3.0, PlotLengthUnit::Data), PlotLength::new(3.0, PlotLengthUnit::Data));
            (a.horizontal_alignment, a.vertical_alignment, a.interpolate) = (crate::HorizontalAlignment::Left, crate::VerticalAlignment::Middle, false);
            m.annotations.push(a);
            let mut a = ImageAnnotation::new(image, PlotLength::new(0.95, PlotLengthUnit::RelativeToPlotArea), PlotLength::new(0.05, PlotLengthUnit::RelativeToPlotArea));
            (a.width, a.height) = (PlotLength::new(80.0, PlotLengthUnit::ScreenUnits), PlotLength::new(80.0, PlotLengthUnit::ScreenUnits));
            (a.horizontal_alignment, a.vertical_alignment, a.opacity) = (crate::HorizontalAlignment::Right, crate::VerticalAlignment::Top, 0.6);
            m.annotations.push(a);
            m
        }
        "annot-layers" => {
            let mut m = model("Annotation layers");
            for p in [AxisPosition::Bottom, AxisPosition::Left] {
                let mut a = LinearAxis::new(p);
                (a.minimum, a.maximum, a.major_gridline_style, a.major_gridline_thickness) = (0.0, 10.0, LineStyle::Solid, 2.0);
                m.axes.push(a);
            }
            let mut s = LineSeries::from_points([dp(0.0, 5.0), dp(10.0, 5.0)]);
            (s.color, s.stroke_thickness) = (PlotterColors::BLACK, 6.0);
            m.series.push(s);
            for (layer, x0, x1, fill, text) in [
                (AnnotationLayer::BelowAxes, 0.5, 3.0, PlotterColors::GOLD, "BelowAxes"),
                (AnnotationLayer::BelowSeries, 3.75, 6.25, PlotterColors::LIGHT_SKY_BLUE, "BelowSeries"),
                (AnnotationLayer::AboveSeries, 7.0, 9.5, PlotterColors::LIGHT_PINK, "AboveSeries"),
            ] {
                let mut a = RectangleAnnotation::new(x0, x1, 3.0, 7.0);
                (a.layer, a.fill) = (layer, fill);
                a.text = text.into();
                m.annotations.push(a);
            }
            m
        }
        "annot-clipping" => {
            let mut m = model("Annotation clipping");
            m.plot_margins = PlotterThickness::new(60.0, 40.0, 60.0, 60.0);
            for p in [AxisPosition::Bottom, AxisPosition::Left] {
                let mut a = LinearAxis::new(p);
                (a.minimum, a.maximum) = (0.0, 10.0);
                m.axes.push(a);
            }
            let mut a = RectangleAnnotation::new(-2.0, 3.0, 6.0, 12.0);
            a.fill = PlotterColor::from_argb(120, 70, 130, 180);
            a.text = "clipped".into();
            m.annotations.push(a);
            let mut a = RectangleAnnotation::new(7.0, 12.0, -2.0, 3.0);
            a.fill = PlotterColor::from_argb(120, 255, 99, 71);
            (a.clip_by_x_axis, a.clip_by_y_axis) = (false, false);
            a.text = "not clipped".into();
            m.annotations.push(a);
            let mut a = LineAnnotation::linear(1.0, 0.0);
            (a.clip_by_x_axis, a.clip_by_y_axis, a.color) = (false, false, PlotterColors::GREEN);
            a.text = "unclipped line".into();
            m.annotations.push(a);
            m
        }
        _ => return None,
    };
    Some(m)
}

#[test]
fn every_catalogue_model_of_the_group_renders_without_an_error() {
    for id in ANNOTATIONS_SHAPES_IDS {
        let mut m = catalogue_model(id).expect(id);
        m.update(true);
        let mut rc = RecordingRenderContext::new();
        m.render(&mut rc, PlotterRect::new(0.0, 0.0, 800.0, 500.0));
        assert!(m.get_last_plot_error().is_none(), "{id}: {:?}", m.get_last_plot_error());
        let drawn = rc.calls.iter().filter(|c| matches!(c, DrawCall::LineSegments { .. } | DrawCall::Polygon { .. } | DrawCall::Rectangle { .. } | DrawCall::Ellipse { .. } | DrawCall::Image { .. } | DrawCall::Line { .. } | DrawCall::Polygons { .. } | DrawCall::Ellipses { .. } | DrawCall::Rectangles { .. })).count();
        assert!(drawn > m.annotations.len(), "{id}: only {drawn} shapes drawn");
    }
    assert!(catalogue_model("no-such-model").is_none());
}
