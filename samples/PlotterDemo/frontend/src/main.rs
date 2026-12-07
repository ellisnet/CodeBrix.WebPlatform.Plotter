//! The PlotterDemo application, served at the site root: the CodeBrix.WebPlatform plotter (`codebrix-plotter`) as a
//! gallery - one page per feature group of the reference catalogue, each plot named by its catalogue id (pages/mod.rs
//! says how to add a page) -, a custom-elements page (a series, an axis and an annotation written in this application
//! against the plotter's public traits, custom/), an interaction page (pan, zoom, tracker and reset with the web bindings, and the desktop
//! preset), a station page whose data comes from the backend as the application's own types (a request and a SignalR
//! stream, pages/station.rs), and a self-test page (`/self-test`) that runs every check without a person (one PASS or FAIL line per
//! check, in the page and the console, and a summary in the page's title, "DONE n passed, m failed").
//!
//! Every plot is a `PlotCanvas` (the package's component): a model in, the fonts, and a size from the page's CSS.

mod custom;
mod fonts;
mod generated;
mod layout;
mod pages;
mod reference;
mod routes;
mod selftest;
mod shell;
mod web;

use codebrix_webgpu_animation::text::FontRegistry;
use dioxus::prelude::*;

use crate::routes::Route;

/// The stylesheet the platform generates with Tailwind (build output, in assets/generated/).
const TAILWIND_CSS: Asset = asset!("/assets/generated/tailwind.css");
/// The site icon (the CodeBrix icon as an .ico file). Served without a hash suffix, at the fixed path `index.html`
/// also links, so the browser finds it before the application has started.
const FAVICON: Asset = asset!("/assets/favicon.ico", AssetOptions::builder().with_hash_suffix(false));

fn main() {
    // Keeps the query the page was opened with (`?only=`, `?bench=`), before the router rewrites the address to its
    // route and drops the query.
    codebrix_webplatform::browser::capture_opened_query();
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    // The platform's REST client, set up for this backend, on the first render.
    use_hook(generated::configure_platform);
    // The fonts, fetched once from the backend (fonts.rs) and shared by every plot.
    let fonts: Resource<Result<FontRegistry, String>> = use_resource(fonts::load_fonts);
    use_context_provider(|| fonts);
    // The reference pictures a person may choose on a gallery page (reference.rs), shared by every gallery page.
    reference::provide();
    rsx! {
        document::Stylesheet { href: TAILWIND_CSS }
        document::Link { rel: "icon", r#type: "image/x-icon", href: FAVICON }
        Router::<Route> {}
    }
}
