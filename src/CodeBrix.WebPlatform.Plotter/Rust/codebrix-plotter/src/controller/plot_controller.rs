//! `PlotController`: gestures to commands, and the manipulators in progress (C#
//! `ControllerBase` + `PlotController` + `ControllerExtensions`).

use std::fmt;

use super::{InputCommandBinding, IntoViewCommand, ManipulatorBase, PlotView, ViewCommand};
use crate::input::{
    PlotterInputEventArgs, PlotterInputGesture, PlotterKey, PlotterKeyEventArgs, PlotterKeyGesture, PlotterModifierKeys, PlotterMouseButton, PlotterMouseDownEventArgs,
    PlotterMouseDownGesture, PlotterMouseEnterGesture, PlotterMouseEventArgs, PlotterMouseWheelEventArgs, PlotterMouseWheelGesture, PlotterTouchEventArgs,
    PlotterTouchGesture,
};
use crate::PlotterError;

/// A mouse manipulator in the controller's lists.
pub type MouseManipulatorBox = Box<dyn ManipulatorBase<PlotterMouseEventArgs>>;
/// A touch manipulator in the controller's lists.
pub type TouchManipulatorBox = Box<dyn ManipulatorBase<PlotterTouchEventArgs>>;

/// The arguments of any event, for [`PlotController::handle_gesture`] (C# passes the base class
/// `PlotterInputEventArgs`).
#[derive(Debug)]
pub enum PlotterInputEvent<'a> {
    /// A press.
    MouseDown(&'a mut PlotterMouseDownEventArgs),
    /// Any other mouse event.
    Mouse(&'a mut PlotterMouseEventArgs),
    /// A wheel turn.
    MouseWheel(&'a mut PlotterMouseWheelEventArgs),
    /// A key press.
    Key(&'a mut PlotterKeyEventArgs),
    /// A touch.
    Touch(&'a mut PlotterTouchEventArgs),
}

/// Turns a view's input events into commands (C# `PlotController`, with `ControllerBase` and
/// `ControllerExtensions`): a list of gesture-to-command BINDINGS, and the MANIPULATORS of the
/// gestures in progress (a drag, a hover, a touch).
///
/// A view hands every event to the matching `handle_*` method with itself as the
/// [`PlotView`]; each returns whether a command or manipulator HANDLED the event (the view then
/// stops the browser's default action). Pointer moves go to `handle_mouse_move` whether or not
/// a button is down; `handle_mouse_enter` / `handle_mouse_leave` when the pointer enters or
/// leaves the view (hover tracking needs them).
///
/// THE DEFAULT BINDINGS ARE A WEB TABLE ([`PlotController::new`]):
///
/// | Gesture | Command |
/// | --- | --- |
/// | pointer over the plot (mouse enter, no modifier) | HoverSnapTrack |
/// | left drag | PanAt |
/// | Shift + left drag | ZoomRectangle |
/// | left double-click | ResetAt |
/// | wheel / Ctrl + wheel | ZoomWheel / ZoomWheelFine |
/// | touch | PanZoomTrackByTouch |
/// | A, Home | Reset |
/// | arrows / Ctrl + arrows | PanLeft ... / PanLeftFine ... |
/// | Add, Subtract / Ctrl + Add, Ctrl + Subtract | ZoomIn, ZoomOut / ZoomInFine, ZoomOutFine |
///
/// The right, middle and extra buttons and PageUp / PageDown are left to the browser. The .NET
/// library's table is one call away: [`PlotController::with_desktop_bindings`] /
/// [`PlotController::bind_desktop_defaults`].
pub struct PlotController {
    input_command_bindings: Vec<InputCommandBinding>,
    mouse_down_manipulators: Vec<MouseManipulatorBox>,
    mouse_hover_manipulators: Vec<MouseManipulatorBox>,
    touch_manipulators: Vec<TouchManipulatorBox>,
}

impl Default for PlotController {
    /// The web default bindings, as [`PlotController::new`].
    fn default() -> PlotController {
        PlotController::new()
    }
}

impl fmt::Debug for PlotController {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("PlotController")
            .field("input_command_bindings", &self.input_command_bindings.iter().map(|b| b.to_string()).collect::<Vec<_>>())
            .field("mouse_down_manipulators", &self.mouse_down_manipulators.len())
            .field("mouse_hover_manipulators", &self.mouse_hover_manipulators.len())
            .field("touch_manipulators", &self.touch_manipulators.len())
            .finish()
    }
}

impl PlotController {
    /// A controller with the WEB default bindings (see the type's table; C# `new
    /// PlotController()` has the desktop table - [`PlotController::with_desktop_bindings`]).
    pub fn new() -> PlotController {
        let mut c = PlotController::without_bindings();
        c.bind_web_defaults();
        c
    }

    /// A controller with the .NET library's default bindings, less CopyCode and Shake (C# `new
    /// PlotController()`).
    pub fn with_desktop_bindings() -> PlotController {
        let mut c = PlotController::without_bindings();
        c.bind_desktop_defaults();
        c
    }

    /// A controller with no binding at all (C# `ControllerBase`).
    pub fn without_bindings() -> PlotController {
        PlotController {
            input_command_bindings: Vec::new(),
            mouse_down_manipulators: Vec::new(),
            mouse_hover_manipulators: Vec::new(),
            touch_manipulators: Vec::new(),
        }
    }

    /// The bindings, in the order they were made (C# `InputCommandBindings`). Change them with
    /// the `bind_*` / `unbind_*` methods.
    pub fn input_command_bindings(&self) -> &[InputCommandBinding] {
        &self.input_command_bindings
    }

    /// The command bound to a gesture, if any.
    pub fn get_command(&self, gesture: &PlotterInputGesture) -> Option<&ViewCommand> {
        self.input_command_bindings.iter().find(|b| b.gesture() == gesture).map(|b| b.command())
    }

    /// The number of mouse manipulators in progress (button down) (C# `MouseDownManipulators`).
    pub fn mouse_down_manipulator_count(&self) -> usize {
        self.mouse_down_manipulators.len()
    }

    /// The number of hover manipulators in progress (C# `MouseHoverManipulators`).
    pub fn mouse_hover_manipulator_count(&self) -> usize {
        self.mouse_hover_manipulators.len()
    }

    /// The number of touch manipulators in progress (C# `TouchManipulators`).
    pub fn touch_manipulator_count(&self) -> usize {
        self.touch_manipulators.len()
    }

    // ---- the entry points a view calls -------------------------------------------------------

    /// A button was pressed (C# `HandleMouseDown`): runs the command bound to the press's
    /// button, modifiers and click count. Returns whether it was handled.
    pub fn handle_mouse_down(&mut self, view: &mut dyn PlotView, args: &mut PlotterMouseDownEventArgs) -> bool {
        let gesture = PlotterInputGesture::MouseDown(PlotterMouseDownGesture::new(args.changed_button, args.modifier_keys, args.click_count));
        self.handle_gesture(view, &gesture, PlotterInputEvent::MouseDown(args))
    }

    /// The pointer moved, with or without a button down (C# `HandleMouseMove`): every mouse and
    /// hover manipulator in progress gets the move. Returns whether it was handled.
    pub fn handle_mouse_move(&mut self, view: &mut dyn PlotView, args: &mut PlotterMouseEventArgs) -> bool {
        for m in self.mouse_down_manipulators.iter_mut() {
            m.delta(view, args);
        }
        for m in self.mouse_hover_manipulators.iter_mut() {
            m.delta(view, args);
        }
        args.handled
    }

    /// A button was released (C# `HandleMouseUp`): every mouse manipulator in progress completes
    /// and is dropped. Returns whether it was handled.
    pub fn handle_mouse_up(&mut self, view: &mut dyn PlotView, args: &mut PlotterMouseEventArgs) -> bool {
        let manipulators = std::mem::take(&mut self.mouse_down_manipulators);
        for mut m in manipulators {
            m.completed(view, args);
        }
        args.handled
    }

    /// The pointer entered the view (C# `HandleMouseEnter`): runs the command bound to the
    /// mouse-enter gesture with these modifiers (the hover trackers). Returns whether it was
    /// handled. A hover still in progress (an enter without its leave) is completed first, so a
    /// view that misses a leave never stacks hover trackers.
    ///
    /// DELIBERATE DIFFERENCE: when nothing is bound to the enter gesture with the modifiers held
    /// (a pointer that comes in while Shift or Ctrl happens to be down), the binding of the enter
    /// gesture WITHOUT modifiers runs - so the web table's hover tracker does not depend on the
    /// keys held on entry. A binding for those exact modifiers still wins. The desktop preset
    /// binds no enter gesture (as .NET), so it is not touched by this.
    pub fn handle_mouse_enter(&mut self, view: &mut dyn PlotView, args: &mut PlotterMouseEventArgs) -> bool {
        for mut m in std::mem::take(&mut self.mouse_hover_manipulators) {
            m.completed(view, &mut PlotterMouseEventArgs::new(args.position, args.modifier_keys));
        }
        let mut gesture = PlotterInputGesture::MouseEnter(PlotterMouseEnterGesture::new(args.modifier_keys));
        if self.get_command(&gesture).is_none() {
            gesture = PlotterInputGesture::MouseEnter(PlotterMouseEnterGesture::new(PlotterModifierKeys::NONE));
        }
        self.handle_gesture(view, &gesture, PlotterInputEvent::Mouse(args))
    }

    /// The browser CANCELLED the pointer of a press in progress (no C# counterpart; a
    /// `pointercancel`, a lost pointer capture): every mouse manipulator ends WITHOUT acting (a
    /// zoom rectangle does not zoom; what a pan already moved stays) and is dropped; the zoom
    /// rectangle is hidden and the cursor reset. Hover tracking goes on. Returns whether a
    /// manipulator was in progress.
    pub fn handle_mouse_cancel(&mut self, view: &mut dyn PlotView, args: &mut PlotterMouseEventArgs) -> bool {
        let manipulators = std::mem::take(&mut self.mouse_down_manipulators);
        if manipulators.is_empty() {
            return false;
        }
        for mut m in manipulators {
            m.cancelled(view, args);
        }
        view.hide_zoom_rectangle();
        view.set_cursor_type(crate::CursorType::Default);
        true
    }

    /// The browser CANCELLED the touch in progress (no C# counterpart): every touch manipulator
    /// ends without acting (its tracker hides; what it panned or zoomed stays) and is dropped.
    /// Returns whether a touch was in progress.
    pub fn handle_touch_cancelled(&mut self, view: &mut dyn PlotView, args: &mut PlotterTouchEventArgs) -> bool {
        let manipulators = std::mem::take(&mut self.touch_manipulators);
        if manipulators.is_empty() {
            return false;
        }
        for mut m in manipulators {
            m.cancelled(view, args);
        }
        true
    }

    /// The plot changed under the gestures in progress (no C# counterpart: a key pan, a
    /// programmatic zoom, new data, a new size): the press and hover manipulators look again at
    /// the pointer's last position (`args`) - a tracker moves to what is there now, or hides.
    /// Call it after the model was updated and laid out (after drawing). Nothing here
    /// invalidates the plot.
    pub fn refresh_mouse_manipulators(&mut self, view: &mut dyn PlotView, args: &mut PlotterMouseEventArgs) {
        for m in self.mouse_down_manipulators.iter_mut() {
            m.refresh(view, args);
        }
        for m in self.mouse_hover_manipulators.iter_mut() {
            m.refresh(view, args);
        }
    }

    /// The touch twin of [`refresh_mouse_manipulators`](PlotController::refresh_mouse_manipulators):
    /// the touch manipulators look again at the touch's last position (`args`).
    pub fn refresh_touch_manipulators(&mut self, view: &mut dyn PlotView, args: &mut PlotterTouchEventArgs) {
        for m in self.touch_manipulators.iter_mut() {
            m.refresh(view, args);
        }
    }

    /// The pointer left the view (C# `HandleMouseLeave`): every hover manipulator completes and
    /// is dropped. Returns whether it was handled.
    pub fn handle_mouse_leave(&mut self, view: &mut dyn PlotView, args: &mut PlotterMouseEventArgs) -> bool {
        let manipulators = std::mem::take(&mut self.mouse_hover_manipulators);
        for mut m in manipulators {
            m.completed(view, args);
        }
        args.handled
    }

    /// The wheel turned (C# `HandleMouseWheel`): runs the command bound to the wheel with these
    /// modifiers. Returns whether it was handled.
    pub fn handle_mouse_wheel(&mut self, view: &mut dyn PlotView, args: &mut PlotterMouseWheelEventArgs) -> bool {
        let gesture = PlotterInputGesture::MouseWheel(PlotterMouseWheelGesture::new(args.modifier_keys));
        self.handle_gesture(view, &gesture, PlotterInputEvent::MouseWheel(args))
    }

    /// A touch started (C# `HandleTouchStarted`): runs the touch binding. Returns whether it was
    /// handled. A touch still in progress (a start without its completion) is completed first.
    pub fn handle_touch_started(&mut self, view: &mut dyn PlotView, args: &mut PlotterTouchEventArgs) -> bool {
        for mut m in std::mem::take(&mut self.touch_manipulators) {
            m.completed(view, &mut PlotterTouchEventArgs::at(args.position));
        }
        let gesture = PlotterInputGesture::Touch(PlotterTouchGesture);
        self.handle_gesture(view, &gesture, PlotterInputEvent::Touch(args))
    }

    /// The touches moved (C# `HandleTouchDelta`): every touch manipulator in progress gets the
    /// move. Build `args` with [`PlotterTouchEventArgs::from_touches`]. Returns whether it was
    /// handled.
    pub fn handle_touch_delta(&mut self, view: &mut dyn PlotView, args: &mut PlotterTouchEventArgs) -> bool {
        for m in self.touch_manipulators.iter_mut() {
            m.delta(view, args);
        }
        args.handled
    }

    /// The touch ended (C# `HandleTouchCompleted`): every touch manipulator completes and is
    /// dropped. Returns whether it was handled.
    pub fn handle_touch_completed(&mut self, view: &mut dyn PlotView, args: &mut PlotterTouchEventArgs) -> bool {
        let manipulators = std::mem::take(&mut self.touch_manipulators);
        for mut m in manipulators {
            m.completed(view, args);
        }
        args.handled
    }

    /// A key was pressed (C# `HandleKeyDown`): runs the command bound to the key and modifiers.
    /// Returns whether it was handled.
    pub fn handle_key_down(&mut self, view: &mut dyn PlotView, args: &mut PlotterKeyEventArgs) -> bool {
        let gesture = PlotterInputGesture::Key(PlotterKeyGesture::new(args.key, args.modifier_keys));
        self.handle_gesture(view, &gesture, PlotterInputEvent::Key(args))
    }

    /// Runs the command bound to a gesture with the event's arguments (C# `HandleGesture`).
    /// Returns whether the event was handled; false when nothing is bound or the command does not
    /// take these arguments.
    pub fn handle_gesture(&mut self, view: &mut dyn PlotView, gesture: &PlotterInputGesture, args: PlotterInputEvent<'_>) -> bool {
        let Some(command) = self.get_command(gesture).cloned() else {
            return handled_of(&args);
        };
        match (command, args) {
            (ViewCommand::MouseDown(c), PlotterInputEvent::MouseDown(a)) => {
                c.execute(view, self, a);
                a.handled
            }
            (ViewCommand::Mouse(c), PlotterInputEvent::MouseDown(a)) => {
                c.execute(view, self, &mut a.mouse);
                a.handled
            }
            (ViewCommand::Mouse(c), PlotterInputEvent::Mouse(a)) => {
                c.execute(view, self, a);
                a.handled
            }
            (ViewCommand::Mouse(c), PlotterInputEvent::MouseWheel(a)) => {
                c.execute(view, self, &mut a.mouse);
                a.handled
            }
            (ViewCommand::MouseWheel(c), PlotterInputEvent::MouseWheel(a)) => {
                c.execute(view, self, a);
                a.handled
            }
            (ViewCommand::Key(c), PlotterInputEvent::Key(a)) => {
                c.execute(view, self, a);
                a.handled
            }
            (ViewCommand::Touch(c), PlotterInputEvent::Touch(a)) => {
                c.execute(view, self, a);
                a.handled
            }
            (_, args) => handled_of(&args),
        }
    }

    // ---- manipulators -------------------------------------------------------------------------

    /// Starts a mouse manipulator for a press and keeps it until the button is released (C#
    /// `AddMouseManipulator`).
    pub fn add_mouse_manipulator(&mut self, view: &mut dyn PlotView, mut manipulator: MouseManipulatorBox, args: &mut PlotterMouseDownEventArgs) {
        manipulator.started(view, &mut args.mouse);
        self.mouse_down_manipulators.push(manipulator);
    }

    /// Starts a hover manipulator and keeps it until the pointer leaves the view (C#
    /// `AddHoverManipulator`).
    pub fn add_hover_manipulator(&mut self, view: &mut dyn PlotView, mut manipulator: MouseManipulatorBox, args: &mut PlotterMouseEventArgs) {
        manipulator.started(view, args);
        self.mouse_hover_manipulators.push(manipulator);
    }

    /// Starts a touch manipulator and keeps it until the touch ends (C# `AddTouchManipulator`).
    pub fn add_touch_manipulator(&mut self, view: &mut dyn PlotView, mut manipulator: TouchManipulatorBox, args: &mut PlotterTouchEventArgs) {
        manipulator.started(view, args);
        self.touch_manipulators.push(manipulator);
    }

    // ---- binding ------------------------------------------------------------------------------

    /// Binds a command to a gesture (C# `Bind(gesture, command)`), replacing the gesture's
    /// earlier command; an error when the command cannot take the gesture's events (a key
    /// command on a mouse gesture ...). The typed `bind_*` methods cannot fail.
    pub fn bind(&mut self, gesture: impl Into<PlotterInputGesture>, command: impl Into<ViewCommand>) -> Result<(), PlotterError> {
        let binding = InputCommandBinding::new(gesture, command)?;
        self.input_command_bindings.retain(|b| b.gesture() != binding.gesture());
        self.input_command_bindings.push(binding);
        Ok(())
    }

    fn bind_checked(&mut self, gesture: PlotterInputGesture, command: ViewCommand) {
        // The typed methods only pair a gesture with a command that fits it.
        if let Ok(binding) = InputCommandBinding::new(gesture, command) {
            self.input_command_bindings.retain(|b| b.gesture() != binding.gesture());
            self.input_command_bindings.push(binding);
        }
    }

    /// Binds a single click of a button with no modifier (C# `BindMouseDown(button, command)`).
    pub fn bind_mouse_down(&mut self, button: PlotterMouseButton, command: impl IntoViewCommand<PlotterMouseDownEventArgs>) {
        self.bind_mouse_down_clicks(button, PlotterModifierKeys::NONE, 1, command);
    }

    /// Binds a single click of a button with modifiers (C# `BindMouseDown(button, modifiers,
    /// command)`).
    pub fn bind_mouse_down_modifiers(&mut self, button: PlotterMouseButton, modifiers: PlotterModifierKeys, command: impl IntoViewCommand<PlotterMouseDownEventArgs>) {
        self.bind_mouse_down_clicks(button, modifiers, 1, command);
    }

    /// Binds a button with modifiers and a click count (C# `BindMouseDown(button, modifiers,
    /// clickCount, command)`).
    pub fn bind_mouse_down_clicks(&mut self, button: PlotterMouseButton, modifiers: PlotterModifierKeys, click_count: u32, command: impl IntoViewCommand<PlotterMouseDownEventArgs>) {
        let g = PlotterMouseDownGesture::new(button, modifiers, click_count).into();
        self.bind_checked(g, command.into_view_command());
    }

    /// Binds a key with no modifier (C# `BindKeyDown(key, command)`).
    pub fn bind_key_down(&mut self, key: PlotterKey, command: impl IntoViewCommand<PlotterKeyEventArgs>) {
        self.bind_key_down_modifiers(key, PlotterModifierKeys::NONE, command);
    }

    /// Binds a key with modifiers (C# `BindKeyDown(key, modifiers, command)`).
    pub fn bind_key_down_modifiers(&mut self, key: PlotterKey, modifiers: PlotterModifierKeys, command: impl IntoViewCommand<PlotterKeyEventArgs>) {
        self.bind_checked(PlotterKeyGesture::new(key, modifiers).into(), command.into_view_command());
    }

    /// Binds the pointer entering the view with no modifier: the hover commands (C#
    /// `BindMouseEnter(command)`).
    pub fn bind_mouse_enter(&mut self, command: impl IntoViewCommand<PlotterMouseEventArgs>) {
        self.bind_mouse_enter_modifiers(PlotterModifierKeys::NONE, command);
    }

    /// Binds the pointer entering the view with modifiers (C# `Bind(new
    /// PlotterMouseEnterGesture(modifiers), command)`).
    pub fn bind_mouse_enter_modifiers(&mut self, modifiers: PlotterModifierKeys, command: impl IntoViewCommand<PlotterMouseEventArgs>) {
        self.bind_checked(PlotterMouseEnterGesture::new(modifiers).into(), command.into_view_command());
    }

    /// Binds the wheel with no modifier (C# `BindMouseWheel(command)`).
    pub fn bind_mouse_wheel(&mut self, command: impl IntoViewCommand<PlotterMouseWheelEventArgs>) {
        self.bind_mouse_wheel_modifiers(PlotterModifierKeys::NONE, command);
    }

    /// Binds the wheel with modifiers (C# `BindMouseWheel(modifiers, command)`).
    pub fn bind_mouse_wheel_modifiers(&mut self, modifiers: PlotterModifierKeys, command: impl IntoViewCommand<PlotterMouseWheelEventArgs>) {
        self.bind_checked(PlotterMouseWheelGesture::new(modifiers).into(), command.into_view_command());
    }

    /// Binds the touch gesture, replacing the one touch binding (C# `BindTouchDown(command)`).
    pub fn bind_touch_down(&mut self, command: impl IntoViewCommand<PlotterTouchEventArgs>) {
        self.bind_checked(PlotterTouchGesture.into(), command.into_view_command());
    }

    // ---- unbinding ----------------------------------------------------------------------------

    /// Removes the binding of a gesture (C# `Unbind(gesture)`).
    pub fn unbind_gesture(&mut self, gesture: impl Into<PlotterInputGesture>) {
        let gesture = gesture.into();
        self.input_command_bindings.retain(|b| *b.gesture() != gesture);
    }

    /// Removes every binding of a command (C# `Unbind(command)`), e.g.
    /// `unbind_command(PlotCommands::reset())`.
    pub fn unbind_command(&mut self, command: impl Into<ViewCommand>) {
        let id = command.into().id();
        self.input_command_bindings.retain(|b| b.command().id() != id);
    }

    /// Removes every binding (C# `UnbindAll()`).
    pub fn unbind_all(&mut self) {
        self.input_command_bindings.clear();
    }

    /// Removes the binding of a single click of a button with no modifier (C#
    /// `UnbindMouseDown(button)`).
    pub fn unbind_mouse_down(&mut self, button: PlotterMouseButton) {
        self.unbind_mouse_down_clicks(button, PlotterModifierKeys::NONE, 1);
    }

    /// Removes the binding of a single click of a button with modifiers (C#
    /// `UnbindMouseDown(button, modifiers)`).
    pub fn unbind_mouse_down_modifiers(&mut self, button: PlotterMouseButton, modifiers: PlotterModifierKeys) {
        self.unbind_mouse_down_clicks(button, modifiers, 1);
    }

    /// Removes the binding of a button with modifiers and a click count (C#
    /// `UnbindMouseDown(button, modifiers, clickCount)`).
    pub fn unbind_mouse_down_clicks(&mut self, button: PlotterMouseButton, modifiers: PlotterModifierKeys, click_count: u32) {
        self.unbind_gesture(PlotterMouseDownGesture::new(button, modifiers, click_count));
    }

    /// Removes the binding of a key with no modifier (C# `UnbindKeyDown(key)`).
    pub fn unbind_key_down(&mut self, key: PlotterKey) {
        self.unbind_key_down_modifiers(key, PlotterModifierKeys::NONE);
    }

    /// Removes the binding of a key with modifiers (C# `UnbindKeyDown(key, modifiers)`).
    pub fn unbind_key_down_modifiers(&mut self, key: PlotterKey, modifiers: PlotterModifierKeys) {
        self.unbind_gesture(PlotterKeyGesture::new(key, modifiers));
    }

    /// Removes the binding of the pointer entering with no modifier (C# `UnbindMouseEnter()`).
    pub fn unbind_mouse_enter(&mut self) {
        self.unbind_gesture(PlotterMouseEnterGesture::new(PlotterModifierKeys::NONE));
    }

    /// Removes the touch binding (C# `UnbindTouchDown()`).
    pub fn unbind_touch_down(&mut self) {
        self.unbind_gesture(PlotterTouchGesture);
    }

    /// Removes the binding of the wheel with no modifier (C# `UnbindMouseWheel()`).
    pub fn unbind_mouse_wheel(&mut self) {
        self.unbind_mouse_wheel_modifiers(PlotterModifierKeys::NONE);
    }

    /// Removes the binding of the wheel with modifiers.
    pub fn unbind_mouse_wheel_modifiers(&mut self, modifiers: PlotterModifierKeys) {
        self.unbind_gesture(PlotterMouseWheelGesture::new(modifiers));
    }
}

fn handled_of(args: &PlotterInputEvent<'_>) -> bool {
    match args {
        PlotterInputEvent::MouseDown(a) => a.handled(),
        PlotterInputEvent::Mouse(a) => a.handled(),
        PlotterInputEvent::MouseWheel(a) => a.handled(),
        PlotterInputEvent::Key(a) => a.handled(),
        PlotterInputEvent::Touch(a) => a.handled(),
    }
}
