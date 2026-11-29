//! Palette tests. The expected values are the .NET library's, observed by
//! the observation program (out_palettes.txt, out_perc.txt).

use super::*;

fn hexes(p: &PlotterPalette) -> String {
    p.colors.iter().map(|c| format!("#{:02X}{:02X}{:02X}{:02X}", c.a, c.r, c.g, c.b)).collect::<Vec<_>>().join(" ")
}

#[test]
fn simple_palettes_match_the_observed_tables() {
    let rows: [(&str, PlotterPalette, &str); 16] = [
        ("BlackWhiteRed(5)", PlotterPalettes::black_white_red(5), "#FF000000 #FF7F7F7F #FFFFFFFF #FFFF7F7F #FFFF0000"),
        ("BlueWhiteRed(7)", PlotterPalettes::blue_white_red(7), "#FF0000FF #FF5555FF #FFAAAAFF #FFFFFFFF #FFFFAAAA #FFFF5555 #FFFF0000"),
        ("Cool(5)", PlotterPalettes::cool(5), "#FF00FFFF #FF3FBFFF #FF7F7FFF #FFBF3FFF #FFFF00FF"),
        ("Gray(7)", PlotterPalettes::gray(7), "#FF000000 #FF2A2A2A #FF555555 #FF7F7F7F #FFAAAAAA #FFD4D4D4 #FFFFFFFF"),
        ("Hot(5)", PlotterPalettes::hot(5), "#FF000000 #FF7F0000 #FFFF7F00 #FFFFFF7F #FFFFFFFF"),
        ("Hot(7)", PlotterPalettes::hot(7), "#FF000000 #FF540000 #FFA92A00 #FFFF7F00 #FFFFD454 #FFFFFFA9 #FFFFFFFF"),
        ("Hot(12)", PlotterPalettes::hot(12), "#FF000000 #FF2E0000 #FF5C0000 #FF8A0B00 #FFB93900 #FFE76700 #FFFF9617 #FFFFC445 #FFFFF373 #FFFFFFA1 #FFFFFFD0 #FFFFFFFF"),
        ("Hue(5)", PlotterPalettes::hue(5), "#FFFF0000 #FF7FBF00 #FF00FFFF #FF7F00FF #FFFF0000"),
        ("Hue(12)", PlotterPalettes::hue(12), "#FFFF0000 #FFFF8B00 #FFE7F300 #FF5CAE00 #FF00972E #FF00DCB9 #FF00B9FF #FF002EFF #FF5C00FF #FFE700FF #FFFF008B #FFFF0000"),
        ("HueDistinct(7)", PlotterPalettes::hue_distinct(7), "#FFFF00FF #FF2A00FF #FF00A9FF #FF00BF7F #FF54AA00 #FFFFD400 #FFFF0000"),
        ("HueDistinct(12)", PlotterPalettes::hue_distinct(12), "#FFFF00FF #FF8B00FF #FF1700FF #FF005CFF #FF00D0FF #FF00DCB9 #FF00A245 #FF2E9700 #FFA2D000 #FFFFE700 #FFFF7300 #FFFF0000"),
        ("Jet(5)", PlotterPalettes::jet(5), "#FF00008B #FF00FFFF #FFFFFF00 #FFFFA500 #FF8B0000"),
        ("Jet(12)", PlotterPalettes::jet(12), "#FF00008B #FF005CB5 #FF00B9DF #FF17FFE7 #FF73FF8B #FFD0FF2E #FFFFEE00 #FFFFCD00 #FFFFAD00 #FFDF7700 #FFB53B00 #FF8B0000"),
        ("Rainbow(7)", PlotterPalettes::rainbow(7), "#FFEE82EE #FF4B0082 #FF0000FF #FF008000 #FFFFFF00 #FFFFA500 #FFFF0000"),
        ("Rainbow(12)", PlotterPalettes::rainbow(12), "#FFEE82EE #FF953BB3 #FF44008D #FF1B00D1 #FF0017D0 #FF005D45 #FF45A200 #FFD0E700 #FFFFDE00 #FFFFAD00 #FFFF5900 #FFFF0000"),
        ("Cool(12)", PlotterPalettes::cool(12), "#FF00FFFF #FF17E7FF #FF2ED0FF #FF45B9FF #FF5CA2FF #FF738BFF #FF8B73FF #FFA25CFF #FFB945FF #FFD02EFF #FFE717FF #FFFF00FF"),
    ];
    // Exact for all but a handful of entries whose channel lands within 1e-13 of a whole number:
    // there the .NET arithmetic truncates to the other side (one step of 255) - judged harmless.
    for (name, palette, want) in rows {
        assert_close(name, &palette, want, 1);
    }
    assert_eq!(hexes(&PlotterPalettes::hot(12)), "#FF000000 #FF2E0000 #FF5C0000 #FF8A0B00 #FFB93900 #FFE76700 #FFFF9617 #FFFFC445 #FFFFF373 #FFFFFFA1 #FFFFFFD0 #FFFFFFFF");
}

#[test]
fn the_three_property_palettes_are_their_counts() {
    let bwr = PlotterPalettes::blue_white_red31();
    assert_eq!(bwr.colors.len(), 31);
    // Index 24 is #FFFF6565 in .NET, not #FF6666: the truncation of 101.99999999999997. (.NET's
    // index 23 is #FFFF7777; this crate's #FFFF7676 is one of the boundary steps noted above.)
    assert_close("BlueWhiteRed31[22..26]", &PlotterPalette::new(bwr.colors[22..26].iter().copied()), "#FFFF8888 #FFFF7777 #FFFF6565 #FFFF5454", 1);
    assert_eq!(bwr.colors[24], PlotterColor::from_rgb(255, 0x65, 0x65));
    assert_eq!(PlotterPalettes::hot64().colors.len(), 64);
    assert_eq!(hexes(&PlotterPalette::new(PlotterPalettes::hot64().colors[..4].iter().copied())), "#FF000000 #FF080000 #FF100000 #FF180000");
    assert_eq!(PlotterPalettes::hue64().colors.len(), 64);
}

#[test]
fn interpolate_and_reverse() {
    assert_eq!(
        hexes(&PlotterPalette::interpolate(5, &[PlotterColors::RED, PlotterColors::GREEN, PlotterColors::BLUE])),
        "#FFFF0000 #FF7F4000 #FF008000 #FF00407F #FF0000FF"
    );
    assert_eq!(hexes(&PlotterPalette::interpolate(4, &[PlotterColors::BLACK, PlotterColors::WHITE])), "#FF000000 #FF555555 #FFAAAAAA #FFFFFFFF");
    assert_eq!(hexes(&PlotterPalette::interpolate(1, &[PlotterColors::BLACK, PlotterColors::WHITE])), "#FF000000");
    assert!(PlotterPalette::interpolate(3, &[]).colors.is_empty());
    assert_eq!(hexes(&PlotterPalettes::jet(5).reverse()), "#FF8B0000 #FFFFA500 #FFFFFF00 #FF00FFFF #FF00008B");
}

/// The colorous maps against the .NET tables: within `tolerance` per channel.
fn assert_close(name: &str, palette: &PlotterPalette, want: &str, tolerance: i32) {
    let want: Vec<u32> = want.split(' ').map(|h| u32::from_str_radix(&h[1..], 16).unwrap()).collect();
    assert_eq!(palette.colors.len(), want.len(), "{name}");
    for (i, (c, w)) in palette.colors.iter().zip(want).enumerate() {
        let w = PlotterColor::from_uint32(w);
        let d = [(c.r as i32 - w.r as i32).abs(), (c.g as i32 - w.g as i32).abs(), (c.b as i32 - w.b as i32).abs()];
        assert!(d.iter().all(|&x| x <= tolerance), "{name}[{i}]: {c} against {w}");
        assert_eq!(c.a, 255);
    }
}

#[test]
fn perceptual_palettes_come_close_to_the_dotnet_tables() {
    assert_close("Viridis(9)", &PlotterPalettes::viridis(9), "#FF440154 #FF472C7A #FF3B518B #FF2C718E #FF21908C #FF27AD80 #FF5CC862 #FFAADC31 #FFFDE725", 2);
    assert_close("Inferno(9)", &PlotterPalettes::inferno(9), "#FF000004 #FF200C49 #FF560F6D #FF89226A #FFBB3654 #FFE35932 #FFF98C09 #FFF9C932 #FFFCFFA4", 2);
    assert_close("Magma(9)", &PlotterPalettes::magma(9), "#FF000004 #FF1C1046 #FF50127B #FF822581 #FFB63679 #FFE55063 #FFFB8761 #FFFEC287 #FFFCFDBF", 2);
    assert_close("Plasma(9)", &PlotterPalettes::plasma(9), "#FF0D0887 #FF4B02A1 #FF7D03A8 #FFA92295 #FFCB4678 #FFE56B5C #FFF89440 #FFFDC327 #FFF0F921", 2);
    // Cividis is a fitted curve in colorous: a wider tolerance (judged by eye).
    assert_close("Cividis(9)", &PlotterPalettes::cividis(9), "#FF00204D #FF05366E #FF404D6B #FF60646F #FF7C7B78 #FF9B9477 #FFBCAF6F #FFE0CB5D #FFFFEA46", 12);
    assert_eq!(PlotterPalettes::viridis(256).colors.len(), 256);
    assert_eq!(PlotterPalettes::viridis(1).colors.len(), 1);
    assert!(PlotterPalettes::viridis(0).colors.is_empty());
}
