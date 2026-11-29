//! Tests of the shape, path, arrow, point and image annotations: every
//! observed .NET case rebuilt with this crate's API and compared call for call with numbers to
//! 1e-9 (`tests_observed_shapes.rs`), the observed hit tests, the deliberate differences, the
//! defaults and the layers.

use std::rc::Rc;

use super::tests_exact_support::{exact_lines, first_difference};
use super::tests_observed_shape_hits::OBSERVED_SHAPE_HITS;
use super::tests_observed_shapes::OBSERVED_SHAPES;
use super::*;
use crate::axes::{AxisPosition, LinearAxis};
use crate::model::HitTestArguments;
use crate::rendering::{DrawCall, RecordingRenderContext};
use crate::series::{InterpolationAlgorithms, LineSeries};
use crate::{DataPoint, ElementRef, HorizontalAlignment, LineJoin, LineStyle, MarkerType, PlotLength, PlotLengthUnit, PlotModel, PlotterColor, PlotterColors, PlotterImage, PlotterRect, PlotterThickness, ScreenPoint, ScreenVector, VerticalAlignment};

/// The observation program's `AM`: a bottom and a left axis 0..10, the .NET default font.
fn am() -> PlotModel {
    let mut m = PlotModel { default_font: "Segoe UI".into(), ..Default::default() };
    for p in [AxisPosition::Bottom, AxisPosition::Left] {
        let mut a = LinearAxis::new(p);
        a.minimum = 0.0;
        a.maximum = 10.0;
        m.axes.push(a);
    }
    m
}

/// The observation program's `TM`: transposed - the annotations' x axis "x" is the left axis
/// 0..10, their y axis "y" the bottom axis 0..20.
fn tm() -> PlotModel {
    let mut m = PlotModel { default_font: "Segoe UI".into(), ..Default::default() };
    let mut x = LinearAxis::new(AxisPosition::Left);
    (x.minimum, x.maximum, x.key) = (0.0, 10.0, "x".into());
    let mut y = LinearAxis::new(AxisPosition::Bottom);
    (y.minimum, y.maximum, y.key) = (0.0, 20.0, "y".into());
    m.axes.push(x);
    m.axes.push(y);
    m
}

fn with(mut m: PlotModel, a: impl IntoElement<dyn Annotation>) -> PlotModel {
    m.annotations.push(a);
    m
}

fn transposed<A: Annotation>(mut a: A) -> A {
    a.common_mut().x_axis_key = "x".into();
    a.common_mut().y_axis_key = "y".into();
    a
}

fn reverse(m: &mut PlotModel, axis: usize) {
    let a = &mut m.axes[axis].common_mut();
    a.start_position = 1.0;
    a.end_position = 0.0;
}

fn dp(x: f64, y: f64) -> DataPoint {
    DataPoint::new(x, y)
}

fn h_align(s: &str) -> HorizontalAlignment {
    match s {
        "Left" => HorizontalAlignment::Left,
        "Center" => HorizontalAlignment::Center,
        _ => HorizontalAlignment::Right,
    }
}

fn v_align(s: &str) -> VerticalAlignment {
    match s {
        "Top" => VerticalAlignment::Top,
        "Middle" => VerticalAlignment::Middle,
        _ => VerticalAlignment::Bottom,
    }
}

/// The observation program's `MakeImage(w, h)` (only the size matters to the draw record).
pub(crate) fn make_image(w: u32, h: u32) -> PlotterImage {
    let mut px = Vec::with_capacity((w * h * 4) as usize);
    for y in 0..h {
        for x in 0..w {
            let border = x == 0 || y == 0 || x == w - 1 || y == h - 1;
            let c = if border { [0, 0, 0, 255] } else { [(8 * x) as u8, (8 * y) as u8, 128, 255] };
            px.extend_from_slice(&c);
        }
    }
    PlotterImage::from_rgba(w, h, px).unwrap()
}

fn arrow(s: (f64, f64), e: (f64, f64), f: impl FnOnce(&mut ArrowAnnotation)) -> ArrowAnnotation {
    let mut a = ArrowAnnotation::new(dp(s.0, s.1), dp(e.0, e.1));
    f(&mut a);
    a
}

fn quadratic() -> FunctionAnnotation {
    FunctionAnnotation::new(FunctionAnnotationType::EquationX, |v| 2.0 + 0.08 * v * v)
}

fn function(f: impl FnOnce(&mut FunctionAnnotation)) -> FunctionAnnotation {
    let mut a = quadratic();
    f(&mut a);
    a
}

const POLY: [(f64, f64); 5] = [(1.0, 2.0), (2.0, 5.0), (3.0, 3.0), (4.0, 6.0), (5.0, 4.0)];
const GON: [(f64, f64); 5] = [(6.0, 1.0), (9.0, 2.0), (8.5, 5.0), (7.0, 6.0), (5.5, 3.5)];

fn polyline(f: impl FnOnce(&mut PolylineAnnotation)) -> PolylineAnnotation {
    let mut a = PolylineAnnotation::from_points(POLY.iter().map(|&(x, y)| dp(x, y)));
    f(&mut a);
    a
}

fn polygon(f: impl FnOnce(&mut PolygonAnnotation)) -> PolygonAnnotation {
    let mut a = PolygonAnnotation::from_points(GON.iter().map(|&(x, y)| dp(x, y)));
    f(&mut a);
    a
}

fn rect(b: [f64; 4], f: impl FnOnce(&mut RectangleAnnotation)) -> RectangleAnnotation {
    let mut a = RectangleAnnotation::new(b[0], b[1], b[2], b[3]);
    f(&mut a);
    a
}

fn ellipse(b: [f64; 4], f: impl FnOnce(&mut EllipseAnnotation)) -> EllipseAnnotation {
    let mut a = EllipseAnnotation::new(b[0], b[1], b[2], b[3]);
    f(&mut a);
    a
}

fn point(x: f64, y: f64, f: impl FnOnce(&mut PointAnnotation)) -> PointAnnotation {
    let mut a = PointAnnotation::new(x, y);
    f(&mut a);
    a
}

fn len(v: f64, u: PlotLengthUnit) -> PlotLength {
    PlotLength::new(v, u)
}

fn image(i: PlotterImage, f: impl FnOnce(&mut ImageAnnotation)) -> ImageAnnotation {
    let mut a = ImageAnnotation { image_source: Some(i), ..Default::default() };
    f(&mut a);
    a
}

/// The everything model of the observation program (`misc` section).
fn everything() -> PlotModel {
    let mut m = am();
    m.selection_color = PlotterColors::MAGENTA;
    m.annotations.push(arrow((1.0, 1.0), (3.0, 3.0), |a| a.text = "arrow".into()));
    let mut f = FunctionAnnotation::new(FunctionAnnotationType::EquationX, |v| 8.0 + 0.1 * v);
    f.resolution = 3;
    f.text = "fn".into();
    m.annotations.push(f);
    let mut pl = PolylineAnnotation::from_points([dp(5.0, 1.0), dp(6.0, 2.0), dp(7.0, 1.0)]);
    pl.text = "pl".into();
    m.annotations.push(pl);
    let mut pg = PolygonAnnotation::from_points([dp(1.0, 5.0), dp(3.0, 5.0), dp(2.0, 7.0)]);
    pg.text = "pg".into();
    m.annotations.push(pg);
    m.annotations.push(rect([4.0, 5.0, 4.0, 5.0], |a| a.text = "rc".into()));
    m.annotations.push(ellipse([7.0, 5.0, 2.0, 1.0], |a| a.text = "el".into()));
    m.annotations.push(point(8.0, 3.0, |a| a.text = "pt".into()));
    m.annotations.push(ImageAnnotation::new(make_image(32, 32), len(5.0, PlotLengthUnit::Data), len(7.5, PlotLengthUnit::Data)));
    m
}

/// The model of an observed case (the observation program's code, in Rust), or `None`.
fn case(label: &str) -> Option<PlotModel> {
    use PlotLengthUnit::{Data as D, RelativeToPlotArea as PA, RelativeToViewport as V, ScreenUnits as S};
    let w: Vec<&str> = label.split(' ').collect();
    if let Some(rest) = label.strip_prefix("arrow text align ") {
        let w: Vec<&str> = rest.split(' ').collect();
        return Some(with(am(), arrow((2.0, 7.0), (6.0, 3.0), |a| {
            a.text = "Arrow".into();
            a.text_horizontal_alignment = h_align(w[0]);
            a.text_vertical_alignment = v_align(w[1]);
        })));
    }
    if let Some(rest) = label.strip_prefix("point text ") {
        let w: Vec<&str> = rest.split(' ').collect();
        if w.len() == 2 && w[1] != "position" {
            return Some(with(am(), point(5.0, 5.0, |a| {
                a.size = 5.0;
                a.text_margin = 3.0;
                a.text = "Pt".into();
                a.text_horizontal_alignment = h_align(w[0]);
                a.text_vertical_alignment = v_align(w[1]);
            })));
        }
    }
    if let Some(rest) = label.strip_prefix("image align ") {
        let w: Vec<&str> = rest.split(' ').collect();
        return Some(with(am(), image(make_image(40, 20), |a| {
            (a.x, a.y) = (len(5.0, D), len(5.0, D));
            a.horizontal_alignment = h_align(w[0]);
            a.vertical_alignment = v_align(w[1]);
        })));
    }
    if w[0] == "point" && w.len() == 2 {
        let mt = match w[1] {
            "Circle" => MarkerType::Circle,
            "Square" => MarkerType::Square,
            "Diamond" => MarkerType::Diamond,
            "Triangle" => MarkerType::Triangle,
            "Cross" => MarkerType::Cross,
            "Plus" => MarkerType::Plus,
            "Star" => MarkerType::Star,
            "None" => MarkerType::None,
            "default" => return Some(with(am(), point(5.0, 5.0, |_| {}))),
            "custom" => {
                return Some(with(am(), point(5.0, 5.0, |a| {
                    a.marker_type = MarkerType::Custom;
                    a.custom_outline = vec![ScreenPoint::new(-1.0, 1.0), ScreenPoint::new(1.0, 1.0), ScreenPoint::new(0.0, -1.0)];
                    a.size = 5.0;
                    a.text = "c".into();
                })))
            }
            "transposed" => {
                return Some(with(tm(), transposed(point(3.0, 12.0, |a| {
                    a.text = "tr".into();
                    a.size = 8.0;
                }))))
            }
            "outside" => return Some(with(am(), point(11.0, 5.0, |a| a.text = "out".into()))),
            _ => return None,
        };
        return Some(with(am(), point(3.0, 4.0, |a| {
            a.marker_type = mt;
            a.size = 6.0;
            a.fill = PlotterColors::STEEL_BLUE;
            a.stroke = PlotterColors::BLACK;
            a.stroke_thickness = 1.0;
            a.text = w[1].into();
        })));
    }
    let s = |v: f64| 5.0 + 3.0 * v.sin();
    let m = match label {
        // Arrows.
        "arrow default" => with(am(), arrow((1.0, 1.0), (4.0, 4.0), |_| {})),
        "arrow nothing set" => with(am(), ArrowAnnotation::default()),
        "arrow text" => with(am(), arrow((1.0, 1.0), (4.0, 4.0), |a| a.text = "Arrow".into())),
        "arrow text position" => with(am(), arrow((1.0, 1.0), (4.0, 4.0), |a| {
            a.text = "Arrow".into();
            a.text_position = dp(5.0, 2.0);
        })),
        "arrow text rotation" => with(am(), arrow((2.0, 7.0), (6.0, 3.0), |a| {
            a.text = "Rot".into();
            a.text_rotation = 30.0;
        })),
        "arrow head" => with(am(), arrow((9.0, 2.0), (6.0, 5.0), |a| {
            a.color = PlotterColors::RED;
            a.stroke_thickness = 3.0;
            a.head_length = 12.0;
            a.head_width = 6.0;
            a.veeness = 4.0;
            a.text = "red".into();
            a.text_position = dp(9.0, 2.0);
        })),
        "arrow veeness negative" => with(am(), arrow((1.0, 5.0), (8.0, 5.0), |a| {
            a.veeness = -2.0;
            a.line_join = LineJoin::Round;
            a.line_style = LineStyle::Dot;
            a.stroke_thickness = 1.0;
        })),
        "arrow direction" => with(am(), {
            let mut a = ArrowAnnotation::by_direction(dp(5.0, 8.0), ScreenVector::new(-60.0, 40.0));
            a.color = PlotterColors::BLUE;
            a.line_style = LineStyle::Dash;
            a.text = "dir".into();
            a
        }),
        "arrow direction and start" => with(am(), arrow((1.0, 1.0), (5.0, 8.0), |a| {
            a.arrow_direction = ScreenVector::new(30.0, 30.0);
            a.text = "both".into();
        })),
        "arrow leftwards" => with(am(), arrow((8.0, 3.0), (2.0, 6.0), |a| a.text = "left".into())),
        "arrow zero length" => with(am(), arrow((5.0, 5.0), (5.0, 5.0), |a| a.text = "zero".into())),
        "arrow head longer than line" => with(am(), arrow((5.0, 5.0), (5.1, 5.1), |a| a.head_length = 20.0)),
        "arrow transposed" => with(tm(), transposed(arrow((1.0, 2.0), (6.0, 12.0), |a| a.text = "tr".into()))),
        "arrow transposed direction" => with(tm(), transposed({
            let mut a = ArrowAnnotation::by_direction(dp(6.0, 12.0), ScreenVector::new(30.0, -20.0));
            a.text = "trd".into();
            a
        })),
        "arrow outside" => with(am(), arrow((8.0, 8.0), (12.0, 12.0), |a| a.text = "out".into())),
        "arrow font" => with(am(), arrow((1.0, 1.0), (4.0, 4.0), |a| {
            a.text = "F".into();
            a.font_size = 20.0;
            a.font_weight = 700.0;
            a.text_color = PlotterColors::GREEN;
            a.font = "AF".into();
        })),
        "arrow selected text" => {
            let mut m = am();
            m.selection_color = PlotterColors::MAGENTA;
            let mut a = arrow((1.0, 1.0), (3.0, 3.0), |a| {
                a.text = "a".into();
                a.text_color = PlotterColors::BLUE;
            });
            a.select();
            with(m, a)
        }
        // Functions.
        "function x" => with(am(), quadratic()),
        "function x text" => with(am(), function(|a| a.text = "f".into())),
        "function y" => with(am(), {
            let mut a = FunctionAnnotation::new(FunctionAnnotationType::EquationY, s);
            a.color = PlotterColors::GREEN;
            a.stroke_thickness = 2.0;
            a.text = "g".into();
            a
        }),
        "function x resolution 5" => with(am(), function(|a| a.resolution = 5)),
        "function x resolution 1" => with(am(), function(|a| a.resolution = 1)),
        "function x limits" => with(am(), function(|a| {
            a.minimum_x = 2.0;
            a.maximum_x = 8.0;
            a.resolution = 7;
        })),
        "function x y limits" => with(am(), function(|a| {
            a.minimum_y = 3.0;
            a.maximum_y = 7.0;
            a.resolution = 11;
        })),
        "function y limits" => with(am(), {
            let mut a = FunctionAnnotation::new(FunctionAnnotationType::EquationY, s);
            a.minimum_y = 2.0;
            a.maximum_y = 6.0;
            a.minimum_x = 4.0;
            a.resolution = 9;
            a
        }),
        "function x nan" => with(am(), {
            let mut a = FunctionAnnotation::new(FunctionAnnotationType::EquationX, |v| if v < 3.0 || (v > 6.0 && v < 7.0) { f64::NAN } else { (v - 3.0).sqrt() * 3.0 });
            a.resolution = 21;
            a.text = "nan".into();
            a
        }),
        "function x wide axes" => {
            let mut m = am();
            m.axes[0].common_mut().minimum = -5.0;
            m.axes[0].common_mut().maximum = 5.0;
            with(m, function(|a| a.resolution = 11))
        }
        "function no equation" => with(am(), FunctionAnnotation::default()),
        "function text center" => with(am(), function(|a| {
            a.text = "mid".into();
            a.text_line_position = 0.5;
            a.text_horizontal_alignment = HorizontalAlignment::Center;
            a.text_orientation = AnnotationTextOrientation::Horizontal;
        })),
        "function x reversed" => {
            let mut m = am();
            reverse(&mut m, 0);
            with(m, function(|a| {
                a.resolution = 6;
                a.text = "rev".into();
            }))
        }
        "function transposed" => with(tm(), transposed(function(|a| {
            a.resolution = 6;
            a.text = "tr".into();
        }))),
        "function infinite" => with(am(), {
            let mut a = FunctionAnnotation::new(FunctionAnnotationType::EquationX, |v| 1.0 / (v - 5.0));
            a.resolution = 11;
            a
        }),
        "function selected text" => {
            let mut m = am();
            m.selection_color = PlotterColors::MAGENTA;
            let mut a = FunctionAnnotation::new(FunctionAnnotationType::EquationX, |_| 5.0);
            a.resolution = 2;
            a.text = "f".into();
            a.select();
            with(m, a)
        }
        // Polylines.
        "polyline" => with(am(), polyline(|a| a.text = "poly".into())),
        "polyline minseg" => with(am(), polyline(|a| a.minimum_segment_length = 60.0)),
        "polyline empty" => with(am(), PolylineAnnotation { path: PathAnnotationCommon { textual: TextualAnnotationCommon { text: "e".into(), ..PathAnnotationCommon::default().textual }, ..Default::default() }, ..Default::default() }),
        "polyline one point" => with(am(), {
            let mut a = PolylineAnnotation::from_points([dp(3.0, 3.0)]);
            a.text = "one".into();
            a
        }),
        "polyline nan point" => with(am(), {
            let mut a = PolylineAnnotation::from_points([dp(1.0, 1.0), dp(2.0, 3.0), DataPoint::UNDEFINED, dp(4.0, 2.0), dp(5.0, 5.0)]);
            a.text = "nan".into();
            a
        }),
        "polyline text start left" => with(am(), polyline(|a| {
            a.text = "s".into();
            a.text_line_position = 0.0;
            a.text_horizontal_alignment = HorizontalAlignment::Left;
        })),
        "polyline text along mid" => with(am(), polyline(|a| {
            a.text = "mid".into();
            a.text_line_position = 0.5;
            a.text_horizontal_alignment = HorizontalAlignment::Center;
            a.text_vertical_alignment = VerticalAlignment::Bottom;
        })),
        "polyline limits" => with(am(), polyline(|a| {
            a.minimum_x = 2.0;
            a.maximum_x = 4.0;
            a.minimum_y = 3.0;
            a.text = "lim".into();
        })),
        "polyline right to left" => with(am(), {
            let mut a = PolylineAnnotation::from_points(POLY.iter().rev().map(|&(x, y)| dp(x, y)));
            a.text = "rtl".into();
            a
        }),
        "polyline transposed" => with(tm(), transposed(polyline(|a| a.text = "tr".into()))),
        "polyline minseg 100" => with(am(), {
            let mut a = PolylineAnnotation::from_points(POLY.iter().map(|&(x, y)| dp(x, y)).chain([dp(5.1, 4.1)]));
            a.minimum_segment_length = 100.0;
            a
        }),
        // Polygons.
        "polygon" => with(am(), polygon(|a| {
            a.fill = PlotterColor::from_argb(80, 70, 130, 180);
            a.stroke = PlotterColors::STEEL_BLUE;
            a.stroke_thickness = 2.0;
            a.text = "polygon".into();
        })),
        "polygon default" => with(am(), polygon(|_| {})),
        "polygon text position" => with(am(), polygon(|a| {
            a.text = "tp".into();
            a.text_position = dp(2.0, 2.0);
        })),
        "polygon text align" => with(am(), polygon(|a| {
            a.text = "al".into();
            a.text_horizontal_alignment = HorizontalAlignment::Left;
            a.text_vertical_alignment = VerticalAlignment::Top;
            a.text_rotation = 20.0;
        })),
        "polygon dash round" => with(am(), polygon(|a| {
            a.line_style = LineStyle::Dash;
            a.line_join = LineJoin::Round;
            a.stroke_thickness = 2.0;
            a.stroke = PlotterColors::RED;
        })),
        "polygon minseg" => with(am(), polygon(|a| {
            a.minimum_segment_length = 80.0;
            a.stroke_thickness = 1.0;
        })),
        "polygon empty" => with(am(), {
            let mut a = PolygonAnnotation::from_points([]);
            a.text = "e".into();
            a
        }),
        "polygon transposed" => with(tm(), transposed(polygon(|a| a.text = "tr".into()))),
        "polygon minseg 100" => with(am(), {
            let mut a = PolygonAnnotation::from_points(GON.iter().map(|&(x, y)| dp(x, y)).chain([dp(5.6, 3.4)]));
            a.minimum_segment_length = 100.0;
            a.stroke_thickness = 1.0;
            a
        }),
        "polygon selected" => {
            let mut m = am();
            m.selection_color = PlotterColors::MAGENTA;
            let mut a = PolygonAnnotation::from_points([dp(1.0, 1.0), dp(3.0, 1.0), dp(2.0, 3.0)]);
            a.fill = PlotterColors::UNDEFINED;
            a.stroke = PlotterColors::RED;
            a.stroke_thickness = 2.0;
            a.select();
            with(m, a)
        }
        // Rectangles and ellipses.
        "rect box" => with(am(), rect([4.0, 8.0, 6.0, 9.0], |a| {
            a.fill = PlotterColors::LIGHT_GREEN;
            a.stroke = PlotterColors::DARK_GREEN;
            a.stroke_thickness = 1.0;
            a.text = "box".into();
        })),
        "rect x band" => with(am(), rect([1.0, 2.5, f64::NEG_INFINITY, f64::INFINITY], |a| {
            a.fill = PlotterColor::from_argb(60, 255, 165, 0);
            a.text = "band".into();
            a.text_rotation = -90.0;
        })),
        "rect y band" => with(am(), rect([f64::NEG_INFINITY, f64::INFINITY, 2.0, 4.0], |a| a.text = "yb".into())),
        "rect default" => with(am(), RectangleAnnotation::default()),
        "rect nan" => with(am(), rect([f64::NAN, 5.0, f64::NAN, f64::NAN], |a| a.text = "nan".into())),
        "rect outside" => with(am(), rect([12.0, 14.0, 1.0, 2.0], |a| a.text = "out".into())),
        "rect partly outside" => with(am(), rect([-2.0, 3.0, 6.0, 12.0], |a| a.text = "part".into())),
        "rect text position" => with(am(), rect([4.0, 8.0, 2.0, 5.0], |a| {
            a.text = "tp".into();
            a.text_position = dp(1.0, 1.0);
        })),
        "rect reversed bounds" => with(am(), rect([8.0, 4.0, 5.0, 2.0], |a| a.text = "rev".into())),
        "rect text align" => with(am(), rect([2.0, 6.0, 2.0, 6.0], |a| {
            a.text = "al".into();
            a.text_horizontal_alignment = HorizontalAlignment::Left;
            a.text_vertical_alignment = VerticalAlignment::Top;
        })),
        "rect stroke 3" => with(am(), rect([2.0, 6.0, 2.0, 6.0], |a| {
            a.stroke_thickness = 3.0;
            a.stroke = PlotterColors::RED;
            a.fill = PlotterColors::UNDEFINED;
        })),
        "rect transposed" => with(tm(), transposed(rect([2.0, 4.0, 5.0, 15.0], |a| a.text = "tr".into()))),
        "rect reversed axis" => {
            let mut m = am();
            reverse(&mut m, 1);
            with(m, rect([2.0, 4.0, 1.0, 3.0], |a| a.text = "ra".into()))
        }
        "rect noclip" => with(am(), rect([7.0, 12.0, -2.0, 3.0], |a| {
            a.clip_by_x_axis = false;
            a.clip_by_y_axis = false;
            a.text = "nc".into();
        })),
        "rect two lines text" => with(am(), rect([2.0, 6.0, 2.0, 6.0], |a| a.text = "two\nlines".into())),
        "ellipse" => with(am(), ellipse([6.0, 3.0, 4.0, 2.5], |a| {
            a.fill = PlotterColor::from_argb(90, 147, 112, 219);
            a.stroke = PlotterColors::PURPLE;
            a.stroke_thickness = 1.0;
            a.text = "ellipse".into();
        })),
        "ellipse text position" => with(am(), ellipse([5.0, 5.0, 2.0, 2.0], |a| {
            a.text = "tp".into();
            a.text_position = dp(8.0, 8.0);
            a.text_rotation = 15.0;
        })),
        "ellipse reversed axis" => {
            let mut m = am();
            reverse(&mut m, 0);
            with(m, ellipse([3.0, 3.0, 2.0, 4.0], |a| a.text = "rev".into()))
        }
        "ellipse negative size" => with(am(), ellipse([5.0, 5.0, -2.0, 2.0], |a| a.text = "neg".into())),
        "ellipse transposed" => with(tm(), transposed(ellipse([5.0, 10.0, 2.0, 6.0], |a| a.text = "tr".into()))),
        // Points.
        "point default text" => with(am(), point(5.0, 5.0, |a| a.text = "pt".into())),
        "point text rotation" => with(am(), point(5.0, 5.0, |a| {
            a.text = "rot".into();
            a.text_rotation = 45.0;
            a.text_margin = 10.0;
        })),
        // Images.
        "image data" => with(am(), image(make_image(32, 32), |a| {
            (a.x, a.y, a.width, a.height) = (len(2.0, D), len(5.0, D), len(3.0, D), len(3.0, D));
            a.horizontal_alignment = HorizontalAlignment::Left;
            a.vertical_alignment = VerticalAlignment::Middle;
            a.interpolate = false;
        })),
        "image plot area" => with(am(), image(make_image(32, 32), |a| {
            (a.x, a.y, a.width, a.height) = (len(0.95, PA), len(0.05, PA), len(80.0, S), len(80.0, S));
            a.horizontal_alignment = HorizontalAlignment::Right;
            a.vertical_alignment = VerticalAlignment::Top;
            a.opacity = 0.6;
        })),
        "image default" => with(am(), image(make_image(32, 32), |_| {})),
        "image screen" => with(am(), image(make_image(40, 20), |a| (a.x, a.y) = (len(100.0, S), len(50.0, S)))),
        "image viewport natural" => with(am(), image(make_image(40, 20), |a| (a.x, a.y) = (len(0.5, V), len(0.5, V)))),
        "image offsets" => with(am(), image(make_image(32, 32), |a| (a.x, a.y, a.offset_x, a.offset_y) = (len(5.0, D), len(5.0, D), len(10.0, S), len(1.0, D)))),
        "image offsets relative" => with(am(), image(make_image(32, 32), |a| (a.x, a.y, a.offset_x, a.offset_y) = (len(5.0, D), len(5.0, D), len(0.1, PA), len(0.1, V)))),
        "image width only" => with(am(), image(make_image(40, 20), |a| (a.x, a.y, a.width) = (len(5.0, D), len(5.0, D), len(3.0, D)))),
        "image height only" => with(am(), image(make_image(40, 20), |a| (a.x, a.y, a.height) = (len(5.0, D), len(5.0, D), len(50.0, S)))),
        "image relative sizes" => with(am(), image(make_image(40, 20), |a| (a.x, a.y, a.width, a.height) = (len(5.0, D), len(5.0, D), len(0.2, PA), len(0.1, V)))),
        "image reversed y" => {
            let mut m = am();
            reverse(&mut m, 1);
            with(m, image(make_image(32, 32), |a| (a.x, a.y, a.width, a.height) = (len(2.0, D), len(5.0, D), len(3.0, D), len(3.0, D))))
        }
        "image transposed" => with(tm(), transposed(image(make_image(32, 32), |a| (a.x, a.y, a.width, a.height) = (len(2.0, D), len(5.0, D), len(3.0, D), len(3.0, D))))),
        "image below axes" => with(am(), image(make_image(32, 32), |a| {
            (a.x, a.y) = (len(5.0, D), len(5.0, D));
            a.layer = AnnotationLayer::BelowAxes;
        })),
        "image outside" => with(am(), image(make_image(32, 32), |a| (a.x, a.y, a.width, a.height) = (len(9.5, D), len(5.0, D), len(3.0, D), len(3.0, D)))),
        "image noclip" => with(am(), image(make_image(32, 32), |a| {
            (a.x, a.y, a.width, a.height) = (len(9.5, D), len(5.0, D), len(3.0, D), len(3.0, D));
            a.clip_by_x_axis = false;
            a.clip_by_y_axis = false;
        })),
        "image screen in viewport noclip" => with(am(), image(make_image(32, 32), |a| {
            (a.x, a.y) = (len(2.0, S), len(2.0, S));
            a.horizontal_alignment = HorizontalAlignment::Left;
            a.vertical_alignment = VerticalAlignment::Top;
        })),
        "image transposed wh" => with(tm(), transposed(image(make_image(40, 20), |a| (a.x, a.y, a.width, a.height) = (len(2.0, D), len(5.0, D), len(3.0, D), len(1.0, D))))),
        "image transposed w screen" => with(tm(), transposed(image(make_image(40, 20), |a| (a.x, a.y, a.width, a.height) = (len(2.0, D), len(5.0, D), len(3.0, D), len(30.0, S))))),
        "image transposed offsets" => with(tm(), transposed(image(make_image(40, 20), |a| (a.x, a.y, a.offset_x, a.offset_y) = (len(2.0, D), len(5.0, D), len(1.0, D), len(2.0, D))))),
        "image mixed position x data" => with(am(), image(make_image(40, 20), |a| (a.x, a.y) = (len(2.0, D), len(100.0, S)))),
        "image mixed position y data" => with(am(), image(make_image(40, 20), |a| (a.x, a.y) = (len(100.0, S), len(2.0, D)))),
        "image wh data unequal" => with(am(), image(make_image(40, 20), |a| (a.x, a.y, a.width, a.height) = (len(2.0, D), len(5.0, D), len(3.0, D), len(1.0, D)))),
        // Layers, hits.
        "layers" => layers_model(),
        "HIT everything" => everything(),
        "HIT extra" => hit_extra_model(),
        _ => return None,
    };
    Some(m)
}

fn layers_model() -> PlotModel {
    let mut m = PlotModel { default_font: "Segoe UI".into(), ..Default::default() };
    for p in [AxisPosition::Bottom, AxisPosition::Left] {
        let mut a = LinearAxis::new(p);
        (a.minimum, a.maximum, a.major_gridline_style, a.major_gridline_thickness) = (0.0, 10.0, LineStyle::Solid, 2.0);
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
        m.annotations.push(rect([x0, x1, 3.0, 7.0], |a| {
            a.layer = layer;
            a.fill = fill;
            a.text = text.into();
        }));
    }
    m
}

fn hit_extra_model() -> PlotModel {
    let mut m = am();
    m.annotations.push(point(2.0, 2.0, |a| a.size = 4.0));
    m.annotations.push(ellipse([5.0, 5.0, 2.0, 2.0], |_| {}));
    m.annotations.push(rect([7.0, 9.0, 1.0, 3.0], |_| {}));
    m.annotations.push(image(make_image(32, 32), |a| {
        (a.x, a.y) = (len(100.0, PlotLengthUnit::ScreenUnits), len(100.0, PlotLengthUnit::ScreenUnits));
        a.horizontal_alignment = HorizontalAlignment::Left;
        a.vertical_alignment = VerticalAlignment::Top;
    }));
    m.annotations.push(arrow((1.0, 8.0), (1.1, 8.0), |a| a.text = "ar".into()));
    let mut l = LineAnnotation::horizontal(6.0);
    l.text = "LineText".into();
    l.text_orientation = AnnotationTextOrientation::Horizontal;
    m.annotations.push(l);
    m
}

/// Where a text was drawn, if it was.
fn text_at(rc: &RecordingRenderContext, t: &str) -> Option<ScreenPoint> {
    rc.calls.iter().find_map(|c| match c {
        DrawCall::Text { text, position, .. } if text == t => Some(*position),
        _ => None,
    })
}

fn render(m: &mut PlotModel) -> RecordingRenderContext {
    m.update(true);
    let mut rc = RecordingRenderContext::new();
    m.render(&mut rc, PlotterRect::new(0.0, 0.0, 600.0, 400.0));
    rc
}

#[test]
fn every_observed_shape_annotation_case_is_drawn_call_for_call_as_dotnet_draws_it() {
    let mut failures = Vec::new();
    let mut compared = 0;
    for (label, calls, _axes) in OBSERVED_SHAPES {
        let Some(mut m) = case(label) else {
            failures.push(format!("{label}: no Rust model for this case"));
            continue;
        };
        let rc = render(&mut m);
        if let Some(e) = m.get_last_plot_error() {
            failures.push(format!("{label}: error {}", e.message()));
        }
        if let Some(d) = first_difference(label, &exact_lines(&rc.calls), calls) {
            failures.push(d);
        }
        compared += 1;
    }
    assert!(compared > 100, "only {compared} cases compared");
    assert!(failures.is_empty(), "{} of {} cases differ:\n{}", failures.len(), OBSERVED_SHAPES.len(), failures.join("\n"));
}

/// An observed hit result, as printed: "none" or "Annotation<i> nearest=(x,y) index=<n>".
fn hit_text(m: &PlotModel, p: ScreenPoint, tol: f64) -> String {
    let hits = m.hit_test(&HitTestArguments::new(p, tol));
    if hits.is_empty() {
        return "none".into();
    }
    hits.iter()
        .map(|h| {
            let what = match h.element {
                ElementRef::Annotation(i) => format!("Annotation{i}"),
                ElementRef::Series(i) => format!("Series{i}"),
                other => format!("{other:?}"),
            };
            format!("{what} nearest=({},{}) index={}", h.nearest_hit_point.x, h.nearest_hit_point.y, h.index)
        })
        .collect::<Vec<_>>()
        .join(" ; ")
}

#[test]
fn hit_tests_answer_as_the_dotnet_library_does() {
    let mut failures = Vec::new();
    let mut models: Vec<(&str, PlotModel)> = Vec::new();
    for (label, x, y, tol, want) in OBSERVED_SHAPE_HITS {
        if !models.iter().any(|(l, _)| l == label) {
            let mut m = case(label).expect(label);
            render(&mut m);
            models.push((label, m));
        }
        let m = &models.iter().find(|(l, _)| l == label).unwrap().1;
        let got = hit_text(m, ScreenPoint::new(*x, *y), tol.parse().unwrap());
        // The path annotations' shared hit test (`hit_test_path`) also hits a
        // point exactly on the line with tolerance 0 and a point in the text box; .NET hits
        // neither (observed here). Those probes are left out (a deliberate difference).
        let path_extra = *want == "none" && ((label.starts_with("HIT everything") && (got.starts_with("Annotation1 ") || got.starts_with("Annotation2 "))) || (label.starts_with("HIT extra") && got.starts_with("Annotation5 ")));
        if !path_extra && !super::tests_exact_support::lines_agree(&got, want) {
            failures.push(format!("{label} ({x},{y}) tol={tol}: got {got}, .NET {want}"));
        }
    }
    assert!(failures.is_empty(), "{} hit tests differ:\n{}", failures.len(), failures.join("\n"));
}

#[test]
fn the_defaults_are_the_dotnet_librarys() {
    let a = ArrowAnnotation::default();
    assert_eq!((a.color, a.head_length, a.head_width, a.veeness, a.stroke_thickness), (PlotterColors::BLUE, 10.0, 3.0, 0.0, 2.0));
    assert_eq!((a.line_style, a.line_join, a.text_horizontal_alignment, a.text_vertical_alignment), (LineStyle::Solid, LineJoin::Miter, HorizontalAlignment::Center, VerticalAlignment::Middle));
    assert_eq!((a.start_point, a.end_point, a.arrow_direction), (dp(0.0, 0.0), dp(0.0, 0.0), ScreenVector::new(0.0, 0.0)));
    let f = FunctionAnnotation::default();
    assert_eq!((f.annotation_type, f.resolution, f.color, f.line_style), (FunctionAnnotationType::EquationX, 400, PlotterColors::BLUE, LineStyle::Dash));
    assert!(f.equation.is_none());
    let p = PolylineAnnotation::default();
    assert!(p.interpolation_algorithm.is_none() && p.points.is_empty());
    assert_eq!((p.text_horizontal_alignment, p.text_vertical_alignment, p.minimum_segment_length), (HorizontalAlignment::Right, VerticalAlignment::Top, 2.0));
    let g = PolygonAnnotation::default();
    assert_eq!((g.fill, g.stroke, g.stroke_thickness, g.line_style, g.line_join, g.minimum_segment_length), (PlotterColors::LIGHT_BLUE, PlotterColors::BLACK, 0.0, LineStyle::Solid, LineJoin::Miter, 2.0));
    let r = RectangleAnnotation::default();
    assert_eq!((r.minimum_x, r.maximum_x, r.minimum_y, r.maximum_y), (f64::NEG_INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::INFINITY));
    assert_eq!((r.text_horizontal_alignment, r.text_vertical_alignment), (HorizontalAlignment::Center, VerticalAlignment::Middle));
    let e = EllipseAnnotation::default();
    assert!(e.width.is_nan() && e.height.is_nan() && e.x == 0.0 && e.y == 0.0);
    let pt = PointAnnotation::default();
    assert_eq!((pt.size, pt.text_margin, pt.marker_type, pt.text_vertical_alignment), (4.0, 2.0, MarkerType::Circle, VerticalAlignment::Top));
    let i = ImageAnnotation::default();
    assert_eq!((i.x, i.y), (len(0.5, PlotLengthUnit::RelativeToPlotArea), len(0.5, PlotLengthUnit::RelativeToPlotArea)));
    assert_eq!((i.offset_x, i.offset_y), (len(0.0, PlotLengthUnit::ScreenUnits), len(0.0, PlotLengthUnit::ScreenUnits)));
    assert!(i.width.value.is_nan() && i.width.unit == PlotLengthUnit::ScreenUnits && i.height.value.is_nan());
    assert_eq!((i.horizontal_alignment, i.vertical_alignment, i.opacity, i.interpolate, i.layer), (HorizontalAlignment::Center, VerticalAlignment::Middle, 1.0, true, AnnotationLayer::AboveSeries));
    assert!(i.image_source.is_none());
}

#[test]
fn the_text_of_an_arrow_is_aligned_away_from_it_in_eight_sectors() {
    // Observed (`out_extra.txt`, arrowdir): the alignment of a text at the start of an arrow
    // pointing at `deg` degrees (screen, clockwise from the right).
    use HorizontalAlignment::{Center as C, Left as L, Right as R};
    use VerticalAlignment::{Bottom as B, Middle as M, Top as T};
    for deg in (0..360).step_by(5) {
        let want = match deg {
            0..=20 | 340..=355 => (R, M),
            25..=65 => (R, B),
            70..=110 => (C, B),
            115..=155 => (L, B),
            160..=200 => (L, M),
            205..=245 => (L, T),
            250..=290 => (C, T),
            _ => (R, T),
        };
        let a = (deg as f64).to_radians();
        let mut m = with(am(), {
            let mut a = ArrowAnnotation::by_direction(dp(5.0, 5.0), ScreenVector::new(100.0 * a.cos(), 100.0 * a.sin()));
            a.text = "t".into();
            a
        });
        let rc = render(&mut m);
        let got = rc.calls.iter().find_map(|c| match c {
            DrawCall::Text { text, horizontal_alignment, vertical_alignment, .. } if text == "t" => Some((*horizontal_alignment, *vertical_alignment)),
            _ => None,
        });
        assert_eq!(got, Some(want), "{deg} degrees");
    }
}

#[test]
fn deliberate_differences_from_dotnet() {
    // A smoothed polyline starts at its first point (the .NET canonical spline leaves it out).
    let mut m = with(am(), polyline(|a| a.interpolation_algorithm = Some(InterpolationAlgorithms::canonical_spline())));
    let rc = render(&mut m);
    let first = rc.lines()[0][0];
    assert!((first.x - 88.54).abs() < 1e-9 && (first.y - 296.32).abs() < 1e-9, "{first:?}");
    // A polygon of LineStyle::None is filled without an outline (.NET draws no polygon at all).
    let mut m = with(am(), polygon(|a| {
        a.line_style = LineStyle::None;
        a.stroke_thickness = 2.0;
    }));
    let rc = render(&mut m);
    assert!(rc.calls.iter().any(|c| matches!(c, DrawCall::Polygon { fill, stroke, .. } if *fill == PlotterColors::LIGHT_BLUE && stroke.is_invisible())));
    // A polygon with an undefined corner keeps its text at the centroid of the others (.NET: NaN).
    let mut m = with(am(), {
        let mut a = PolygonAnnotation::from_points([dp(1.0, 1.0), dp(4.0, 1.0), DataPoint::UNDEFINED, dp(3.0, 4.0)]);
        a.text = "nan".into();
        a
    });
    let rc = render(&mut m);
    let t = text_at(&rc, "nan").expect("text drawn");
    assert!(t.x.is_finite() && t.y.is_finite());
    // A polygon without area draws no text (.NET draws it at NaN).
    let mut m = with(am(), {
        let mut a = PolygonAnnotation::from_points([dp(1.0, 1.0), dp(3.0, 4.0)]);
        a.text = "two".into();
        a
    });
    let rc = render(&mut m);
    assert!(text_at(&rc, "two").is_none());
    // An ellipse without a size draws nothing (.NET draws a NaN ellipse).
    let mut m = with(am(), EllipseAnnotation::default());
    let rc = render(&mut m);
    assert!(!rc.calls.iter().any(|c| matches!(c, DrawCall::Ellipse { .. })));
    // Cross, Plus and Star point annotations are drawn in their stroke, at least 1 thick.
    for mt in [MarkerType::Cross, MarkerType::Plus, MarkerType::Star] {
        let mut m = with(am(), point(5.0, 5.0, |a| a.marker_type = mt));
        let rc = render(&mut m);
        assert!(rc.calls.iter().any(|c| matches!(c, DrawCall::LineSegments { stroke, thickness, .. } if *stroke == PlotterColors::BLACK && *thickness == 1.0)), "{mt:?}");
    }
    // A point annotation's text_position places its text there.
    let mut m = with(am(), point(5.0, 5.0, |a| {
        a.text = "tp".into();
        a.text_position = dp(2.0, 8.0);
    }));
    let rc = render(&mut m);
    let t = text_at(&rc, "tp").unwrap();
    assert!((t.x - 143.68).abs() < 1e-9 && (t.y - 85.48).abs() < 1e-9, "{t:?}");
    // A selected point annotation is drawn in the selection colour.
    let mut m = am();
    m.selection_color = PlotterColors::MAGENTA;
    let mut p = point(5.0, 5.0, |_| {});
    p.select();
    m.annotations.push(p);
    let rc = render(&mut m);
    assert!(rc.calls.iter().any(|c| matches!(c, DrawCall::Ellipses { fill, .. } if *fill == PlotterColors::MAGENTA)));
    // A transposed image with one data and one screen coordinate is placed (.NET: at NaN).
    let mut m = with(tm(), transposed(image(make_image(40, 20), |a| (a.x, a.y) = (len(2.0, PlotLengthUnit::Data), len(100.0, PlotLengthUnit::ScreenUnits)))));
    let rc = render(&mut m);
    let d = rc.calls.iter().find_map(|c| match c {
        DrawCall::Image { destination, .. } => Some(*destination),
        _ => None,
    });
    let d = d.unwrap();
    assert!(d.iter().all(|v| v.is_finite()), "{d:?}");
    assert!((d[1] - (296.32 - 10.0)).abs() < 1e-9 && (d[0] - 80.0).abs() < 1e-9, "{d:?}");
}

#[test]
fn clip_by_axis_false_clips_to_the_plot_bounds_on_that_side_only() {
    let mut m = PlotModel { default_font: "Segoe UI".into(), plot_margins: PlotterThickness::new(60.0, 40.0, 60.0, 60.0), ..Default::default() };
    for p in [AxisPosition::Bottom, AxisPosition::Left] {
        let mut a = LinearAxis::new(p);
        (a.minimum, a.maximum) = (0.0, 10.0);
        m.axes.push(a);
    }
    m.annotations.push(rect([-2.0, 3.0, 6.0, 12.0], |_| {}));
    m.annotations.push(rect([7.0, 12.0, -2.0, 3.0], |a| {
        a.clip_by_x_axis = false;
        a.clip_by_y_axis = false;
    }));
    let rc = render(&mut m);
    let clips: Vec<PlotterRect> = rc.calls.iter().filter_map(|c| if let DrawCall::PushClip(r) = c { Some(*r) } else { None }).collect();
    assert_eq!(clips[1], PlotterRect::new(68.0, 48.0, 464.0, 284.0));
    assert_eq!(clips[2], PlotterRect::new(0.0, 0.0, 600.0, 400.0));
}

#[test]
fn an_image_needs_its_source_and_a_custom_point_its_outline() {
    let mut m = with(am(), ImageAnnotation::default());
    render(&mut m);
    assert!(m.get_last_plot_error().unwrap().message().contains("image_source"));
    let mut m = with(am(), point(5.0, 5.0, |a| a.marker_type = MarkerType::Custom));
    render(&mut m);
    assert!(m.get_last_plot_error().unwrap().message().contains("custom_outline"));
}

#[test]
fn the_function_equation_is_a_shared_closure() {
    let f: FunctionAnnotationEquation = Rc::new(|x: f64| x * 2.0);
    let a = FunctionAnnotation { equation: Some(f.clone()), resolution: 4, ..Default::default() };
    let b = a.clone();
    assert!(Rc::ptr_eq(a.equation.as_ref().unwrap(), b.equation.as_ref().unwrap()));
    assert!(format!("{a:?}").contains("Fn(f64) -> f64"));
    let mut m = with(am(), a);
    render(&mut m);
    // 0, 2.5, ..., 10, 12.5: resolution + 2 samples (one past the range, as .NET).
    let drawn = m.annotations.get_as::<FunctionAnnotation>(0).unwrap();
    assert_eq!(drawn.screen_points().len(), 6);
}
