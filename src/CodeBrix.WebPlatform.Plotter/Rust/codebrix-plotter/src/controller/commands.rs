//! Commands (C# `IViewCommand`, `IViewCommand<T>`, `DelegatePlotCommand<T>`) and bindings (C#
//! `InputCommandBinding`).

use std::fmt;
use std::rc::Rc;
use std::sync::atomic::{AtomicU64, Ordering};

use super::{PlotController, PlotView};
use crate::input::{PlotterInputGesture, PlotterKeyEventArgs, PlotterMouseDownEventArgs, PlotterMouseEventArgs, PlotterMouseWheelEventArgs, PlotterTouchEventArgs};
use crate::PlotterError;

/// The handler of a [`DelegatePlotCommand`]: the view, the controller running the command (to add
/// a manipulator) and the event's arguments (set `handled` when the command acted).
pub type PlotCommandHandler<T> = Rc<dyn Fn(&mut dyn PlotView, &mut PlotController, &mut T)>;

// Built-in commands take ids 1..=99 (PlotCommands); application commands count from 1000.
static NEXT_COMMAND_ID: AtomicU64 = AtomicU64::new(1000);

/// A command over one kind of event arguments `T` (C# `DelegatePlotCommand<T>`, an
/// `IViewCommand<T>`): a handler closure with a NAME (shown by
/// [`PlotController::input_command_bindings`] listings) and an identity. Clones are the same
/// command (they compare equal), so `unbind_command(PlotCommands::pan_at())` finds every binding
/// of the built-in PanAt.
pub struct DelegatePlotCommand<T> {
    id: u64,
    name: Rc<str>,
    handler: PlotCommandHandler<T>,
}

impl<T> DelegatePlotCommand<T> {
    /// A command of the application's own (C# `new DelegatePlotCommand<T>(handler)`), with a name
    /// for listings (may be empty).
    pub fn new(name: impl Into<String>, handler: impl Fn(&mut dyn PlotView, &mut PlotController, &mut T) + 'static) -> DelegatePlotCommand<T> {
        let id = NEXT_COMMAND_ID.fetch_add(1, Ordering::Relaxed);
        DelegatePlotCommand { id, name: Rc::from(name.into()), handler: Rc::new(handler) }
    }

    /// A built-in command with a fixed id (PlotCommands).
    pub(crate) fn built_in(id: u64, name: &str, handler: impl Fn(&mut dyn PlotView, &mut PlotController, &mut T) + 'static) -> DelegatePlotCommand<T> {
        DelegatePlotCommand { id, name: Rc::from(name), handler: Rc::new(handler) }
    }

    /// The name: the C# property name for the built-in commands (`"PanAt"`, `"ZoomWheel"` ...).
    pub fn name(&self) -> &str {
        &self.name
    }

    /// The identity: equal for clones of one command, different for different commands.
    pub fn id(&self) -> u64 {
        self.id
    }

    /// Runs the command (C# `Execute(view, controller, args)`).
    pub fn execute(&self, view: &mut dyn PlotView, controller: &mut PlotController, args: &mut T) {
        (self.handler)(view, controller, args);
    }
}

impl<T> Clone for DelegatePlotCommand<T> {
    fn clone(&self) -> DelegatePlotCommand<T> {
        DelegatePlotCommand { id: self.id, name: self.name.clone(), handler: self.handler.clone() }
    }
}

impl<T> PartialEq for DelegatePlotCommand<T> {
    fn eq(&self, other: &DelegatePlotCommand<T>) -> bool {
        self.id == other.id
    }
}

impl<T> fmt::Debug for DelegatePlotCommand<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("DelegatePlotCommand").field("name", &self.name).field("id", &self.id).finish()
    }
}

/// Any command (C# `IViewCommand`): a [`DelegatePlotCommand`] over one of the five argument
/// kinds. Compare by identity (`==`); [`name`](ViewCommand::name) for display.
#[derive(Clone, Debug, PartialEq)]
pub enum ViewCommand {
    /// A command over mouse-button presses.
    MouseDown(DelegatePlotCommand<PlotterMouseDownEventArgs>),
    /// A command over any mouse event (it can also be bound to a press, the hover gesture or the
    /// wheel, as C#'s contravariant `IViewCommand<PlotterMouseEventArgs>`).
    Mouse(DelegatePlotCommand<PlotterMouseEventArgs>),
    /// A command over wheel turns.
    MouseWheel(DelegatePlotCommand<PlotterMouseWheelEventArgs>),
    /// A command over key presses.
    Key(DelegatePlotCommand<PlotterKeyEventArgs>),
    /// A command over touches.
    Touch(DelegatePlotCommand<PlotterTouchEventArgs>),
}

impl ViewCommand {
    /// The command's name.
    pub fn name(&self) -> &str {
        match self {
            ViewCommand::MouseDown(c) => c.name(),
            ViewCommand::Mouse(c) => c.name(),
            ViewCommand::MouseWheel(c) => c.name(),
            ViewCommand::Key(c) => c.name(),
            ViewCommand::Touch(c) => c.name(),
        }
    }

    /// The command's identity.
    pub fn id(&self) -> u64 {
        match self {
            ViewCommand::MouseDown(c) => c.id(),
            ViewCommand::Mouse(c) => c.id(),
            ViewCommand::MouseWheel(c) => c.id(),
            ViewCommand::Key(c) => c.id(),
            ViewCommand::Touch(c) => c.id(),
        }
    }

    /// True when the command can be bound to the gesture (its arguments are the gesture's, or a
    /// mouse command on a mouse gesture). The shake gesture takes a key command (C# binds Reset,
    /// a key command, to it); nothing in a browser raises it.
    pub fn fits(&self, gesture: &PlotterInputGesture) -> bool {
        matches!(
            (gesture, self),
            (PlotterInputGesture::MouseDown(_), ViewCommand::MouseDown(_) | ViewCommand::Mouse(_))
                | (PlotterInputGesture::MouseEnter(_), ViewCommand::Mouse(_))
                | (PlotterInputGesture::MouseWheel(_), ViewCommand::MouseWheel(_) | ViewCommand::Mouse(_))
                | (PlotterInputGesture::Key(_) | PlotterInputGesture::Shake(_), ViewCommand::Key(_))
                | (PlotterInputGesture::Touch(_), ViewCommand::Touch(_))
        )
    }
}

impl From<DelegatePlotCommand<PlotterMouseDownEventArgs>> for ViewCommand {
    fn from(c: DelegatePlotCommand<PlotterMouseDownEventArgs>) -> ViewCommand {
        ViewCommand::MouseDown(c)
    }
}

impl From<DelegatePlotCommand<PlotterMouseEventArgs>> for ViewCommand {
    fn from(c: DelegatePlotCommand<PlotterMouseEventArgs>) -> ViewCommand {
        ViewCommand::Mouse(c)
    }
}

impl From<DelegatePlotCommand<PlotterMouseWheelEventArgs>> for ViewCommand {
    fn from(c: DelegatePlotCommand<PlotterMouseWheelEventArgs>) -> ViewCommand {
        ViewCommand::MouseWheel(c)
    }
}

impl From<DelegatePlotCommand<PlotterKeyEventArgs>> for ViewCommand {
    fn from(c: DelegatePlotCommand<PlotterKeyEventArgs>) -> ViewCommand {
        ViewCommand::Key(c)
    }
}

impl From<DelegatePlotCommand<PlotterTouchEventArgs>> for ViewCommand {
    fn from(c: DelegatePlotCommand<PlotterTouchEventArgs>) -> ViewCommand {
        ViewCommand::Touch(c)
    }
}

/// A command that may be bound to a gesture whose events carry `T` (C#'s typed `Bind`
/// overloads, with `IViewCommand<in T>`'s contravariance: a command over any mouse event binds to
/// a press or the wheel too).
pub trait IntoViewCommand<T> {
    /// The command as a [`ViewCommand`].
    fn into_view_command(self) -> ViewCommand;
}

impl IntoViewCommand<PlotterMouseDownEventArgs> for DelegatePlotCommand<PlotterMouseDownEventArgs> {
    fn into_view_command(self) -> ViewCommand {
        ViewCommand::MouseDown(self)
    }
}

impl IntoViewCommand<PlotterMouseDownEventArgs> for DelegatePlotCommand<PlotterMouseEventArgs> {
    fn into_view_command(self) -> ViewCommand {
        ViewCommand::Mouse(self)
    }
}

impl IntoViewCommand<PlotterMouseEventArgs> for DelegatePlotCommand<PlotterMouseEventArgs> {
    fn into_view_command(self) -> ViewCommand {
        ViewCommand::Mouse(self)
    }
}

impl IntoViewCommand<PlotterMouseWheelEventArgs> for DelegatePlotCommand<PlotterMouseWheelEventArgs> {
    fn into_view_command(self) -> ViewCommand {
        ViewCommand::MouseWheel(self)
    }
}

impl IntoViewCommand<PlotterMouseWheelEventArgs> for DelegatePlotCommand<PlotterMouseEventArgs> {
    fn into_view_command(self) -> ViewCommand {
        ViewCommand::Mouse(self)
    }
}

impl IntoViewCommand<PlotterKeyEventArgs> for DelegatePlotCommand<PlotterKeyEventArgs> {
    fn into_view_command(self) -> ViewCommand {
        ViewCommand::Key(self)
    }
}

impl IntoViewCommand<PlotterTouchEventArgs> for DelegatePlotCommand<PlotterTouchEventArgs> {
    fn into_view_command(self) -> ViewCommand {
        ViewCommand::Touch(self)
    }
}

/// A gesture and the command bound to it (C# `InputCommandBinding`).
#[derive(Clone, Debug, PartialEq)]
pub struct InputCommandBinding {
    gesture: PlotterInputGesture,
    command: ViewCommand,
}

impl InputCommandBinding {
    /// A binding (C# `new InputCommandBinding(gesture, command)`); an error when the command
    /// cannot take the gesture's events (see [`ViewCommand::fits`]).
    pub fn new(gesture: impl Into<PlotterInputGesture>, command: impl Into<ViewCommand>) -> Result<InputCommandBinding, PlotterError> {
        let gesture = gesture.into();
        let command = command.into();
        if !command.fits(&gesture) {
            return Err(PlotterError::new(format!(
                "the command '{}' cannot be bound to the gesture {gesture}: its events are of another kind (a key command binds to a key gesture, a touch command to the touch gesture, and so on)",
                command.name()
            )));
        }
        Ok(InputCommandBinding { gesture, command })
    }

    /// The gesture (C# `Gesture`).
    pub fn gesture(&self) -> &PlotterInputGesture {
        &self.gesture
    }

    /// The command (C# `Command`).
    pub fn command(&self) -> &ViewCommand {
        &self.command
    }
}

impl fmt::Display for InputCommandBinding {
    /// `gesture -> CommandName`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} -> {}", self.gesture, self.command.name())
    }
}
