//! The one layout: the navigation (the gallery's pages from the registry, then the station page, the custom-elements
//! page, the export, interaction, live and animation pages, the text-rendering page and the self-test) and the page.

use dioxus::prelude::*;

use crate::pages::PAGES;
use crate::routes::Route;
use crate::shell::GallerySlug;

/// The layout around every page.
#[component]
pub fn SiteLayout() -> Element {
    rsx! {
        div { class: "min-h-dvh",
            header { class: "border-b border-slate-200 bg-slate-50",
                nav { id: "site-nav", class: "mx-auto flex max-w-[1700px] flex-wrap gap-x-4 gap-y-1 px-4 py-3 text-sm",
                    Link { to: Route::Home {}, class: "font-semibold text-indigo-700", "PlotterDemo" }
                    for page in PAGES.iter() {
                        Link { to: Route::Gallery { slug: GallerySlug(page.slug.to_string()) }, class: "text-slate-700 hover:text-indigo-700", active_class: "font-semibold text-indigo-700", "{page.title}" }
                    }
                    Link { to: Route::StationPage {}, class: "text-slate-700 hover:text-indigo-700", active_class: "font-semibold text-indigo-700", "Station data" }
                    Link { to: Route::CustomElementsPage {}, class: "text-slate-700 hover:text-indigo-700", active_class: "font-semibold text-indigo-700", "Custom elements" }
                    Link { to: Route::ExportPage {}, class: "text-slate-700 hover:text-indigo-700", active_class: "font-semibold text-indigo-700", "Export" }
                    Link { to: Route::InteractionPage {}, class: "text-slate-700 hover:text-indigo-700", active_class: "font-semibold text-indigo-700", "Interaction" }
                    Link { to: Route::LivePage {}, class: "text-slate-700 hover:text-indigo-700", active_class: "font-semibold text-indigo-700", "Live signals" }
                    Link { to: Route::AnimationPage {}, class: "text-slate-700 hover:text-indigo-700", active_class: "font-semibold text-indigo-700", "Animation" }
                    Link { to: Route::TextRenderingPage {}, class: "text-slate-700 hover:text-indigo-700", active_class: "font-semibold text-indigo-700", "Text rendering" }
                    Link { to: Route::SelfTest {}, class: "text-slate-700 hover:text-indigo-700", active_class: "font-semibold text-indigo-700", "Self-test" }
                }
            }
            main { class: "mx-auto max-w-[1700px] px-4 py-6", Outlet::<Route> {} }
        }
    }
}
