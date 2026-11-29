//! The two binding tables, bind / unbind, and that every binding of each table is reached from
//! the event a view sends.

use std::cell::RefCell;
use std::rc::Rc;

use super::tests_support::{line_model, FakeView};
use crate::{
    DelegatePlotCommand, InputCommandBinding, PlotCommands, PlotController, PlotterInputEvent, PlotterInputGesture, PlotterKey, PlotterKeyEventArgs, PlotterKeyGesture,
    PlotterModifierKeys, PlotterMouseButton, PlotterMouseDownEventArgs, PlotterMouseDownGesture, PlotterMouseEventArgs, PlotterMouseWheelEventArgs, PlotterShakeGesture,
    PlotterTouchEventArgs, ScreenPoint, ViewCommand,
};

/// The .NET controller's default bindings in its order, as the observation program listed them
/// from the published package - less `Key(C, Control, Alt) -> CopyCode` and `Shake -> Reset`.
const DESKTOP_TABLE: &[&str] = &[
    "MouseDown(Middle, None, 1) -> ZoomRectangle",
    "MouseDown(Right, Control, 1) -> ZoomRectangle",
    "MouseDown(Left, Control, Alt, 1) -> ZoomRectangle",
    "MouseDown(Middle, None, 2) -> ResetAt",
    "MouseDown(Right, Control, 2) -> ResetAt",
    "MouseDown(Left, Control, Alt, 2) -> ResetAt",
    "Key(A, None) -> Reset",
    "Key(Home, None) -> Reset",
    "MouseDown(Right, None, 1) -> PanAt",
    "MouseDown(Left, Alt, 1) -> PanAt",
    "Key(Left, None) -> PanLeft",
    "Key(Right, None) -> PanRight",
    "Key(Up, None) -> PanUp",
    "Key(Down, None) -> PanDown",
    "Key(Left, Control) -> PanLeftFine",
    "Key(Right, Control) -> PanRightFine",
    "Key(Up, Control) -> PanUpFine",
    "Key(Down, Control) -> PanDownFine",
    "MouseDown(Left, None, 1) -> SnapTrack",
    "MouseDown(Left, Control, 1) -> Track",
    "MouseDown(Left, Shift, 1) -> PointsOnlyTrack",
    "Touch -> PanZoomTrackByTouch",
    "MouseDown(XButton1, None, 1) -> ZoomInAt",
    "MouseDown(XButton2, None, 1) -> ZoomOutAt",
    "MouseWheel(None) -> ZoomWheel",
    "MouseWheel(Control) -> ZoomWheelFine",
    "Key(Add, None) -> ZoomIn",
    "Key(Subtract, None) -> ZoomOut",
    "Key(PageUp, None) -> ZoomIn",
    "Key(PageDown, None) -> ZoomOut",
    "Key(Add, Control) -> ZoomInFine",
    "Key(Subtract, Control) -> ZoomOutFine",
    "Key(PageUp, Control) -> ZoomInFine",
    "Key(PageDown, Control) -> ZoomOutFine",
];

/// The web default table.
const WEB_TABLE: &[&str] = &[
    "MouseEnter(None) -> HoverSnapTrack",
    "MouseDown(Left, None, 1) -> PanAt",
    "MouseDown(Left, Shift, 1) -> ZoomRectangle",
    "MouseDown(Left, None, 2) -> ResetAt",
    "MouseWheel(None) -> ZoomWheel",
    "MouseWheel(Control) -> ZoomWheelFine",
    "Touch -> PanZoomTrackByTouch",
    "Key(A, None) -> Reset",
    "Key(Home, None) -> Reset",
    "Key(Left, None) -> PanLeft",
    "Key(Right, None) -> PanRight",
    "Key(Up, None) -> PanUp",
    "Key(Down, None) -> PanDown",
    "Key(Left, Control) -> PanLeftFine",
    "Key(Right, Control) -> PanRightFine",
    "Key(Up, Control) -> PanUpFine",
    "Key(Down, Control) -> PanDownFine",
    "Key(Add, None) -> ZoomIn",
    "Key(Subtract, None) -> ZoomOut",
    "Key(Add, Control) -> ZoomInFine",
    "Key(Subtract, Control) -> ZoomOutFine",
];

fn listing(c: &PlotController) -> Vec<String> {
    c.input_command_bindings().iter().map(|b| b.to_string()).collect()
}

#[test]
fn the_default_controller_has_the_web_table() {
    assert_eq!(listing(&PlotController::new()), WEB_TABLE);
    assert_eq!(listing(&PlotController::default()), WEB_TABLE);
}

#[test]
fn the_desktop_preset_is_the_observed_dotnet_table_less_copy_code_and_shake() {
    assert_eq!(listing(&PlotController::with_desktop_bindings()), DESKTOP_TABLE);
    let mut c = PlotController::new();
    c.bind_mouse_down(PlotterMouseButton::Middle, PlotCommands::reset_at());
    c.bind_desktop_defaults();
    assert_eq!(listing(&c), DESKTOP_TABLE, "bind_desktop_defaults replaces every binding");
    c.bind_web_defaults();
    assert_eq!(listing(&c), WEB_TABLE);
    assert!(listing(&PlotController::with_desktop_bindings()).iter().all(|s| !s.contains("CopyCode") && !s.contains("Shake")));
}

#[test]
fn the_web_table_leaves_the_browsers_buttons_and_page_keys_alone() {
    let c = PlotController::new();
    for b in [PlotterMouseButton::Right, PlotterMouseButton::Middle, PlotterMouseButton::XButton1, PlotterMouseButton::XButton2] {
        assert!(!c.input_command_bindings().iter().any(|x| matches!(x.gesture(), PlotterInputGesture::MouseDown(g) if g.mouse_button == b)), "{b:?} is bound");
    }
    for k in [PlotterKey::PageUp, PlotterKey::PageDown] {
        assert!(!c.input_command_bindings().iter().any(|x| matches!(x.gesture(), PlotterInputGesture::Key(g) if g.key == k)), "{k:?} is bound");
    }
}

/// A controller with the same gestures as `table`, each bound to a command that records the
/// original command's name.
fn recording_controller(table: &PlotController, hits: &Rc<RefCell<Vec<String>>>) -> PlotController {
    let mut c = PlotController::without_bindings();
    for b in table.input_command_bindings() {
        let name = b.command().name().to_string();
        let h = hits.clone();
        let command: ViewCommand = match b.command() {
            ViewCommand::MouseDown(_) => DelegatePlotCommand::<PlotterMouseDownEventArgs>::new(name.clone(), move |_, _, e| {
                h.borrow_mut().push(name.clone());
                e.handled = true;
            })
            .into(),
            ViewCommand::Mouse(_) => DelegatePlotCommand::<PlotterMouseEventArgs>::new(name.clone(), move |_, _, e| {
                h.borrow_mut().push(name.clone());
                e.handled = true;
            })
            .into(),
            ViewCommand::MouseWheel(_) => DelegatePlotCommand::<PlotterMouseWheelEventArgs>::new(name.clone(), move |_, _, e| {
                h.borrow_mut().push(name.clone());
                e.handled = true;
            })
            .into(),
            ViewCommand::Key(_) => DelegatePlotCommand::<PlotterKeyEventArgs>::new(name.clone(), move |_, _, e| {
                h.borrow_mut().push(name.clone());
                e.handled = true;
            })
            .into(),
            ViewCommand::Touch(_) => DelegatePlotCommand::<PlotterTouchEventArgs>::new(name.clone(), move |_, _, e| {
                h.borrow_mut().push(name.clone());
                e.handled = true;
            })
            .into(),
        };
        c.bind(*b.gesture(), command).unwrap();
    }
    c
}

/// Sends the event a view would send for a gesture; returns whether it was handled.
fn send(c: &mut PlotController, view: &mut FakeView, gesture: &PlotterInputGesture) -> bool {
    let at = ScreenPoint::new(300.0, 200.0);
    match *gesture {
        PlotterInputGesture::MouseDown(g) => {
            let mut e = PlotterMouseDownEventArgs::new(at, g.mouse_button, g.click_count, g.modifiers);
            let handled = c.handle_mouse_down(view, &mut e);
            c.handle_mouse_up(view, &mut PlotterMouseEventArgs::new(at, g.modifiers));
            handled
        }
        PlotterInputGesture::MouseEnter(g) => {
            let handled = c.handle_mouse_enter(view, &mut PlotterMouseEventArgs::new(at, g.modifiers));
            c.handle_mouse_leave(view, &mut PlotterMouseEventArgs::new(at, g.modifiers));
            handled
        }
        PlotterInputGesture::MouseWheel(g) => c.handle_mouse_wheel(view, &mut PlotterMouseWheelEventArgs::new(at, 120, g.modifiers)),
        PlotterInputGesture::Key(g) => c.handle_key_down(view, &mut PlotterKeyEventArgs::new(g.key, g.modifiers)),
        PlotterInputGesture::Touch(_) => {
            let handled = c.handle_touch_started(view, &mut PlotterTouchEventArgs::at(at));
            c.handle_touch_completed(view, &mut PlotterTouchEventArgs::at(at));
            handled
        }
        PlotterInputGesture::Shake(_) => c.handle_gesture(view, gesture, PlotterInputEvent::Key(&mut PlotterKeyEventArgs::default())),
    }
}

fn assert_every_binding_dispatches(table: PlotController) {
    let hits = Rc::new(RefCell::new(Vec::new()));
    let mut c = recording_controller(&table, &hits);
    let mut view = FakeView::new(line_model());
    for b in table.input_command_bindings() {
        hits.borrow_mut().clear();
        assert!(send(&mut c, &mut view, b.gesture()), "{b}: not handled");
        assert_eq!(*hits.borrow(), vec![b.command().name().to_string()], "{b}");
    }
}

#[test]
fn every_web_binding_dispatches_its_command_from_the_views_event() {
    assert_every_binding_dispatches(PlotController::new());
}

#[test]
fn every_desktop_binding_dispatches_its_command_from_the_views_event() {
    assert_every_binding_dispatches(PlotController::with_desktop_bindings());
}

#[test]
fn an_unbound_gesture_is_not_handled() {
    let mut c = PlotController::with_desktop_bindings();
    let mut v = FakeView::new(line_model());
    assert!(!c.handle_key_down(&mut v, &mut PlotterKeyEventArgs::new(PlotterKey::B, PlotterModifierKeys::NONE)));
    assert!(!c.handle_key_down(&mut v, &mut PlotterKeyEventArgs::new(PlotterKey::Left, PlotterModifierKeys::SHIFT)));
    let mut e = PlotterMouseDownEventArgs::new(ScreenPoint::new(1.0, 1.0), PlotterMouseButton::XButton1, 1, PlotterModifierKeys::CONTROL);
    assert!(!c.handle_mouse_down(&mut v, &mut e));
    let mut e = PlotterMouseDownEventArgs::new(ScreenPoint::new(300.0, 200.0), PlotterMouseButton::Left, 0, PlotterModifierKeys::NONE);
    assert!(!c.handle_mouse_down(&mut v, &mut e), "click count 0 matches no binding (observed)");
    assert!(!c.handle_mouse_move(&mut v, &mut PlotterMouseEventArgs::default()));
    assert!(!c.handle_mouse_up(&mut v, &mut PlotterMouseEventArgs::default()));
    assert!(!c.handle_mouse_leave(&mut v, &mut PlotterMouseEventArgs::default()));
    assert!(!c.handle_mouse_enter(&mut v, &mut PlotterMouseEventArgs::default()), "the desktop table has no hover binding");
    assert!(!c.handle_touch_delta(&mut v, &mut PlotterTouchEventArgs::default()));
    assert!(!c.handle_touch_completed(&mut v, &mut PlotterTouchEventArgs::default()));
    assert!(!c.handle_mouse_wheel(&mut v, &mut PlotterMouseWheelEventArgs::new(ScreenPoint::new(300.0, 200.0), 120, PlotterModifierKeys::SHIFT)));
    assert_eq!(v.take_log(), "");
}

#[test]
fn binding_a_gesture_again_replaces_its_command_and_moves_it_to_the_end() {
    let mut c = PlotController::with_desktop_bindings();
    let n = c.input_command_bindings().len();
    c.bind_key_down(PlotterKey::Home, PlotCommands::zoom_in());
    assert_eq!(c.input_command_bindings().len(), n);
    assert_eq!(c.input_command_bindings().last().unwrap().to_string(), "Key(Home, None) -> ZoomIn", "observed: position 35 of 36 in .NET");
    let g: PlotterInputGesture = PlotterKeyGesture::new(PlotterKey::Home, PlotterModifierKeys::NONE).into();
    assert_eq!(c.get_command(&g).unwrap().name(), "ZoomIn");
}

#[test]
fn unbind_by_gesture_by_command_and_all() {
    let mut c = PlotController::with_desktop_bindings();
    let n = c.input_command_bindings().len();
    c.unbind_command(PlotCommands::reset());
    assert_eq!(c.input_command_bindings().len(), n - 2, "A and Home");
    c.unbind_mouse_down(PlotterMouseButton::Left);
    assert_eq!(c.input_command_bindings().len(), n - 3);
    c.unbind_mouse_down_modifiers(PlotterMouseButton::Left, PlotterModifierKeys::CONTROL);
    c.unbind_mouse_down_clicks(PlotterMouseButton::Middle, PlotterModifierKeys::NONE, 2);
    c.unbind_key_down(PlotterKey::Left);
    c.unbind_key_down_modifiers(PlotterKey::Left, PlotterModifierKeys::CONTROL);
    c.unbind_mouse_wheel();
    c.unbind_mouse_wheel_modifiers(PlotterModifierKeys::CONTROL);
    c.unbind_touch_down();
    assert_eq!(c.input_command_bindings().len(), n - 10);
    let listed = listing(&c).join("\n");
    for gone in ["MouseDown(Left, None, 1)", "MouseDown(Left, Control, 1)", "MouseDown(Middle, None, 2)", "Key(Left, None)", "Key(Left, Control)", "MouseWheel", "Touch", "Reset\n"] {
        assert!(!listed.contains(gone), "{gone} still bound:\n{listed}");
    }
    c.unbind_gesture(PlotterMouseDownGesture::from_button(PlotterMouseButton::Right));
    assert_eq!(c.input_command_bindings().len(), n - 11);
    let mut w = PlotController::new();
    w.unbind_mouse_enter();
    assert!(!listing(&w).iter().any(|s| s.contains("MouseEnter")));
    c.unbind_all();
    assert!(c.input_command_bindings().is_empty());
    let mut v = FakeView::new(line_model());
    let mut e = PlotterKeyEventArgs::new(PlotterKey::A, PlotterModifierKeys::NONE);
    assert!(!c.handle_key_down(&mut v, &mut e));
}

#[test]
fn a_command_that_does_not_take_the_gestures_events_is_refused() {
    let mut c = PlotController::without_bindings();
    let err = c.bind(PlotterMouseDownGesture::from_button(PlotterMouseButton::Left), PlotCommands::reset()).unwrap_err();
    assert!(err.message().contains("Reset"), "{err}");
    assert!(c.bind(PlotterKeyGesture::new(PlotterKey::A, PlotterModifierKeys::NONE), PlotCommands::pan_at()).is_err());
    assert!(InputCommandBinding::new(PlotterShakeGesture, PlotCommands::zoom_wheel()).is_err());
    // Mouse commands bind to presses and the wheel too (C#'s contravariance); key commands to the shake.
    assert!(c.bind(PlotterMouseDownGesture::from_button(PlotterMouseButton::Middle), PlotCommands::reset_at()).is_ok());
    assert!(c.bind(PlotterShakeGesture, PlotCommands::reset()).is_ok());
    assert_eq!(c.input_command_bindings().len(), 2);
}

#[test]
fn the_shake_gesture_runs_its_command_only_through_handle_gesture() {
    let mut c = PlotController::without_bindings();
    c.bind(PlotterShakeGesture, PlotCommands::reset()).unwrap();
    let mut v = FakeView::new(line_model());
    let mut e = PlotterKeyEventArgs::new(PlotterKey::A, PlotterModifierKeys::NONE);
    assert!(c.handle_gesture(&mut v, &PlotterShakeGesture.into(), PlotterInputEvent::Key(&mut e)), "observed: true in .NET");
    assert!(!c.handle_key_down(&mut v, &mut PlotterKeyEventArgs::new(PlotterKey::A, PlotterModifierKeys::NONE)), "A itself is not bound");
}

#[test]
fn commands_compare_by_identity_and_keep_the_dotnet_names() {
    assert_eq!(PlotCommands::pan_at(), PlotCommands::pan_at());
    assert_ne!(ViewCommand::from(PlotCommands::zoom_in()), ViewCommand::from(PlotCommands::zoom_out()));
    let a = DelegatePlotCommand::<PlotterKeyEventArgs>::new("mine", |_, _, _| {});
    let b = DelegatePlotCommand::<PlotterKeyEventArgs>::new("mine", |_, _, _| {});
    assert_eq!(a, a.clone());
    assert_ne!(a, b);
    let names: Vec<String> = [
        ViewCommand::from(PlotCommands::reset()),
        PlotCommands::reset_at().into(),
        PlotCommands::pan_at().into(),
        PlotCommands::pan_left().into(),
        PlotCommands::pan_right().into(),
        PlotCommands::pan_up().into(),
        PlotCommands::pan_down().into(),
        PlotCommands::pan_left_fine().into(),
        PlotCommands::pan_right_fine().into(),
        PlotCommands::pan_up_fine().into(),
        PlotCommands::pan_down_fine().into(),
        PlotCommands::zoom_rectangle().into(),
        PlotCommands::zoom_wheel().into(),
        PlotCommands::zoom_wheel_fine().into(),
        PlotCommands::zoom_in_at().into(),
        PlotCommands::zoom_out_at().into(),
        PlotCommands::zoom_in().into(),
        PlotCommands::zoom_out().into(),
        PlotCommands::zoom_in_fine().into(),
        PlotCommands::zoom_out_fine().into(),
        PlotCommands::track().into(),
        PlotCommands::snap_track().into(),
        PlotCommands::points_only_track().into(),
        PlotCommands::hover_track().into(),
        PlotCommands::hover_snap_track().into(),
        PlotCommands::hover_points_only_track().into(),
        PlotCommands::pan_zoom_by_touch().into(),
        PlotCommands::snap_track_touch().into(),
        PlotCommands::points_only_track_touch().into(),
        PlotCommands::pan_zoom_track_by_touch().into(),
    ]
    .iter()
    .map(|c| c.name().to_string())
    .collect();
    assert_eq!(
        names.join(" "),
        "Reset ResetAt PanAt PanLeft PanRight PanUp PanDown PanLeftFine PanRightFine PanUpFine PanDownFine ZoomRectangle ZoomWheel ZoomWheelFine ZoomInAt ZoomOutAt ZoomIn ZoomOut ZoomInFine ZoomOutFine Track SnapTrack PointsOnlyTrack HoverTrack HoverSnapTrack HoverPointsOnlyTrack PanZoomByTouch SnapTrackTouch PointsOnlyTrackTouch PanZoomTrackByTouch"
    );
}

#[test]
fn an_application_command_can_add_a_manipulator_and_read_the_model() {
    let mut c = PlotController::without_bindings();
    c.bind_mouse_down(
        PlotterMouseButton::Middle,
        DelegatePlotCommand::<PlotterMouseDownEventArgs>::new("ZoomAllTwice", |view, _c, e| {
            if let Some(m) = view.actual_model() {
                m.update(|m| m.zoom_all_axes(2.0));
            }
            view.invalidate_plot(false);
            e.handled = true;
        }),
    );
    let mut v = FakeView::new(line_model());
    let mut e = PlotterMouseDownEventArgs::new(ScreenPoint::new(300.0, 200.0), PlotterMouseButton::Middle, 1, PlotterModifierKeys::NONE);
    assert!(c.handle_mouse_down(&mut v, &mut e));
    let r = v.ranges();
    assert!((r[0].1 - r[0].0 - 5.1).abs() < 1e-9, "{r:?}");
    assert_eq!(v.take_log(), "invalidate False");
}

#[test]
fn an_enter_or_touch_without_its_end_does_not_stack_manipulators() {
    let mut c = PlotController::new();
    let mut v = FakeView::new(line_model());
    let at = ScreenPoint::new(300.0, 200.0);
    c.handle_mouse_enter(&mut v, &mut PlotterMouseEventArgs::new(at, PlotterModifierKeys::NONE));
    c.handle_mouse_enter(&mut v, &mut PlotterMouseEventArgs::new(at, PlotterModifierKeys::NONE));
    assert_eq!(c.mouse_hover_manipulator_count(), 1);
    c.handle_touch_started(&mut v, &mut PlotterTouchEventArgs::at(at));
    c.handle_touch_started(&mut v, &mut PlotterTouchEventArgs::at(at));
    assert_eq!(c.touch_manipulator_count(), 1);
}
