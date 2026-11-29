//! The demo's Roboto files as WEB FONTS of the page, for the text-rendering page's browser-text strips: the same bytes
//! the plots are drawn with (fetched from the backend with the generated `font_file_bytes` call) handed to the
//! document through the FontFace API (web-sys only). They are registered under family names of their own
//! ("PlotterDemoRoboto", "PlotterDemoRobotoBold"), so that no font of the system with the same name can stand in.

use std::cell::Cell;

use wasm_bindgen::JsValue;
use wasm_bindgen_futures::JsFuture;

use crate::generated::api::fonts;
use crate::web;

/// The font files and the family names the page's stylesheet classes name.
const WEB_FONTS: [(&str, &str); 2] = [("roboto-regular.ttf", "PlotterDemoRoboto"), ("roboto-bold.ttf", "PlotterDemoRobotoBold")];

thread_local! {
    static REGISTERED: Cell<bool> = const { Cell::new(false) };
}

fn described(e: JsValue) -> String {
    e.as_string().unwrap_or_else(|| format!("{e:?}"))
}

/// Registers the two faces with the document once and waits until the browser has read them; the reason when it
/// could not.
pub async fn register_browser_fonts() -> Result<(), String> {
    if REGISTERED.with(Cell::get) {
        return Ok(());
    }
    let document = web::window().document().ok_or("the page has no document")?;
    for (file, family) in WEB_FONTS {
        let bytes = fonts::font_file_bytes(file).await.map_err(|e| format!("the font {file} could not be read from the backend: {}", e.message()))?;
        let face = web_sys::FontFace::new_with_u8_array(family, &bytes).map_err(|e| format!("the browser refused {file} as a font face: {}", described(e)))?;
        document.fonts().add(&face).map_err(|e| format!("the document did not take {family}: {}", described(e)))?;
        let loading = face.load().map_err(|e| format!("{family} could not be loaded: {}", described(e)))?;
        JsFuture::from(loading).await.map_err(|e| format!("{family} could not be loaded: {}", described(e)))?;
    }
    REGISTERED.with(|r| r.set(true));
    Ok(())
}
