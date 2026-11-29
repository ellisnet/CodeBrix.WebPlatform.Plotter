//! Tests of the input values: modifier flags, the browser translations, gestures, arguments.

use crate::{
    PlotterInputEventArgs, PlotterInputGesture, PlotterKey, PlotterKeyEventArgs, PlotterKeyGesture, PlotterModifierKeys, PlotterMouseButton, PlotterMouseDownEventArgs,
    PlotterMouseDownGesture, PlotterMouseEnterGesture, PlotterMouseWheelEventArgs, PlotterMouseWheelGesture, PlotterShakeGesture, PlotterTouchGesture, ScreenPoint,
};

#[test]
fn modifier_keys_are_flags_with_the_csharp_bits() {
    let ca = PlotterModifierKeys::CONTROL | PlotterModifierKeys::ALT;
    assert_eq!(ca.bits(), 3);
    assert!(ca.contains(PlotterModifierKeys::CONTROL) && !ca.contains(PlotterModifierKeys::SHIFT));
    assert_eq!(PlotterModifierKeys::from_flags(true, false, true, true).bits(), 1 | 4 | 8);
    assert_eq!(PlotterModifierKeys::from_bits(0xFF).bits(), 15);
    assert!(PlotterModifierKeys::default().is_empty());
    assert_eq!(ca.to_string(), "Control, Alt");
    assert_eq!(PlotterModifierKeys::NONE.to_string(), "None");
    assert_eq!(format!("{:?}", PlotterModifierKeys::SHIFT | PlotterModifierKeys::WINDOWS), "Shift, Windows");
    assert_eq!((ca & PlotterModifierKeys::ALT), PlotterModifierKeys::ALT);
}

#[test]
fn the_enums_keep_the_csharp_discriminants() {
    assert_eq!(PlotterMouseButton::XButton2 as i32, 5);
    assert_eq!(PlotterKey::Space as i32, 0);
    assert_eq!(PlotterKey::A as i32, 15);
    assert_eq!(PlotterKey::D0 as i32, 41);
    assert_eq!(PlotterKey::Add as i32, 61);
    assert_eq!(PlotterKey::F12 as i32, 77);
    assert_eq!(PlotterKey::Unknown as i32, 78);
    assert_eq!(PlotterKey::default(), PlotterKey::Unknown);
}

#[test]
fn browser_buttons_map_to_mouse_buttons() {
    let b: Vec<PlotterMouseButton> = (-1..=5).map(PlotterMouseButton::from_web_button).collect();
    use PlotterMouseButton::*;
    assert_eq!(b, [None, Left, Middle, Right, XButton1, XButton2, None]);
}

#[test]
fn browser_keys_map_to_plotter_keys() {
    let k = PlotterKey::from_web_key;
    assert_eq!(k("a", "KeyA"), PlotterKey::A);
    assert_eq!(k("A", "KeyA"), PlotterKey::A);
    assert_eq!(k("q", "KeyA"), PlotterKey::Q, "the layout's letter, not the physical key");
    assert_eq!(k("7", "Digit7"), PlotterKey::D7);
    assert_eq!(k("7", "Numpad7"), PlotterKey::NumPad7);
    assert_eq!(k("+", "NumpadAdd"), PlotterKey::Add);
    assert_eq!(k("+", "Equal"), PlotterKey::Add, "the main keyboard's plus");
    assert_eq!(k("-", "Minus"), PlotterKey::Subtract);
    assert_eq!(k("*", "NumpadMultiply"), PlotterKey::Multiply);
    assert_eq!(k("/", "NumpadDivide"), PlotterKey::Divide);
    assert_eq!(k(".", "NumpadDecimal"), PlotterKey::Decimal);
    assert_eq!(k(".", "Period"), PlotterKey::Unknown);
    assert_eq!(k(" ", "Space"), PlotterKey::Space);
    for (name, key) in [
        ("ArrowLeft", PlotterKey::Left),
        ("ArrowRight", PlotterKey::Right),
        ("ArrowUp", PlotterKey::Up),
        ("ArrowDown", PlotterKey::Down),
        ("Home", PlotterKey::Home),
        ("End", PlotterKey::End),
        ("PageUp", PlotterKey::PageUp),
        ("PageDown", PlotterKey::PageDown),
        ("Enter", PlotterKey::Enter),
        ("Escape", PlotterKey::Escape),
        ("Tab", PlotterKey::Tab),
        ("Backspace", PlotterKey::Backspace),
        ("Insert", PlotterKey::Insert),
        ("Delete", PlotterKey::Delete),
        ("F1", PlotterKey::F1),
        ("F12", PlotterKey::F12),
        ("F13", PlotterKey::Unknown),
        ("Shift", PlotterKey::Unknown),
        ("é", PlotterKey::Unknown),
    ] {
        assert_eq!(k(name, ""), key, "{name}");
    }
}

#[test]
fn browser_wheel_deltas_become_dotnet_deltas() {
    let d = PlotterMouseWheelEventArgs::delta_from_web_wheel;
    assert_eq!(d(-100.0, 0), 120, "one notch away from the user, in pixels");
    assert_eq!(d(100.0, 0), -120);
    assert_eq!(d(-3.0, 1), 120, "three lines");
    assert_eq!(d(-1.0, 2), 120, "a page");
    assert_eq!(d(-0.2, 0), 1, "a touchpad's small step still zooms");
    assert_eq!(d(0.2, 0), -1);
    assert_eq!(d(0.0, 0), 0);
    assert_eq!(d(f64::NAN, 0), 0);
}

#[test]
fn the_arguments_share_the_base_members() {
    let mut e = PlotterMouseDownEventArgs::new(ScreenPoint::new(1.0, 2.0), PlotterMouseButton::Right, 2, PlotterModifierKeys::CONTROL | PlotterModifierKeys::SHIFT);
    assert_eq!(e.position, ScreenPoint::new(1.0, 2.0), "through Deref");
    assert!(e.is_control_down() && e.is_shift_down() && !e.is_alt_down());
    assert!(!e.handled());
    e.set_handled(true);
    assert!(e.mouse.handled);
    let w = PlotterMouseWheelEventArgs::new(ScreenPoint::new(3.0, 4.0), -120, PlotterModifierKeys::ALT);
    assert!(w.is_alt_down());
    assert_eq!((w.position.x, w.delta), (3.0, -120));
    let k = PlotterKeyEventArgs::new(PlotterKey::Home, PlotterModifierKeys::NONE);
    assert_eq!(k.modifier_keys(), PlotterModifierKeys::NONE);
}

#[test]
fn gestures_compare_by_value_and_print_readably() {
    let a: PlotterInputGesture = PlotterMouseDownGesture::new(PlotterMouseButton::Left, PlotterModifierKeys::NONE, 1).into();
    assert_eq!(a, PlotterMouseDownGesture::from_button(PlotterMouseButton::Left).into());
    assert_ne!(a, PlotterMouseDownGesture::new(PlotterMouseButton::Left, PlotterModifierKeys::NONE, 2).into());
    let all: Vec<String> = [
        a,
        PlotterMouseEnterGesture::new(PlotterModifierKeys::NONE).into(),
        PlotterMouseWheelGesture::new(PlotterModifierKeys::CONTROL).into(),
        PlotterKeyGesture::new(PlotterKey::C, PlotterModifierKeys::CONTROL | PlotterModifierKeys::ALT).into(),
        PlotterTouchGesture.into(),
        PlotterShakeGesture.into(),
    ]
    .iter()
    .map(|g| g.to_string())
    .collect();
    assert_eq!(all, ["MouseDown(Left, None, 1)", "MouseEnter(None)", "MouseWheel(Control)", "Key(C, Control, Alt)", "Touch", "Shake"]);
}

/// What a web user expects: what Chrome sends for each zoom key on
/// a US keyboard - `key`, `code`, Shift - and the gesture each becomes. "+" on the main row is
/// Shift + "=" (key "+", code "Equal", Shift held): before the fix its Shift stayed in the gesture
/// and matched no binding.
#[test]
fn the_zoom_keys_of_both_keyboard_rows_and_the_keypad_are_add_and_subtract_without_the_shift_that_typed_them() {
    let none = PlotterModifierKeys::NONE;
    let shift = PlotterModifierKeys::SHIFT;
    let ctrl = PlotterModifierKeys::CONTROL;
    for (key, code, held, expected_key, expected_modifiers) in [
        ("+", "Equal", shift, PlotterKey::Add, none),          // main row "+": Shift + "="
        ("=", "Equal", none, PlotterKey::Add, none),           // main row "=" (the plus key unshifted)
        ("-", "Minus", none, PlotterKey::Subtract, none),      // main row "-"
        ("+", "NumpadAdd", none, PlotterKey::Add, none),       // keypad "+"
        ("-", "NumpadSubtract", none, PlotterKey::Subtract, none),
        ("+", "NumpadAdd", shift, PlotterKey::Add, none),      // keypad "+" with Shift held
        ("+", "Equal", shift | ctrl, PlotterKey::Add, ctrl),   // Ctrl + "+": the fine zoom
        ("=", "Equal", ctrl, PlotterKey::Add, ctrl),           // Ctrl + "="
        ("-", "Minus", ctrl, PlotterKey::Subtract, ctrl),
        ("+", "BracketRight", none, PlotterKey::Add, none),    // a German keyboard's own "+" key
        ("A", "KeyA", shift, PlotterKey::A, shift),            // Shift stays a modifier of letters
        ("ArrowLeft", "ArrowLeft", shift, PlotterKey::Left, shift), // ... and of named keys
    ] {
        let args = PlotterKeyEventArgs::from_web_key(key, code, held);
        assert_eq!((args.key, args.modifier_keys), (expected_key, expected_modifiers), "key {key:?} code {code:?} held {held:?}");
    }
    assert_eq!(PlotterKey::from_web_key("_", "Minus"), PlotterKey::Unknown, "Shift + \"-\" is not bound");
}

#[test]
fn every_zoom_key_a_web_user_presses_reaches_the_web_tables_zoom_commands() {
    let c = crate::PlotController::new();
    let name = |key: &str, code: &str, held: PlotterModifierKeys| {
        let a = PlotterKeyEventArgs::from_web_key(key, code, held);
        c.get_command(&crate::PlotterInputGesture::Key(crate::PlotterKeyGesture::new(a.key, a.modifier_keys))).map(|cmd| cmd.name().to_string())
    };
    let (none, shift, ctrl) = (PlotterModifierKeys::NONE, PlotterModifierKeys::SHIFT, PlotterModifierKeys::CONTROL);
    assert_eq!(name("+", "Equal", shift).as_deref(), Some("ZoomIn"), "before the fix: None");
    assert_eq!(name("=", "Equal", none).as_deref(), Some("ZoomIn"));
    assert_eq!(name("+", "NumpadAdd", none).as_deref(), Some("ZoomIn"));
    assert_eq!(name("-", "Minus", none).as_deref(), Some("ZoomOut"));
    assert_eq!(name("-", "NumpadSubtract", none).as_deref(), Some("ZoomOut"));
    assert_eq!(name("+", "Equal", shift | ctrl).as_deref(), Some("ZoomInFine"));
    assert_eq!(name("-", "Minus", ctrl).as_deref(), Some("ZoomOutFine"));
}
