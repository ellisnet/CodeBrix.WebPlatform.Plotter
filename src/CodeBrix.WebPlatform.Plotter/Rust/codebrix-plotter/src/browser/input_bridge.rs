//! Canvas input to the controller's event arguments: pointer down / move / up per
//! pointer id - mouse and pen as the mouse, every touch pointer into touch arguments built from
//! ALL active touches in the order they went down -, the wheel at its place with its modifiers,
//! keys while the plot has the keyboard. Also the answers the canvas host asks for before an
//! event (does the plot claim this key, this turn of the wheel).

use codebrix_webgpu::{CanvasInput, ModifierKeys, PointerButton, PointerKind};

use crate::{
    PlotController, PlotModel, PlotView, PlotterInputGesture, PlotterKey, PlotterKeyEventArgs, PlotterKeyGesture, PlotterModifierKeys, PlotterMouseButton,
    PlotterMouseDownEventArgs, PlotterMouseEventArgs, PlotterMouseWheelEventArgs, PlotterMouseWheelGesture, PlotterRect, PlotterTouchEventArgs, ScreenPoint, SharedPlotModel,
};

/// The pointers and the keyboard as one plot sees them.
#[derive(Debug, Default)]
pub(crate) struct InputBridge {
    /// Mouse or pen pointers pressed inside the plot (their moves and release are the plot's,
    /// wherever they go).
    mouse_pointers: Vec<i32>,
    /// The touch pointers of the plot's touch gesture, in the order they went down.
    touches: Vec<(i32, ScreenPoint)>,
    /// True while the mouse is over the plot (hover tracking runs).
    hovering: bool,
    /// The mouse's last position the plot saw (while it hovers or presses), for a tracker that
    /// must look again after the plot changed.
    last_mouse: Option<ScreenPoint>,
    /// True when the last press on the canvas was on this plot: its keys are the plot's.
    pub(crate) has_keyboard: bool,
    /// True once a press on the canvas (or the application) decided who has the keyboard.
    pub(crate) seen_press: bool,
}

/// The controller's modifier keys from the canvas host's.
pub(crate) fn modifiers_of(m: ModifierKeys) -> PlotterModifierKeys {
    PlotterModifierKeys::from_flags(m.ctrl, m.alt, m.shift, m.meta)
}

/// The controller's mouse button from the canvas host's.
pub(crate) fn button_of(b: PointerButton) -> PlotterMouseButton {
    match b {
        PointerButton::Primary => PlotterMouseButton::Left,
        PointerButton::Middle => PlotterMouseButton::Middle,
        PointerButton::Secondary => PlotterMouseButton::Right,
        PointerButton::Back => PlotterMouseButton::XButton1,
        PointerButton::Forward => PlotterMouseButton::XButton2,
        _ => PlotterMouseButton::None,
    }
}

/// The `key` a browser sends for a PHYSICAL key code on a US layout (the canvas host asks for a
/// claim by the code only, before the press's `key` is known): letters, digits, the keypad, the
/// named keys; "Equal" is "=" and with Shift "+", "Minus" is "-" and with Shift "_".
fn key_text_of_code(code: &str, shift: bool) -> String {
    if let Some(letter) = code.strip_prefix("Key") {
        letter.to_ascii_lowercase()
    } else if let Some(digit) = code.strip_prefix("Digit") {
        digit.to_string()
    } else if let Some(rest) = code.strip_prefix("Numpad") {
        match rest {
            "Add" => "+".to_string(),
            "Subtract" => "-".to_string(),
            "Multiply" => "*".to_string(),
            "Divide" => "/".to_string(),
            "Decimal" => ".".to_string(),
            "Enter" => "Enter".to_string(),
            other => other.to_string(),
        }
    } else {
        match code {
            "Equal" if shift => "+".to_string(),
            "Equal" => "=".to_string(),
            "Minus" if shift => "_".to_string(),
            "Minus" => "-".to_string(),
            "Space" => " ".to_string(),
            other => other.to_string(),
        }
    }
}

/// The key a PHYSICAL key code stands for, as `PlotterKey::from_web_key` reads it (the US
/// layout's places of the zoom keys: "Equal" is `Add` with or without Shift, "Minus" is
/// `Subtract`).
#[cfg(test)]
pub(crate) fn key_of_code(code: &str, shift: bool) -> PlotterKey {
    PlotterKey::from_web_key(&key_text_of_code(code, shift), code)
}

/// The key gesture a PHYSICAL key code with these modifiers stands for (the Shift that types a
/// symbol is dropped, as `PlotterKeyEventArgs::from_web_key` does for the press).
pub(crate) fn key_gesture_of_code(code: &str, modifiers: ModifierKeys) -> Option<PlotterKeyGesture> {
    let text = key_text_of_code(code, modifiers.shift);
    let key = PlotterKey::from_web_key(&text, code);
    if key == PlotterKey::Unknown {
        return None;
    }
    Some(PlotterKeyGesture::new(key, PlotterKey::web_gesture_modifiers(&text, modifiers_of(modifiers))))
}

/// True when a turn of the wheel at `p` would act: an axis under the point (inside the plot area
/// both, over an axis that axis - `get_axes_from_point`) allows zooming. Over the title, the
/// padding or a legend outside the plot area nothing would zoom.
pub(crate) fn wheel_would_act(model: &PlotModel, p: ScreenPoint) -> bool {
    let (x, y) = model.get_axes_from_point(p);
    [x, y].into_iter().flatten().filter_map(|i| model.axes.get(i)).any(|a| a.common().is_zoom_enabled)
}

impl InputBridge {
    /// A bridge with nothing pressed; `has_keyboard`: whether the plot has the keyboard before
    /// any press (a plot that fills its canvas does; one of several plots on a canvas waits for a
    /// press on it).
    pub(crate) fn new(has_keyboard: bool) -> InputBridge {
        InputBridge { has_keyboard, ..InputBridge::default() }
    }

    /// Whether the plot claims a key press (the canvas then keeps it from the page): only while
    /// the plot has the keyboard, and only a key the controller has a binding for.
    pub(crate) fn claims_key(&self, controller: &PlotController, code: &str, modifiers: ModifierKeys) -> bool {
        if !self.has_keyboard {
            return false;
        }
        let Some(gesture) = key_gesture_of_code(code, modifiers) else { return false };
        controller.get_command(&PlotterInputGesture::Key(gesture)).is_some()
    }

    /// Whether the plot claims a turn of the wheel at (x, y): on the plot's rectangle, where the
    /// wheel would act (an axis that zooms under the point), with a wheel binding for these
    /// modifiers - and, when the plot leaves the wheel to the page, only with Ctrl held. While
    /// the model is busy the answer is yes (the page must not scroll under a plot mid-gesture).
    pub(crate) fn claims_wheel(controller: &PlotController, model: &SharedPlotModel, area: PlotterRect, x: f64, y: f64, modifiers: ModifierKeys, leave_wheel_to_page: bool) -> bool {
        if !area.contains(x, y) || (leave_wheel_to_page && !modifiers.ctrl) {
            return false;
        }
        if controller.get_command(&PlotterInputGesture::MouseWheel(PlotterMouseWheelGesture::new(modifiers_of(modifiers)))).is_none() {
            return false;
        }
        model.try_read(|m| wheel_would_act(m, ScreenPoint::new(x, y))).unwrap_or(true)
    }

    /// The pointer left the canvas (or the plot's element): hover tracking ends.
    pub(crate) fn pointer_left(&mut self, controller: &mut PlotController, view: &mut dyn PlotView, position: ScreenPoint) -> bool {
        if self.mouse_pointers.is_empty() {
            self.last_mouse = None;
        }
        if self.hovering {
            self.hovering = false;
            let mut args = PlotterMouseEventArgs::new(position, PlotterModifierKeys::NONE);
            return controller.handle_mouse_leave(view, &mut args);
        }
        false
    }

    /// True when a gesture is in progress that shows something for the pointer's place (a hover,
    /// a press, a touch): after the plot changed, [`refresh`](InputBridge::refresh) looks again.
    pub(crate) fn has_pointer_gesture(&self) -> bool {
        (self.last_mouse.is_some() && (self.hovering || !self.mouse_pointers.is_empty())) || !self.touches.is_empty()
    }

    /// The plot changed (new data, a new view, a new size): the trackers in progress look again
    /// at the pointer's and the touch's last positions.
    pub(crate) fn refresh(&mut self, controller: &mut PlotController, view: &mut dyn PlotView) {
        if let Some(p) = self.last_mouse {
            if self.hovering || !self.mouse_pointers.is_empty() {
                controller.refresh_mouse_manipulators(view, &mut PlotterMouseEventArgs::new(p, PlotterModifierKeys::NONE));
            }
        }
        if let Some((_, p)) = self.touches.first() {
            controller.refresh_touch_manipulators(view, &mut PlotterTouchEventArgs::at(*p));
        }
    }

    /// Hands one canvas event to the controller; true when the controller handled it.
    pub(crate) fn dispatch(&mut self, controller: &mut PlotController, view: &mut dyn PlotView, area: PlotterRect, input: &CanvasInput, leave_wheel_to_page: bool) -> bool {
        match input {
            CanvasInput::PointerDown { x, y, pointer_id, button, kind, modifiers, tap_count, .. } => {
                let p = ScreenPoint::new(*x, *y);
                let inside = area.contains(*x, *y);
                self.seen_press = true;
                if *kind == PointerKind::Touch {
                    if self.touches.is_empty() {
                        if !inside {
                            // A touch elsewhere on the canvas takes the keyboard, as a press does.
                            self.has_keyboard = false;
                            return false;
                        }
                        self.has_keyboard = true;
                        self.touches.push((*pointer_id, p));
                        let mut args = PlotterTouchEventArgs::at(p);
                        return controller.handle_touch_started(view, &mut args);
                    }
                    let previous = self.touch_points();
                    self.touches.push((*pointer_id, p));
                    let mut args = PlotterTouchEventArgs::from_touches(&self.touch_points(), &previous);
                    return controller.handle_touch_delta(view, &mut args);
                }
                if !inside {
                    self.has_keyboard = false;
                    return false;
                }
                self.has_keyboard = true;
                self.last_mouse = Some(p);
                if !self.mouse_pointers.contains(pointer_id) {
                    self.mouse_pointers.push(*pointer_id);
                }
                let mut args = PlotterMouseDownEventArgs::new(p, button_of(*button), (*tap_count).max(1), modifiers_of(*modifiers));
                controller.handle_mouse_down(view, &mut args)
            }
            CanvasInput::PointerMove { x, y, pointer_id, kind, modifiers, pressed, .. } => {
                let p = ScreenPoint::new(*x, *y);
                if *kind == PointerKind::Touch {
                    let Some(i) = self.touches.iter().position(|(id, _)| id == pointer_id) else { return false };
                    let previous = self.touch_points();
                    self.touches[i].1 = p;
                    let mut args = PlotterTouchEventArgs::from_touches(&self.touch_points(), &previous);
                    return controller.handle_touch_delta(view, &mut args);
                }
                let mut args = PlotterMouseEventArgs::new(p, modifiers_of(*modifiers));
                if self.mouse_pointers.contains(pointer_id) {
                    self.last_mouse = Some(p);
                    return controller.handle_mouse_move(view, &mut args);
                }
                if *pressed {
                    // A drag that began outside the plot passes over it: not the plot's.
                    return false;
                }
                let inside = area.contains(*x, *y);
                let mut handled = false;
                if inside && !self.hovering {
                    self.hovering = true;
                    self.last_mouse = Some(p);
                    handled |= controller.handle_mouse_enter(view, &mut args);
                } else if !inside && self.hovering {
                    return self.pointer_left(controller, view, p);
                }
                if inside {
                    self.last_mouse = Some(p);
                    handled |= controller.handle_mouse_move(view, &mut args);
                }
                handled
            }
            CanvasInput::PointerUp { x, y, pointer_id, kind, modifiers, cancelled, .. } => {
                let p = ScreenPoint::new(*x, *y);
                if *kind == PointerKind::Touch {
                    let Some(i) = self.touches.iter().position(|(id, _)| id == pointer_id) else { return false };
                    if *cancelled {
                        // The browser took the touch over (a gesture of its own): the whole touch gesture ends without
                        // acting; the other fingers' later events are not the plot's any more.
                        self.touches.clear();
                        let mut args = PlotterTouchEventArgs::at(p);
                        return controller.handle_touch_cancelled(view, &mut args);
                    }
                    let previous = self.touch_points();
                    self.touches.remove(i);
                    if self.touches.is_empty() {
                        let mut args = PlotterTouchEventArgs::at(p);
                        return controller.handle_touch_completed(view, &mut args);
                    }
                    // A finger lifted while others stay: lists of different lengths (no move, no
                    // scale this time), the gesture goes on with the fingers left.
                    let mut args = PlotterTouchEventArgs::from_touches(&self.touch_points(), &previous);
                    return controller.handle_touch_delta(view, &mut args);
                }
                let Some(i) = self.mouse_pointers.iter().position(|id| id == pointer_id) else { return false };
                self.mouse_pointers.remove(i);
                let mut args = PlotterMouseEventArgs::new(p, modifiers_of(*modifiers));
                if *cancelled {
                    // The browser cancelled the pointer: the press ends WITHOUT acting (no zoom, no reset).
                    return controller.handle_mouse_cancel(view, &mut args);
                }
                controller.handle_mouse_up(view, &mut args)
            }
            CanvasInput::Wheel { delta_y, x, y, modifiers, .. } => {
                let Some(model) = view.actual_model() else { return false };
                if !InputBridge::claims_wheel(controller, &model, area, *x, *y, *modifiers, leave_wheel_to_page) {
                    return false;
                }
                let delta = PlotterMouseWheelEventArgs::delta_from_web_wheel(*delta_y, 0);
                if delta == 0 {
                    return false;
                }
                let mut args = PlotterMouseWheelEventArgs::new(ScreenPoint::new(*x, *y), delta, modifiers_of(*modifiers));
                controller.handle_mouse_wheel(view, &mut args)
            }
            CanvasInput::KeyDown { key, code, modifiers, .. } => {
                if !self.has_keyboard {
                    return false;
                }
                let mut args = PlotterKeyEventArgs::from_web_key(key, code, modifiers_of(*modifiers));
                if args.key == PlotterKey::Unknown {
                    return false;
                }
                controller.handle_key_down(view, &mut args)
            }
            _ => false,
        }
    }

    fn touch_points(&self) -> Vec<ScreenPoint> {
        self.touches.iter().map(|(_, p)| *p).collect()
    }
}
