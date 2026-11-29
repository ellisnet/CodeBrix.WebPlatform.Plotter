//! `PlotLayer`: a layer of the codebrix-webgpu canvas host that draws a shared plot model into a
//! rectangle of the canvas, keeps the scene it built, and turns the canvas's input into
//! the controller's events.

use std::cell::RefCell;
use std::rc::{Rc, Weak};

use codebrix_webgpu::{CanvasClock, CanvasFrame, CanvasInput, CanvasLayers, CanvasRenderer, CanvasTarget, GpuContext, ModifierKeys, RendererHandle};
use codebrix_webgpu_animation::rendering::{OffscreenRenderer, RenderStats, TextBackdrop};
use codebrix_webgpu_animation::text::{FontRegistry, TextRendering};

use super::input_bridge::InputBridge;
use super::layer_view::{LayerView, ViewState};
use super::plot_layer_motion::LayerMotion;
use super::overlay::{draw_default_tracker, draw_default_zoom_rectangle, OverlayContext, TrackerLook, ZoomRectangleLook};
use crate::rendering::{FontTextMeasurer, RenderContext, WebGpuRenderContext};
use crate::{CursorType, EdgeRenderingMode, PlotController, PlotterColors, PlotterInputGesture, PlotterMouseButton, PlotterRect, RedrawToken, ScreenPoint, SharedPlotModel, TrackerHitResult};

/// The texts a scene drew, each with the rendering it was handed to its scene with (tests).
#[cfg(test)]
pub(crate) type DrawnTexts = Vec<crate::rendering::DrawnText>;

/// The application's tracker callback: the tracker's hit when it shows or moves, `None` when it
/// hides (the value an application builds an HTML tooltip of its own from).
pub type TrackerCallback = Rc<dyn Fn(Option<&TrackerHitResult>)>;

/// Shows a cursor type on the plot's element (the plot canvas maps it to a CSS cursor).
pub type CursorHandler = Rc<dyn Fn(CursorType)>;

/// Puts text on the clipboard (in a browser build: the browser's clipboard by default).
pub type ClipboardHandler = Rc<dyn Fn(&str)>;

/// What a plot layer has done (no C# counterpart): for a page that wants to know what a plot
/// costs, and for tests and self-tests.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PlotLayerStats {
    /// Frames the layer drew (each re-submits the kept scene).
    pub frames_drawn: u64,
    /// Times the plot's scene was built (after an invalidation, a resize or the first frame).
    pub scenes_built: u64,
    /// Times the overlay (tracker, zoom rectangle) was built.
    pub overlays_built: u64,
    /// Input events the layer was given.
    pub inputs: u64,
    /// Input events the controller handled.
    pub inputs_handled: u64,
}

struct Inner {
    model: SharedPlotModel,
    controller: Option<Rc<RefCell<PlotController>>>,
    area: Option<PlotterRect>,
    canvas_css: (f64, f64),
    // The two contexts are TAKEN OUT while the plot / the overlay is drawn (user closures run then and
    // may use the layer): `None` only during that time.
    plot: Option<WebGpuRenderContext>,
    overlay: Option<WebGpuRenderContext>,
    plot_renderer: Option<OffscreenRenderer>,
    overlay_renderer: Option<OffscreenRenderer>,
    built_for: Option<(PlotterRect, f64)>,
    rebuild_requested: bool,
    view: ViewState,
    /// Raised whenever the view state is reset (a new model or controller), so that a controller
    /// call that ran meanwhile does not bring back the old state.
    view_generation: u64,
    bridge: InputBridge,
    leave_wheel_to_page: bool,
    tracker_look: Option<TrackerLook>,
    zoom_rectangle_look: Option<ZoomRectangleLook>,
    on_tracker: Option<TrackerCallback>,
    on_cursor: Option<CursorHandler>,
    on_clipboard: Option<ClipboardHandler>,
    layers: Option<CanvasLayers>,
    redraw_token: Option<RedrawToken>,
    stats: PlotLayerStats,
    last_plot_error: Option<String>,
    /// What the Animation renderer reported for the plot's scene at the last frame drawn.
    last_render_stats: Option<RenderStats>,
    /// The plot animations' frame time, driven clock and reduced-motion setting.
    motion: LayerMotion,
    /// How the plot's and the overlay's text is drawn (coverage text by default).
    text_rendering: TextRendering,
}

/// A layer for the codebrix-webgpu canvas host that draws a [`SharedPlotModel`] into a rectangle
/// of the canvas (the whole canvas by default): put it beside other layers (an Animation session
/// over or under the plot, a 3D scene behind it), or put SEVERAL plots on one canvas, each with
/// its own rectangle. [`PlotCanvas`](super::PlotCanvas) is the component that does all of this for
/// one plot.
///
/// WHEN IT DRAWS: the layer keeps the scene it last built and draws it again each frame; it
/// builds a new one only when the model was invalidated (`model.invalidate_plot(..)`, which the
/// controller also calls after a pan or a zoom), the rectangle or the pixel ratio changed, or
/// [`invalidate`](PlotLayer::invalidate) was called. The tracker and the zoom rectangle are a
/// second, small scene over the plot, rebuilt only when they change. [`attach`](PlotLayer::attach)
/// makes every invalidation of the model ask the canvas for a frame, so a canvas that idles while
/// its clock is paused (`idle_when_paused: true`) draws exactly when something changed.
///
/// INPUT: with a controller ([`set_controller`](PlotLayer::set_controller)) the layer hands the
/// canvas's pointer, wheel and key events to it - only those on its own rectangle (a press inside
/// it owns that pointer until it is released; keys while the last press on the canvas was on this
/// plot). It claims the wheel over its rectangle when the controller has a wheel binding (the page
/// does not scroll then), and the keys the controller has bindings for while it has the keyboard.
/// Without a controller it is a still picture: it claims nothing.
///
/// WHAT SEVERAL PLOTS ON ONE CANVAS COST: each layer draws its plot with a renderer of its own (and a
/// second, small one for the tracker and zoom rectangle), so N plots are N renderers, each recording
/// its own passes every frame it draws. The renderer's internal targets (a 4-sample colour target
/// and stencil, 20 bytes a device pixel for each nesting level of clips and groups) are by default
/// as large as the CANVAS; a layer given an [`area`](PlotLayer::set_area) of its own sizes them to
/// its DRAWING instead (the Animation renderer's content-sized targets), so four plots in the four
/// quarters of a canvas hold about one canvas of targets, not four. A layer that fills its canvas
/// keeps canvas-sized targets (drawn exactly as before). The pixels drawn - the clears and the final
/// step onto the canvas - follow each plot's drawing either way.
///
/// TEXT: drawn as COVERAGE TEXT by default - crisp glyph masks on whole device pixels with the
/// weight of a browser's text, the renderer finding what lies behind each text itself (the
/// model's background, which the layer fills into its scene, or a box under the text; else the
/// canvas's backdrop, which both of the layer's renderers are told each frame: the page through a
/// transparent canvas, or an opaque canvas's clear colour). One setting goes back to glyph
/// outlines: [`set_text_rendering`](PlotLayer::set_text_rendering)`(TextRendering::Outlines)`
/// (`PlotCanvas { text_rendering, .. }`). The tracker's text follows the same setting.
///
/// KEYBOARD: a layer that fills its canvas has the keyboard from the start (while the canvas has
/// the focus); a layer given an [`area`](PlotLayer::set_area) of its own before any press - one of
/// several plots on a canvas - gets it with the first press on it, so that a key acts on one plot
/// only ([`set_keyboard`](PlotLayer::set_keyboard) gives it explicitly).
///
/// It is a cheap handle: clones are the same layer. [`handle`](PlotLayer::handle) wraps it for a
/// `CanvasLayers` list. LIFETIME: keep a `PlotLayer` handle while the plot is shown (the plot canvas
/// does); when the last of the application's handles is dropped the layer DETACHES itself (its
/// model's redraw request and its link to the canvas's layers go), so an attached layer that is
/// never detached does not keep itself, its model and the canvas's layers alive in a cycle. The
/// canvas's list keeps drawing what the layer last built until the list itself is dropped.
///
/// CLOSURES: the tracker and zoom-rectangle looks, the tracker callback, the cursor and clipboard
/// handlers and the controller's commands run while the layer holds no borrow of itself, so they
/// may call the layer. A closure that runs INSIDE the model while it is drawn (a label formatter, a
/// decorator) must not borrow the model through its `SharedPlotModel` - use its `try_` methods
/// (see [`SharedPlotModel`]).
#[derive(Clone)]
pub struct PlotLayer {
    inner: Rc<RefCell<Inner>>,
    /// The application's handles share this; the canvas list's handle has none. When the last
    /// application handle goes, the layer detaches.
    _owner: Option<Rc<LayerOwner>>,
}

/// Detaches the layer when the last application handle is dropped (breaks the cycle layer ->
/// canvas layers -> layer and model -> redraw request -> canvas layers).
struct LayerOwner {
    inner: Weak<RefCell<Inner>>,
}

impl Drop for LayerOwner {
    fn drop(&mut self) {
        let Some(inner) = self.inner.upgrade() else { return };
        let (model, token, layers, view) = match inner.try_borrow_mut() {
            Ok(mut i) => (i.model.clone(), i.redraw_token.take(), i.layers.take(), i.motion.view_id),
            Err(_) => return,
        };
        if let Some(token) = token {
            model.remove_redraw_request(token);
        }
        // The layer no longer drives the model's animation clock.
        let _ = model.try_update(|m| m.release_animation_clock(view));
        // Dropped after the borrow is let go: the list may hold the last other handle.
        drop(layers);
    }
}

impl std::fmt::Debug for PlotLayer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self.inner.try_borrow() {
            Ok(i) => f.debug_struct("PlotLayer").field("area", &i.area).field("interactive", &i.controller.is_some()).field("stats", &i.stats).finish_non_exhaustive(),
            Err(_) => f.write_str("PlotLayer { (busy) }"),
        }
    }
}

impl PartialEq for PlotLayer {
    /// Two handles are equal when they are the same layer.
    fn eq(&self, other: &PlotLayer) -> bool {
        Rc::ptr_eq(&self.inner, &other.inner)
    }
}

impl PlotLayer {
    /// A layer showing `model` with the fonts of `fonts` (a shared handle: fonts registered later
    /// are used from the next build of the scene - invalidate the model after registering them).
    /// It starts as a still picture: give it a controller for pan, zoom and the tracker.
    pub fn new(model: impl Into<SharedPlotModel>, fonts: FontRegistry) -> PlotLayer {
        PlotLayer::with_measurer(model, FontTextMeasurer::new(fonts))
    }

    /// A layer whose text is measured and drawn through a measurer of the application's own (for
    /// example one with a font resolver).
    pub fn with_measurer(model: impl Into<SharedPlotModel>, measurer: FontTextMeasurer) -> PlotLayer {
        let inner = Inner {
            model: model.into(),
            controller: None,
            area: None,
            canvas_css: (0.0, 0.0),
            plot: Some(WebGpuRenderContext::with_measurer(measurer.clone())),
            overlay: Some(WebGpuRenderContext::with_measurer(measurer)),
            plot_renderer: None,
            overlay_renderer: None,
            built_for: None,
            rebuild_requested: false,
            view: ViewState::default(),
            view_generation: 0,
            bridge: InputBridge::new(true),
            leave_wheel_to_page: false,
            tracker_look: None,
            zoom_rectangle_look: None,
            on_tracker: None,
            on_cursor: None,
            on_clipboard: default_clipboard_handler(),
            layers: None,
            redraw_token: None,
            stats: PlotLayerStats::default(),
            last_plot_error: None,
            last_render_stats: None,
            motion: LayerMotion::default(),
            text_rendering: TextRendering::COVERAGE,
        };
        let inner = Rc::new(RefCell::new(inner));
        let owner = Rc::new(LayerOwner { inner: Rc::downgrade(&inner) });
        PlotLayer { inner, _owner: Some(owner) }
    }

    /// A layer with a controller (`PlotController::new()` for the web bindings): the usual
    /// interactive plot.
    pub fn interactive(model: impl Into<SharedPlotModel>, fonts: FontRegistry, controller: PlotController) -> PlotLayer {
        let layer = PlotLayer::new(model, fonts);
        layer.set_controller(Some(controller));
        layer
    }

    /// The layer as a renderer of a `CanvasLayers` list (keep a `PlotLayer` handle too while the
    /// plot is shown: see the type's LIFETIME).
    pub fn handle(&self) -> RendererHandle {
        RendererHandle::new(PlotLayer { inner: self.inner.clone(), _owner: None })
    }

    /// Joins the layer to the canvas's layers: every `invalidate_plot` of the model then asks the
    /// canvas for a frame (`layers.request_redraw()`), so an idling canvas draws the change. The
    /// layer installs its OWN redraw request on the model (other views of the same model keep
    /// theirs); attaching again replaces only this layer's.
    pub fn attach(&self, layers: &CanvasLayers) {
        let (model, old) = {
            let mut inner = self.inner.borrow_mut();
            inner.layers = Some(layers.clone());
            (inner.model.clone(), inner.redraw_token.take())
        };
        if let Some(old) = old {
            model.remove_redraw_request(old);
        }
        let for_request = layers.clone();
        let token = model.add_redraw_request(move || for_request.request_redraw());
        self.inner.borrow_mut().redraw_token = Some(token);
    }

    /// Ends the layer's link to the canvas's layers and removes ITS redraw request from the model
    /// (a page that stops showing the plot; other views of the model keep theirs).
    pub fn detach(&self) {
        let (model, token, layers, view) = {
            let mut inner = self.inner.borrow_mut();
            (inner.model.clone(), inner.redraw_token.take(), inner.layers.take(), inner.motion.view_id)
        };
        if let Some(token) = token {
            model.remove_redraw_request(token);
        }
        // Another view of the model drives its animation clock from now on.
        let _ = model.try_update(|m| m.release_animation_clock(view));
        drop(layers);
    }

    /// Detaches the layer only when it is attached to `layers` (a canvas that unmounts after the
    /// same layer was attached to the next canvas leaves the new link alone). True when it did.
    pub fn detach_from(&self, layers: &CanvasLayers) -> bool {
        let attached_here = self.inner.borrow().layers.as_ref() == Some(layers);
        if attached_here {
            self.detach();
        }
        attached_here
    }

    /// True while the layer is attached to a canvas's layers.
    pub fn is_attached(&self) -> bool {
        self.inner.borrow().layers.is_some()
    }

    /// Shows another model (the same handle again changes nothing). The tracker and the zoom
    /// rectangle are hidden (a tracker that was shown is reported hidden to the tracker callback);
    /// an attached layer moves its redraw request to the new model.
    pub fn set_model(&self, model: impl Into<SharedPlotModel>) {
        let model = model.into();
        let (old, token, layers, hidden) = {
            let mut inner = self.inner.borrow_mut();
            if SharedPlotModel::ptr_eq(&inner.model, &model) {
                return;
            }
            let old = std::mem::replace(&mut inner.model, model.clone());
            let hidden = reset_view(&mut inner);
            inner.rebuild_requested = true;
            (old, inner.redraw_token.take(), inner.layers.clone(), hidden)
        };
        if let Some(token) = token {
            old.remove_redraw_request(token);
        }
        let view = self.inner.borrow().motion.view_id;
        let _ = old.try_update(|m| m.release_animation_clock(view));
        if let Some(layers) = layers {
            self.attach(&layers);
            layers.request_redraw();
        }
        tell_tracker_hidden(hidden);
    }

    /// The model the layer shows.
    pub fn model(&self) -> SharedPlotModel {
        self.inner.borrow().model.clone()
    }

    /// Gives the layer a controller (or takes it away: a still picture again). The tracker and
    /// the zoom rectangle are hidden (a tracker that was shown is reported hidden to the tracker
    /// callback).
    pub fn set_controller(&self, controller: Option<PlotController>) {
        self.set_shared_controller(controller.map(|c| Rc::new(RefCell::new(c))));
    }

    /// Gives the layer a controller the application shares (it changes its bindings itself), or
    /// takes it away. The tracker and the zoom rectangle are hidden (a tracker that was shown is
    /// reported hidden to the tracker callback).
    pub fn set_shared_controller(&self, controller: Option<Rc<RefCell<PlotController>>>) {
        let hidden = {
            let mut inner = self.inner.borrow_mut();
            inner.controller = controller;
            reset_view(&mut inner)
        };
        tell_tracker_hidden(hidden);
    }

    /// The layer's controller, shared: change its bindings at any time
    /// (`layer.controller().unwrap().borrow_mut().bind_desktop_defaults()`).
    pub fn controller(&self) -> Option<Rc<RefCell<PlotController>>> {
        self.inner.borrow().controller.clone()
    }

    /// True when the controller has a binding of the right mouse button (the plot canvas keeps
    /// the browser's context menu away from the canvas only then).
    pub fn has_right_button_binding(&self) -> bool {
        self.has_button_binding(PlotterMouseButton::Right)
    }

    /// True when the controller binds a press of `button` (with any modifiers and click count).
    /// The plot canvas keeps the browser's own action of the extra buttons (Back, Forward) away
    /// from the canvas only while they are bound.
    pub fn has_button_binding(&self, button: PlotterMouseButton) -> bool {
        let Some(controller) = self.controller() else { return false };
        let Ok(controller) = controller.try_borrow() else { return true };
        controller.input_command_bindings().iter().any(|b| matches!(b.gesture(), PlotterInputGesture::MouseDown(g) if g.mouse_button == button))
    }

    /// The rectangle of the canvas the plot is drawn into, in CSS pixels (`None`, the default:
    /// the whole canvas).
    ///
    /// A layer given an area before any press does not have the keyboard until a press lands on
    /// it (see the type's KEYBOARD).
    pub fn set_area(&self, area: Option<PlotterRect>) {
        let mut inner = self.inner.borrow_mut();
        if inner.area != area {
            inner.area = area;
            inner.rebuild_requested = true;
        }
        if area.is_some() && !inner.bridge.seen_press {
            inner.bridge.has_keyboard = false;
        }
        drop(inner);
        self.request_redraw();
    }

    /// Gives the layer the keyboard (true) or takes it away (false): its bound keys act while the
    /// canvas has the focus. A press on the canvas decides again (on the plot: true; elsewhere:
    /// false).
    pub fn set_keyboard(&self, has_keyboard: bool) {
        let mut inner = self.inner.borrow_mut();
        inner.bridge.has_keyboard = has_keyboard;
        inner.bridge.seen_press = true;
    }

    /// True while the layer's keys act (see [`set_keyboard`](PlotLayer::set_keyboard)).
    pub fn has_keyboard(&self) -> bool {
        self.inner.borrow().bridge.has_keyboard
    }

    /// The view's area (C# `ClientArea`): the plot's rectangle on the canvas, CSS pixels.
    pub fn client_area(&self) -> PlotterRect {
        let inner = self.inner.borrow();
        client_area_of(&inner)
    }

    /// True (default false): the plot leaves the plain wheel to the page - a plot inside a long
    /// scrolling page then zooms only with Ctrl + wheel, a pinch and the keys.
    pub fn set_leave_wheel_to_page(&self, leave: bool) {
        self.inner.borrow_mut().leave_wheel_to_page = leave;
    }

    /// Whether the plot leaves the plain wheel to the page.
    pub fn leaves_wheel_to_page(&self) -> bool {
        self.inner.borrow().leave_wheel_to_page
    }

    /// How the plot's text - and the tracker's - is drawn (no C# counterpart): `TextRendering::COVERAGE`
    /// (THE DEFAULT; coverage text, the renderer finding the colour behind each text itself),
    /// `TextRendering::Outlines` (the glyph outlines filled by the vector renderer, as every
    /// shape), or coverage text for one background of the application's choice
    /// (`TextRendering::Coverage(CoverageBackground::Color(..))`).
    /// The rules: [`WebGpuRenderContext::set_text_rendering`]. Layout is the same either way. A
    /// change builds the scene again at the next frame (and asks for that frame).
    pub fn set_text_rendering(&self, rendering: TextRendering) {
        let changed = {
            let mut inner = self.inner.borrow_mut();
            let changed = inner.text_rendering != rendering;
            if changed {
                inner.text_rendering = rendering;
                inner.rebuild_requested = true;
            }
            changed
        };
        if changed {
            self.request_redraw();
        }
    }

    /// How the plot's text is drawn (see [`set_text_rendering`](PlotLayer::set_text_rendering)).
    pub fn text_rendering(&self) -> TextRendering {
        self.inner.borrow().text_rendering
    }

    /// The tracker's look (`None`: [`draw_default_tracker`]).
    pub fn set_tracker_look(&self, look: Option<TrackerLook>) {
        let mut inner = self.inner.borrow_mut();
        inner.tracker_look = look;
        inner.view.overlay_changed = true;
    }

    /// The zoom rectangle's look (`None`: [`draw_default_zoom_rectangle`]).
    pub fn set_zoom_rectangle_look(&self, look: Option<ZoomRectangleLook>) {
        let mut inner = self.inner.borrow_mut();
        inner.zoom_rectangle_look = look;
        inner.view.overlay_changed = true;
    }

    /// The tracker callback: called with the tracker's hit whenever it shows or moves, and with
    /// `None` when it hides - also when a new model or controller hides it (the tracker is still
    /// drawn in the canvas; draw nothing there with a look that draws nothing when the application
    /// shows its own). `None` (the default): no callback.
    pub fn set_tracker_callback(&self, callback: Option<TrackerCallback>) {
        self.inner.borrow_mut().on_tracker = callback;
    }

    /// Where cursor changes go (the plot canvas sets the canvas element's CSS cursor).
    pub fn set_cursor_handler(&self, handler: Option<CursorHandler>) {
        self.inner.borrow_mut().on_cursor = handler;
    }

    /// Where clipboard text goes (in a browser build the browser's clipboard by default).
    pub fn set_clipboard_handler(&self, handler: Option<ClipboardHandler>) {
        self.inner.borrow_mut().on_clipboard = handler;
    }

    /// The tracker shown now, if any.
    pub fn tracker(&self) -> Option<TrackerHitResult> {
        self.inner.borrow().view.tracker.clone()
    }

    /// The zoom rectangle shown now, if any.
    pub fn zoom_rectangle(&self) -> Option<PlotterRect> {
        self.inner.borrow().view.zoom_rectangle
    }

    /// The cursor the controller last asked for.
    pub fn cursor(&self) -> CursorType {
        self.inner.borrow().view.cursor
    }

    /// What the layer has done.
    pub fn stats(&self) -> PlotLayerStats {
        self.inner.borrow().stats
    }

    /// The model's last plot error at the last build of the scene (C# `GetLastPlotException`,
    /// as text): `None` when the plot drew without one.
    pub fn last_plot_error(&self) -> Option<String> {
        self.inner.borrow().last_plot_error.clone()
    }

    /// Builds the scene again at the next frame (and asks for that frame) - for a change the
    /// model does not know about (fonts registered, a look changed).
    pub fn invalidate(&self) {
        self.inner.borrow_mut().rebuild_requested = true;
        self.request_redraw();
    }

    fn request_redraw(&self) {
        let layers = self.inner.borrow().layers.clone();
        if let Some(layers) = layers {
            layers.request_redraw();
        }
    }

    /// The pointer left the plot's element (the plot canvas calls it from the element's
    /// `pointerleave`; a page that hosts the layer itself calls it the same way): the hover tracker
    /// hides.
    pub fn pointer_left(&self) {
        self.with_controller(|bridge, controller, view, _area, _leave| bridge.pointer_left(controller, view, ScreenPoint::new(f64::NAN, f64::NAN)));
    }

    /// Hands one canvas event to the controller (what the canvas host does with every input
    /// event; a self-test drives the plot through it too). True when the controller handled it.
    pub fn handle_input(&self, input: &CanvasInput) -> bool {
        self.inner.borrow_mut().stats.inputs += 1;
        let generation = self.model().try_read(|m| m.animation_generation());
        let handled = self.with_controller(|bridge, controller, view, area, leave| bridge.dispatch(controller, view, area, input, leave));
        if handled {
            self.inner.borrow_mut().stats.inputs_handled += 1;
        }
        // A command may have started an eased pan or zoom: it runs on THIS layer's clock (the layer drives the
        // model's animation clock from now on), and the driven clock runs from now on.
        self.take_clock_if_started(generation);
        self.drive_clock();
        handled
    }

    /// Takes the model's animation clock when the model started an animation since `generation`
    /// (several views of one model: the animation runs on the clock of the view the user acted on).
    fn take_clock_if_started(&self, generation: Option<u64>) {
        let Some(generation) = generation else { return };
        let Ok((view, last)) = self.inner.try_borrow().map(|i| (i.motion.view_id, i.motion.last_time)) else { return };
        let Some(last) = last else { return };
        let model = self.model();
        let _ = model.try_update(|m| {
            if m.animation_generation() != generation {
                m.take_animation_clock(view, last);
            }
        });
    }

    /// THE PLOT ANIMATIONS (`crate::animation`; no C# counterpart): a clock the layer RUNS while
    /// the model animates and PAUSES again when the last animation has ended - the plot canvas
    /// hands it its own clock, so that a still plot costs no frame on a canvas that idles while
    /// paused. `None` (the default): the layer never touches a clock; it draws the animations on
    /// whatever clock its canvas has (an application's own clock: pausing it holds the plot
    /// still, a seek shows what playing to that time shows).
    pub fn set_driven_clock(&self, clock: Option<CanvasClock>) {
        let mut inner = self.inner.borrow_mut();
        inner.motion.driven_clock = clock;
        inner.motion.running_for_plot = false;
    }

    /// The clock the layer runs while the model animates, if any.
    pub fn driven_clock(&self) -> Option<CanvasClock> {
        self.inner.borrow().motion.driven_clock.clone()
    }

    /// The layer's identity as a view of its model's animation clock (compare it with
    /// `PlotModel::animation_clock_driver()` to know whether this layer drives it).
    pub fn animation_view_id(&self) -> crate::animation::AnimationViewId {
        self.inner.borrow().motion.view_id
    }

    /// The application's own answer to "does the visitor ask for reduced motion" (a setting of
    /// the site) OVERRIDING the browser's, or `None` (the default) for the browser's
    /// `prefers-reduced-motion`. The layer hands the answer in force to its model before every
    /// frame (`PlotModel::set_prefers_reduced_motion(bool)`, which a model drawn elsewhere is given
    /// directly). While the answer is yes and the model's `animation.honour_reduced_motion` is set,
    /// nothing animates.
    pub fn set_reduced_motion_override(&self, answer: Option<bool>) {
        self.inner.borrow_mut().motion.reduced_motion_override = answer;
        self.request_redraw();
    }

    /// Plays the model's entrance again (`PlotModel::replay_entrance`) and asks for a frame.
    pub fn replay_entrance(&self) {
        let model = self.model();
        if model.try_update(|m| m.replay_entrance()).is_ok() {
            model.invalidate_plot(false);
        }
    }

    /// True while the model animates (`PlotModel::is_animating`).
    pub fn is_animating(&self) -> bool {
        self.model().try_read(|m| m.is_animating()).unwrap_or(false)
    }

    /// Hands the model the frame time of the canvas clock (seconds) before a frame is built - what
    /// the layer does at every frame it draws, with `frame.info.time`; a page or test that builds
    /// the scenes itself ([`build_scenes`](PlotLayer::build_scenes)) calls it first. The layer is
    /// one VIEW of the model's animation clock (`PlotModel::advance_animation_clock` with the
    /// layer's own identity): when it drives that clock its frame times move it; several layers
    /// (several plot canvases, each on its own clock) can show one model and every one shows the
    /// animations running. While the model keeps an animation, a new time of the model's clock
    /// builds the plot's scene again. With the model's animations off this hands over the time
    /// and changes nothing else.
    pub fn set_frame_time(&self, time: f64) {
        let model = self.model();
        let animated = model.try_read(|m| !m.animation.is_off() || m.has_animations()).unwrap_or(false);
        let (reduced, view) = {
            let Ok(mut inner) = self.inner.try_borrow_mut() else { return };
            let reduced = if animated { Some(inner.motion.prefers_reduced_motion()) } else { None };
            (reduced, inner.motion.view_id)
        };
        let kept_at = model
            .try_update(|m| {
                if let Some(reduced) = reduced {
                    m.set_prefers_reduced_motion(reduced);
                }
                m.advance_animation_clock(view, time);
                if m.has_animations() {
                    m.animation_time()
                } else {
                    None
                }
            })
            .ok()
            .flatten();
        let Ok(mut inner) = self.inner.try_borrow_mut() else { return };
        if let Some(at) = kept_at {
            if inner.motion.built_at != Some(at) {
                inner.rebuild_requested = true;
                inner.motion.built_at = Some(at);
            }
        }
        if time.is_finite() {
            inner.motion.last_time = Some(time);
        }
    }

    /// What a frame does at `time`, without a GPU (host tests): the frame time, the scenes, the
    /// driven clock.
    #[cfg(test)]
    pub(crate) fn frame_on_host(&self, time: f64, css_width: f64, css_height: f64) -> bool {
        self.set_frame_time(time);
        let built = self.build_scenes(css_width, css_height, 1.0);
        self.drive_clock();
        built
    }

    /// Runs or pauses the driven clock for the model's animations.
    fn drive_clock(&self) {
        let animating = self.is_animating();
        if let Ok(mut inner) = self.inner.try_borrow_mut() {
            inner.motion.drive_clock(animating);
        }
    }

    /// Runs one controller call with the layer's view, then hands the application what the call
    /// changed (tracker, cursor, clipboard). The layer's own state is taken out while the
    /// controller runs and every borrow of the layer is let go before the application's callbacks
    /// are called, so that a command, a look or a callback may use the layer. A call that comes
    /// while another one runs (from inside it) does nothing.
    fn with_controller(&self, call: impl FnOnce(&mut InputBridge, &mut PlotController, &mut LayerView<'_>, PlotterRect, bool) -> bool) -> bool {
        self.with_controller_then(true, call)
    }

    /// [`with_controller`](PlotLayer::with_controller); `request_frame` false when the caller
    /// draws the overlay itself right after (no extra frame).
    fn with_controller_then(&self, request_frame: bool, call: impl FnOnce(&mut InputBridge, &mut PlotController, &mut LayerView<'_>, PlotterRect, bool) -> bool) -> bool {
        let (controller, model, area, leave, generation, mut bridge, mut state) = {
            let Ok(mut guard) = self.inner.try_borrow_mut() else { return false };
            let inner = &mut *guard;
            let Some(controller) = inner.controller.clone() else { return false };
            let area = client_area_of(inner);
            let generation = inner.view_generation;
            (controller, inner.model.clone(), area, inner.leave_wheel_to_page, generation, std::mem::take(&mut inner.bridge), std::mem::take(&mut inner.view))
        };
        let handled = match controller.try_borrow_mut() {
            Ok(mut controller) => {
                let mut view = LayerView { model, client_area: area, state: &mut state };
                call(&mut bridge, &mut controller, &mut view, area, leave)
            }
            Err(_) => false,
        };
        let tracker_events = std::mem::take(&mut state.tracker_events);
        let cursor = state.cursor_changed.take();
        let clipboard = std::mem::take(&mut state.clipboard);
        let (on_tracker, on_cursor, on_clipboard, redraw) = {
            let Ok(mut inner) = self.inner.try_borrow_mut() else { return handled };
            // A changed tracker or zoom rectangle needs a frame (the canvas host asks for one after its own input
            // events; this call may come from elsewhere, a self-test or the pointer leaving the element).
            let redraw = if state.overlay_changed && request_frame { inner.layers.clone() } else { None };
            if inner.view_generation == generation {
                // A look set meanwhile marked the placeholder's overlay as changed: keep that.
                let placeholder = std::mem::replace(&mut inner.view, state);
                inner.view.overlay_changed |= placeholder.overlay_changed;
            }
            // Else a callback replaced the view state meanwhile (set_controller, set_model): the replacement
            // wins and what the controller left is dropped.
            inner.bridge = bridge;
            (inner.on_tracker.clone(), inner.on_cursor.clone(), inner.on_clipboard.clone(), redraw)
        };
        if let Some(layers) = redraw {
            layers.request_redraw();
        }
        if let Some(callback) = on_tracker {
            for event in &tracker_events {
                callback(event.as_ref());
            }
        }
        if let (Some(handler), Some(cursor)) = (on_cursor, cursor) {
            handler(cursor);
        }
        if let Some(handler) = on_clipboard {
            for text in &clipboard {
                handler(text);
            }
        }
        handled
    }

    /// Builds what changed for a canvas of `css_width` x `css_height` CSS pixels at
    /// `pixel_ratio` device pixels per CSS pixel, exactly as the next frame of that size would -
    /// the plot's scene after an invalidation, a resize or [`invalidate`](PlotLayer::invalidate),
    /// the overlay after the tracker or the zoom rectangle changed - without drawing anything (a
    /// page that lays out before its first frame, a test). After the plot's scene was built, a
    /// tracker in progress looks again at the pointer's last position (it follows the new view or
    /// data, or hides). False while the layer is busy.
    pub fn build_scenes(&self, css_width: f64, css_height: f64, pixel_ratio: f64) -> bool {
        let ratio = if pixel_ratio.is_finite() && pixel_ratio > 0.0 { pixel_ratio } else { 1.0 };
        let plan = {
            let Ok(mut guard) = self.inner.try_borrow_mut() else { return false };
            let inner = &mut *guard;
            inner.canvas_css = (css_width, css_height);
            let area = client_area_of(inner);
            let changed = inner.built_for != Some((area, ratio)) || inner.rebuild_requested || inner.model.is_invalidated();
            let mut plot = if changed { inner.plot.take() } else { None };
            if let Some(plot) = plot.as_mut() {
                plot.set_text_rendering(inner.text_rendering);
            }
            (area, changed, plot, inner.model.clone())
        };
        let (area, changed, plot, model) = plan;
        if changed {
            let Some(mut plot) = plot else { return false };
            let error = build_plot(&model, &mut plot, area, ratio);
            let gesture = {
                let Ok(mut inner) = self.inner.try_borrow_mut() else { return false };
                inner.plot = Some(plot);
                match error {
                    Ok(last) => {
                        inner.last_plot_error = last;
                        inner.built_for = Some((area, ratio));
                        inner.rebuild_requested = false;
                        inner.stats.scenes_built += 1;
                    }
                    // The model was busy: try again at the next frame.
                    Err(()) => return false,
                }
                inner.bridge.has_pointer_gesture()
            };
            if gesture {
                // The overlay is built right below, in this frame: no extra frame.
                self.with_controller_then(false, |bridge, controller, view, _area, _leave| {
                    bridge.refresh(controller, view);
                    false
                });
            }
        }
        self.build_overlay(area, ratio, changed);
        true
    }

    /// Records the tracker and the zoom rectangle into the overlay scene when they changed (or the
    /// plot was rebuilt). The looks run while the layer holds no borrow of itself.
    fn build_overlay(&self, area: PlotterRect, ratio: f64, plot_changed: bool) {
        let (mut overlay, tracker, zoom_rectangle, tracker_look, zoom_rectangle_look, model) = {
            let Ok(mut inner) = self.inner.try_borrow_mut() else { return };
            if !plot_changed && !inner.view.overlay_changed {
                return;
            }
            let Some(mut overlay) = inner.overlay.take() else { return };
            inner.view.overlay_changed = false;
            // The overlay's text as the plot's.
            overlay.set_text_rendering(inner.text_rendering);
            overlay.begin(ratio);
            (overlay, inner.view.tracker.clone(), inner.view.zoom_rectangle, inner.tracker_look.clone(), inner.zoom_rectangle_look.clone(), inner.model.clone())
        };
        let drawn = if tracker.is_none() && zoom_rectangle.is_none() {
            false
        } else {
            let ctx = model
                .try_read(|model| OverlayContext {
                    client_area: area,
                    plot_area: model.plot_area(),
                    font: model.default_font.clone(),
                    font_size: if model.default_font_size > 0.0 { model.default_font_size } else { 12.0 },
                    text_color: model.text_color,
                })
                .unwrap_or_else(|| OverlayContext { client_area: area, plot_area: area, ..OverlayContext::default() });
            overlay.push_clip(area);
            if let Some(rect) = zoom_rectangle {
                match &zoom_rectangle_look {
                    Some(look) => look(&mut overlay, rect, &ctx),
                    None => draw_default_zoom_rectangle(&mut overlay, rect, &ctx),
                }
            }
            if let Some(hit) = &tracker {
                match &tracker_look {
                    Some(look) => look(&mut overlay, hit, &ctx),
                    None => draw_default_tracker(&mut overlay, hit, &ctx),
                }
            }
            overlay.pop_clip();
            // A look that left a clip open must not leave the overlay's scene unbalanced.
            overlay.clean_up();
            // An overlay error (no font for the tracker text) is not the plot's: it shows on the console
            // of a browser build only.
            if let Some(error) = overlay.take_error() {
                report_overlay_error(&error.to_string());
            }
            true
        };
        if let Ok(mut inner) = self.inner.try_borrow_mut() {
            inner.overlay = Some(overlay);
            if drawn {
                inner.stats.overlays_built += 1;
            }
        }
    }

    /// What the Animation crate's renderer reported for the PLOT's scene at the last frame the layer
    /// drew (`RenderStats`: draws, culled, cache hits and misses, vertices, passes, the CPU time of
    /// the frame's geometry and encoding - and the GPU time when the renderer measures it); `None`
    /// before the first frame on a canvas (and always on the host, where nothing is drawn). The
    /// overlay's small scene is not counted. For a page that wants to know what its plot costs.
    pub fn last_render_stats(&self) -> Option<RenderStats> {
        self.inner.borrow().last_render_stats
    }

    /// What the plot's scene and the overlay's scene recorded at their last build.
    pub fn scene_stats(&self) -> (crate::rendering::WebGpuRenderStats, crate::rendering::WebGpuRenderStats) {
        let inner = self.inner.borrow();
        (inner.plot.as_ref().map(|p| p.stats()).unwrap_or_default(), inner.overlay.as_ref().map(|o| o.stats()).unwrap_or_default())
    }

    /// The texts the plot's and the overlay's scenes drew at their last build, with the rendering
    /// each was handed to its scene with (tests).
    #[cfg(test)]
    pub(crate) fn drawn_texts(&self) -> (DrawnTexts, DrawnTexts) {
        let inner = self.inner.borrow();
        (inner.plot.as_ref().map(|p| p.drawn_texts().to_vec()).unwrap_or_default(), inner.overlay.as_ref().map(|o| o.drawn_texts().to_vec()).unwrap_or_default())
    }

    /// The clips the overlay's scene left open at its last build (tests: always 0).
    #[cfg(test)]
    pub(crate) fn overlay_clip_depth(&self) -> usize {
        self.inner.borrow().overlay.as_ref().map_or(0, |o| o.clip_count())
    }

    /// True when the plot's renderer sizes its internal targets to the plot's drawing (N plots
    /// on one canvas would otherwise cost N canvas-sized targets): a layer
    /// with an area of its own does; one that fills the canvas draws with canvas-sized targets.
    pub fn uses_content_sized_targets(&self) -> bool {
        self.inner.borrow().area.is_some()
    }

    /// Builds what changed and records the kept scenes over the frame's view.
    fn draw(&self, frame: &mut CanvasFrame<'_>) {
        let info = frame.info;
        self.set_frame_time(info.time);
        // A scene that could not be built now (the model was busy) is built at the next frame: this one draws the
        // scene the layer kept, so that a frame never shows blank.
        let _built = self.build_scenes(info.css_width, info.css_height, info.surface_ratio());
        // The animations decide whether the plot's own clock keeps running.
        self.drive_clock();
        let Ok(mut guard) = self.inner.try_borrow_mut() else { return };
        let inner = &mut *guard;
        let (context, target_format) = (frame.context, frame.target.format);
        let content_sized = inner.area.is_some();
        // What lies under the layer where it leaves the canvas's texture transparent, for coverage text with the
        // automatic background: the page through a transparent canvas, or the canvas's opaque clear colour.
        let backdrop = TextBackdrop::of_canvas_frame(frame);
        if let Some(plot) = &inner.plot {
            let plot_renderer = inner.plot_renderer.get_or_insert_with(|| OffscreenRenderer::new(context, target_format));
            // A plot on a part of the canvas: the renderer's internal targets (4x colour + stencil per nesting
            // level) follow the plot's drawing instead of covering the whole canvas.
            plot_renderer.set_content_sized_targets(content_sized);
            plot_renderer.set_text_backdrop(backdrop);
            inner.last_render_stats = Some(plot_renderer.render(frame.context, frame.encoder, frame.view, info.width, info.height, plot.scene()));
        }
        if let Some(overlay) = inner.overlay.as_ref().filter(|o| !o.scene().is_empty()) {
            let overlay_renderer = inner.overlay_renderer.get_or_insert_with(|| {
                let mut r = OffscreenRenderer::new(context, target_format);
                // The overlay is small: its targets follow its content, not the canvas.
                r.set_content_sized_targets(true);
                r
            });
            // The tracker's text over its own box (nearly opaque: a background the renderer takes); elsewhere over
            // the canvas's backdrop.
            overlay_renderer.set_text_backdrop(backdrop);
            overlay_renderer.render(frame.context, frame.encoder, frame.view, info.width, info.height, overlay.scene());
        }
        inner.stats.frames_drawn += 1;
    }
}

/// Hides the tracker and the zoom rectangle (a new model or controller); the tracker callback to
/// tell when a tracker was shown (called by [`tell_tracker_hidden`] once the layer is let go).
fn reset_view(inner: &mut Inner) -> Option<TrackerCallback> {
    let shown = inner.view.tracker.is_some();
    inner.view = ViewState { overlay_changed: true, ..ViewState::default() };
    inner.view_generation += 1;
    if shown {
        inner.on_tracker.clone()
    } else {
        None
    }
}

/// Tells the application's tracker callback that the tracker hid (an HTML tooltip built
/// from it would otherwise stay up). Called while the layer holds no borrow of itself.
fn tell_tracker_hidden(callback: Option<TrackerCallback>) {
    if let Some(callback) = callback {
        callback(None);
    }
}

/// The layer's rectangle: its area, or the whole canvas as the last frame measured it.
fn client_area_of(inner: &Inner) -> PlotterRect {
    inner.area.unwrap_or(PlotterRect::new(0.0, 0.0, inner.canvas_css.0, inner.canvas_css.1))
}

/// Updates the model when it was invalidated and records it into the plot scene (the layer is
/// not borrowed meanwhile: the model's closures may use it). `Ok(last plot error)`, or `Err` when
/// the model was borrowed just now (nothing recorded; the next frame tries again).
fn build_plot(model: &SharedPlotModel, plot: &mut WebGpuRenderContext, area: PlotterRect, ratio: f64) -> Result<Option<String>, ()> {
    model.update_if_invalidated();
    let Ok(mut model) = model.try_borrow_mut() else { return Err(()) };
    plot.begin(ratio);
    // Geometry drawn outside every clip is still bounded by the plot's rectangle (the context's safety net).
    plot.set_visible_area(Some(area));
    // The host's part (C#: the view clears with the model's background).
    if model.background.is_visible() {
        plot.draw_rectangle(area, model.background, PlotterColors::UNDEFINED, 0.0, EdgeRenderingMode::PreferSharpness);
    }
    model.render(plot, area);
    Ok(model.get_last_plot_error().map(|e| e.to_string()))
}

impl CanvasRenderer for PlotLayer {
    fn prepare(&mut self, context: &GpuContext, target: &CanvasTarget) {
        let mut inner = self.inner.borrow_mut();
        inner.plot_renderer = Some(OffscreenRenderer::new(context, target.format));
        inner.overlay_renderer = None;
        inner.rebuild_requested = true;
    }

    fn render(&mut self, frame: &mut CanvasFrame<'_>) {
        self.draw(frame);
    }

    fn input(&mut self, input: &CanvasInput) {
        self.handle_input(input);
    }

    fn claims_key(&mut self, code: &str, modifiers: ModifierKeys) -> bool {
        let Ok(inner) = self.inner.try_borrow() else { return false };
        let Some(controller) = &inner.controller else { return false };
        let Ok(controller) = controller.try_borrow() else { return false };
        inner.bridge.claims_key(&controller, code, modifiers)
    }

    /// Claims the wheel only where it would act: on the layer's rectangle over an axis that zooms
    /// (inside the plot area, or over an axis), not over the title, the padding or an outside legend.
    fn claims_wheel(&mut self, x: f64, y: f64, modifiers: ModifierKeys) -> bool {
        let Ok(inner) = self.inner.try_borrow() else { return true };
        let Some(controller) = &inner.controller else { return false };
        let Ok(controller) = controller.try_borrow() else { return true };
        InputBridge::claims_wheel(&controller, &inner.model, client_area_of(&inner), x, y, modifiers, inner.leave_wheel_to_page)
    }
}

#[cfg(target_arch = "wasm32")]
fn default_clipboard_handler() -> Option<ClipboardHandler> {
    Some(Rc::new(super::web::write_clipboard_text))
}

#[cfg(not(target_arch = "wasm32"))]
fn default_clipboard_handler() -> Option<ClipboardHandler> {
    None
}

#[cfg(target_arch = "wasm32")]
fn report_overlay_error(message: &str) {
    super::web::console_warn(&format!("plot overlay: {message}"));
}

#[cfg(not(target_arch = "wasm32"))]
fn report_overlay_error(_message: &str) {}
