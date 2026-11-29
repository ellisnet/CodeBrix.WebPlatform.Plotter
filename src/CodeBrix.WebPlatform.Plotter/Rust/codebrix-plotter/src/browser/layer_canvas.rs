//! A `PlotLayer` on an APPLICATION'S OWN canvas: what `PlotCanvas` sets on
//! its `WebGpuCanvas` and does on the element around it, as small helpers on the layer, so that a
//! page hosting the layer itself gets the same browser behaviour - the context menu and the Back /
//! Forward buttons left to the browser unless the controller binds those buttons.

use crate::PlotterMouseButton;

use super::PlotLayer;

/// The `WebGpuCanvas` properties that make an application's own canvas behave as the plot
/// canvas does for the layer (no C# counterpart; [`PlotLayer::canvas_settings`]):
///
/// ```ignore
/// let settings = layer.canvas_settings();
/// rsx! {
///     div {
///         oncontextmenu: move |e| menu_layer.handle_context_menu(&e),
///         onmousedown: move |e| down_layer.handle_extra_button(&e),
///         onmouseup: move |e| up_layer.handle_extra_button(&e),
///         WebGpuCanvas {
///             context: gpu, layers: layers.clone(), clock: clock.clone(),
///             interactive: settings.interactive,
///             suppress_context_menu: settings.suppress_context_menu,
///             idle_when_paused: settings.idle_when_paused,
///         }
///     }
/// }
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PlotCanvasSettings {
    /// The canvas takes input (`WebGpuCanvas { interactive }`): true while the layer has a
    /// controller; false for a still picture (the page keeps its wheel and touch scrolling).
    pub interactive: bool,
    /// The canvas host keeps the browser's context menu away (`WebGpuCanvas {
    /// suppress_context_menu }`, which defaults to TRUE): true only while the controller binds the
    /// right button (the desktop preset). The canvas host takes it once; a page that rebinds the
    /// shared controller later sets this false and calls [`PlotLayer::handle_context_menu`] from
    /// the element's `oncontextmenu` instead (what the plot canvas does), which decides at each
    /// right-click.
    pub suppress_context_menu: bool,
    /// The canvas idles while its clock is paused (`WebGpuCanvas { idle_when_paused }`): true, as
    /// the plot canvas has it - a still plot costs no frame, and every change asks for one.
    pub idle_when_paused: bool,
}

impl PlotLayer {
    /// The `WebGpuCanvas` properties for an application's own canvas showing this layer, as the
    /// plot canvas sets them (see [`PlotCanvasSettings`]): taken now, from the layer's controller
    /// and its bindings.
    pub fn canvas_settings(&self) -> PlotCanvasSettings {
        PlotCanvasSettings { interactive: self.controller().is_some(), suppress_context_menu: self.has_right_button_binding(), idle_when_paused: true }
    }

    /// True when the browser's own action of a mouse button is kept from the plot's element: the
    /// right button's context menu and the extra buttons' Back / Forward, while the controller
    /// binds that button (the web bindings bind none of them; the desktop preset binds them all).
    /// What [`handle_context_menu`](PlotLayer::handle_context_menu) and
    /// [`handle_extra_button`](PlotLayer::handle_extra_button) decide by.
    pub fn keeps_button_from_browser(&self, button: PlotterMouseButton) -> bool {
        matches!(button, PlotterMouseButton::Right | PlotterMouseButton::XButton1 | PlotterMouseButton::XButton2) && self.has_button_binding(button)
    }
}

#[cfg(target_arch = "wasm32")]
impl PlotLayer {
    /// For the `oncontextmenu` of the element around an application's own canvas: keeps the
    /// browser's context menu away while the controller binds the right button (decided at each
    /// right-click, so rebinding the shared controller counts at once). What the plot canvas does.
    pub fn handle_context_menu(&self, event: &dioxus::prelude::MouseEvent) {
        if self.keeps_button_from_browser(PlotterMouseButton::Right) {
            event.prevent_default();
        }
    }

    /// For the `onmousedown` and `onmouseup` of the element around an application's own canvas:
    /// keeps the browser's Back / Forward (the extra mouse buttons) away while the controller binds
    /// that button. What the plot canvas does.
    pub fn handle_extra_button(&self, event: &dioxus::prelude::MouseEvent) {
        use dioxus::html::input_data::MouseButton;
        use dioxus::prelude::*;
        let button = match event.trigger_button() {
            Some(MouseButton::Fourth) => PlotterMouseButton::XButton1,
            Some(MouseButton::Fifth) => PlotterMouseButton::XButton2,
            _ => return,
        };
        if self.keeps_button_from_browser(button) {
            event.prevent_default();
        }
    }
}
