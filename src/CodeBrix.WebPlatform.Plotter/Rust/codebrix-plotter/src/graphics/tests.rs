//! Colour and pen tests. The expected values are the .NET library's, observed by
//! the observation program (out_colors.txt, out_defaults.txt).

use super::*;

fn hex(c: PlotterColor) -> String {
    format!("#{:02X}{:02X}{:02X}{:02X}", c.a, c.r, c.g, c.b)
}

#[test]
fn sentinels_and_named_colours_have_the_dotnet_values() {
    assert_eq!(PlotterColors::UNDEFINED.to_uint(), 0x0000_0000);
    assert_eq!(PlotterColors::AUTOMATIC.to_uint(), 0x0000_0001);
    assert_eq!(PlotterColors::NAMED.len(), 141);
    assert_eq!(hex(PlotterColors::ALICE_BLUE), "#FFF0F8FF");
    assert_eq!(hex(PlotterColors::TRANSPARENT), "#00FFFFFF");
    assert_eq!(hex(PlotterColors::GREEN), "#FF008000");
    assert_eq!(hex(PlotterColors::STEEL_BLUE), "#FF4682B4");
    assert_eq!(hex(PlotterColors::YELLOW_GREEN), "#FF9ACD32");
    assert_eq!(PlotterColor::default(), PlotterColors::UNDEFINED);
}

#[test]
fn display_byte_string_uint_and_names() {
    let c = PlotterColor::from_rgb(200, 100, 50);
    assert_eq!(c.to_string(), "#ffc86432");
    assert_eq!(c.to_byte_string(), "255,200,100,50");
    assert_eq!(c.to_uint(), 0xFFC8_6432);
    assert_eq!(PlotterColors::RED.get_color_name(), Some("Red"));
    assert_eq!(c.get_color_name(), None);
    assert_eq!(PlotterColors::UNDEFINED.to_string(), "#00000000");
    assert_eq!(PlotterColor::from_uint32(0x8011_2233), PlotterColor::from_argb(0x80, 0x11, 0x22, 0x33));
    assert_eq!(PlotterColor::from_a_color(128, PlotterColors::RED), PlotterColor::from_argb(128, 255, 0, 0));
}

#[test]
fn parse_reads_the_dotnet_forms() {
    let p = |s: &str| hex(PlotterColor::parse(s).unwrap());
    assert_eq!(p("#FF0000"), "#FFFF0000");
    assert_eq!(p("#80FF0000"), "#80FF0000");
    assert_eq!(p("#F00"), "#FFFF0000");
    assert_eq!(p("#8F00"), "#FF008F00");
    assert_eq!(p("#12345"), "#FF012345");
    assert_eq!(p("255,0,0"), "#FFFF0000");
    assert_eq!(p("128,255,0,0"), "#80FF0000");
    assert_eq!(p("  #ff00ff "), "#FFFF00FF");
    assert_eq!(p("none"), "#00000000");
    assert_eq!(p("#ABCDEF"), "#FFABCDEF");
    // An addition to C#: colour names.
    assert_eq!(p("steelblue"), "#FF4682B4");
    for bad in ["zzz", "0x00FF00", "#1234567", "#GG0000", "1,2", "1,2,300"] {
        let e = PlotterColor::parse(bad).unwrap_err();
        assert!(e.message().contains("is not a colour"), "{bad}: {e}");
    }
}

#[test]
fn from_hsv_matches_the_observed_table() {
    let cases = [
        ((0.0, 1.0, 1.0), "#FFFF0000"),
        ((1.0 / 6.0, 1.0, 1.0), "#FFFFFF00"),
        ((0.5, 0.5, 0.5), "#FF3F7F7F"),
        ((2.0 / 3.0, 1.0, 0.75), "#FF0000BF"),
        ((0.99, 0.3, 0.9), "#FFE5A0A4"),
        ((1.0, 1.0, 1.0), "#FFFF0000"),
        ((0.25, 0.0, 0.4), "#FF666666"),
        ((0.1, 0.8, 0.0), "#FF000000"),
        ((0.3333, 0.6, 0.6), "#FF3D993D"),
        ((0.75, 0.25, 1.0), "#FFDFBFFF"),
    ];
    for ((h, s, v), want) in cases {
        assert_eq!(hex(PlotterColor::from_hsv(h, s, v)), want, "hsv {h} {s} {v}");
    }
    assert_eq!(PlotterColor::from_hsv_array([0.0, 1.0, 1.0]), PlotterColors::RED);
}

#[test]
fn hsv_helpers_match_the_observed_table() {
    let steel = PlotterColors::STEEL_BLUE;
    let hsv = steel.to_hsv();
    assert!((hsv[0] - 0.5757575757575758).abs() < 1e-12);
    assert!((hsv[1] - 0.6111111111111112).abs() < 1e-12);
    assert!((hsv[2] - 0.7058823529411765).abs() < 1e-12);
    // (colour, complementary, intensity 0.5, intensity 1.5, saturation 0.5, opacity 0.5)
    let rows = [
        (PlotterColors::RED, "#FF00FFFF", "#FF7F0000", "#FFFF0000", "#FFFF7F7F", "#7FFF0000"),
        (steel, "#FFB47845", "#FF22405A", "#FF63B8FF", "#FF7D9BB4", "#7F4682B4"),
        (PlotterColors::GRAY, "#FF808080", "#FF404040", "#FFC0C0C0", "#FF808080", "#7F808080"),
        (PlotterColors::BLACK, "#FF000000", "#FF000000", "#FF000000", "#FF000000", "#7F000000"),
        (PlotterColors::WHITE, "#FFFFFFFF", "#FF7F7F7F", "#FFFFFFFF", "#FFFFFFFF", "#7FFFFFFF"),
        (PlotterColor::from_rgb(200, 100, 50), "#FF3295C8", "#FF643219", "#FFFF7F3F", "#FFC8967D", "#7FC86432"),
        (PlotterColor::from_rgb(10, 200, 120), "#FFC80A59", "#FF05643C", "#FF0CFF99", "#FF69C8A0", "#7F0AC878"),
    ];
    for (c, comp, i05, i15, s05, o05) in rows {
        assert_eq!(hex(c.complementary()), comp, "complementary of {}", hex(c));
        assert_eq!(hex(c.change_intensity(0.5)), i05, "intensity 0.5 of {}", hex(c));
        assert_eq!(hex(c.change_intensity(1.5)), i15, "intensity 1.5 of {}", hex(c));
        assert_eq!(hex(c.change_saturation(0.5)), s05, "saturation 0.5 of {}", hex(c));
        assert_eq!(hex(c.change_opacity(0.5)), o05, "opacity 0.5 of {}", hex(c));
    }
}

#[test]
fn interpolate_truncates_and_saturates() {
    let (red, blue) = (PlotterColors::RED, PlotterColors::BLUE);
    assert_eq!(hex(PlotterColor::interpolate(red, blue, 0.5)), "#FF7F007F");
    assert_eq!(hex(PlotterColor::interpolate(red, blue, 0.25)), "#FFBF003F");
    assert_eq!(hex(PlotterColor::interpolate(PlotterColor::from_argb(0, 0, 0, 0), PlotterColor::from_argb(255, 255, 255, 255), 0.3)), "#4C4C4C4C");
    assert_eq!(hex(PlotterColor::interpolate(PlotterColor::from_rgb(10, 20, 30), PlotterColor::from_rgb(11, 21, 31), 0.7)), "#FF0A141E");
    // C# wraps these round (#FFFE0001, #FF0100FE); Rust saturates.
    assert_eq!(hex(PlotterColor::interpolate(red, blue, -1.0)), "#FFFF0000");
    assert_eq!(hex(PlotterColor::interpolate(red, blue, 2.0)), "#FF0000FF");
}

#[test]
fn differences_match_the_observed_values() {
    assert_eq!(PlotterColor::color_difference(PlotterColors::RED, PlotterColors::BLUE), std::f64::consts::SQRT_2);
    assert_eq!(PlotterColor::color_difference(PlotterColors::RED, PlotterColors::RED), 0.0);
    assert_eq!(PlotterColor::color_difference(PlotterColors::BLACK, PlotterColors::WHITE), 1.7320508075688772);
    assert!((PlotterColor::color_difference(PlotterColor::from_argb(10, 20, 30, 40), PlotterColor::from_argb(50, 60, 70, 80)) - 0.3137254901960784).abs() < 1e-15);
    assert!((PlotterColor::hue_difference(PlotterColors::RED, PlotterColors::BLUE) - 0.33333333333333337).abs() < 1e-15);
    assert!((PlotterColor::hue_difference(PlotterColors::RED, PlotterColors::YELLOW) - 0.16666666666666666).abs() < 1e-15);
    assert!((PlotterColor::hue_difference(PlotterColors::RED, PlotterColors::MAGENTA) - 0.16666666666666663).abs() < 1e-15);
}

#[test]
fn visibility_tests_and_actual_colour() {
    let rows = [
        (PlotterColors::UNDEFINED, true, false, true, "#00000000"),
        (PlotterColors::AUTOMATIC, false, true, true, "#FF0000FF"),
        (PlotterColors::TRANSPARENT, false, false, true, "#00FFFFFF"),
        (PlotterColors::RED, false, false, false, "#FFFF0000"),
        (PlotterColor::from_argb(0, 10, 10, 10), false, false, true, "#000A0A0A"),
    ];
    for (c, undefined, automatic, invisible, actual) in rows {
        assert_eq!(c.is_undefined(), undefined);
        assert_eq!(c.is_automatic(), automatic);
        assert_eq!(c.is_invisible(), invisible);
        assert_eq!(c.is_visible(), !invisible);
        assert_eq!(hex(c.get_actual_color(PlotterColors::BLUE)), actual);
    }
}

#[test]
fn dash_arrays_are_the_dotnet_ones() {
    assert_eq!(LineStyle::Solid.dash_array(), None);
    assert_eq!(LineStyle::None.dash_array(), None);
    assert_eq!(LineStyle::Automatic.dash_array(), None);
    assert_eq!(LineStyle::Dash.dash_array(), Some(&[4.0, 1.0][..]));
    assert_eq!(LineStyle::Dot.dash_array(), Some(&[1.0, 1.0][..]));
    assert_eq!(LineStyle::DashDot.dash_array(), Some(&[4.0, 1.0, 1.0, 1.0][..]));
    assert_eq!(LineStyle::DashDashDot.dash_array(), Some(&[4.0, 1.0, 4.0, 1.0, 1.0, 1.0][..]));
    assert_eq!(LineStyle::DashDotDot.dash_array(), Some(&[4.0, 1.0, 1.0, 1.0, 1.0, 1.0][..]));
    assert_eq!(LineStyle::DashDashDotDot.dash_array(), Some(&[4.0, 1.0, 4.0, 1.0, 1.0, 1.0, 1.0, 1.0][..]));
    assert_eq!(LineStyle::LongDash.dash_array(), Some(&[10.0, 1.0][..]));
    assert_eq!(LineStyle::LongDashDot.dash_array(), Some(&[10.0, 1.0, 1.0, 1.0][..]));
    assert_eq!(LineStyle::LongDashDotDot.dash_array(), Some(&[10.0, 1.0, 1.0, 1.0, 1.0, 1.0][..]));
    assert_eq!(LineStyle::Automatic as i32, 11);
    assert_eq!(MarkerType::Custom as i32, 8);
    assert_eq!(LineJoin::Bevel as i32, 2);
}

#[test]
fn pens_create_and_dash_arrays() {
    let pen = PlotterPen::new(PlotterColors::RED, 2.0, LineStyle::Dash, LineJoin::Miter);
    assert_eq!(pen.actual_dash_array(), Some(&[4.0, 1.0][..]));
    let pen = PlotterPen { dash_array: Some(vec![1.0, 2.0, 3.0]), ..pen };
    assert_eq!(pen.actual_dash_array(), Some(&[1.0, 2.0, 3.0][..]));
    assert!(PlotterPen::create(PlotterColors::UNDEFINED, 1.0, LineStyle::Solid, LineJoin::Miter).is_none());
    assert!(PlotterPen::create(PlotterColors::RED, 0.0, LineStyle::Solid, LineJoin::Miter).is_none());
    assert!(PlotterPen::create(PlotterColors::RED, 1.0, LineStyle::None, LineJoin::Miter).is_none());
    assert!(PlotterPen::create(PlotterColors::TRANSPARENT, 1.0, LineStyle::Solid, LineJoin::Miter).is_none());
    assert!(PlotterPen::create(PlotterColors::RED, 1.0, LineStyle::Solid, LineJoin::Miter).is_some());
    let d = PlotterPen::default();
    assert_eq!((d.thickness, d.line_style, d.line_join), (1.0, LineStyle::Solid, LineJoin::Miter));
}

#[test]
fn images_check_their_byte_count() {
    let img = PlotterImage::from_rgba(2, 1, vec![0; 8]).unwrap();
    assert_eq!((img.width(), img.height(), img.pixels().len()), (2, 1, 8));
    assert!(img.shares_pixels_with(&img.clone()));
    assert!(PlotterImage::from_rgba(2, 2, vec![0; 8]).unwrap_err().message().contains("16 RGBA bytes"));
}
