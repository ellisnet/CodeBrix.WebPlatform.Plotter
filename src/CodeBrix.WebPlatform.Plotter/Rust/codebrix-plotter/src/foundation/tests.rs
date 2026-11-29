use super::*;

#[test]
fn data_point_undefined_is_not_defined_and_arithmetic_works() {
    assert!(!DataPoint::UNDEFINED.is_defined());
    assert!(!DataPoint::new(1.0, f64::NAN).is_defined());
    assert!(DataPoint::new(1.0, f64::INFINITY).is_defined());
    let p = DataPoint::new(1.0, 2.0) + DataVector::new(3.0, 4.0);
    assert_eq!(p, DataPoint::new(4.0, 6.0));
    assert_eq!(p - DataPoint::new(1.0, 1.0), DataVector::new(3.0, 5.0));
    assert_eq!(DataVector::new(3.0, 4.0).length(), 5.0);
    assert_eq!((DataVector::new(1.0, -2.0) * 2.0), DataVector::new(2.0, -4.0));
}

#[test]
fn screen_point_distances_and_vectors() {
    let a = ScreenPoint::new(1.0, 1.0);
    let b = ScreenPoint::new(4.0, 5.0);
    assert_eq!(a.distance_to(b), 5.0);
    assert_eq!(a.distance_to_squared(b), 25.0);
    assert!(ScreenPoint::UNDEFINED.is_undefined());
    assert!(!a.is_undefined());
    let v = b - a;
    assert_eq!(v, ScreenVector::new(3.0, 4.0));
    assert_eq!(a + v, b);
    let mut n = v;
    n.normalize();
    assert!((n.length() - 1.0).abs() < 1e-15);
    assert_eq!(ScreenVector::default().normalized(), ScreenVector::default());
}

#[test]
fn plotter_rect_constructors_normalise() {
    let r = PlotterRect::create(10.0, 20.0, 4.0, 2.0);
    assert_eq!(r, PlotterRect::new(4.0, 2.0, 6.0, 18.0));
    assert_eq!(PlotterRect::new(0.0, 0.0, -5.0, f64::NAN).width, 0.0);
    assert_eq!(PlotterRect::new(0.0, 0.0, -5.0, f64::NAN).height, 0.0);
    assert_eq!(r.right(), 10.0);
    assert_eq!(r.bottom(), 20.0);
    assert_eq!(r.center(), ScreenPoint::new(7.0, 11.0));
    assert!(r.contains(4.0, 2.0) && r.contains(10.0, 20.0) && !r.contains(10.1, 5.0));
    assert!(PlotterRect::EVERYTHING.contains(-1e300, 1e300));
}

#[test]
fn plotter_rect_inflate_deflate_intersect() {
    let r = PlotterRect::new(0.0, 0.0, 600.0, 400.0);
    let t = PlotterThickness::uniform(8.0);
    let d = r.deflate(t);
    assert_eq!(d, PlotterRect::new(8.0, 8.0, 584.0, 384.0));
    assert_eq!(d.inflate_thickness(t), r);
    assert_eq!(r.inflate(1.0, 2.0), PlotterRect::new(-1.0, -2.0, 602.0, 404.0));
    assert_eq!(r.intersect(PlotterRect::new(500.0, 300.0, 200.0, 200.0)), PlotterRect::new(500.0, 300.0, 100.0, 100.0));
    assert_eq!(r.intersect(PlotterRect::new(700.0, 0.0, 10.0, 10.0)).width, 0.0);
    assert_eq!(r.offset(5.0, 6.0).top_left(), ScreenPoint::new(5.0, 6.0));
}

#[test]
fn thickness_and_size_include_take_the_larger_values() {
    let a = PlotterThickness::new(1.0, 5.0, 2.0, 0.0);
    let b = PlotterThickness::new(3.0, 1.0, 2.0, 4.0);
    assert_eq!(a.include(b), PlotterThickness::new(3.0, 5.0, 2.0, 4.0));
    assert!(PlotterThickness::uniform(2.0).is_uniform());
    assert_eq!(PlotterSize::new(1.0, 5.0).include(PlotterSize::new(3.0, 2.0)), PlotterSize::new(3.0, 5.0));
}

#[test]
fn rotated_bounds_match_the_observed_label_boxes() {
    // Observed in the .NET library (45 degree labels of 14.4 x 14.4): 20.3647 both ways.
    let s = PlotterSize::new(14.4, 14.4).rotated_bounds(45.0);
    assert!((s.width - 20.364675298172564).abs() < 1e-9);
    assert!((s.height - 20.364675298172564).abs() < 1e-9);
    let s = PlotterSize::new(21.6, 14.4).rotated_bounds(90.0);
    assert!((s.width - 14.4).abs() < 1e-9 && (s.height - 21.6).abs() < 1e-9);
}

#[test]
fn data_range_contains_and_intersects() {
    let r = DataRange::new(5.0, 0.0);
    assert_eq!(r.minimum, 0.0);
    assert!(r.contains(5.0) && !r.contains(5.1));
    assert!(r.intersects_with(DataRange::new(4.0, 9.0)));
    assert!(!DataRange::UNDEFINED.is_defined());
}

#[test]
fn enums_keep_the_dotnet_values() {
    assert_eq!(HorizontalAlignment::Left as i32, -1);
    assert_eq!(VerticalAlignment::Bottom as i32, 1);
    assert_eq!(EdgeRenderingMode::PreferGeometricAccuracy as i32, 4);
    assert_eq!(EdgeRenderingMode::Automatic.get_actual(EdgeRenderingMode::PreferSharpness), EdgeRenderingMode::PreferSharpness);
    assert_eq!(EdgeRenderingMode::PreferSpeed.get_actual(EdgeRenderingMode::PreferSharpness), EdgeRenderingMode::PreferSpeed);
    assert_eq!(PlotType::Polar as i32, 2);
    assert_eq!(FontWeights::BOLD, 700.0);
}
