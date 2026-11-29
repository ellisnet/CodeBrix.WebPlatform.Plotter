//! Input gestures (C# `PlotterInputGesture` and its derived classes): what a binding listens
//! for. Gestures compare by value (C# `IEquatable<PlotterInputGesture>`): binding a gesture again
//! replaces its command.

use std::fmt;

use super::{PlotterKey, PlotterModifierKeys, PlotterMouseButton};

/// A mouse-button press with modifiers and a click count (C# `PlotterMouseDownGesture(button,
/// modifiers = None, clickCount = 1)`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct PlotterMouseDownGesture {
    /// The button (C# `MouseButton`).
    pub mouse_button: PlotterMouseButton,
    /// The modifier keys (C# `Modifiers`).
    pub modifiers: PlotterModifierKeys,
    /// The click count: 1 a click, 2 a double click (C# `ClickCount`).
    pub click_count: u32,
}

impl PlotterMouseDownGesture {
    /// The gesture with every member given.
    pub fn new(mouse_button: PlotterMouseButton, modifiers: PlotterModifierKeys, click_count: u32) -> PlotterMouseDownGesture {
        PlotterMouseDownGesture { mouse_button, modifiers, click_count }
    }

    /// A single click of a button with no modifier (C# `new PlotterMouseDownGesture(button)`).
    pub fn from_button(mouse_button: PlotterMouseButton) -> PlotterMouseDownGesture {
        PlotterMouseDownGesture::new(mouse_button, PlotterModifierKeys::NONE, 1)
    }
}

/// The pointer entering the view (C# `PlotterMouseEnterGesture(modifiers = None)`): the hover
/// commands bind here.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct PlotterMouseEnterGesture {
    /// The modifier keys (C# `Modifiers`).
    pub modifiers: PlotterModifierKeys,
}

impl PlotterMouseEnterGesture {
    /// The gesture (C# `new PlotterMouseEnterGesture(modifiers)`).
    pub fn new(modifiers: PlotterModifierKeys) -> PlotterMouseEnterGesture {
        PlotterMouseEnterGesture { modifiers }
    }
}

/// A turn of the wheel with modifiers (C# `PlotterMouseWheelGesture(modifiers = None)`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct PlotterMouseWheelGesture {
    /// The modifier keys (C# `Modifiers`).
    pub modifiers: PlotterModifierKeys,
}

impl PlotterMouseWheelGesture {
    /// The gesture (C# `new PlotterMouseWheelGesture(modifiers)`).
    pub fn new(modifiers: PlotterModifierKeys) -> PlotterMouseWheelGesture {
        PlotterMouseWheelGesture { modifiers }
    }
}

/// A key with modifiers (C# `PlotterKeyGesture(key, modifiers = None)`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct PlotterKeyGesture {
    /// The key (C# `Key`).
    pub key: PlotterKey,
    /// The modifier keys (C# `Modifiers`).
    pub modifiers: PlotterModifierKeys,
}

impl PlotterKeyGesture {
    /// The gesture (C# `new PlotterKeyGesture(key, modifiers)`).
    pub fn new(key: PlotterKey, modifiers: PlotterModifierKeys) -> PlotterKeyGesture {
        PlotterKeyGesture { key, modifiers }
    }
}

/// A touch starting (C# `PlotterTouchGesture`). A controller has ONE touch binding.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct PlotterTouchGesture;

/// A shake of the device (C# `PlotterShakeGesture`). The type is kept for parity; nothing in a
/// browser raises it and no default binds it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct PlotterShakeGesture;

/// Any gesture (C# abstract class `PlotterInputGesture`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PlotterInputGesture {
    /// A mouse-button press.
    MouseDown(PlotterMouseDownGesture),
    /// The pointer entering the view.
    MouseEnter(PlotterMouseEnterGesture),
    /// A turn of the wheel.
    MouseWheel(PlotterMouseWheelGesture),
    /// A key press.
    Key(PlotterKeyGesture),
    /// A touch.
    Touch(PlotterTouchGesture),
    /// A shake (nothing raises it in a browser).
    Shake(PlotterShakeGesture),
}

impl From<PlotterMouseDownGesture> for PlotterInputGesture {
    fn from(g: PlotterMouseDownGesture) -> PlotterInputGesture {
        PlotterInputGesture::MouseDown(g)
    }
}

impl From<PlotterMouseEnterGesture> for PlotterInputGesture {
    fn from(g: PlotterMouseEnterGesture) -> PlotterInputGesture {
        PlotterInputGesture::MouseEnter(g)
    }
}

impl From<PlotterMouseWheelGesture> for PlotterInputGesture {
    fn from(g: PlotterMouseWheelGesture) -> PlotterInputGesture {
        PlotterInputGesture::MouseWheel(g)
    }
}

impl From<PlotterKeyGesture> for PlotterInputGesture {
    fn from(g: PlotterKeyGesture) -> PlotterInputGesture {
        PlotterInputGesture::Key(g)
    }
}

impl From<PlotterTouchGesture> for PlotterInputGesture {
    fn from(g: PlotterTouchGesture) -> PlotterInputGesture {
        PlotterInputGesture::Touch(g)
    }
}

impl From<PlotterShakeGesture> for PlotterInputGesture {
    fn from(g: PlotterShakeGesture) -> PlotterInputGesture {
        PlotterInputGesture::Shake(g)
    }
}

impl fmt::Display for PlotterInputGesture {
    /// A short readable form, e.g. `MouseDown(Left, Control, 1)`, `Key(A, None)`, `Touch`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PlotterInputGesture::MouseDown(g) => write!(f, "MouseDown({:?}, {}, {})", g.mouse_button, g.modifiers, g.click_count),
            PlotterInputGesture::MouseEnter(g) => write!(f, "MouseEnter({})", g.modifiers),
            PlotterInputGesture::MouseWheel(g) => write!(f, "MouseWheel({})", g.modifiers),
            PlotterInputGesture::Key(g) => write!(f, "Key({:?}, {})", g.key, g.modifiers),
            PlotterInputGesture::Touch(_) => f.write_str("Touch"),
            PlotterInputGesture::Shake(_) => f.write_str("Shake"),
        }
    }
}
