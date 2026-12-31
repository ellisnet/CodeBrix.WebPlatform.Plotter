//! The view: [`PlotLayer`], a layer of the codebrix-webgpu canvas host that draws a
//! shared plot model into a rectangle of a canvas and turns the canvas's input into the
//! controller's events, and [`PlotCanvas`], the component that puts one plot
//! on a canvas of its own - the "few obvious lines" route:
//!
//! ```ignore
//! let model = use_hook(|| SharedPlotModel::new(my_model()));
//! rsx! { PlotCanvas { model: model.clone(), fonts: fonts.clone(), class: "h-96 w-full" } }
//! ```
//!
//! The tracker and the zoom rectangle are DRAWN in the canvas over the plot ([`draw_default_tracker`],
//! [`draw_default_zoom_rectangle`], or a look of the application's own), and the tracker's hit is
//! also handed to the application (`set_tracker_callback`; `PlotCanvas`'s `on_tracker`).
//!
//! THE SAME CODE ON EVERY TARGET. An application whose pages are prepared as HTML when it is built is
//! compiled for the machine that prepares them too, so everything here compiles there, and an
//! application names it without a guard. OUTSIDE A BROWSER nothing here fails and nothing here acts:
//! [`PlotCanvas`] draws what its boundary shows while the browser has not answered about WebGPU
//! (`pending`, or nothing), the layer is drawn and driven only by what holds a canvas, and every call
//! that needs the page asks web.rs for its window first, which answers "none" (a download is an
//! error, a clipboard text is refused, the reduced-motion setting is not known).

mod download;
mod export;
mod input_bridge;
mod layer_canvas;
mod layer_view;
mod overlay;
mod plot_canvas;
mod plot_layer;
mod plot_layer_motion;
mod web;

pub use download::{offer_download, offer_text_download};
pub use export::{export_png, export_svg};
pub use layer_canvas::PlotCanvasSettings;
pub use layer_view::css_cursor;
pub use overlay::{draw_default_tracker, draw_default_zoom_rectangle, OverlayContext, TrackerLook, ZoomRectangleLook};
pub use plot_canvas::{PlotCanvas, PlotCanvasProps};
pub use plot_layer::{ClipboardHandler, CursorHandler, PlotLayer, PlotLayerStats, TrackerCallback};
pub use web::last_clipboard_error;

#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_animation;
#[cfg(test)]
mod test_page;
#[cfg(test)]
mod tests_export;
#[cfg(test)]
mod tests_outside_a_browser;
#[cfg(test)]
mod tests_robustness;
#[cfg(test)]
mod tests_text_rendering;
#[cfg(test)]
mod tests_view_seams;
