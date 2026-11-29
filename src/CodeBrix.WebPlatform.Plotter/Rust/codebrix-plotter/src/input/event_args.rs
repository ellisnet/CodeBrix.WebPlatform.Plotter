//! The input event arguments (C# `PlotterInputEventArgs` and its derived classes): plain values a
//! view fills from its own events and hands to a [`crate::PlotController`]. Positions are in the
//! view's screen units (CSS pixels, top-left origin), as every screen value of the crate.
//!
//! C# inheritance becomes nesting with `Deref`: [`PlotterMouseDownEventArgs`] and
//! [`PlotterMouseWheelEventArgs`] hold a [`PlotterMouseEventArgs`] as `mouse` and dereference to
//! it, so `args.position` and `args.handled` work on all three. The base class's members are the
//! [`PlotterInputEventArgs`] trait, implemented by every argument type.

use std::ops::{Deref, DerefMut};

use super::{PlotterKey, PlotterModifierKeys, PlotterMouseButton};
use crate::{HitTestResult, ScreenPoint, ScreenVector};

/// What every input event argument has (C# abstract class `PlotterInputEventArgs`): whether a
/// command handled the event, and the modifier keys held.
pub trait PlotterInputEventArgs {
    /// True when a command or manipulator handled the event (C# `Handled`); a view then stops the
    /// browser's default action (`preventDefault`).
    fn handled(&self) -> bool;
    /// Marks the event handled or not (C# `Handled = ..`).
    fn set_handled(&mut self, handled: bool);
    /// The modifier keys held (C# `ModifierKeys`).
    fn modifier_keys(&self) -> PlotterModifierKeys;
    /// True when Alt is held (C# `IsAltDown`).
    fn is_alt_down(&self) -> bool {
        self.modifier_keys().contains(PlotterModifierKeys::ALT)
    }
    /// True when Control is held (C# `IsControlDown`).
    fn is_control_down(&self) -> bool {
        self.modifier_keys().contains(PlotterModifierKeys::CONTROL)
    }
    /// True when Shift is held (C# `IsShiftDown`).
    fn is_shift_down(&self) -> bool {
        self.modifier_keys().contains(PlotterModifierKeys::SHIFT)
    }
}

/// A mouse (pointer) event: move, up, enter, leave (C# `PlotterMouseEventArgs`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PlotterMouseEventArgs {
    /// Where the pointer is, in screen units (C# `Position`).
    pub position: ScreenPoint,
    /// The modifier keys held (C# `ModifierKeys`).
    pub modifier_keys: PlotterModifierKeys,
    /// True when the event was handled (C# `Handled`, default false).
    pub handled: bool,
}

impl PlotterMouseEventArgs {
    /// The arguments of a mouse event at a position.
    pub fn new(position: ScreenPoint, modifier_keys: PlotterModifierKeys) -> PlotterMouseEventArgs {
        PlotterMouseEventArgs { position, modifier_keys, handled: false }
    }
}

/// A mouse-button press (C# `PlotterMouseDownEventArgs`): the button that changed, the click
/// count (2 for a double click) and, if the view did one, a hit-test result.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PlotterMouseDownEventArgs {
    /// The position, modifiers and handled flag (C# base class `PlotterMouseEventArgs`).
    pub mouse: PlotterMouseEventArgs,
    /// The button pressed (C# `ChangedButton`, default `None`).
    pub changed_button: PlotterMouseButton,
    /// How many clicks in a row: 1, 2 for a double click ... (C# `ClickCount`; the default 0
    /// matches no binding: set it to at least 1).
    pub click_count: u32,
    /// What the press hit, if the view hit-tested (C# `HitTestResult`, default null). The
    /// controller does not need it.
    pub hit_test_result: Option<HitTestResult>,
}

impl PlotterMouseDownEventArgs {
    /// The arguments of a button press.
    pub fn new(position: ScreenPoint, changed_button: PlotterMouseButton, click_count: u32, modifier_keys: PlotterModifierKeys) -> PlotterMouseDownEventArgs {
        PlotterMouseDownEventArgs {
            mouse: PlotterMouseEventArgs::new(position, modifier_keys),
            changed_button,
            click_count,
            hit_test_result: None,
        }
    }
}

impl Deref for PlotterMouseDownEventArgs {
    type Target = PlotterMouseEventArgs;
    fn deref(&self) -> &PlotterMouseEventArgs {
        &self.mouse
    }
}

impl DerefMut for PlotterMouseDownEventArgs {
    fn deref_mut(&mut self) -> &mut PlotterMouseEventArgs {
        &mut self.mouse
    }
}

/// A turn of the mouse wheel (C# `PlotterMouseWheelEventArgs`). `delta` is in the .NET unit:
/// 120 per notch, positive when the wheel turns away from the user (zoom in).
/// [`PlotterMouseWheelEventArgs::delta_from_web_wheel`] converts a browser's `deltaY`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PlotterMouseWheelEventArgs {
    /// The position, modifiers and handled flag (C# base class `PlotterMouseEventArgs`).
    pub mouse: PlotterMouseEventArgs,
    /// The wheel's turn, 120 per notch, positive away from the user (C# `Delta`).
    pub delta: i32,
}

impl PlotterMouseWheelEventArgs {
    /// The arguments of a wheel turn.
    pub fn new(position: ScreenPoint, delta: i32, modifier_keys: PlotterModifierKeys) -> PlotterMouseWheelEventArgs {
        PlotterMouseWheelEventArgs { mouse: PlotterMouseEventArgs::new(position, modifier_keys), delta }
    }

    /// The .NET wheel delta for a browser wheel event's `deltaY` and `deltaMode` (0 pixels,
    /// 1 lines, 2 pages): a notch is about 100 pixels or 3 lines in a browser and 120 in .NET, and
    /// the browser's sign is the other way round (a negative `deltaY` turns away from the user).
    /// A non-zero `deltaY` always gives a non-zero delta (a touchpad's small steps still zoom).
    pub fn delta_from_web_wheel(delta_y: f64, delta_mode: u32) -> i32 {
        if !delta_y.is_finite() || delta_y == 0.0 {
            return 0;
        }
        let notches = match delta_mode {
            1 => delta_y / 3.0,
            2 => delta_y,
            _ => delta_y / 100.0,
        };
        let d = (-notches * 120.0).round().clamp(-1.0e6, 1.0e6) as i32;
        if d == 0 {
            if delta_y < 0.0 {
                1
            } else {
                -1
            }
        } else {
            d
        }
    }
}

impl Deref for PlotterMouseWheelEventArgs {
    type Target = PlotterMouseEventArgs;
    fn deref(&self) -> &PlotterMouseEventArgs {
        &self.mouse
    }
}

impl DerefMut for PlotterMouseWheelEventArgs {
    fn deref_mut(&mut self) -> &mut PlotterMouseEventArgs {
        &mut self.mouse
    }
}

/// A key press (C# `PlotterKeyEventArgs`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PlotterKeyEventArgs {
    /// The key (C# `Key`).
    pub key: PlotterKey,
    /// The modifier keys held (C# `ModifierKeys`).
    pub modifier_keys: PlotterModifierKeys,
    /// True when the event was handled (C# `Handled`).
    pub handled: bool,
}

impl PlotterKeyEventArgs {
    /// The arguments of a key press.
    pub fn new(key: PlotterKey, modifier_keys: PlotterModifierKeys) -> PlotterKeyEventArgs {
        PlotterKeyEventArgs { key, modifier_keys, handled: false }
    }

    /// The arguments of a browser key press (no C# counterpart): the key from the event's `key`
    /// and `code` ([`PlotterKey::from_web_key`]) and the modifiers as the gesture has them
    /// ([`PlotterKey::web_gesture_modifiers`]: the Shift that typed a symbol is dropped, so "+"
    /// on the main row - Shift + "=" on a US keyboard - is `Add` without modifiers).
    pub fn from_web_key(key: &str, code: &str, modifier_keys: PlotterModifierKeys) -> PlotterKeyEventArgs {
        PlotterKeyEventArgs::new(PlotterKey::from_web_key(key, code), PlotterKey::web_gesture_modifiers(key, modifier_keys))
    }
}

/// A touch event: started, delta (moved) or completed (C# `PlotterTouchEventArgs`).
///
/// `position` and `delta_translation` describe the FIRST touch only; `delta_scale` is the
/// change in distance between the first two touches (the ratio of the distances, both
/// components the same, kept within 0.5 and 2 per event - as observed in .NET). [`PlotterTouchEventArgs::from_touches`]
/// (C#'s array constructor) computes them and keeps both lists in `current_touches` /
/// `previous_touches` (`None` from [`Default`], C#'s parameterless constructor), which is how a
/// manipulator finds the centre of a pinch. A view builds every touch-MOVE event with
/// `from_touches`, passing all active touches in the order they went down; lists of different
/// lengths (a finger went down or up) mean "no translation, no scale".
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PlotterTouchEventArgs {
    /// The first touch's position (C# `Position`).
    pub position: ScreenPoint,
    /// The change of scale (C# `DeltaScale`).
    pub delta_scale: ScreenVector,
    /// The first touch's move since the previous event (C# `DeltaTranslation`).
    pub delta_translation: ScreenVector,
    /// Every active touch now, in the order they went down (C# `CurrentTouches`).
    pub current_touches: Option<Vec<ScreenPoint>>,
    /// The same touches at the previous event (C# `PreviousTouches`).
    pub previous_touches: Option<Vec<ScreenPoint>>,
    /// The modifier keys held (C# `ModifierKeys`).
    pub modifier_keys: PlotterModifierKeys,
    /// True when the event was handled (C# `Handled`).
    pub handled: bool,
}

impl PlotterTouchEventArgs {
    /// The arguments of a touch that starts or ends at a point (no move, no scale).
    pub fn at(position: ScreenPoint) -> PlotterTouchEventArgs {
        PlotterTouchEventArgs { position, delta_scale: ScreenVector::new(1.0, 1.0), ..Default::default() }
    }

    /// The arguments from all active touches now and at the previous event (C#
    /// `new PlotterTouchEventArgs(currentTouches, previousTouches)`). Where .NET gives NaN (two
    /// touches on one spot before) the scale here is 1, and empty lists (which .NET refuses) give
    /// a still event at (0, 0).
    pub fn from_touches(current_touches: &[ScreenPoint], previous_touches: &[ScreenPoint]) -> PlotterTouchEventArgs {
        let mut e = PlotterTouchEventArgs {
            position: current_touches.first().copied().unwrap_or_default(),
            delta_scale: ScreenVector::new(1.0, 1.0),
            delta_translation: ScreenVector::default(),
            current_touches: Some(current_touches.to_vec()),
            previous_touches: Some(previous_touches.to_vec()),
            modifier_keys: PlotterModifierKeys::NONE,
            handled: false,
        };
        if current_touches.len() == previous_touches.len() && !current_touches.is_empty() {
            let (c0, p0) = (current_touches[0], previous_touches[0]);
            e.delta_translation = ScreenVector::new(c0.x - p0.x, c0.y - p0.y);
            if current_touches.len() > 1 {
                let (c1, p1) = (current_touches[1], previous_touches[1]);
                let cs = ScreenVector::new((c1.x - c0.x).abs(), (c1.y - c0.y).abs());
                let ps = ScreenVector::new((p1.x - p0.x).abs(), (p1.y - p0.y).abs());
                let pd = ps.length();
                if pd > 0.0 {
                    let s = (cs.length() / pd).clamp(0.5, 2.0);
                    e.delta_scale = ScreenVector::new(s, s);
                }
            }
        }
        e
    }
}

macro_rules! impl_input_args {
    ($t:ty, $($path:ident).+) => {
        impl PlotterInputEventArgs for $t {
            fn handled(&self) -> bool {
                self.$($path).+.handled
            }
            fn set_handled(&mut self, handled: bool) {
                self.$($path).+.handled = handled;
            }
            fn modifier_keys(&self) -> PlotterModifierKeys {
                self.$($path).+.modifier_keys
            }
        }
    };
    ($t:ty) => {
        impl PlotterInputEventArgs for $t {
            fn handled(&self) -> bool {
                self.handled
            }
            fn set_handled(&mut self, handled: bool) {
                self.handled = handled;
            }
            fn modifier_keys(&self) -> PlotterModifierKeys {
                self.modifier_keys
            }
        }
    };
}

impl_input_args!(PlotterMouseEventArgs);
impl_input_args!(PlotterMouseDownEventArgs, mouse);
impl_input_args!(PlotterMouseWheelEventArgs, mouse);
impl_input_args!(PlotterKeyEventArgs);
impl_input_args!(PlotterTouchEventArgs);
