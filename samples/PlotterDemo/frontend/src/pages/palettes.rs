//! Catalogue group `palettes`: every palette maker of `PlotterPalettes`, each drawn as a strip of its cells (a
//! one-row heat map of the palette indices, as rectangles) with its colour axis on the right.

use codebrix_plotter::axes::{AxisCommon, AxisPosition, LinearAxis, LinearColorAxis};
use codebrix_plotter::series::{HeatMapCoordinateDefinition, HeatMapRenderMethod, HeatMapSeries};
use codebrix_plotter::utilities::ValueGrid;
use codebrix_plotter::{PlotModel, PlotterPalette, PlotterPalettes};

use super::{as_in_the_catalogue, GalleryPage, PlotEntry};

/// The page.
pub const PAGE: GalleryPage = GalleryPage {
    slug: "palettes",
    title: "Palettes",
    description: "Every palette maker as a strip of its colours: the simple maps, the perceptual maps (Cividis, Inferno, Magma, Plasma, Viridis) and the fixed palettes.",
    plots: &[
        PlotEntry { id: "palette-blackwhitered-16", description: "PlotterPalettes.BlackWhiteRed(16) as a strip of 16 cells, with its colour axis on the right.", build: || strip("BlackWhiteRed(16)", PlotterPalettes::black_white_red(16)) },
        PlotEntry { id: "palette-bluewhitered-16", description: "PlotterPalettes.BlueWhiteRed(16) as a strip of 16 cells, with its colour axis on the right.", build: || strip("BlueWhiteRed(16)", PlotterPalettes::blue_white_red(16)) },
        PlotEntry { id: "palette-cool-16", description: "PlotterPalettes.Cool(16) as a strip of 16 cells, with its colour axis on the right.", build: || strip("Cool(16)", PlotterPalettes::cool(16)) },
        PlotEntry { id: "palette-gray-16", description: "PlotterPalettes.Gray(16) as a strip of 16 cells, with its colour axis on the right.", build: || strip("Gray(16)", PlotterPalettes::gray(16)) },
        PlotEntry { id: "palette-hot-16", description: "PlotterPalettes.Hot(16) as a strip of 16 cells, with its colour axis on the right.", build: || strip("Hot(16)", PlotterPalettes::hot(16)) },
        PlotEntry { id: "palette-hue-16", description: "PlotterPalettes.Hue(16) as a strip of 16 cells, with its colour axis on the right.", build: || strip("Hue(16)", PlotterPalettes::hue(16)) },
        PlotEntry { id: "palette-huedistinct-16", description: "PlotterPalettes.HueDistinct(16) as a strip of 16 cells, with its colour axis on the right.", build: || strip("HueDistinct(16)", PlotterPalettes::hue_distinct(16)) },
        PlotEntry { id: "palette-jet-16", description: "PlotterPalettes.Jet(16) as a strip of 16 cells, with its colour axis on the right.", build: || strip("Jet(16)", PlotterPalettes::jet(16)) },
        PlotEntry { id: "palette-rainbow-16", description: "PlotterPalettes.Rainbow(16) as a strip of 16 cells, with its colour axis on the right.", build: || strip("Rainbow(16)", PlotterPalettes::rainbow(16)) },
        PlotEntry { id: "palette-cividis-16", description: "PlotterPalettes.Cividis(16) as a strip of 16 cells, with its colour axis on the right.", build: || strip("Cividis(16)", PlotterPalettes::cividis(16)) },
        PlotEntry { id: "palette-inferno-16", description: "PlotterPalettes.Inferno(16) as a strip of 16 cells, with its colour axis on the right.", build: || strip("Inferno(16)", PlotterPalettes::inferno(16)) },
        PlotEntry { id: "palette-magma-16", description: "PlotterPalettes.Magma(16) as a strip of 16 cells, with its colour axis on the right.", build: || strip("Magma(16)", PlotterPalettes::magma(16)) },
        PlotEntry { id: "palette-plasma-16", description: "PlotterPalettes.Plasma(16) as a strip of 16 cells, with its colour axis on the right.", build: || strip("Plasma(16)", PlotterPalettes::plasma(16)) },
        PlotEntry { id: "palette-viridis-16", description: "PlotterPalettes.Viridis(16) as a strip of 16 cells, with its colour axis on the right.", build: || strip("Viridis(16)", PlotterPalettes::viridis(16)) },
        PlotEntry { id: "palette-viridis-256", description: "PlotterPalettes.Viridis(256) as a strip of 256 cells, with its colour axis on the right.", build: || strip("Viridis(256)", PlotterPalettes::viridis(256)) },
        PlotEntry { id: "palette-bluewhitered31", description: "PlotterPalettes.BlueWhiteRed31 as a strip of 31 cells, with its colour axis on the right.", build: || strip("BlueWhiteRed31", PlotterPalettes::blue_white_red31()) },
        PlotEntry { id: "palette-hot64", description: "PlotterPalettes.Hot64 as a strip of 64 cells, with its colour axis on the right.", build: || strip("Hot64", PlotterPalettes::hot64()) },
        PlotEntry { id: "palette-hue64", description: "PlotterPalettes.Hue64 as a strip of 64 cells, with its colour axis on the right.", build: || strip("Hue64", PlotterPalettes::hue64()) },
    ],
};

/// The palette strip of the catalogue: x 0..n (the palette index), y 0..1 hidden, the colour axis from -0.5 to
/// n - 0.5, and a heat map of n x 1 cells whose values are the indices (edge coordinates, rectangles).
fn strip(title: &str, palette: PlotterPalette) -> PlotModel {
    let n = palette.colors.len();
    let mut m = PlotModel { title: title.into(), ..Default::default() };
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
    as_in_the_catalogue(m)
}
