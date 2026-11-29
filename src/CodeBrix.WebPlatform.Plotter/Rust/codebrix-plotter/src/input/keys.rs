//! Keys, mouse buttons and modifier keys (C# `PlotterKey`, `PlotterMouseButton`,
//! `PlotterModifierKeys`), with the translations from a browser's event values that a view uses.

use std::fmt;
use std::ops::{BitAnd, BitOr, BitOrAssign};

/// The modifier keys held during an input event (C# `[Flags] enum PlotterModifierKeys`). A set of
/// flags: combine them with `|` (`PlotterModifierKeys::CONTROL | PlotterModifierKeys::ALT`). The
/// default is [`PlotterModifierKeys::NONE`]. The bit values are C#'s.
#[derive(Clone, Copy, Default, PartialEq, Eq, Hash)]
pub struct PlotterModifierKeys(u8);

impl PlotterModifierKeys {
    /// No modifier key (C# `None`, 0).
    pub const NONE: PlotterModifierKeys = PlotterModifierKeys(0);
    /// The Control key (C# `Control`, 1).
    pub const CONTROL: PlotterModifierKeys = PlotterModifierKeys(1);
    /// The Alt key (C# `Alt`, 2).
    pub const ALT: PlotterModifierKeys = PlotterModifierKeys(2);
    /// The Shift key (C# `Shift`, 4).
    pub const SHIFT: PlotterModifierKeys = PlotterModifierKeys(4);
    /// The Windows key; in a browser the Meta key (the Command key on a Mac) (C# `Windows`, 8).
    pub const WINDOWS: PlotterModifierKeys = PlotterModifierKeys(8);

    /// The set from the four flags a browser event carries (`ctrlKey`, `altKey`, `shiftKey`,
    /// `metaKey`).
    pub fn from_flags(control: bool, alt: bool, shift: bool, meta: bool) -> PlotterModifierKeys {
        let mut m = PlotterModifierKeys::NONE;
        if control {
            m |= PlotterModifierKeys::CONTROL;
        }
        if alt {
            m |= PlotterModifierKeys::ALT;
        }
        if shift {
            m |= PlotterModifierKeys::SHIFT;
        }
        if meta {
            m |= PlotterModifierKeys::WINDOWS;
        }
        m
    }

    /// The set from its C# bit value (bits above 8 are dropped).
    pub fn from_bits(bits: u8) -> PlotterModifierKeys {
        PlotterModifierKeys(bits & 0x0F)
    }

    /// The C# bit value.
    pub fn bits(self) -> u8 {
        self.0
    }

    /// True when every key of `other` is in this set.
    pub fn contains(self, other: PlotterModifierKeys) -> bool {
        self.0 & other.0 == other.0
    }

    /// True when no key is held.
    pub fn is_empty(self) -> bool {
        self.0 == 0
    }
}

impl BitOr for PlotterModifierKeys {
    type Output = PlotterModifierKeys;
    fn bitor(self, rhs: PlotterModifierKeys) -> PlotterModifierKeys {
        PlotterModifierKeys(self.0 | rhs.0)
    }
}

impl BitOrAssign for PlotterModifierKeys {
    fn bitor_assign(&mut self, rhs: PlotterModifierKeys) {
        self.0 |= rhs.0;
    }
}

impl BitAnd for PlotterModifierKeys {
    type Output = PlotterModifierKeys;
    fn bitand(self, rhs: PlotterModifierKeys) -> PlotterModifierKeys {
        PlotterModifierKeys(self.0 & rhs.0)
    }
}

impl fmt::Debug for PlotterModifierKeys {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self, f)
    }
}

impl fmt::Display for PlotterModifierKeys {
    /// As C# writes the flags: `None`, `Control`, `Control, Alt` ...
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.0 == 0 {
            return f.write_str("None");
        }
        let mut first = true;
        for (bit, name) in [(1u8, "Control"), (2, "Alt"), (4, "Shift"), (8, "Windows")] {
            if self.0 & bit != 0 {
                if !first {
                    f.write_str(", ")?;
                }
                f.write_str(name)?;
                first = false;
            }
        }
        Ok(())
    }
}

/// A mouse button (C# `PlotterMouseButton`; the discriminants are C#'s).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum PlotterMouseButton {
    /// No button.
    #[default]
    None = 0,
    /// The left button.
    Left = 1,
    /// The middle button (the wheel pressed).
    Middle = 2,
    /// The right button.
    Right = 3,
    /// The first extra button (the browser's Back button).
    XButton1 = 4,
    /// The second extra button (the browser's Forward button).
    XButton2 = 5,
}

impl PlotterMouseButton {
    /// The button from a browser pointer event's `button` value (0 left, 1 middle, 2 right,
    /// 3 back, 4 forward; anything else is `None`).
    pub fn from_web_button(button: i16) -> PlotterMouseButton {
        match button {
            0 => PlotterMouseButton::Left,
            1 => PlotterMouseButton::Middle,
            2 => PlotterMouseButton::Right,
            3 => PlotterMouseButton::XButton1,
            4 => PlotterMouseButton::XButton2,
            _ => PlotterMouseButton::None,
        }
    }
}

/// A key (C# `PlotterKey`; the members and discriminants are C#'s, observed from the published
/// .NET package).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum PlotterKey {
    /// The Space key.
    Space = 0,
    /// The Enter key.
    Enter = 1,
    /// The Escape key.
    Escape = 2,
    /// The Tab key.
    Tab = 3,
    /// The Backspace key.
    Backspace = 4,
    /// The Insert key.
    Insert = 5,
    /// The Delete key.
    Delete = 6,
    /// The Home key.
    Home = 7,
    /// The End key.
    End = 8,
    /// The Up key.
    Up = 9,
    /// The Down key.
    Down = 10,
    /// The Left key.
    Left = 11,
    /// The Right key.
    Right = 12,
    /// The PageUp key.
    PageUp = 13,
    /// The PageDown key.
    PageDown = 14,
    /// The A key.
    A = 15,
    /// The B key.
    B = 16,
    /// The C key.
    C = 17,
    /// The D key.
    D = 18,
    /// The E key.
    E = 19,
    /// The F key.
    F = 20,
    /// The G key.
    G = 21,
    /// The H key.
    H = 22,
    /// The I key.
    I = 23,
    /// The J key.
    J = 24,
    /// The K key.
    K = 25,
    /// The L key.
    L = 26,
    /// The M key.
    M = 27,
    /// The N key.
    N = 28,
    /// The O key.
    O = 29,
    /// The P key.
    P = 30,
    /// The Q key.
    Q = 31,
    /// The R key.
    R = 32,
    /// The S key.
    S = 33,
    /// The T key.
    T = 34,
    /// The U key.
    U = 35,
    /// The V key.
    V = 36,
    /// The W key.
    W = 37,
    /// The X key.
    X = 38,
    /// The Y key.
    Y = 39,
    /// The Z key.
    Z = 40,
    /// The main keyboard's 0 key.
    D0 = 41,
    /// The main keyboard's 1 key.
    D1 = 42,
    /// The main keyboard's 2 key.
    D2 = 43,
    /// The main keyboard's 3 key.
    D3 = 44,
    /// The main keyboard's 4 key.
    D4 = 45,
    /// The main keyboard's 5 key.
    D5 = 46,
    /// The main keyboard's 6 key.
    D6 = 47,
    /// The main keyboard's 7 key.
    D7 = 48,
    /// The main keyboard's 8 key.
    D8 = 49,
    /// The main keyboard's 9 key.
    D9 = 50,
    /// The keypad's 0 key.
    NumPad0 = 51,
    /// The keypad's 1 key.
    NumPad1 = 52,
    /// The keypad's 2 key.
    NumPad2 = 53,
    /// The keypad's 3 key.
    NumPad3 = 54,
    /// The keypad's 4 key.
    NumPad4 = 55,
    /// The keypad's 5 key.
    NumPad5 = 56,
    /// The keypad's 6 key.
    NumPad6 = 57,
    /// The keypad's 7 key.
    NumPad7 = 58,
    /// The keypad's 8 key.
    NumPad8 = 59,
    /// The keypad's 9 key.
    NumPad9 = 60,
    /// The plus key (the keypad's, and the main keyboard's "+").
    Add = 61,
    /// The minus key (the keypad's, and the main keyboard's "-").
    Subtract = 62,
    /// The Multiply key.
    Multiply = 63,
    /// The Divide key.
    Divide = 64,
    /// The Decimal key.
    Decimal = 65,
    /// The F1 key.
    F1 = 66,
    /// The F2 key.
    F2 = 67,
    /// The F3 key.
    F3 = 68,
    /// The F4 key.
    F4 = 69,
    /// The F5 key.
    F5 = 70,
    /// The F6 key.
    F6 = 71,
    /// The F7 key.
    F7 = 72,
    /// The F8 key.
    F8 = 73,
    /// The F9 key.
    F9 = 74,
    /// The F10 key.
    F10 = 75,
    /// The F11 key.
    F11 = 76,
    /// The F12 key.
    F12 = 77,
    /// Any key not in this list.
    #[default]
    Unknown = 78,
}

const LETTERS: [PlotterKey; 26] = [
    PlotterKey::A,
    PlotterKey::B,
    PlotterKey::C,
    PlotterKey::D,
    PlotterKey::E,
    PlotterKey::F,
    PlotterKey::G,
    PlotterKey::H,
    PlotterKey::I,
    PlotterKey::J,
    PlotterKey::K,
    PlotterKey::L,
    PlotterKey::M,
    PlotterKey::N,
    PlotterKey::O,
    PlotterKey::P,
    PlotterKey::Q,
    PlotterKey::R,
    PlotterKey::S,
    PlotterKey::T,
    PlotterKey::U,
    PlotterKey::V,
    PlotterKey::W,
    PlotterKey::X,
    PlotterKey::Y,
    PlotterKey::Z,
];

const DIGITS: [PlotterKey; 10] = [
    PlotterKey::D0,
    PlotterKey::D1,
    PlotterKey::D2,
    PlotterKey::D3,
    PlotterKey::D4,
    PlotterKey::D5,
    PlotterKey::D6,
    PlotterKey::D7,
    PlotterKey::D8,
    PlotterKey::D9,
];

const NUMPAD_DIGITS: [PlotterKey; 10] = [
    PlotterKey::NumPad0,
    PlotterKey::NumPad1,
    PlotterKey::NumPad2,
    PlotterKey::NumPad3,
    PlotterKey::NumPad4,
    PlotterKey::NumPad5,
    PlotterKey::NumPad6,
    PlotterKey::NumPad7,
    PlotterKey::NumPad8,
    PlotterKey::NumPad9,
];

const FUNCTION_KEYS: [PlotterKey; 12] = [
    PlotterKey::F1,
    PlotterKey::F2,
    PlotterKey::F3,
    PlotterKey::F4,
    PlotterKey::F5,
    PlotterKey::F6,
    PlotterKey::F7,
    PlotterKey::F8,
    PlotterKey::F9,
    PlotterKey::F10,
    PlotterKey::F11,
    PlotterKey::F12,
];

impl PlotterKey {
    /// The key from a browser keyboard event's `key` (the character or key name the user
    /// meant, so a letter follows the keyboard layout) and `code` (the physical key, which tells
    /// the keypad from the main keyboard). Letters and digits come from `key` (case does not
    /// matter); "+", "-", "*", "/" are `Add`, `Subtract`, `Multiply`, `Divide` from either
    /// keyboard, and "=" (the unshifted key of the main row's plus, as a web user expects) is
    /// `Add` too; a digit or "." whose `code` starts with "Numpad" is the keypad's; the arrows are
    /// `Left` / `Right` / `Up` / `Down`; anything else not in the list is `Unknown`.
    ///
    /// The SHIFT a symbol needed is not part of the gesture: build the modifiers with
    /// [`PlotterKey::web_gesture_modifiers`] (or the whole arguments with
    /// `PlotterKeyEventArgs::from_web_key`), so that "+" typed as Shift + "=" is the `Add`
    /// binding.
    pub fn from_web_key(key: &str, code: &str) -> PlotterKey {
        let numpad = code.starts_with("Numpad");
        let mut chars = key.chars();
        if let (Some(c), None) = (chars.next(), chars.next()) {
            if c.is_ascii_alphabetic() {
                return LETTERS[(c.to_ascii_uppercase() as u8 - b'A') as usize];
            }
            if c.is_ascii_digit() {
                let i = (c as u8 - b'0') as usize;
                return if numpad { NUMPAD_DIGITS[i] } else { DIGITS[i] };
            }
            return match c {
                ' ' => PlotterKey::Space,
                '+' | '=' => PlotterKey::Add,
                '-' => PlotterKey::Subtract,
                '*' => PlotterKey::Multiply,
                '/' => PlotterKey::Divide,
                '.' | ',' if numpad => PlotterKey::Decimal,
                _ => PlotterKey::Unknown,
            };
        }
        match key {
            "Enter" => PlotterKey::Enter,
            "Escape" | "Esc" => PlotterKey::Escape,
            "Tab" => PlotterKey::Tab,
            "Backspace" => PlotterKey::Backspace,
            "Insert" => PlotterKey::Insert,
            "Delete" | "Del" => PlotterKey::Delete,
            "Home" => PlotterKey::Home,
            "End" => PlotterKey::End,
            "ArrowUp" | "Up" => PlotterKey::Up,
            "ArrowDown" | "Down" => PlotterKey::Down,
            "ArrowLeft" | "Left" => PlotterKey::Left,
            "ArrowRight" | "Right" => PlotterKey::Right,
            "PageUp" => PlotterKey::PageUp,
            "PageDown" => PlotterKey::PageDown,
            "Decimal" => PlotterKey::Decimal,
            _ => {
                if let Some(n) = key.strip_prefix('F').and_then(|n| n.parse::<usize>().ok()) {
                    if (1..=12).contains(&n) {
                        return FUNCTION_KEYS[n - 1];
                    }
                }
                PlotterKey::Unknown
            }
        }
    }

    /// The modifiers of a browser key press as the GESTURE has them (no C# counterpart): the
    /// event's modifiers less SHIFT when `key` is one printed symbol that is not a letter or a
    /// digit ("+", "*", "_" ...) - the Shift was what typed the symbol (on a US keyboard "+" is
    /// Shift + "="), so "+" matches the `Add` binding and Ctrl + "+" the `Add` + Ctrl one,
    /// whichever keyboard row or layout made it. Shift stays a modifier of letters, digits and
    /// named keys (Shift + A, Shift + ArrowLeft).
    pub fn web_gesture_modifiers(key: &str, modifiers: PlotterModifierKeys) -> PlotterModifierKeys {
        let mut chars = key.chars();
        let symbol = matches!((chars.next(), chars.next()), (Some(c), None) if !c.is_alphanumeric() && !c.is_whitespace());
        if symbol {
            PlotterModifierKeys::from_bits(modifiers.bits() & !PlotterModifierKeys::SHIFT.bits())
        } else {
            modifiers
        }
    }
}
