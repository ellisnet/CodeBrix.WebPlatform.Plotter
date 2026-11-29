//! THE GALLERY: one page per feature group of the reference catalogue, each plot named by its catalogue id and built
//! exactly as the catalogue defines it (the same data, titles, colours and axis settings), so that it can be looked at
//! beside the .NET library's picture of the same model (MAINTAINER-README.txt says where a maintainer finds the
//! catalogue and the pictures; neither is part of the repository).
//!
//! ADDING A PAGE = ONE FILE + ONE LINE: write `pages/<group>.rs` with
//! `pub const PAGE: GalleryPage = GalleryPage { slug, title, description, plots: &[PlotEntry { id, description, build }, ..] }`
//! (each `build` makes the catalogue's model with the library's types and ends with [`as_in_the_catalogue`]), then add
//! `mod <group>;` and `&<group>::PAGE,` to [`PAGES`] below (the `mod` line and the registry line sit together). The
//! navigation, the page's route (`/gallery/<slug>`), the reference-picture viewer and the self-test's "every plot
//! renders" check pick it up from the registry.

mod annotations_line;
mod annotations_shapes;
mod annotations_text;
mod axes_category;
mod axes_datetime;
mod axes_linear;
mod axes_log;
mod axes_timespan;
mod axis_extras;
mod colour_axes;
mod legends;
mod palettes;
mod polar_plot_types;
mod rendering_extras;
mod series_area;
mod series_bar;
mod series_bar_family;
mod series_financial;
mod series_grid;
mod series_line;
mod series_line_family;
mod series_pie;
mod series_scatter;
mod series_statistical;
mod showcases;

pub mod animation;
pub mod export;
pub mod interaction;
pub mod live;
pub mod station;
pub mod text_rendering;

use codebrix_plotter::{DataPoint, PlotModel};

/// One plot of the gallery: its catalogue id, the catalogue's one-line description and the function that builds its
/// model.
pub struct PlotEntry {
    /// The catalogue id (`linear-basic`); the plot's element id is `plot-<id>`, its reference picture `<id>.png`.
    pub id: &'static str,
    /// What the model shows (the catalogue's description).
    pub description: &'static str,
    /// Builds the model exactly as the catalogue describes it.
    pub build: fn() -> PlotModel,
}

/// One gallery page: a feature group.
pub struct GalleryPage {
    /// The page's address below /gallery/ (the catalogue's group name, `axes-linear`).
    pub slug: &'static str,
    /// The title in the navigation and on the page.
    pub title: &'static str,
    /// One sentence about the page.
    pub description: &'static str,
    /// The plots, in the catalogue's order.
    pub plots: &'static [PlotEntry],
}

/// Every gallery page, in the navigation's order (the catalogue's order of its groups).
pub static PAGES: &[&GalleryPage] = &[
    &axes_linear::PAGE,
    &axes_log::PAGE,
    &axes_category::PAGE,
    &axes_datetime::PAGE,
    &axes_timespan::PAGE,
    &series_line::PAGE,
    &series_area::PAGE,
    &series_scatter::PAGE,
    &series_bar::PAGE,
    &series_pie::PAGE,
    &legends::PAGE,
    &annotations_text::PAGE,
    &annotations_line::PAGE,
    &series_line_family::PAGE,
    &series_bar_family::PAGE,
    &series_statistical::PAGE,
    &series_grid::PAGE,
    &colour_axes::PAGE,
    &palettes::PAGE,
    &series_financial::PAGE,
    &polar_plot_types::PAGE,
    &annotations_shapes::PAGE,
    &axis_extras::PAGE,
    &showcases::PAGE,
    &rendering_extras::PAGE,
];

/// The page of a slug.
pub fn page(slug: &str) -> Option<&'static GalleryPage> {
    PAGES.iter().copied().find(|p| p.slug == slug)
}

/// The registered plot of a catalogue id.
pub fn entry(id: &str) -> Option<&'static PlotEntry> {
    PAGES.iter().flat_map(|p| p.plots.iter()).find(|e| e.id == id)
}

/// What the catalogue's harness sets on EVERY model before it is drawn: a white background and the default font
/// "Roboto" (the reference pictures are drawn that way).
pub fn as_in_the_catalogue(mut model: PlotModel) -> PlotModel {
    model.background = codebrix_plotter::PlotterColors::WHITE;
    model.default_font = "Roboto".into();
    model
}

/// Data points from (x, y) pairs.
pub fn pts(values: impl IntoIterator<Item = (f64, f64)>) -> Vec<DataPoint> {
    values.into_iter().map(|(x, y)| DataPoint::new(x, y)).collect()
}

/// The catalogue's only pseudo-random source, a 32-bit linear congruential generator:
/// `state = (state * 1664525 + 1013904223) mod 2^32`; `u()` steps the state and returns `state / 2^32` (in [0, 1));
/// `n()` is the sum of twelve successive `u()` minus 6. The seed is the initial state.
pub struct Lcg(pub u32);

impl Lcg {
    /// The next uniform value in [0, 1).
    pub fn u(&mut self) -> f64 {
        self.0 = self.0.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        self.0 as f64 / 4_294_967_296.0
    }

    /// The next roughly normal value (twelve uniform values summed, minus 6).
    pub fn n(&mut self) -> f64 {
        (0..12).map(|_| self.u()).sum::<f64>() - 6.0
    }
}
