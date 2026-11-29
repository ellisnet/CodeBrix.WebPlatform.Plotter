//! `PlotterColors`: the named colours and the two sentinels (C# static class `PlotterColors`).
//! The values are the .NET library's, listed from its public fields by the observation program
//! (`out_colors.txt`).

use super::PlotterColor;

/// The named colours (C# static class `PlotterColors`): the two sentinels
/// [`PlotterColors::UNDEFINED`] and [`PlotterColors::AUTOMATIC`] and 141 named colours, from
/// `ALICE_BLUE` to `YELLOW_GREEN` (C# `AliceBlue` ... `YellowGreen`).
#[derive(Clone, Copy, Debug)]
pub struct PlotterColors;

impl PlotterColors {
    /// The undefined colour, 0x00000000: "no colour" - nothing is drawn with it (C# `Undefined`).
    pub const UNDEFINED: PlotterColor = PlotterColor::from_argb(0x00, 0x00, 0x00, 0x00);
    /// The automatic colour, 0x00000001: "let the model choose" - a series takes the next colour of the model's cycle (C# `Automatic`).
    pub const AUTOMATIC: PlotterColor = PlotterColor::from_argb(0x00, 0x00, 0x00, 0x01);
    /// AliceBlue, #FFF0F8FF.
    pub const ALICE_BLUE: PlotterColor = PlotterColor::from_argb(0xFF, 0xF0, 0xF8, 0xFF);
    /// AntiqueWhite, #FFFAEBD7.
    pub const ANTIQUE_WHITE: PlotterColor = PlotterColor::from_argb(0xFF, 0xFA, 0xEB, 0xD7);
    /// Aqua, #FF00FFFF.
    pub const AQUA: PlotterColor = PlotterColor::from_argb(0xFF, 0x00, 0xFF, 0xFF);
    /// Aquamarine, #FF7FFFD4.
    pub const AQUAMARINE: PlotterColor = PlotterColor::from_argb(0xFF, 0x7F, 0xFF, 0xD4);
    /// Azure, #FFF0FFFF.
    pub const AZURE: PlotterColor = PlotterColor::from_argb(0xFF, 0xF0, 0xFF, 0xFF);
    /// Beige, #FFF5F5DC.
    pub const BEIGE: PlotterColor = PlotterColor::from_argb(0xFF, 0xF5, 0xF5, 0xDC);
    /// Bisque, #FFFFE4C4.
    pub const BISQUE: PlotterColor = PlotterColor::from_argb(0xFF, 0xFF, 0xE4, 0xC4);
    /// Black, #FF000000.
    pub const BLACK: PlotterColor = PlotterColor::from_argb(0xFF, 0x00, 0x00, 0x00);
    /// BlanchedAlmond, #FFFFEBCD.
    pub const BLANCHED_ALMOND: PlotterColor = PlotterColor::from_argb(0xFF, 0xFF, 0xEB, 0xCD);
    /// Blue, #FF0000FF.
    pub const BLUE: PlotterColor = PlotterColor::from_argb(0xFF, 0x00, 0x00, 0xFF);
    /// BlueViolet, #FF8A2BE2.
    pub const BLUE_VIOLET: PlotterColor = PlotterColor::from_argb(0xFF, 0x8A, 0x2B, 0xE2);
    /// Brown, #FFA52A2A.
    pub const BROWN: PlotterColor = PlotterColor::from_argb(0xFF, 0xA5, 0x2A, 0x2A);
    /// BurlyWood, #FFDEB887.
    pub const BURLY_WOOD: PlotterColor = PlotterColor::from_argb(0xFF, 0xDE, 0xB8, 0x87);
    /// CadetBlue, #FF5F9EA0.
    pub const CADET_BLUE: PlotterColor = PlotterColor::from_argb(0xFF, 0x5F, 0x9E, 0xA0);
    /// Chartreuse, #FF7FFF00.
    pub const CHARTREUSE: PlotterColor = PlotterColor::from_argb(0xFF, 0x7F, 0xFF, 0x00);
    /// Chocolate, #FFD2691E.
    pub const CHOCOLATE: PlotterColor = PlotterColor::from_argb(0xFF, 0xD2, 0x69, 0x1E);
    /// Coral, #FFFF7F50.
    pub const CORAL: PlotterColor = PlotterColor::from_argb(0xFF, 0xFF, 0x7F, 0x50);
    /// CornflowerBlue, #FF6495ED.
    pub const CORNFLOWER_BLUE: PlotterColor = PlotterColor::from_argb(0xFF, 0x64, 0x95, 0xED);
    /// Cornsilk, #FFFFF8DC.
    pub const CORNSILK: PlotterColor = PlotterColor::from_argb(0xFF, 0xFF, 0xF8, 0xDC);
    /// Crimson, #FFDC143C.
    pub const CRIMSON: PlotterColor = PlotterColor::from_argb(0xFF, 0xDC, 0x14, 0x3C);
    /// Cyan, #FF00FFFF.
    pub const CYAN: PlotterColor = PlotterColor::from_argb(0xFF, 0x00, 0xFF, 0xFF);
    /// DarkBlue, #FF00008B.
    pub const DARK_BLUE: PlotterColor = PlotterColor::from_argb(0xFF, 0x00, 0x00, 0x8B);
    /// DarkCyan, #FF008B8B.
    pub const DARK_CYAN: PlotterColor = PlotterColor::from_argb(0xFF, 0x00, 0x8B, 0x8B);
    /// DarkGoldenrod, #FFB8860B.
    pub const DARK_GOLDENROD: PlotterColor = PlotterColor::from_argb(0xFF, 0xB8, 0x86, 0x0B);
    /// DarkGray, #FFA9A9A9.
    pub const DARK_GRAY: PlotterColor = PlotterColor::from_argb(0xFF, 0xA9, 0xA9, 0xA9);
    /// DarkGreen, #FF006400.
    pub const DARK_GREEN: PlotterColor = PlotterColor::from_argb(0xFF, 0x00, 0x64, 0x00);
    /// DarkKhaki, #FFBDB76B.
    pub const DARK_KHAKI: PlotterColor = PlotterColor::from_argb(0xFF, 0xBD, 0xB7, 0x6B);
    /// DarkMagenta, #FF8B008B.
    pub const DARK_MAGENTA: PlotterColor = PlotterColor::from_argb(0xFF, 0x8B, 0x00, 0x8B);
    /// DarkOliveGreen, #FF556B2F.
    pub const DARK_OLIVE_GREEN: PlotterColor = PlotterColor::from_argb(0xFF, 0x55, 0x6B, 0x2F);
    /// DarkOrange, #FFFF8C00.
    pub const DARK_ORANGE: PlotterColor = PlotterColor::from_argb(0xFF, 0xFF, 0x8C, 0x00);
    /// DarkOrchid, #FF9932CC.
    pub const DARK_ORCHID: PlotterColor = PlotterColor::from_argb(0xFF, 0x99, 0x32, 0xCC);
    /// DarkRed, #FF8B0000.
    pub const DARK_RED: PlotterColor = PlotterColor::from_argb(0xFF, 0x8B, 0x00, 0x00);
    /// DarkSalmon, #FFE9967A.
    pub const DARK_SALMON: PlotterColor = PlotterColor::from_argb(0xFF, 0xE9, 0x96, 0x7A);
    /// DarkSeaGreen, #FF8FBC8F.
    pub const DARK_SEA_GREEN: PlotterColor = PlotterColor::from_argb(0xFF, 0x8F, 0xBC, 0x8F);
    /// DarkSlateBlue, #FF483D8B.
    pub const DARK_SLATE_BLUE: PlotterColor = PlotterColor::from_argb(0xFF, 0x48, 0x3D, 0x8B);
    /// DarkSlateGray, #FF2F4F4F.
    pub const DARK_SLATE_GRAY: PlotterColor = PlotterColor::from_argb(0xFF, 0x2F, 0x4F, 0x4F);
    /// DarkTurquoise, #FF00CED1.
    pub const DARK_TURQUOISE: PlotterColor = PlotterColor::from_argb(0xFF, 0x00, 0xCE, 0xD1);
    /// DarkViolet, #FF9400D3.
    pub const DARK_VIOLET: PlotterColor = PlotterColor::from_argb(0xFF, 0x94, 0x00, 0xD3);
    /// DeepPink, #FFFF1493.
    pub const DEEP_PINK: PlotterColor = PlotterColor::from_argb(0xFF, 0xFF, 0x14, 0x93);
    /// DeepSkyBlue, #FF00BFFF.
    pub const DEEP_SKY_BLUE: PlotterColor = PlotterColor::from_argb(0xFF, 0x00, 0xBF, 0xFF);
    /// DimGray, #FF696969.
    pub const DIM_GRAY: PlotterColor = PlotterColor::from_argb(0xFF, 0x69, 0x69, 0x69);
    /// DodgerBlue, #FF1E90FF.
    pub const DODGER_BLUE: PlotterColor = PlotterColor::from_argb(0xFF, 0x1E, 0x90, 0xFF);
    /// Firebrick, #FFB22222.
    pub const FIREBRICK: PlotterColor = PlotterColor::from_argb(0xFF, 0xB2, 0x22, 0x22);
    /// FloralWhite, #FFFFFAF0.
    pub const FLORAL_WHITE: PlotterColor = PlotterColor::from_argb(0xFF, 0xFF, 0xFA, 0xF0);
    /// ForestGreen, #FF228B22.
    pub const FOREST_GREEN: PlotterColor = PlotterColor::from_argb(0xFF, 0x22, 0x8B, 0x22);
    /// Fuchsia, #FFFF00FF.
    pub const FUCHSIA: PlotterColor = PlotterColor::from_argb(0xFF, 0xFF, 0x00, 0xFF);
    /// Gainsboro, #FFDCDCDC.
    pub const GAINSBORO: PlotterColor = PlotterColor::from_argb(0xFF, 0xDC, 0xDC, 0xDC);
    /// GhostWhite, #FFF8F8FF.
    pub const GHOST_WHITE: PlotterColor = PlotterColor::from_argb(0xFF, 0xF8, 0xF8, 0xFF);
    /// Gold, #FFFFD700.
    pub const GOLD: PlotterColor = PlotterColor::from_argb(0xFF, 0xFF, 0xD7, 0x00);
    /// Goldenrod, #FFDAA520.
    pub const GOLDENROD: PlotterColor = PlotterColor::from_argb(0xFF, 0xDA, 0xA5, 0x20);
    /// Gray, #FF808080.
    pub const GRAY: PlotterColor = PlotterColor::from_argb(0xFF, 0x80, 0x80, 0x80);
    /// Green, #FF008000.
    pub const GREEN: PlotterColor = PlotterColor::from_argb(0xFF, 0x00, 0x80, 0x00);
    /// GreenYellow, #FFADFF2F.
    pub const GREEN_YELLOW: PlotterColor = PlotterColor::from_argb(0xFF, 0xAD, 0xFF, 0x2F);
    /// Honeydew, #FFF0FFF0.
    pub const HONEYDEW: PlotterColor = PlotterColor::from_argb(0xFF, 0xF0, 0xFF, 0xF0);
    /// HotPink, #FFFF69B4.
    pub const HOT_PINK: PlotterColor = PlotterColor::from_argb(0xFF, 0xFF, 0x69, 0xB4);
    /// IndianRed, #FFCD5C5C.
    pub const INDIAN_RED: PlotterColor = PlotterColor::from_argb(0xFF, 0xCD, 0x5C, 0x5C);
    /// Indigo, #FF4B0082.
    pub const INDIGO: PlotterColor = PlotterColor::from_argb(0xFF, 0x4B, 0x00, 0x82);
    /// Ivory, #FFFFFFF0.
    pub const IVORY: PlotterColor = PlotterColor::from_argb(0xFF, 0xFF, 0xFF, 0xF0);
    /// Khaki, #FFF0E68C.
    pub const KHAKI: PlotterColor = PlotterColor::from_argb(0xFF, 0xF0, 0xE6, 0x8C);
    /// Lavender, #FFE6E6FA.
    pub const LAVENDER: PlotterColor = PlotterColor::from_argb(0xFF, 0xE6, 0xE6, 0xFA);
    /// LavenderBlush, #FFFFF0F5.
    pub const LAVENDER_BLUSH: PlotterColor = PlotterColor::from_argb(0xFF, 0xFF, 0xF0, 0xF5);
    /// LawnGreen, #FF7CFC00.
    pub const LAWN_GREEN: PlotterColor = PlotterColor::from_argb(0xFF, 0x7C, 0xFC, 0x00);
    /// LemonChiffon, #FFFFFACD.
    pub const LEMON_CHIFFON: PlotterColor = PlotterColor::from_argb(0xFF, 0xFF, 0xFA, 0xCD);
    /// LightBlue, #FFADD8E6.
    pub const LIGHT_BLUE: PlotterColor = PlotterColor::from_argb(0xFF, 0xAD, 0xD8, 0xE6);
    /// LightCoral, #FFF08080.
    pub const LIGHT_CORAL: PlotterColor = PlotterColor::from_argb(0xFF, 0xF0, 0x80, 0x80);
    /// LightCyan, #FFE0FFFF.
    pub const LIGHT_CYAN: PlotterColor = PlotterColor::from_argb(0xFF, 0xE0, 0xFF, 0xFF);
    /// LightGoldenrodYellow, #FFFAFAD2.
    pub const LIGHT_GOLDENROD_YELLOW: PlotterColor = PlotterColor::from_argb(0xFF, 0xFA, 0xFA, 0xD2);
    /// LightGray, #FFD3D3D3.
    pub const LIGHT_GRAY: PlotterColor = PlotterColor::from_argb(0xFF, 0xD3, 0xD3, 0xD3);
    /// LightGreen, #FF90EE90.
    pub const LIGHT_GREEN: PlotterColor = PlotterColor::from_argb(0xFF, 0x90, 0xEE, 0x90);
    /// LightPink, #FFFFB6C1.
    pub const LIGHT_PINK: PlotterColor = PlotterColor::from_argb(0xFF, 0xFF, 0xB6, 0xC1);
    /// LightSalmon, #FFFFA07A.
    pub const LIGHT_SALMON: PlotterColor = PlotterColor::from_argb(0xFF, 0xFF, 0xA0, 0x7A);
    /// LightSeaGreen, #FF20B2AA.
    pub const LIGHT_SEA_GREEN: PlotterColor = PlotterColor::from_argb(0xFF, 0x20, 0xB2, 0xAA);
    /// LightSkyBlue, #FF87CEFA.
    pub const LIGHT_SKY_BLUE: PlotterColor = PlotterColor::from_argb(0xFF, 0x87, 0xCE, 0xFA);
    /// LightSlateGray, #FF778899.
    pub const LIGHT_SLATE_GRAY: PlotterColor = PlotterColor::from_argb(0xFF, 0x77, 0x88, 0x99);
    /// LightSteelBlue, #FFB0C4DE.
    pub const LIGHT_STEEL_BLUE: PlotterColor = PlotterColor::from_argb(0xFF, 0xB0, 0xC4, 0xDE);
    /// LightYellow, #FFFFFFE0.
    pub const LIGHT_YELLOW: PlotterColor = PlotterColor::from_argb(0xFF, 0xFF, 0xFF, 0xE0);
    /// Lime, #FF00FF00.
    pub const LIME: PlotterColor = PlotterColor::from_argb(0xFF, 0x00, 0xFF, 0x00);
    /// LimeGreen, #FF32CD32.
    pub const LIME_GREEN: PlotterColor = PlotterColor::from_argb(0xFF, 0x32, 0xCD, 0x32);
    /// Linen, #FFFAF0E6.
    pub const LINEN: PlotterColor = PlotterColor::from_argb(0xFF, 0xFA, 0xF0, 0xE6);
    /// Magenta, #FFFF00FF.
    pub const MAGENTA: PlotterColor = PlotterColor::from_argb(0xFF, 0xFF, 0x00, 0xFF);
    /// Maroon, #FF800000.
    pub const MAROON: PlotterColor = PlotterColor::from_argb(0xFF, 0x80, 0x00, 0x00);
    /// MediumAquamarine, #FF66CDAA.
    pub const MEDIUM_AQUAMARINE: PlotterColor = PlotterColor::from_argb(0xFF, 0x66, 0xCD, 0xAA);
    /// MediumBlue, #FF0000CD.
    pub const MEDIUM_BLUE: PlotterColor = PlotterColor::from_argb(0xFF, 0x00, 0x00, 0xCD);
    /// MediumOrchid, #FFBA55D3.
    pub const MEDIUM_ORCHID: PlotterColor = PlotterColor::from_argb(0xFF, 0xBA, 0x55, 0xD3);
    /// MediumPurple, #FF9370DB.
    pub const MEDIUM_PURPLE: PlotterColor = PlotterColor::from_argb(0xFF, 0x93, 0x70, 0xDB);
    /// MediumSeaGreen, #FF3CB371.
    pub const MEDIUM_SEA_GREEN: PlotterColor = PlotterColor::from_argb(0xFF, 0x3C, 0xB3, 0x71);
    /// MediumSlateBlue, #FF7B68EE.
    pub const MEDIUM_SLATE_BLUE: PlotterColor = PlotterColor::from_argb(0xFF, 0x7B, 0x68, 0xEE);
    /// MediumSpringGreen, #FF00FA9A.
    pub const MEDIUM_SPRING_GREEN: PlotterColor = PlotterColor::from_argb(0xFF, 0x00, 0xFA, 0x9A);
    /// MediumTurquoise, #FF48D1CC.
    pub const MEDIUM_TURQUOISE: PlotterColor = PlotterColor::from_argb(0xFF, 0x48, 0xD1, 0xCC);
    /// MediumVioletRed, #FFC71585.
    pub const MEDIUM_VIOLET_RED: PlotterColor = PlotterColor::from_argb(0xFF, 0xC7, 0x15, 0x85);
    /// MidnightBlue, #FF191970.
    pub const MIDNIGHT_BLUE: PlotterColor = PlotterColor::from_argb(0xFF, 0x19, 0x19, 0x70);
    /// MintCream, #FFF5FFFA.
    pub const MINT_CREAM: PlotterColor = PlotterColor::from_argb(0xFF, 0xF5, 0xFF, 0xFA);
    /// MistyRose, #FFFFE4E1.
    pub const MISTY_ROSE: PlotterColor = PlotterColor::from_argb(0xFF, 0xFF, 0xE4, 0xE1);
    /// Moccasin, #FFFFE4B5.
    pub const MOCCASIN: PlotterColor = PlotterColor::from_argb(0xFF, 0xFF, 0xE4, 0xB5);
    /// NavajoWhite, #FFFFDEAD.
    pub const NAVAJO_WHITE: PlotterColor = PlotterColor::from_argb(0xFF, 0xFF, 0xDE, 0xAD);
    /// Navy, #FF000080.
    pub const NAVY: PlotterColor = PlotterColor::from_argb(0xFF, 0x00, 0x00, 0x80);
    /// OldLace, #FFFDF5E6.
    pub const OLD_LACE: PlotterColor = PlotterColor::from_argb(0xFF, 0xFD, 0xF5, 0xE6);
    /// Olive, #FF808000.
    pub const OLIVE: PlotterColor = PlotterColor::from_argb(0xFF, 0x80, 0x80, 0x00);
    /// OliveDrab, #FF6B8E23.
    pub const OLIVE_DRAB: PlotterColor = PlotterColor::from_argb(0xFF, 0x6B, 0x8E, 0x23);
    /// Orange, #FFFFA500.
    pub const ORANGE: PlotterColor = PlotterColor::from_argb(0xFF, 0xFF, 0xA5, 0x00);
    /// OrangeRed, #FFFF4500.
    pub const ORANGE_RED: PlotterColor = PlotterColor::from_argb(0xFF, 0xFF, 0x45, 0x00);
    /// Orchid, #FFDA70D6.
    pub const ORCHID: PlotterColor = PlotterColor::from_argb(0xFF, 0xDA, 0x70, 0xD6);
    /// PaleGoldenrod, #FFEEE8AA.
    pub const PALE_GOLDENROD: PlotterColor = PlotterColor::from_argb(0xFF, 0xEE, 0xE8, 0xAA);
    /// PaleGreen, #FF98FB98.
    pub const PALE_GREEN: PlotterColor = PlotterColor::from_argb(0xFF, 0x98, 0xFB, 0x98);
    /// PaleTurquoise, #FFAFEEEE.
    pub const PALE_TURQUOISE: PlotterColor = PlotterColor::from_argb(0xFF, 0xAF, 0xEE, 0xEE);
    /// PaleVioletRed, #FFDB7093.
    pub const PALE_VIOLET_RED: PlotterColor = PlotterColor::from_argb(0xFF, 0xDB, 0x70, 0x93);
    /// PapayaWhip, #FFFFEFD5.
    pub const PAPAYA_WHIP: PlotterColor = PlotterColor::from_argb(0xFF, 0xFF, 0xEF, 0xD5);
    /// PeachPuff, #FFFFDAB9.
    pub const PEACH_PUFF: PlotterColor = PlotterColor::from_argb(0xFF, 0xFF, 0xDA, 0xB9);
    /// Peru, #FFCD853F.
    pub const PERU: PlotterColor = PlotterColor::from_argb(0xFF, 0xCD, 0x85, 0x3F);
    /// Pink, #FFFFC0CB.
    pub const PINK: PlotterColor = PlotterColor::from_argb(0xFF, 0xFF, 0xC0, 0xCB);
    /// Plum, #FFDDA0DD.
    pub const PLUM: PlotterColor = PlotterColor::from_argb(0xFF, 0xDD, 0xA0, 0xDD);
    /// PowderBlue, #FFB0E0E6.
    pub const POWDER_BLUE: PlotterColor = PlotterColor::from_argb(0xFF, 0xB0, 0xE0, 0xE6);
    /// Purple, #FF800080.
    pub const PURPLE: PlotterColor = PlotterColor::from_argb(0xFF, 0x80, 0x00, 0x80);
    /// Red, #FFFF0000.
    pub const RED: PlotterColor = PlotterColor::from_argb(0xFF, 0xFF, 0x00, 0x00);
    /// RosyBrown, #FFBC8F8F.
    pub const ROSY_BROWN: PlotterColor = PlotterColor::from_argb(0xFF, 0xBC, 0x8F, 0x8F);
    /// RoyalBlue, #FF4169E1.
    pub const ROYAL_BLUE: PlotterColor = PlotterColor::from_argb(0xFF, 0x41, 0x69, 0xE1);
    /// SaddleBrown, #FF8B4513.
    pub const SADDLE_BROWN: PlotterColor = PlotterColor::from_argb(0xFF, 0x8B, 0x45, 0x13);
    /// Salmon, #FFFA8072.
    pub const SALMON: PlotterColor = PlotterColor::from_argb(0xFF, 0xFA, 0x80, 0x72);
    /// SandyBrown, #FFF4A460.
    pub const SANDY_BROWN: PlotterColor = PlotterColor::from_argb(0xFF, 0xF4, 0xA4, 0x60);
    /// SeaGreen, #FF2E8B57.
    pub const SEA_GREEN: PlotterColor = PlotterColor::from_argb(0xFF, 0x2E, 0x8B, 0x57);
    /// SeaShell, #FFFFF5EE.
    pub const SEA_SHELL: PlotterColor = PlotterColor::from_argb(0xFF, 0xFF, 0xF5, 0xEE);
    /// Sienna, #FFA0522D.
    pub const SIENNA: PlotterColor = PlotterColor::from_argb(0xFF, 0xA0, 0x52, 0x2D);
    /// Silver, #FFC0C0C0.
    pub const SILVER: PlotterColor = PlotterColor::from_argb(0xFF, 0xC0, 0xC0, 0xC0);
    /// SkyBlue, #FF87CEEB.
    pub const SKY_BLUE: PlotterColor = PlotterColor::from_argb(0xFF, 0x87, 0xCE, 0xEB);
    /// SlateBlue, #FF6A5ACD.
    pub const SLATE_BLUE: PlotterColor = PlotterColor::from_argb(0xFF, 0x6A, 0x5A, 0xCD);
    /// SlateGray, #FF708090.
    pub const SLATE_GRAY: PlotterColor = PlotterColor::from_argb(0xFF, 0x70, 0x80, 0x90);
    /// Snow, #FFFFFAFA.
    pub const SNOW: PlotterColor = PlotterColor::from_argb(0xFF, 0xFF, 0xFA, 0xFA);
    /// SpringGreen, #FF00FF7F.
    pub const SPRING_GREEN: PlotterColor = PlotterColor::from_argb(0xFF, 0x00, 0xFF, 0x7F);
    /// SteelBlue, #FF4682B4.
    pub const STEEL_BLUE: PlotterColor = PlotterColor::from_argb(0xFF, 0x46, 0x82, 0xB4);
    /// Tan, #FFD2B48C.
    pub const TAN: PlotterColor = PlotterColor::from_argb(0xFF, 0xD2, 0xB4, 0x8C);
    /// Teal, #FF008080.
    pub const TEAL: PlotterColor = PlotterColor::from_argb(0xFF, 0x00, 0x80, 0x80);
    /// Thistle, #FFD8BFD8.
    pub const THISTLE: PlotterColor = PlotterColor::from_argb(0xFF, 0xD8, 0xBF, 0xD8);
    /// Tomato, #FFFF6347.
    pub const TOMATO: PlotterColor = PlotterColor::from_argb(0xFF, 0xFF, 0x63, 0x47);
    /// Transparent, #00FFFFFF.
    pub const TRANSPARENT: PlotterColor = PlotterColor::from_argb(0x00, 0xFF, 0xFF, 0xFF);
    /// Turquoise, #FF40E0D0.
    pub const TURQUOISE: PlotterColor = PlotterColor::from_argb(0xFF, 0x40, 0xE0, 0xD0);
    /// Violet, #FFEE82EE.
    pub const VIOLET: PlotterColor = PlotterColor::from_argb(0xFF, 0xEE, 0x82, 0xEE);
    /// Wheat, #FFF5DEB3.
    pub const WHEAT: PlotterColor = PlotterColor::from_argb(0xFF, 0xF5, 0xDE, 0xB3);
    /// White, #FFFFFFFF.
    pub const WHITE: PlotterColor = PlotterColor::from_argb(0xFF, 0xFF, 0xFF, 0xFF);
    /// WhiteSmoke, #FFF5F5F5.
    pub const WHITE_SMOKE: PlotterColor = PlotterColor::from_argb(0xFF, 0xF5, 0xF5, 0xF5);
    /// Yellow, #FFFFFF00.
    pub const YELLOW: PlotterColor = PlotterColor::from_argb(0xFF, 0xFF, 0xFF, 0x00);
    /// YellowGreen, #FF9ACD32.
    pub const YELLOW_GREEN: PlotterColor = PlotterColor::from_argb(0xFF, 0x9A, 0xCD, 0x32);

    /// Every named colour with its C# name, in the C# order (the sentinels excluded): what
    /// [`PlotterColor::get_color_name`] searches.
    pub const NAMED: &'static [(&'static str, PlotterColor)] = &[
        ("AliceBlue", PlotterColors::ALICE_BLUE),
        ("AntiqueWhite", PlotterColors::ANTIQUE_WHITE),
        ("Aqua", PlotterColors::AQUA),
        ("Aquamarine", PlotterColors::AQUAMARINE),
        ("Azure", PlotterColors::AZURE),
        ("Beige", PlotterColors::BEIGE),
        ("Bisque", PlotterColors::BISQUE),
        ("Black", PlotterColors::BLACK),
        ("BlanchedAlmond", PlotterColors::BLANCHED_ALMOND),
        ("Blue", PlotterColors::BLUE),
        ("BlueViolet", PlotterColors::BLUE_VIOLET),
        ("Brown", PlotterColors::BROWN),
        ("BurlyWood", PlotterColors::BURLY_WOOD),
        ("CadetBlue", PlotterColors::CADET_BLUE),
        ("Chartreuse", PlotterColors::CHARTREUSE),
        ("Chocolate", PlotterColors::CHOCOLATE),
        ("Coral", PlotterColors::CORAL),
        ("CornflowerBlue", PlotterColors::CORNFLOWER_BLUE),
        ("Cornsilk", PlotterColors::CORNSILK),
        ("Crimson", PlotterColors::CRIMSON),
        ("Cyan", PlotterColors::CYAN),
        ("DarkBlue", PlotterColors::DARK_BLUE),
        ("DarkCyan", PlotterColors::DARK_CYAN),
        ("DarkGoldenrod", PlotterColors::DARK_GOLDENROD),
        ("DarkGray", PlotterColors::DARK_GRAY),
        ("DarkGreen", PlotterColors::DARK_GREEN),
        ("DarkKhaki", PlotterColors::DARK_KHAKI),
        ("DarkMagenta", PlotterColors::DARK_MAGENTA),
        ("DarkOliveGreen", PlotterColors::DARK_OLIVE_GREEN),
        ("DarkOrange", PlotterColors::DARK_ORANGE),
        ("DarkOrchid", PlotterColors::DARK_ORCHID),
        ("DarkRed", PlotterColors::DARK_RED),
        ("DarkSalmon", PlotterColors::DARK_SALMON),
        ("DarkSeaGreen", PlotterColors::DARK_SEA_GREEN),
        ("DarkSlateBlue", PlotterColors::DARK_SLATE_BLUE),
        ("DarkSlateGray", PlotterColors::DARK_SLATE_GRAY),
        ("DarkTurquoise", PlotterColors::DARK_TURQUOISE),
        ("DarkViolet", PlotterColors::DARK_VIOLET),
        ("DeepPink", PlotterColors::DEEP_PINK),
        ("DeepSkyBlue", PlotterColors::DEEP_SKY_BLUE),
        ("DimGray", PlotterColors::DIM_GRAY),
        ("DodgerBlue", PlotterColors::DODGER_BLUE),
        ("Firebrick", PlotterColors::FIREBRICK),
        ("FloralWhite", PlotterColors::FLORAL_WHITE),
        ("ForestGreen", PlotterColors::FOREST_GREEN),
        ("Fuchsia", PlotterColors::FUCHSIA),
        ("Gainsboro", PlotterColors::GAINSBORO),
        ("GhostWhite", PlotterColors::GHOST_WHITE),
        ("Gold", PlotterColors::GOLD),
        ("Goldenrod", PlotterColors::GOLDENROD),
        ("Gray", PlotterColors::GRAY),
        ("Green", PlotterColors::GREEN),
        ("GreenYellow", PlotterColors::GREEN_YELLOW),
        ("Honeydew", PlotterColors::HONEYDEW),
        ("HotPink", PlotterColors::HOT_PINK),
        ("IndianRed", PlotterColors::INDIAN_RED),
        ("Indigo", PlotterColors::INDIGO),
        ("Ivory", PlotterColors::IVORY),
        ("Khaki", PlotterColors::KHAKI),
        ("Lavender", PlotterColors::LAVENDER),
        ("LavenderBlush", PlotterColors::LAVENDER_BLUSH),
        ("LawnGreen", PlotterColors::LAWN_GREEN),
        ("LemonChiffon", PlotterColors::LEMON_CHIFFON),
        ("LightBlue", PlotterColors::LIGHT_BLUE),
        ("LightCoral", PlotterColors::LIGHT_CORAL),
        ("LightCyan", PlotterColors::LIGHT_CYAN),
        ("LightGoldenrodYellow", PlotterColors::LIGHT_GOLDENROD_YELLOW),
        ("LightGray", PlotterColors::LIGHT_GRAY),
        ("LightGreen", PlotterColors::LIGHT_GREEN),
        ("LightPink", PlotterColors::LIGHT_PINK),
        ("LightSalmon", PlotterColors::LIGHT_SALMON),
        ("LightSeaGreen", PlotterColors::LIGHT_SEA_GREEN),
        ("LightSkyBlue", PlotterColors::LIGHT_SKY_BLUE),
        ("LightSlateGray", PlotterColors::LIGHT_SLATE_GRAY),
        ("LightSteelBlue", PlotterColors::LIGHT_STEEL_BLUE),
        ("LightYellow", PlotterColors::LIGHT_YELLOW),
        ("Lime", PlotterColors::LIME),
        ("LimeGreen", PlotterColors::LIME_GREEN),
        ("Linen", PlotterColors::LINEN),
        ("Magenta", PlotterColors::MAGENTA),
        ("Maroon", PlotterColors::MAROON),
        ("MediumAquamarine", PlotterColors::MEDIUM_AQUAMARINE),
        ("MediumBlue", PlotterColors::MEDIUM_BLUE),
        ("MediumOrchid", PlotterColors::MEDIUM_ORCHID),
        ("MediumPurple", PlotterColors::MEDIUM_PURPLE),
        ("MediumSeaGreen", PlotterColors::MEDIUM_SEA_GREEN),
        ("MediumSlateBlue", PlotterColors::MEDIUM_SLATE_BLUE),
        ("MediumSpringGreen", PlotterColors::MEDIUM_SPRING_GREEN),
        ("MediumTurquoise", PlotterColors::MEDIUM_TURQUOISE),
        ("MediumVioletRed", PlotterColors::MEDIUM_VIOLET_RED),
        ("MidnightBlue", PlotterColors::MIDNIGHT_BLUE),
        ("MintCream", PlotterColors::MINT_CREAM),
        ("MistyRose", PlotterColors::MISTY_ROSE),
        ("Moccasin", PlotterColors::MOCCASIN),
        ("NavajoWhite", PlotterColors::NAVAJO_WHITE),
        ("Navy", PlotterColors::NAVY),
        ("OldLace", PlotterColors::OLD_LACE),
        ("Olive", PlotterColors::OLIVE),
        ("OliveDrab", PlotterColors::OLIVE_DRAB),
        ("Orange", PlotterColors::ORANGE),
        ("OrangeRed", PlotterColors::ORANGE_RED),
        ("Orchid", PlotterColors::ORCHID),
        ("PaleGoldenrod", PlotterColors::PALE_GOLDENROD),
        ("PaleGreen", PlotterColors::PALE_GREEN),
        ("PaleTurquoise", PlotterColors::PALE_TURQUOISE),
        ("PaleVioletRed", PlotterColors::PALE_VIOLET_RED),
        ("PapayaWhip", PlotterColors::PAPAYA_WHIP),
        ("PeachPuff", PlotterColors::PEACH_PUFF),
        ("Peru", PlotterColors::PERU),
        ("Pink", PlotterColors::PINK),
        ("Plum", PlotterColors::PLUM),
        ("PowderBlue", PlotterColors::POWDER_BLUE),
        ("Purple", PlotterColors::PURPLE),
        ("Red", PlotterColors::RED),
        ("RosyBrown", PlotterColors::ROSY_BROWN),
        ("RoyalBlue", PlotterColors::ROYAL_BLUE),
        ("SaddleBrown", PlotterColors::SADDLE_BROWN),
        ("Salmon", PlotterColors::SALMON),
        ("SandyBrown", PlotterColors::SANDY_BROWN),
        ("SeaGreen", PlotterColors::SEA_GREEN),
        ("SeaShell", PlotterColors::SEA_SHELL),
        ("Sienna", PlotterColors::SIENNA),
        ("Silver", PlotterColors::SILVER),
        ("SkyBlue", PlotterColors::SKY_BLUE),
        ("SlateBlue", PlotterColors::SLATE_BLUE),
        ("SlateGray", PlotterColors::SLATE_GRAY),
        ("Snow", PlotterColors::SNOW),
        ("SpringGreen", PlotterColors::SPRING_GREEN),
        ("SteelBlue", PlotterColors::STEEL_BLUE),
        ("Tan", PlotterColors::TAN),
        ("Teal", PlotterColors::TEAL),
        ("Thistle", PlotterColors::THISTLE),
        ("Tomato", PlotterColors::TOMATO),
        ("Transparent", PlotterColors::TRANSPARENT),
        ("Turquoise", PlotterColors::TURQUOISE),
        ("Violet", PlotterColors::VIOLET),
        ("Wheat", PlotterColors::WHEAT),
        ("White", PlotterColors::WHITE),
        ("WhiteSmoke", PlotterColors::WHITE_SMOKE),
        ("Yellow", PlotterColors::YELLOW),
        ("YellowGreen", PlotterColors::YELLOW_GREEN),
    ];
}
