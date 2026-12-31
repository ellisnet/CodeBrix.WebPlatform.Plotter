//! Offering bytes or text to the person as a DOWNLOAD (through web-sys; no
//! JavaScript): a `Blob` of the bytes, an object URL for it, and a click on an anchor element with
//! a `download` name - what the browser's "save" of a link does. The object URL is revoked a
//! little later (revoking it at once can cancel the download in some browsers).

use wasm_bindgen::closure::Closure;
use wasm_bindgen::JsCast;

use super::web;
use crate::PlotterError;

/// How long the object URL of a download is kept, in milliseconds.
const REVOKE_AFTER_MS: i32 = 30_000;

fn browser_error(what: &str, error: wasm_bindgen::JsValue) -> PlotterError {
    let reason = error.as_string().or_else(|| js_sys::JSON::stringify(&error).ok().and_then(|s| s.as_string())).unwrap_or_default();
    PlotterError::new(format!("cannot offer the download: {what} {reason}").trim_end().to_string())
}

/// Offers `bytes` as a file named `file_name` with the media type `content_type` (for example
/// `"image/png"`): the browser saves it, or asks the person where to, as it does for a link. Call
/// it from a user action (a button's click): browsers may refuse downloads a page starts by itself.
/// `Err` when there is no window (outside a browser) or document, or the browser refuses a step before the
/// download starts (once it has started, the result is `Ok`).
pub fn offer_download(bytes: &[u8], file_name: &str, content_type: &str) -> Result<(), PlotterError> {
    let window = web::window().ok_or_else(|| PlotterError::new("cannot offer the download: there is no window"))?;
    let document = window.document().ok_or_else(|| PlotterError::new("cannot offer the download: there is no document"))?;
    let parts = js_sys::Array::new();
    parts.push(&js_sys::Uint8Array::from(bytes));
    let options = web_sys::BlobPropertyBag::new();
    options.set_type(content_type);
    let blob = web_sys::Blob::new_with_u8_array_sequence_and_options(&parts, &options).map_err(|e| browser_error("the Blob was refused:", e))?;
    let url = web_sys::Url::create_object_url_with_blob(&blob).map_err(|e| browser_error("no object URL:", e))?;
    let anchor = document.create_element("a").map_err(|e| browser_error("no anchor element:", e))?.dyn_into::<web_sys::HtmlAnchorElement>().map_err(|_| PlotterError::new("cannot offer the download: the anchor element is not one"))?;
    anchor.set_href(&url);
    anchor.set_download(file_name);
    anchor.click();
    let revoke = Closure::once_into_js(move || {
        let _ = web_sys::Url::revoke_object_url(&url);
    });
    // The download has started: a refused timer only means the object URL stays until the page
    // goes (a few bytes kept), never that the download failed.
    let _ = window.set_timeout_with_callback_and_timeout_and_arguments_0(revoke.unchecked_ref(), REVOKE_AFTER_MS);
    Ok(())
}

/// Offers `text` (UTF-8) as a file named `file_name` with the media type `content_type` (for
/// example `"image/svg+xml"`); see [`offer_download`].
pub fn offer_text_download(text: &str, file_name: &str, content_type: &str) -> Result<(), PlotterError> {
    offer_download(text.as_bytes(), file_name, content_type)
}
