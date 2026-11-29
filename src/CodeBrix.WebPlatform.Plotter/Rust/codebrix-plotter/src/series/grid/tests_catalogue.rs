//! Every model of the reference catalogue's groups `series-grid`, `colour-axes` and `palettes`
//! (`CATALOGUE.md`), built with this crate's API exactly as
//! the catalogue defines it, rendered at 800 x 500 without an error. (The pictures are compared
//! by eye with the .NET reference pictures; nothing here is an image oracle.)
//! `catalogue_model(id)` is what the demo can mirror. The palettes' colours are compared with
//! the .NET colours the catalogue lists (the largest channel step per palette is asserted and
//! printed).

use super::tests_palette_data::DOTNET_PALETTES;
use super::*;
use crate::axes::{AxisCommon, AxisPosition, CategoryColorAxis, LinearAxis, LinearColorAxis, LogarithmicColorAxis, RangeColorAxis};
use crate::rendering::{DrawCall, RecordingRenderContext};
use crate::series::{ScatterPoint, ScatterSeries};
use crate::utilities::ValueGrid;
use crate::{DataPoint, DataVector, MarkerType, PlotModel, PlotterColor, PlotterColors, PlotterPalette, PlotterPalettes, PlotterRect};

/// The catalogue's pseudo-random source: a 32-bit linear congruential generator.
struct Lcg(u32);

impl Lcg {
    fn u(&mut self) -> f64 {
        self.0 = self.0.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        self.0 as f64 / 4_294_967_296.0
    }
}

fn model(title: &str) -> PlotModel {
    PlotModel { title: title.into(), background: PlotterColors::WHITE, default_font: "Roboto".into(), ..Default::default() }
}

fn xy(m: &mut PlotModel) {
    m.axes.push(LinearAxis::new(AxisPosition::Bottom));
    m.axes.push(LinearAxis::new(AxisPosition::Left));
}

fn padded(position: AxisPosition) -> LinearAxis {
    LinearAxis { axis: AxisCommon { position, minimum_padding: 0.05, maximum_padding: 0.05, ..Default::default() }, ..Default::default() }
}

fn peaks(x: f64, y: f64) -> f64 {
    3.0 * (1.0 - x).powi(2) * (-x * x - (y + 1.0).powi(2)).exp() - 10.0 * (x / 5.0 - x.powi(3) - y.powi(5)) * (-x * x - y * y).exp() - (-(x + 1.0).powi(2) - y * y).exp() / 3.0
}

fn peaks_grid() -> (ValueGrid, Vec<f64>) {
    let xs: Vec<f64> = (0..61).map(|i| -3.0 + 0.1 * i as f64).collect();
    (ValueGrid::from_fn(61, 61, |i, j| peaks(xs[i], xs[j])), xs)
}

/// The palettes of the group `palettes`, by catalogue id.
pub(crate) fn catalogue_palette(id: &str) -> Option<(&'static str, PlotterPalette)> {
    Some(match id {
        "palette-blackwhitered-16" => ("BlackWhiteRed(16)", PlotterPalettes::black_white_red(16)),
        "palette-bluewhitered-16" => ("BlueWhiteRed(16)", PlotterPalettes::blue_white_red(16)),
        "palette-cool-16" => ("Cool(16)", PlotterPalettes::cool(16)),
        "palette-gray-16" => ("Gray(16)", PlotterPalettes::gray(16)),
        "palette-hot-16" => ("Hot(16)", PlotterPalettes::hot(16)),
        "palette-hue-16" => ("Hue(16)", PlotterPalettes::hue(16)),
        "palette-huedistinct-16" => ("HueDistinct(16)", PlotterPalettes::hue_distinct(16)),
        "palette-jet-16" => ("Jet(16)", PlotterPalettes::jet(16)),
        "palette-rainbow-16" => ("Rainbow(16)", PlotterPalettes::rainbow(16)),
        "palette-cividis-16" => ("Cividis(16)", PlotterPalettes::cividis(16)),
        "palette-inferno-16" => ("Inferno(16)", PlotterPalettes::inferno(16)),
        "palette-magma-16" => ("Magma(16)", PlotterPalettes::magma(16)),
        "palette-plasma-16" => ("Plasma(16)", PlotterPalettes::plasma(16)),
        "palette-viridis-16" => ("Viridis(16)", PlotterPalettes::viridis(16)),
        "palette-viridis-256" => ("Viridis(256)", PlotterPalettes::viridis(256)),
        "palette-bluewhitered31" => ("BlueWhiteRed31", PlotterPalettes::blue_white_red31()),
        "palette-hot64" => ("Hot64", PlotterPalettes::hot64()),
        "palette-hue64" => ("Hue64", PlotterPalettes::hue64()),
        _ => return None,
    })
}

/// The models of the three groups, by catalogue id.
pub(crate) fn catalogue_model(id: &str) -> Option<PlotModel> {
    if let Some((title, palette)) = catalogue_palette(id) {
        let n = palette.colors.len();
        let mut m = model(title);
        m.axes.push(LinearAxis { axis: AxisCommon { position: AxisPosition::Bottom, minimum: 0.0, maximum: n as f64, title: "palette index".into(), ..Default::default() }, ..Default::default() });
        m.axes.push(LinearAxis { axis: AxisCommon { position: AxisPosition::Left, minimum: 0.0, maximum: 1.0, is_axis_visible: false, ..Default::default() }, ..Default::default() });
        let mut c = LinearColorAxis::new(AxisPosition::Right, palette);
        c.minimum = -0.5;
        c.maximum = n as f64 - 0.5;
        m.axes.push(c);
        m.series.push(HeatMapSeries {
            coordinate_definition: HeatMapCoordinateDefinition::Edge,
            interpolate: false,
            render_method: HeatMapRenderMethod::Rectangles,
            ..HeatMapSeries::new(0.0, n as f64, 0.0, 1.0, ValueGrid::from_fn(n, 1, |i, _| i as f64))
        });
        return Some(m);
    }
    let m = match id {
        "heatmap-bitmap" => {
            let mut m = model("Heat map (bitmap, interpolated)");
            xy(&mut m);
            let mut c = LinearColorAxis::new(AxisPosition::Right, PlotterPalettes::jet(200));
            c.high_color = PlotterColors::GRAY;
            c.low_color = PlotterColors::BLACK;
            c.key = "colors".into();
            m.axes.push(c);
            let data = ValueGrid::from_fn(100, 80, |x, y| (x as f64 / 10.0).sin() * (y as f64 / 8.0).cos());
            m.series.push(HeatMapSeries { interpolate: true, coordinate_definition: HeatMapCoordinateDefinition::Center, render_method: HeatMapRenderMethod::Bitmap, color_axis_key: "colors".into(), ..HeatMapSeries::new(0.0, 99.0, 0.0, 79.0, data) });
            m
        }
        "heatmap-rectangles" => {
            let mut m = model("Heat map (rectangles, labels)");
            xy(&mut m);
            m.axes.push(LinearColorAxis::new(AxisPosition::Right, PlotterPalettes::viridis(256)));
            let data = ValueGrid::from_fn(5, 4, |i, j| (i as f64 - 2.0).powi(2) + (j as f64 - 1.5).powi(2));
            m.series.push(HeatMapSeries {
                interpolate: false,
                render_method: HeatMapRenderMethod::Rectangles,
                label_format_string: "0.0".into(),
                label_font_size: 0.3,
                ..HeatMapSeries::new(0.0, 4.0, 0.0, 3.0, data)
            });
            m
        }
        "heatmap-edge" => {
            let mut m = model("Heat map (edge coordinates, not interpolated)");
            xy(&mut m);
            m.axes.push(LinearColorAxis::new(AxisPosition::Right, PlotterPalettes::hot(64)));
            let data = ValueGrid::from_fn(10, 6, |i, j| (i as f64 / 2.0).sin() * (j as f64 / 2.0).cos());
            m.series.push(HeatMapSeries { interpolate: false, coordinate_definition: HeatMapCoordinateDefinition::Edge, ..HeatMapSeries::new(0.0, 10.0, 0.0, 6.0, data) });
            m
        }
        "contour-peaks" => {
            let mut m = model("Contour (default levels)");
            xy(&mut m);
            let (data, xs) = peaks_grid();
            m.series.push(ContourSeries::new(data, xs.clone(), xs));
            m
        }
        "contour-over-heatmap" => {
            let mut m = model("Contour levels over a heat map");
            xy(&mut m);
            let mut c = LinearColorAxis::new(AxisPosition::Right, PlotterPalettes::blue_white_red(64));
            c.minimum = -8.0;
            c.maximum = 8.0;
            m.axes.push(c);
            let (data, xs) = peaks_grid();
            m.series.push(HeatMapSeries { interpolate: true, ..HeatMapSeries::new(-3.0, 3.0, -3.0, 3.0, data.clone()) });
            m.series.push(ContourSeries {
                contour_levels: vec![-6.0, -4.0, -2.0, 0.0, 2.0, 4.0, 6.0, 8.0],
                contour_colors: vec![PlotterColors::NAVY, PlotterColors::BLUE, PlotterColors::STEEL_BLUE, PlotterColors::BLACK, PlotterColors::DARK_ORANGE, PlotterColors::ORANGE_RED, PlotterColors::RED, PlotterColors::DARK_RED],
                stroke_thickness: 1.5,
                label_format_string: "0".into(),
                label_background: PlotterColor::from_argb(200, 255, 255, 255),
                ..ContourSeries::new(data, xs.clone(), xs)
            });
            m
        }
        "rectangle-series" => {
            let mut m = model("Rectangle series");
            xy(&mut m);
            m.axes.push(LinearColorAxis::new(AxisPosition::Right, PlotterPalettes::plasma(256)));
            let mut items = Vec::new();
            for i in 0..6 {
                for j in 0..5 {
                    let (x, y) = (i as f64, j as f64);
                    items.push(RectangleItem::new(x, x + 0.9, y, y + 0.9, (x / 2.0).sin() + (y / 2.0).cos()));
                }
            }
            m.series.push(RectangleSeries::from_items(items));
            m
        }
        "vector-series" => {
            let mut m = model("Vector series");
            m.axes.push(padded(AxisPosition::Bottom));
            m.axes.push(padded(AxisPosition::Left));
            let mut c = LinearColorAxis::new(AxisPosition::Right, PlotterPalettes::viridis(256));
            c.title = "|v|".into();
            m.axes.push(c);
            let mut items = Vec::new();
            for i in 0..9 {
                for j in 0..9 {
                    let (x, y) = (i as f64 - 4.0, j as f64 - 4.0);
                    items.push(VectorItem::new(DataPoint::new(x, y), DataVector::new(-0.15 * y, 0.15 * x), (x * x + y * y).sqrt()));
                }
            }
            m.series.push(VectorSeries::from_items(items));
            m
        }
        "coloraxis-linear-top" | "coloraxis-renderasimage" => {
            let top = id == "coloraxis-linear-top";
            let mut m = model(if top { "Linear colour axis on top, high and low colours" } else { "Colour axis rendered as an image" });
            xy(&mut m);
            let c = if top {
                let mut c = LinearColorAxis::new(AxisPosition::Top, PlotterPalettes::viridis(256));
                c.minimum = -1.0;
                c.maximum = 1.0;
                c.high_color = PlotterColors::MAGENTA;
                c.low_color = PlotterColors::BLACK;
                c
            } else {
                let mut c = LinearColorAxis::new(AxisPosition::Right, PlotterPalettes::jet(12));
                c.render_as_image = true;
                c
            };
            m.axes.push(c);
            let data = ValueGrid::from_fn(60, 40, |x, y| 1.2 * (x as f64 / 8.0).sin() * (y as f64 / 6.0).cos());
            m.series.push(HeatMapSeries { interpolate: true, ..HeatMapSeries::new(0.0, 59.0, 0.0, 39.0, data) });
            m
        }
        "coloraxis-logarithmic" => {
            let mut m = model("Logarithmic colour axis");
            xy(&mut m);
            m.axes.push(LogarithmicColorAxis::new(AxisPosition::Right, PlotterPalettes::inferno(256)));
            let data = ValueGrid::from_fn(50, 40, |i, j| 10f64.powf(4.0 * i as f64 / 49.0) * (1.0 + j as f64 / 39.0));
            m.series.push(HeatMapSeries { interpolate: true, ..HeatMapSeries::new(0.0, 49.0, 0.0, 39.0, data) });
            m
        }
        "coloraxis-category" => {
            let mut m = model("Category colour axis");
            xy(&mut m);
            m.axes.push(CategoryColorAxis::new(AxisPosition::Right, ["Water", "Sand", "Grass", "Rock"], PlotterPalette::new([PlotterColors::STEEL_BLUE, PlotterColors::KHAKI, PlotterColors::FOREST_GREEN, PlotterColors::GRAY])));
            let data = ValueGrid::from_fn(40, 30, |i, j| (4.0 * ((i as f64 / 5.0).sin() * (j as f64 / 4.0).cos() + 1.0) / 2.0).floor().min(3.0));
            m.series.push(HeatMapSeries { interpolate: false, render_method: HeatMapRenderMethod::Rectangles, ..HeatMapSeries::new(0.0, 39.0, 0.0, 29.0, data) });
            m
        }
        "coloraxis-range" => {
            let mut m = model("Range colour axis");
            xy(&mut m);
            let mut r = RangeColorAxis::new(AxisPosition::Right);
            r.key = "r".into();
            r.low_color = PlotterColors::BLACK;
            r.high_color = PlotterColors::MAGENTA;
            r.add_range(-5.0, 0.0, PlotterColors::BLUE);
            r.add_range(0.0, 5.0, PlotterColors::GREEN);
            r.add_range(5.0, 10.0, PlotterColors::RED);
            m.axes.push(r);
            let mut rng = Lcg(71);
            let mut s = ScatterSeries { marker_type: MarkerType::Circle, marker_size: 5.0, color_axis_key: "r".into(), ..Default::default() };
            for _ in 0..150 {
                let x = 10.0 * rng.u();
                let y = 10.0 * rng.u();
                s.points.push(ScatterPoint::new(x, y).with_value(x + y - 7.0));
            }
            m.series.push(s);
            m
        }
        _ => return None,
    };
    Some(m)
}

const GRID_IDS: [&str; 7] = ["heatmap-bitmap", "heatmap-rectangles", "heatmap-edge", "contour-peaks", "contour-over-heatmap", "rectangle-series", "vector-series"];
const COLOUR_AXIS_IDS: [&str; 5] = ["coloraxis-linear-top", "coloraxis-logarithmic", "coloraxis-category", "coloraxis-range", "coloraxis-renderasimage"];

fn render(id: &str) -> (PlotModel, RecordingRenderContext) {
    let mut m = catalogue_model(id).unwrap_or_else(|| panic!("no model {id}"));
    m.update(true);
    let mut rc = RecordingRenderContext::new();
    m.render(&mut rc, PlotterRect::new(0.0, 0.0, 800.0, 500.0));
    assert!(m.get_last_plot_error().is_none(), "{id}: {:?}", m.get_last_plot_error());
    (m, rc)
}

#[test]
fn every_catalogue_model_of_the_grid_colour_axis_and_palette_groups_renders_without_an_error() {
    let palette_ids: Vec<&str> = DOTNET_PALETTES.iter().map(|(id, _)| *id).collect();
    for id in GRID_IDS.iter().chain(COLOUR_AXIS_IDS.iter()).chain(palette_ids.iter()) {
        let (_, rc) = render(id);
        let drawn = rc.calls.iter().filter(|c| matches!(c, DrawCall::Line { .. } | DrawCall::Polygon { .. } | DrawCall::Ellipses { .. } | DrawCall::Rectangle { .. } | DrawCall::Image { .. })).count();
        assert!(drawn > 0, "{id} drew nothing");
    }
}

#[test]
fn the_catalogue_heat_map_has_the_observed_ranges() {
    // OBSERVED.md, heatmap-bitmap.
    let (m, rc) = render("heatmap-bitmap");
    let (x, y, c) = (m.axes[0].common(), m.axes[1].common(), m.axes[2].common());
    assert_eq!((x.data_minimum(), x.data_maximum(), y.data_minimum(), y.data_maximum()), (-0.5, 99.5, -0.5, 79.5));
    assert!((x.actual_minimum() - -1.5).abs() < 1e-12 && (x.actual_maximum() - 100.5).abs() < 1e-12);
    assert!((c.data_minimum() - -0.9999232575641008).abs() < 1e-12 && (c.data_maximum() - 0.9997856132097611).abs() < 1e-12);
    assert!((c.actual_minimum() - -1.0199203462718394).abs() < 1e-12 && (c.actual_maximum() - 1.0197827019174996).abs() < 1e-12);
    let image = rc.calls.iter().find_map(|c| match c {
        DrawCall::Image { image_size, interpolate, .. } => Some((*image_size, *interpolate)),
        _ => None,
    });
    assert_eq!(image, Some(((100, 80), true)));
}

#[test]
fn the_catalogue_contours_have_the_observed_levels_and_one_label_per_line() {
    let (m, rc) = render("contour-peaks");
    let s = m.series.get_as::<ContourSeries>(0).unwrap();
    // Observed (the labels of the .NET picture): integer levels over the peaks' range -6.55 .. 8.1.
    assert_eq!(s.actual_contour_levels(), (-6..=8).map(f64::from).collect::<Vec<_>>().as_slice());
    let lines = rc.calls.iter().filter(|c| matches!(c, DrawCall::Line { stroke, .. } if *stroke == s.actual_color())).count();
    assert_eq!(lines, s.contours().len());
    let backgrounds = rc.calls.iter().filter(|c| matches!(c, DrawCall::Polygon { fill, .. } if *fill == s.label_background)).count();
    assert_eq!(backgrounds, lines, "one label (with its background) per line");
    let (m, rc) = render("contour-over-heatmap");
    let s = m.series.get_as::<ContourSeries>(1).unwrap();
    for (k, color) in s.contour_colors.iter().enumerate() {
        let level_lines = s.contours().iter().filter(|l| l.level_index == k).count();
        let drawn = rc.calls.iter().filter(|c| matches!(c, DrawCall::Line { stroke, thickness, .. } if stroke == color && *thickness == 1.5)).count();
        assert_eq!(drawn, level_lines, "level {k}");
    }
    assert!(rc.calls.iter().any(|c| matches!(c, DrawCall::Polygon { fill, .. } if *fill == PlotterColor::from_argb(200, 255, 255, 255))));
}

#[test]
fn the_catalogue_palettes_come_close_to_the_dotnet_colours() {
    // The largest channel step against the .NET colours: exact or one step for the simple maps
    // (truncation at exact boundaries), within 2 for Viridis / Inferno / Magma / Plasma
    // (colorous' tables), within 12 for Cividis (a fitted curve in colorous).
    let mut report = Vec::new();
    for (id, dotnet) in DOTNET_PALETTES {
        let (_, p) = catalogue_palette(id).unwrap();
        assert_eq!(p.colors.len(), dotnet.len(), "{id}");
        let step = p.colors.iter().zip(dotnet.iter()).map(|(c, &w)| {
            let w = PlotterColor::from_uint32(0xFF00_0000 | w);
            [(c.r as i32 - w.r as i32).abs(), (c.g as i32 - w.g as i32).abs(), (c.b as i32 - w.b as i32).abs()].into_iter().max().unwrap_or(0)
        }).max().unwrap_or(0);
        let allowed = if id.contains("cividis") {
            12
        } else if ["viridis", "inferno", "magma", "plasma"].iter().any(|n| id.contains(n)) {
            2
        } else {
            1
        };
        assert!(step <= allowed, "{id}: largest step {step} > {allowed}");
        report.push(format!("{id}={step}"));
    }
    println!("largest channel step per palette: {}", report.join(" "));
}

#[test]
fn the_catalogue_range_axis_colours_the_scatter_points_by_range() {
    let (m, rc) = render("coloraxis-range");
    let s = m.series.get_as::<ScatterSeries>(0).unwrap();
    let fills: Vec<PlotterColor> = rc.calls.iter().filter_map(|c| match c {
        DrawCall::Ellipses { fill, .. } => Some(*fill),
        _ => None,
    }).collect();
    // Values x + y - 7 over 0..20: blue, green, red bands and the high colour above 10, the low below -5.
    for f in &fills {
        assert!([PlotterColors::BLUE, PlotterColors::GREEN, PlotterColors::RED, PlotterColors::MAGENTA, PlotterColors::BLACK].contains(f), "{f}");
    }
    assert!(fills.contains(&PlotterColors::MAGENTA) && fills.contains(&PlotterColors::BLACK));
    assert_eq!(s.points.len(), 150);
}
