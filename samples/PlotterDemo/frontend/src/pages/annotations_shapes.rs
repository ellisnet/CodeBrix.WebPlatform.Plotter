//! Catalogue group `annotations-shapes`: arrow, function, polyline, polygon, rectangle, ellipse, point and image
//! annotations, the three annotation layers, and clipping by the axes.

use codebrix_plotter::annotations::{
    AnnotationLayer, ArrowAnnotation, EllipseAnnotation, FunctionAnnotation, FunctionAnnotationType, ImageAnnotation, LineAnnotation, PointAnnotation, PolygonAnnotation, PolylineAnnotation, RectangleAnnotation,
};
use codebrix_plotter::axes::{AxisPosition, LinearAxis};
use codebrix_plotter::series::{InterpolationAlgorithms, LineSeries};
use codebrix_plotter::{DataPoint, HorizontalAlignment, LineStyle, MarkerType, PlotLength, PlotLengthUnit, PlotModel, PlotterColor, PlotterColors, PlotterImage, PlotterThickness, ScreenVector, VerticalAlignment};

use super::{as_in_the_catalogue, GalleryPage, PlotEntry};

/// The page.
pub const PAGE: GalleryPage = GalleryPage {
    slug: "annotations-shapes",
    title: "Shape annotations",
    description: "Annotations: arrow, function, polyline, polygon, rectangle, ellipse, point and image; the three layers; clipping by the axes.",
    plots: &[
        PlotEntry { id: "annot-arrow", description: "Arrow annotations: data start/end points with text, head shape settings, and a screen-vector direction.", build: annot_arrow },
        PlotEntry { id: "annot-function", description: "Function annotations. Observed: Type=EquationX draws y = f(x), Type=EquationY draws x = f(y).", build: annot_function },
        PlotEntry { id: "annot-polyline-polygon", description: "A smoothed polyline annotation and a translucent polygon annotation, both with text.", build: annot_polyline_polygon },
        PlotEntry { id: "annot-rectangle-ellipse", description: "Rectangle annotations (a vertical band and a box) and an ellipse annotation, with text.", build: annot_rectangle_ellipse },
        PlotEntry { id: "annot-point", description: "Point annotations in each marker shape with text, size 6.", build: annot_point },
        PlotEntry { id: "annot-image", description: "Image annotations from a generated 32x32 image: one placed in data units, one relative to the plot area.", build: annot_image },
        PlotEntry { id: "annot-layers", description: "Three opaque rectangles on the three layers (BelowAxes, BelowSeries, AboveSeries) across a thick line and gridlines.", build: annot_layers },
        PlotEntry { id: "annot-clipping", description: "Annotations reaching outside the axes: default clipping against ClipByXAxis/ClipByYAxis=false (in this library the unclipped ones reach past the axes, to the edge of the model's area).", build: annot_clipping },
    ],
};

fn dp(x: f64, y: f64) -> DataPoint {
    DataPoint::new(x, y)
}

/// The catalogue's box: both axes 0..10 with dotted major gridlines.
fn boxed(title: &str) -> PlotModel {
    let mut m = PlotModel { title: title.into(), ..Default::default() };
    for position in [AxisPosition::Bottom, AxisPosition::Left] {
        let mut a = LinearAxis::new(position);
        a.minimum = 0.0;
        a.maximum = 10.0;
        a.major_gridline_style = LineStyle::Dot;
        m.axes.push(a);
    }
    m
}

fn annot_arrow() -> PlotModel {
    let mut m = boxed("Arrow annotations");
    let mut a = ArrowAnnotation::new(dp(1.0, 1.0), dp(4.0, 4.0));
    a.text = "default arrow".into();
    m.annotations.push(a);
    let mut a = ArrowAnnotation::new(dp(9.0, 2.0), dp(6.0, 5.0));
    a.color = PlotterColors::RED;
    a.stroke_thickness = 2.0;
    a.head_length = 12.0;
    a.head_width = 6.0;
    a.veeness = 4.0;
    a.text = "red, wide head".into();
    a.text_position = dp(9.0, 2.0);
    m.annotations.push(a);
    let mut a = ArrowAnnotation::by_direction(dp(5.0, 8.0), ScreenVector::new(-60.0, 40.0));
    a.color = PlotterColors::BLUE;
    a.line_style = LineStyle::Dash;
    a.text = "by direction".into();
    m.annotations.push(a);
    as_in_the_catalogue(m)
}

fn annot_function() -> PlotModel {
    let mut m = boxed("Function annotations");
    let mut a = FunctionAnnotation::new(FunctionAnnotationType::EquationY, |v| 5.0 + 3.0 * v.sin());
    a.color = PlotterColors::GREEN;
    a.stroke_thickness = 2.0;
    a.text = "x = 5 + 3 sin y".into();
    m.annotations.push(a);
    let mut a = FunctionAnnotation::new(FunctionAnnotationType::EquationX, |v| 2.0 + 0.08 * v * v);
    a.color = PlotterColors::PURPLE;
    a.line_style = LineStyle::Dash;
    a.text = "y = 2 + 0.08 x^2".into();
    m.annotations.push(a);
    as_in_the_catalogue(m)
}

fn annot_polyline_polygon() -> PlotModel {
    let mut m = boxed("Polyline and polygon annotations");
    let mut a = PolylineAnnotation::from_points([dp(1.0, 2.0), dp(2.0, 5.0), dp(3.0, 3.0), dp(4.0, 6.0), dp(5.0, 4.0)]);
    a.interpolation_algorithm = Some(InterpolationAlgorithms::canonical_spline());
    a.color = PlotterColors::DARK_ORANGE;
    a.stroke_thickness = 2.0;
    a.text = "smoothed polyline".into();
    m.annotations.push(a);
    let mut a = PolygonAnnotation::from_points([dp(6.0, 1.0), dp(9.0, 2.0), dp(8.5, 5.0), dp(7.0, 6.0), dp(5.5, 3.5)]);
    a.fill = PlotterColor::from_argb(80, 70, 130, 180);
    a.stroke = PlotterColors::STEEL_BLUE;
    a.stroke_thickness = 2.0;
    a.text = "polygon".into();
    m.annotations.push(a);
    as_in_the_catalogue(m)
}

fn annot_rectangle_ellipse() -> PlotModel {
    let mut m = boxed("Rectangle and ellipse annotations");
    // MinimumX / MaximumX only: the y bounds stay infinite (the axis' ends).
    let mut a = RectangleAnnotation::new(1.0, 2.5, f64::NEG_INFINITY, f64::INFINITY);
    a.fill = PlotterColor::from_argb(60, 255, 165, 0);
    a.text = "band (x only)".into();
    a.text_rotation = -90.0;
    m.annotations.push(a);
    let mut a = RectangleAnnotation::new(4.0, 8.0, 6.0, 9.0);
    a.fill = PlotterColors::LIGHT_GREEN;
    a.stroke = PlotterColors::DARK_GREEN;
    a.stroke_thickness = 1.0;
    a.text = "box".into();
    m.annotations.push(a);
    let mut a = EllipseAnnotation::new(6.0, 3.0, 4.0, 2.5);
    a.fill = PlotterColor::from_argb(90, 147, 112, 219);
    a.stroke = PlotterColors::PURPLE;
    a.stroke_thickness = 1.0;
    a.text = "ellipse".into();
    m.annotations.push(a);
    as_in_the_catalogue(m)
}

fn annot_point() -> PlotModel {
    let mut m = boxed("Point annotations");
    let shapes = [("Circle", MarkerType::Circle), ("Square", MarkerType::Square), ("Diamond", MarkerType::Diamond), ("Triangle", MarkerType::Triangle), ("Cross", MarkerType::Cross), ("Plus", MarkerType::Plus), ("Star", MarkerType::Star)];
    for (k, (name, shape)) in shapes.into_iter().enumerate() {
        let mut a = PointAnnotation::new(1.0 + 1.3 * k as f64, 5.0 + 2.0 * (k as f64).sin());
        a.marker_type = shape;
        a.size = 6.0;
        a.fill = PlotterColors::STEEL_BLUE;
        a.stroke = PlotterColors::BLACK;
        a.stroke_thickness = 1.0;
        a.text = name.into();
        m.annotations.push(a);
    }
    as_in_the_catalogue(m)
}

/// The catalogue's 32 x 32 picture: pixel (x, y) = rgb(8x, 8y, 128), a black border. (The .NET model encodes it as
/// a PNG first; here the decoded pixels go in directly.)
fn picture() -> Option<PlotterImage> {
    let (w, h) = (32u32, 32u32);
    let mut pixels = Vec::with_capacity((w * h * 4) as usize);
    for y in 0..h {
        for x in 0..w {
            let border = x == 0 || y == 0 || x == w - 1 || y == h - 1;
            pixels.extend_from_slice(&if border { [0, 0, 0, 255] } else { [(8 * x) as u8, (8 * y) as u8, 128, 255] });
        }
    }
    PlotterImage::from_rgba(w, h, pixels).ok()
}

fn annot_image() -> PlotModel {
    let mut m = boxed("Image annotations");
    if let Some(image) = picture() {
        let mut a = ImageAnnotation::new(image.clone(), PlotLength::new(2.0, PlotLengthUnit::Data), PlotLength::new(5.0, PlotLengthUnit::Data));
        a.width = PlotLength::new(3.0, PlotLengthUnit::Data);
        a.height = PlotLength::new(3.0, PlotLengthUnit::Data);
        a.horizontal_alignment = HorizontalAlignment::Left;
        a.vertical_alignment = VerticalAlignment::Middle;
        a.interpolate = false;
        m.annotations.push(a);
        let mut a = ImageAnnotation::new(image, PlotLength::new(0.95, PlotLengthUnit::RelativeToPlotArea), PlotLength::new(0.05, PlotLengthUnit::RelativeToPlotArea));
        a.width = PlotLength::new(80.0, PlotLengthUnit::ScreenUnits);
        a.height = PlotLength::new(80.0, PlotLengthUnit::ScreenUnits);
        a.horizontal_alignment = HorizontalAlignment::Right;
        a.vertical_alignment = VerticalAlignment::Top;
        a.opacity = 0.6;
        m.annotations.push(a);
    }
    as_in_the_catalogue(m)
}

fn annot_layers() -> PlotModel {
    let mut m = PlotModel { title: "Annotation layers".into(), ..Default::default() };
    for position in [AxisPosition::Bottom, AxisPosition::Left] {
        let mut a = LinearAxis::new(position);
        a.minimum = 0.0;
        a.maximum = 10.0;
        a.major_gridline_style = LineStyle::Solid;
        a.major_gridline_thickness = 2.0;
        m.axes.push(a);
    }
    let mut s = LineSeries::from_points([dp(0.0, 5.0), dp(10.0, 5.0)]);
    s.color = PlotterColors::BLACK;
    s.stroke_thickness = 6.0;
    m.series.push(s);
    for (layer, x0, x1, fill, text) in [
        (AnnotationLayer::BelowAxes, 0.5, 3.0, PlotterColors::GOLD, "BelowAxes"),
        (AnnotationLayer::BelowSeries, 3.75, 6.25, PlotterColors::LIGHT_SKY_BLUE, "BelowSeries"),
        (AnnotationLayer::AboveSeries, 7.0, 9.5, PlotterColors::LIGHT_PINK, "AboveSeries"),
    ] {
        let mut a = RectangleAnnotation::new(x0, x1, 3.0, 7.0);
        a.layer = layer;
        a.fill = fill;
        a.text = text.into();
        m.annotations.push(a);
    }
    as_in_the_catalogue(m)
}

fn annot_clipping() -> PlotModel {
    let mut m = PlotModel { title: "Annotation clipping".into(), plot_margins: PlotterThickness::new(60.0, 40.0, 60.0, 60.0), ..Default::default() };
    for position in [AxisPosition::Bottom, AxisPosition::Left] {
        let mut a = LinearAxis::new(position);
        a.minimum = 0.0;
        a.maximum = 10.0;
        m.axes.push(a);
    }
    let mut a = RectangleAnnotation::new(-2.0, 3.0, 6.0, 12.0);
    a.fill = PlotterColor::from_argb(120, 70, 130, 180);
    a.text = "clipped".into();
    m.annotations.push(a);
    let mut a = RectangleAnnotation::new(7.0, 12.0, -2.0, 3.0);
    a.fill = PlotterColor::from_argb(120, 255, 99, 71);
    a.clip_by_x_axis = false;
    a.clip_by_y_axis = false;
    a.text = "not clipped".into();
    m.annotations.push(a);
    let mut a = LineAnnotation::linear(1.0, 0.0);
    a.clip_by_x_axis = false;
    a.clip_by_y_axis = false;
    a.color = PlotterColors::GREEN;
    a.text = "unclipped line".into();
    m.annotations.push(a);
    as_in_the_catalogue(m)
}
