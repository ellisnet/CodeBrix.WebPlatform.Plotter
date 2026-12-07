//! Small helpers on the browser (Rust only, through web-sys and js-sys): the clock, timers to wait on, the console
//! and the page's elements. The query the page was opened with and the page's title come from the platform's shared
//! crate (`codebrix_webplatform::browser`).

use wasm_bindgen::JsValue;
use wasm_bindgen_futures::JsFuture;

/// The page's window.
pub fn window() -> web_sys::Window {
    web_sys::window().expect("the frontend runs in a page")
}

/// performance.now(), in milliseconds.
pub fn now_ms() -> f64 {
    window().performance().map_or(0.0, |p| p.now())
}

/// Waits `milliseconds` (a timer; it runs while the page is hidden, at the browser's slower pace).
pub async fn sleep_ms(milliseconds: f64) {
    let promise = js_sys::Promise::new(&mut |resolve, _reject| {
        let _ = window().set_timeout_with_callback_and_timeout_and_arguments_0(&resolve, milliseconds.max(0.0) as i32);
    });
    let _ = JsFuture::from(promise).await;
}

/// Writes a line to the browser's console.
pub fn console_log(text: &str) {
    web_sys::console::log_1(&JsValue::from_str(text));
}

/// The element of an id, once it is in the page.
pub fn element(id: &str) -> Option<web_sys::Element> {
    window().document()?.get_element_by_id(id)
}
