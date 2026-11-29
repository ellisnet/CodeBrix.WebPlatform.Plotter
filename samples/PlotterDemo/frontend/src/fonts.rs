//! WHERE THE FONTS ARE REGISTERED: the plots' text is drawn in fonts the application gives the plotter as BYTES (never a
//! system font, no fallback font). This sample keeps them on its backend (PlotterDemo.Assets/Fonts/, each family with
//! its OFL.txt) and fetches them once at start-up with the generated `font_file_bytes` call, the way the GraphicsDemo
//! sample does, into ONE `FontRegistry` every plot shares:
//!
//!   "Roboto"       roboto-regular.ttf   (the catalogue's default font: registered first, so it is also the default)
//!   "Roboto Bold"  roboto-bold.ttf      (weights of 600 and more resolve to "<family> Bold": titles)
//!   "Open Sans"    opensans-regular.ttf

use codebrix_webgpu_animation::text::FontRegistry;
use dioxus::prelude::*;

use crate::generated::api::fonts;

/// The fonts: the backend's file name and the family name the registry knows it by, in registration order.
pub const FONT_FILES: [(&str, &str); 3] = [("roboto-regular.ttf", "Roboto"), ("roboto-bold.ttf", "Roboto Bold"), ("opensans-regular.ttf", "Open Sans")];

/// Fetches and registers the fonts.
pub async fn load_fonts() -> Result<FontRegistry, String> {
    let registry = FontRegistry::new();
    for (file, family) in FONT_FILES {
        let bytes = fonts::font_file_bytes(file).await.map_err(|e| format!("The font {family} ({file}) could not be read from the backend: {}", e.message()))?;
        registry.register_font(bytes, Some(family))?;
    }
    Ok(registry)
}

/// The page's font registry, once the fonts are in (a context the application provides).
pub fn use_fonts() -> Option<FontRegistry> {
    let fonts: Resource<Result<FontRegistry, String>> = use_context();
    let state = fonts.read();
    match &*state {
        Some(Ok(registry)) => Some(registry.clone()),
        _ => None,
    }
}

/// Shows what the fonts are doing while they are not there yet.
#[component]
pub fn FontsPending() -> Element {
    let fonts: Resource<Result<FontRegistry, String>> = use_context();
    let state = fonts.read();
    match &*state {
        Some(Err(message)) => rsx! { p { id: "fonts-failed", class: "text-red-700", "{message}" } },
        _ => rsx! { p { id: "fonts-pending", class: "text-sm text-slate-500", "Loading the fonts..." } },
    }
}
