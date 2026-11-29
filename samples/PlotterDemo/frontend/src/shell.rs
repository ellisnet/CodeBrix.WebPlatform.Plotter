//! The start page and the gallery page (one component for every registered page).

use codebrix_plotter::browser::PlotCanvas;
use codebrix_plotter::SharedPlotModel;
use dioxus::prelude::*;

use crate::fonts::{use_fonts, FontsPending};
use crate::pages::{page, PlotEntry, PAGES};
use crate::reference::{self, ReferenceChooser};
use crate::routes::Route;

/// The start page: what the sample is, and the gallery's pages.
#[component]
pub fn Home() -> Element {
    rsx! {
        h1 { id: "page-title", class: "text-2xl font-semibold", "PlotterDemo" }
        p { class: "mt-2 max-w-3xl text-slate-600",
            "Plots drawn through WebGPU by the CodeBrix.WebPlatform plotter. Each gallery page shows one feature group; every plot carries its catalogue id, so it can be looked at beside the reference picture of the same model (choose the pictures' folder on a gallery page)."
        }
        p { class: "mt-2 max-w-3xl text-slate-600",
            "The "
            Link { to: Route::StationPage {}, class: "text-indigo-700", "station page" }
            " plots data from the backend: a batch of readings fetched with a request, then readings streamed over SignalR - the application's own types, put into a plot model by the frontend."
        }
        p { class: "mt-2 max-w-3xl text-slate-600",
            "The "
            Link { to: Route::CustomElementsPage {}, class: "text-indigo-700", "custom-elements page" }
            " shows a series, an axis and an annotation written in this application against the plotter's public traits, working with pan, zoom, the tracker and the hit test."
        }
        ul { class: "mt-4 list-disc pl-6",
            for p in PAGES.iter() {
                li { Link { to: Route::Gallery { slug: GallerySlug(p.slug.to_string()) }, class: "text-indigo-700", "{p.title}" } " - {p.description}" }
            }
        }
    }
}

/// The address segment of a gallery page (its slug). Read from the address, it must be a registered page's.
#[derive(Clone, Debug, PartialEq)]
pub struct GallerySlug(pub String);

impl std::str::FromStr for GallerySlug {
    type Err = String;

    fn from_str(s: &str) -> Result<GallerySlug, String> {
        match page(s) {
            Some(_) => Ok(GallerySlug(s.to_string())),
            None => Err(format!("There is no gallery page \"{s}\".")),
        }
    }
}

impl std::fmt::Display for GallerySlug {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

/// A gallery page: the reference-picture chooser, then every plot of the registered page, each in a canvas of its own
/// at the catalogue's size (800 x 500), with its id and description.
#[component]
pub fn Gallery(slug: GallerySlug) -> Element {
    let slug = slug.0;
    let Some(found) = page(&slug) else {
        return rsx! { p { id: "page-missing", "There is no gallery page \"{slug}\"." } };
    };
    let Some(fonts) = use_fonts() else { return rsx! { FontsPending {} } };
    rsx! {
        h1 { id: "page-title", class: "text-2xl font-semibold", "{found.title}" }
        p { class: "mt-1 text-slate-600", "{found.description}" }
        ReferenceChooser {}
        div { class: "mt-4 flex flex-col gap-6",
            for entry in found.plots.iter() {
                PlotCard { key: "{entry.id}", id: entry.id, fonts: fonts.clone() }
            }
        }
    }
}

/// One plot of a gallery page: its catalogue id and description above it, the live plot (800 x 500 CSS pixels, the
/// size of the reference pictures) and, when the reference pictures were chosen, the picture of the same id beside it.
/// The plots take the web bindings, but leave the plain wheel to the page (a gallery page is long and scrolls): zoom
/// with Ctrl + wheel, drag to pan, double-click to reset.
#[component]
fn PlotCard(id: &'static str, fonts: codebrix_webgpu_animation::text::FontRegistry) -> Element {
    let Some(entry): Option<&'static PlotEntry> = crate::pages::entry(id) else {
        return rsx! { p { "There is no plot \"{id}\"." } };
    };
    let model = use_hook(|| SharedPlotModel::new((entry.build)()));
    let picture = reference::picture(id);
    rsx! {
        figure { id: "card-{id}", class: "rounded border border-slate-200 p-3",
            figcaption { class: "mb-2",
                span { class: "font-mono text-sm font-semibold text-slate-800", "{id}" }
                span { class: "ml-2 text-sm text-slate-600", "{entry.description}" }
            }
            div { class: "flex flex-wrap gap-4",
                div { class: "flex flex-col gap-1",
                    if picture.is_some() {
                        span { class: "text-xs text-slate-500", "Live (this library, WebGPU)" }
                    }
                    PlotCanvas { model, fonts, id: "plot-{id}", label: "Catalogue plot {id}", leave_wheel_to_page: true, class: "h-[500px] w-[800px]", unavailable_class: "w-[800px] rounded border border-amber-400 bg-amber-50 p-4 text-amber-900" }
                }
                if let Some(src) = picture {
                    div { class: "flex flex-col gap-1",
                        span { class: "text-xs text-slate-500", "Reference ({id}.png)" }
                        img { id: "reference-{id}", src, width: "800", height: "500", alt: "The reference picture of {id}", class: "h-[500px] w-[800px] border border-slate-200" }
                    }
                }
            }
        }
    }
}
