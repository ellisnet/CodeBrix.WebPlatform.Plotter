//! `PlotCanvas`: the package's one component - a plot on a canvas of its
//! own, with its controller and input, in a few obvious lines.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use codebrix_webgpu::{use_gpu, CanvasClock, CanvasLayers, GpuUnavailable, RendererHandle, WebGpuBoundary, WebGpuCanvas, WebGpuUnavailable};
use codebrix_webgpu_animation::text::{FontRegistry, TextRendering};
use dioxus::prelude::*;

use super::web;
use super::PlotLayer;
use crate::{PlotController, SharedPlotModel, TrackerHitResult};

thread_local! {
    static NEXT_CANVAS: Cell<u64> = const { Cell::new(1) };
}

/// The properties of [`PlotCanvas`]. `model` and `fonts` are required; everything else has a
/// default. `fonts`, `controller`, `display_only`, `layer`, `layers_below`, `layers_above` and
/// `clock` are taken at the FIRST render (as the canvas host takes its context and layers): change
/// the bindings through the shared controller.
/// A different `model` handle replaces the shown model.
#[derive(Props, Clone)]
pub struct PlotCanvasProps {
    /// The model shown (a shared handle: the application keeps a clone, changes the model and
    /// calls `invalidate_plot`).
    pub model: SharedPlotModel,
    /// The fonts the plot's text is drawn in (bytes the application registered; never a system
    /// font). Register them before the plot shows, or invalidate the model after registering.
    pub fonts: FontRegistry,
    /// The controller, shared so that the application can change its bindings at any time
    /// (`controller.borrow_mut().bind_desktop_defaults()`). Default: `PlotController::new()`, the
    /// web bindings - pointer over the plot tracks, drag pans, Shift + drag zooms a rectangle,
    /// double-click resets, the wheel zooms.
    #[props(default)]
    pub controller: Option<Rc<RefCell<PlotController>>>,
    /// True for a still plot: no controller, no input (the page keeps its wheel).
    #[props(default)]
    pub display_only: bool,
    /// Called with the tracker's hit when it shows or moves and `None` when it hides (the
    /// tracker is drawn in the canvas either way).
    #[props(default)]
    pub on_tracker: Option<EventHandler<Option<TrackerHitResult>>>,
    /// True: the plain wheel scrolls the page; the plot zooms with Ctrl + wheel, a pinch and the
    /// keys (default false: the wheel over the plot zooms it).
    #[props(default)]
    pub leave_wheel_to_page: bool,
    /// A layer the application built itself (its own looks for the tracker and the zoom rectangle,
    /// a font resolver); `model`, `fonts` and `controller` are then the layer's own.
    #[props(default)]
    pub layer: Option<PlotLayer>,
    /// Called once with the layer when the canvas is made (to reach the controller, the tracker,
    /// the stats).
    #[props(default)]
    pub on_layer: Option<EventHandler<PlotLayer>>,
    /// Layers of the application's own drawn BELOW the plot, in order (an Animation session, a
    /// 3D scene behind it): the canvas's list is `layers_below`, the plot, `layers_above`. Taken at
    /// the first render. Each gets the canvas's input too (the plot claims only its own wheel and
    /// keys). Default: none.
    #[props(default)]
    pub layers_below: Vec<RendererHandle>,
    /// Layers of the application's own drawn ABOVE the plot, in order (see `layers_below`).
    #[props(default)]
    pub layers_above: Vec<RendererHandle>,
    /// The classes of the element around the canvas: SIZE IT HERE (the canvas fills it).
    #[props(default)]
    pub class: String,
    /// The canvas element's id (default: a generated one).
    #[props(default)]
    pub id: String,
    /// The canvas's accessible name (default "Plot"): say what it shows.
    #[props(default)]
    pub label: String,
    /// The classes of the "WebGPU is not available" message.
    #[props(default)]
    pub unavailable_class: String,
    /// What stands in the plot's place while the browser has not answered whether it has WebGPU
    /// (the `pending` of the `WebGpuBoundary` around the canvas). Default: nothing. For a page that is
    /// prepared as HTML when the application is built: this is what a search engine reads there, so
    /// say what the plot shows - its caption - beside the standard text `WebGpuPending`. It gives way
    /// to the canvas, or to the "WebGPU is not available" message. Give it the plot's size when the
    /// page must not move then.
    #[props(default)]
    pub pending: Option<Element>,
    /// The canvas clock, when the APPLICATION wants to control it (pause, seek, speed - a page that
    /// shows the plot's animations in slow motion or stepped). Taken at the first render. `None`
    /// (the default): the plot canvas has a clock of its own, kept paused while nothing animates
    /// and run only while one of the model's animations runs (`PlotModel::animation`), so a
    /// still plot costs no frame. With the application's clock the plot never pauses or resumes
    /// it: a paused clock holds the plot still (and the canvas idles), a seek shows what playing to
    /// that time shows (several canvases of one model: the canvas that drives the model's
    /// animation clock - `PlotModel::advance_animation_clock`).
    #[props(default)]
    pub clock: Option<CanvasClock>,
    /// How the plot's text is drawn (`PlotLayer::set_text_rendering`): `TextRendering::COVERAGE`
    /// (the default: crisp coverage text with a browser's weight) or `TextRendering::Outlines`
    /// (glyph outlines filled by the vector renderer). Followed on every render; with a `layer` of
    /// the application's own, that layer's setting is used instead.
    #[props(default = TextRendering::COVERAGE)]
    pub text_rendering: TextRendering,
}

impl PartialEq for PlotCanvasProps {
    fn eq(&self, other: &PlotCanvasProps) -> bool {
        self.model == other.model
            && self.fonts == other.fonts
            && match (&self.controller, &other.controller) {
                (Some(a), Some(b)) => Rc::ptr_eq(a, b),
                (None, None) => true,
                _ => false,
            }
            && self.display_only == other.display_only
            && self.on_tracker == other.on_tracker
            && self.leave_wheel_to_page == other.leave_wheel_to_page
            && self.layer == other.layer
            && self.layers_below == other.layers_below
            && self.layers_above == other.layers_above
            && self.on_layer == other.on_layer
            && self.class == other.class
            && self.id == other.id
            && self.label == other.label
            && self.unavailable_class == other.unavailable_class
            && self.pending == other.pending
            && self.clock == other.clock
            && self.text_rendering == other.text_rendering
    }
}

/// A plot on a canvas of its own, drawn through WebGPU: a `WebGpuCanvas` with one
/// [`PlotLayer`], a controller and the input wiring. Where the browser has no WebGPU it shows the
/// family's "WebGPU is not available" message instead.
///
/// ```ignore
/// let model = use_hook(|| SharedPlotModel::new(build_my_model()));
/// rsx! { PlotCanvas { model: model.clone(), fonts: fonts.clone(), class: "h-96 w-full" } }
/// ```
///
/// On a page that is prepared as HTML when the application is built, and until the application is
/// attached to that page in the browser, the component draws its `pending` element, or nothing; the
/// canvas is made once the browser has answered. The same holds in a native program, a unit test for
/// example, where nobody answers:
///
/// ```ignore
/// PlotCanvas {
///     model: model.clone(), fonts: fonts.clone(), class: "h-96 w-full",
///     pending: rsx! {
///         p { "Temperature over the last hour: from 18 to 21 degrees, rising." }
///         WebGpuPending {}
///     },
/// }
/// ```
///
/// - The canvas idles: its clock stays paused, and a frame is drawn only when something changed
///   (an invalidation of the model, a resize, input). After changing the model call
///   `model.invalidate_plot(true)` (data) or `(false)` (look, layout).
/// - The model's animations (`PlotModel::animation`, off by default: eased pan / zoom / reset,
///   data transitions, entrance effects) run the canvas's own clock while they run; `clock`
///   gives the canvas the application's clock instead.
/// - Text is COVERAGE TEXT by default (`text_rendering: TextRendering::Outlines` goes back to
///   glyph outlines).
/// - The tracker and the zoom rectangle are drawn in the canvas; `on_tracker` hands the tracker's
///   hit to the application too.
/// - Cursors are the canvas's CSS cursor; the browser's context menu is kept away from the canvas
///   only while the controller binds the right button (the desktop preset does).
/// - The wheel over the plot area zooms and the page does not scroll then; elsewhere on the canvas
///   (and with `leave_wheel_to_page` without Ctrl) the page scrolls. Keys act while the canvas has
///   the focus (it takes it when pressed); the keys the controller binds are kept from the page.
#[allow(non_snake_case)]
pub fn PlotCanvas(mut props: PlotCanvasProps) -> Element {
    let unavailable_class = props.unavailable_class.clone();
    // Taken out for the boundary: an element is equal to nothing but itself, so with it in the properties the canvas
    // inside would be drawn again whenever the page around the plot is.
    let pending = props.pending.take();
    rsx! {
        WebGpuBoundary {
            pending,
            fallback: move |reason: GpuUnavailable| rsx! { WebGpuUnavailable { reason, class: unavailable_class.clone() } },
            PlotCanvasOnGpu { canvas: props.clone() }
        }
    }
}

/// The canvas, made inside the boundary (where the page's GPU context is): never outside a browser,
/// and in one not before the application is attached to its page.
#[component]
fn PlotCanvasOnGpu(canvas: PlotCanvasProps) -> Element {
    let props = canvas;
    let gpu = use_gpu();
    let canvas_id = use_hook(|| {
        if props.id.is_empty() {
            NEXT_CANVAS.with(|n| {
                let id = n.get();
                n.set(id + 1);
                format!("plot-canvas-{id}")
            })
        } else {
            props.id.clone()
        }
    });
    let layer = use_hook(|| {
        let layer = props.layer.clone().unwrap_or_else(|| PlotLayer::new(props.model.clone(), props.fonts.clone()));
        if props.layer.is_none() && !props.display_only {
            layer.set_shared_controller(Some(props.controller.clone().unwrap_or_else(|| Rc::new(RefCell::new(PlotController::new())))));
        }
        let id = canvas_id.clone();
        layer.set_cursor_handler(Some(Rc::new(move |cursor| web::set_element_cursor(&id, cursor))));
        layer
    });
    let layers = use_hook(|| {
        // The application's own layers below and above the plot (none by default).
        let list: Vec<RendererHandle> = props.layers_below.iter().cloned().chain(std::iter::once(layer.handle())).chain(props.layers_above.iter().cloned()).collect();
        let layers = CanvasLayers::new(list);
        layer.attach(&layers);
        layers
    });
    let clock = use_hook(|| match props.clock.clone() {
        // The application's clock: the plot never pauses or resumes it.
        Some(clock) => clock,
        None => {
            // Paused: a still plot costs nothing per frame (the canvas idles while paused). The layer runs it while
            // the model animates and pauses it again after the last animation.
            let clock = CanvasClock::new();
            clock.pause();
            layer.set_driven_clock(Some(clock.clone()));
            clock
        }
    });
    // Followed on every render (cheap): the model (a new handle replaces the shown one), the text settings, the wheel
    // option and the tracker callback.
    if props.layer.is_none() {
        layer.set_model(props.model.clone());
        layer.set_text_rendering(props.text_rendering);
    }
    layer.set_leave_wheel_to_page(props.leave_wheel_to_page);
    let on_tracker = props.on_tracker;
    layer.set_tracker_callback(on_tracker.map(|h| Rc::new(move |hit: Option<&TrackerHitResult>| h.call(hit.cloned())) as super::TrackerCallback));
    use_hook(|| {
        if let Some(on_layer) = props.on_layer {
            on_layer.call(layer.clone());
        }
    });
    {
        // Only the link to THIS canvas's layers: a layer handed to the next page's canvas before this one is dropped
        // keeps its new link (and the model's other views keep their redraw requests).
        let layer = layer.clone();
        let layers = layers.clone();
        use_drop(move || {
            layer.detach_from(&layers);
        });
    }
    let label = if props.label.is_empty() { "Plot".to_string() } else { props.label.clone() };
    let leave = layer.clone();
    let menu = layer.clone();
    let (xdown, xup) = (layer.clone(), layer.clone());
    let fill_id = canvas_id.clone();
    rsx! {
        div {
            class: if props.class.is_empty() { None } else { Some(props.class.clone()) },
            onmounted: move |_| web::fill_parent(&fill_id),
            onpointerleave: move |_| leave.pointer_left(),
            // The extra buttons are the browser's Back and Forward: while the controller binds them (the desktop
            // preset), their press and release over the canvas are kept from the browser.
            onmousedown: move |event: MouseEvent| xdown.handle_extra_button(&event),
            onmouseup: move |event: MouseEvent| xup.handle_extra_button(&event),
            // Decided at each right-click, so that rebinding the shared controller counts at once: the browser's
            // menu stays away from the canvas only while the controller binds the right button.
            oncontextmenu: move |event: MouseEvent| menu.handle_context_menu(&event),
            WebGpuCanvas {
                context: gpu,
                layers: layers.clone(),
                clock: clock.clone(),
                transparent: true,
                id: canvas_id.clone(),
                label,
                suppress_context_menu: false,
                interactive: !props.display_only,
                idle_when_paused: true,
            }
        }
    }
}
