//! The view: [`PlotLayer`], a layer of the codebrix-webgpu canvas host that draws a
//! shared plot model into a rectangle of a canvas and turns the canvas's input into the
//! controller's events, and [`PlotCanvas`] (browser builds), the component that puts one plot
//! on a canvas of its own - the "few obvious lines" route:
//!
//! ```ignore
//! let model = use_hook(|| SharedPlotModel::new(my_model()));
//! rsx! { PlotCanvas { model: model.clone(), fonts: fonts.clone(), class: "h-96 w-full" } }
//! ```
//!
//! The tracker and the zoom rectangle are DRAWN in the canvas over the plot ([`draw_default_tracker`],
//! [`draw_default_zoom_rectangle`], or a look of the application's own), and the tracker's hit is
//! also handed to the application (`set_tracker_callback`; `PlotCanvas`'s `on_tracker`). The layer and its input translation build on the
//! host too (they are tested there); the component and the browser calls (cursor, clipboard) are
//! in browser builds only.

#[cfg(target_arch = "wasm32")]
mod download;
mod export;
mod input_bridge;
mod layer_canvas;
mod layer_view;
mod overlay;
#[cfg(target_arch = "wasm32")]
mod plot_canvas;
mod plot_layer;
mod plot_layer_motion;
#[cfg(target_arch = "wasm32")]
mod web;

#[cfg(target_arch = "wasm32")]
pub use download::{offer_download, offer_text_download};
pub use export::{export_png, export_svg};
pub use layer_canvas::PlotCanvasSettings;
pub use layer_view::css_cursor;
pub use overlay::{draw_default_tracker, draw_default_zoom_rectangle, OverlayContext, TrackerLook, ZoomRectangleLook};
#[cfg(target_arch = "wasm32")]
pub use plot_canvas::{PlotCanvas, PlotCanvasProps};
pub use plot_layer::{ClipboardHandler, CursorHandler, PlotLayer, PlotLayerStats, TrackerCallback};
#[cfg(target_arch = "wasm32")]
pub use web::last_clipboard_error;

#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_animation;
#[cfg(test)]
mod tests_export;
#[cfg(test)]
mod tests_robustness;
#[cfg(test)]
mod tests_text_rendering;
#[cfg(test)]
mod tests_view_seams;
