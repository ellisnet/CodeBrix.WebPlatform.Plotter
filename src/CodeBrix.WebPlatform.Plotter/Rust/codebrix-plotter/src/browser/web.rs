//! The browser calls of the view, through web-sys: the page's window, the canvas element's CSS
//! cursor, the clipboard, the console.
//!
//! OUTSIDE A BROWSER (the machine that prepares pages as HTML, a test) there is no page to ask, and
//! calling into web-sys there panics. So every browser call of the view begins with [`window`], which
//! has none to give there, and then does what it does in a page that has no window.

use std::cell::RefCell;

use wasm_bindgen::JsCast;

use super::layer_view::css_cursor;
use crate::CursorType;

thread_local! {
    static CLIPBOARD_ERROR: RefCell<Option<String>> = const { RefCell::new(None) };
}

/// The page's window; `None` where there is none, which is everywhere outside a browser.
pub(crate) fn window() -> Option<web_sys::Window> {
    if cfg!(target_arch = "wasm32") {
        web_sys::window()
    } else {
        None
    }
}

/// Writes a warning to the browser's console (outside a browser: nowhere).
pub(crate) fn console_warn(message: &str) {
    if cfg!(target_arch = "wasm32") {
        web_sys::console::warn_1(&message.into());
    }
}

/// Sets the CSS cursor of the element with `element_id` (nothing when there is none).
pub(crate) fn set_element_cursor(element_id: &str, cursor: CursorType) {
    let element = window().and_then(|w| w.document()).and_then(|d| d.get_element_by_id(element_id));
    if let Some(element) = element.and_then(|e| e.dyn_into::<web_sys::HtmlElement>().ok()) {
        let _ = element.style().set_property("cursor", css_cursor(cursor));
    }
}

/// Gives an element the size of its parent through its style object (no inline style attribute,
/// so a strict Content-Security-Policy allows it).
pub(crate) fn fill_parent(element_id: &str) {
    let element = window().and_then(|w| w.document()).and_then(|d| d.get_element_by_id(element_id));
    if let Some(element) = element.and_then(|e| e.dyn_into::<web_sys::HtmlElement>().ok()) {
        let style = element.style();
        let _ = style.set_property("display", "block");
        let _ = style.set_property("width", "100%");
        let _ = style.set_property("height", "100%");
    }
}

/// Puts text on the browser's clipboard (`navigator.clipboard.writeText`). The browser may refuse
/// (no user gesture, an insecure page, no permission): the refusal is written to the console and
/// kept for [`last_clipboard_error`]; nothing else changes.
pub(crate) fn write_clipboard_text(text: &str) {
    let Some(window) = window() else {
        refused("there is no window".to_string());
        return;
    };
    // `navigator.clipboard` is undefined on an insecure page (plain http other than localhost) and in some embedded
    // views: calling through it would throw a TypeError into wasm. Asked first, through Reflect (no JavaScript).
    let navigator = window.navigator();
    let has_clipboard = js_sys::Reflect::get(&navigator, &wasm_bindgen::JsValue::from_str("clipboard")).is_ok_and(|c| !c.is_undefined() && !c.is_null());
    if !has_clipboard {
        refused("the browser offers no clipboard to this page (navigator.clipboard is missing: an insecure page, or a view without it)".to_string());
        return;
    }
    let promise = navigator.clipboard().write_text(text);
    wasm_bindgen_futures::spawn_local(async move {
        match wasm_bindgen_futures::JsFuture::from(promise).await {
            Ok(_) => CLIPBOARD_ERROR.with(|e| *e.borrow_mut() = None),
            Err(reason) => refused(refusal_text(&reason)),
        }
    });
}

/// The words of a refusal: a string as it is, an exception (a `DOMException` such as NotAllowedError) by its name and
/// message - JSON of an exception is "{}" -, anything else as JSON.
fn refusal_text(reason: &wasm_bindgen::JsValue) -> String {
    if let Some(text) = reason.as_string() {
        return text;
    }
    let field = |name: &str| js_sys::Reflect::get(reason, &wasm_bindgen::JsValue::from_str(name)).ok().and_then(|v| v.as_string()).filter(|s| !s.is_empty());
    match (field("name"), field("message")) {
        (Some(name), Some(message)) => format!("{name}: {message}"),
        (None, Some(message)) => message,
        (Some(name), None) => name,
        (None, None) => js_sys::JSON::stringify(reason).ok().and_then(|s| s.as_string()).filter(|s| s != "{}").unwrap_or_else(|| "the browser refused".to_string()),
    }
}

fn refused(reason: String) {
    console_warn(&format!("the plot could not put text on the clipboard: {reason}"));
    CLIPBOARD_ERROR.with(|e| *e.borrow_mut() = Some(reason));
}

/// Why the browser refused the last clipboard text the plot gave it (`None` when the last one
/// was taken, or none was given).
pub fn last_clipboard_error() -> Option<String> {
    CLIPBOARD_ERROR.with(|e| e.borrow().clone())
}
