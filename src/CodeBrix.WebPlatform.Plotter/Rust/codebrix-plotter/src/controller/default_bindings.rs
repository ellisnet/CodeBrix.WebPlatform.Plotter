//! The two default binding tables: the WEB table (the default) and the DESKTOP preset (the .NET
//! library's table).

use super::{PlotCommands, PlotController};
use crate::input::{PlotterKey, PlotterModifierKeys, PlotterMouseButton};

const CTRL: PlotterModifierKeys = PlotterModifierKeys::CONTROL;
const SHIFT: PlotterModifierKeys = PlotterModifierKeys::SHIFT;
const ALT: PlotterModifierKeys = PlotterModifierKeys::ALT;
const NONE: PlotterModifierKeys = PlotterModifierKeys::NONE;

impl PlotController {
    /// The arrows pan by a tenth of the plot area, with Ctrl by a hundredth (both tables).
    fn bind_arrow_keys(&mut self) {
        self.bind_key_down(PlotterKey::Left, PlotCommands::pan_left());
        self.bind_key_down(PlotterKey::Right, PlotCommands::pan_right());
        self.bind_key_down(PlotterKey::Up, PlotCommands::pan_up());
        self.bind_key_down(PlotterKey::Down, PlotCommands::pan_down());
        self.bind_key_down_modifiers(PlotterKey::Left, CTRL, PlotCommands::pan_left_fine());
        self.bind_key_down_modifiers(PlotterKey::Right, CTRL, PlotCommands::pan_right_fine());
        self.bind_key_down_modifiers(PlotterKey::Up, CTRL, PlotCommands::pan_up_fine());
        self.bind_key_down_modifiers(PlotterKey::Down, CTRL, PlotCommands::pan_down_fine());
    }

    /// Replaces every binding with the WEB default table (what [`PlotController::new`] has):
    /// hovering shows the snapping tracker; left drag pans; Shift + left drag draws a zoom
    /// rectangle; left double-click resets the axes under the pointer; the wheel zooms (Ctrl +
    /// wheel in fine steps); touch pans, pinches and tracks; the keys as in .NET (A / Home
    /// reset, arrows pan, Add / Subtract zoom, with Ctrl finer). The right, middle and extra
    /// buttons and PageUp / PageDown are not bound: the browser keeps its context menu,
    /// auto-scroll, Back / Forward and page scrolling.
    pub fn bind_web_defaults(&mut self) {
        self.unbind_all();
        self.bind_mouse_enter(PlotCommands::hover_snap_track());
        self.bind_mouse_down(PlotterMouseButton::Left, PlotCommands::pan_at());
        self.bind_mouse_down_modifiers(PlotterMouseButton::Left, SHIFT, PlotCommands::zoom_rectangle());
        self.bind_mouse_down_clicks(PlotterMouseButton::Left, NONE, 2, PlotCommands::reset_at());
        self.bind_mouse_wheel(PlotCommands::zoom_wheel());
        self.bind_mouse_wheel_modifiers(CTRL, PlotCommands::zoom_wheel_fine());
        self.bind_touch_down(PlotCommands::pan_zoom_track_by_touch());
        self.bind_key_down(PlotterKey::A, PlotCommands::reset());
        self.bind_key_down(PlotterKey::Home, PlotCommands::reset());
        self.bind_arrow_keys();
        self.bind_key_down(PlotterKey::Add, PlotCommands::zoom_in());
        self.bind_key_down(PlotterKey::Subtract, PlotCommands::zoom_out());
        self.bind_key_down_modifiers(PlotterKey::Add, CTRL, PlotCommands::zoom_in_fine());
        self.bind_key_down_modifiers(PlotterKey::Subtract, CTRL, PlotCommands::zoom_out_fine());
    }

    /// Replaces every binding with the .NET library's default table (C# `new
    /// PlotController()`, observed from the published package), less CopyCode (no source code
    /// is emitted) and Shake (nothing in a browser raises it): left SnapTrack, Ctrl + left Track,
    /// Shift + left PointsOnlyTrack; right and Alt + left PanAt; middle, Ctrl + right and Ctrl +
    /// Alt + left ZoomRectangle, their double clicks ResetAt; XButton1 / XButton2 ZoomInAt /
    /// ZoomOutAt; wheel ZoomWheel, Ctrl + wheel ZoomWheelFine; touch PanZoomTrackByTouch; A and
    /// Home Reset; arrows (Ctrl: fine) pan; Add and PageUp ZoomIn, Subtract and PageDown ZoomOut
    /// (Ctrl: fine).
    pub fn bind_desktop_defaults(&mut self) {
        use PlotterMouseButton::{Left, Middle, Right, XButton1, XButton2};
        // In the order the .NET controller lists them.
        self.unbind_all();
        self.bind_mouse_down(Middle, PlotCommands::zoom_rectangle());
        self.bind_mouse_down_modifiers(Right, CTRL, PlotCommands::zoom_rectangle());
        self.bind_mouse_down_modifiers(Left, CTRL | ALT, PlotCommands::zoom_rectangle());
        self.bind_mouse_down_clicks(Middle, NONE, 2, PlotCommands::reset_at());
        self.bind_mouse_down_clicks(Right, CTRL, 2, PlotCommands::reset_at());
        self.bind_mouse_down_clicks(Left, CTRL | ALT, 2, PlotCommands::reset_at());
        self.bind_key_down(PlotterKey::A, PlotCommands::reset());
        self.bind_key_down(PlotterKey::Home, PlotCommands::reset());
        self.bind_mouse_down(Right, PlotCommands::pan_at());
        self.bind_mouse_down_modifiers(Left, ALT, PlotCommands::pan_at());
        self.bind_arrow_keys();
        self.bind_mouse_down(Left, PlotCommands::snap_track());
        self.bind_mouse_down_modifiers(Left, CTRL, PlotCommands::track());
        self.bind_mouse_down_modifiers(Left, SHIFT, PlotCommands::points_only_track());
        self.bind_touch_down(PlotCommands::pan_zoom_track_by_touch());
        self.bind_mouse_down(XButton1, PlotCommands::zoom_in_at());
        self.bind_mouse_down(XButton2, PlotCommands::zoom_out_at());
        self.bind_mouse_wheel(PlotCommands::zoom_wheel());
        self.bind_mouse_wheel_modifiers(CTRL, PlotCommands::zoom_wheel_fine());
        self.bind_key_down(PlotterKey::Add, PlotCommands::zoom_in());
        self.bind_key_down(PlotterKey::Subtract, PlotCommands::zoom_out());
        self.bind_key_down(PlotterKey::PageUp, PlotCommands::zoom_in());
        self.bind_key_down(PlotterKey::PageDown, PlotCommands::zoom_out());
        self.bind_key_down_modifiers(PlotterKey::Add, CTRL, PlotCommands::zoom_in_fine());
        self.bind_key_down_modifiers(PlotterKey::Subtract, CTRL, PlotCommands::zoom_out_fine());
        self.bind_key_down_modifiers(PlotterKey::PageUp, CTRL, PlotCommands::zoom_in_fine());
        self.bind_key_down_modifiers(PlotterKey::PageDown, CTRL, PlotCommands::zoom_out_fine());
    }
}
