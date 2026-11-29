//! The [`PlotView`] the plot layer hands its controller: what the controller asks the view to
//! show (tracker, zoom rectangle, cursor, clipboard text) is kept here, then drawn by the layer
//! and handed on to the application once the controller call is over.

use crate::{CursorType, PlotView, PlotterRect, SharedPlotModel, TrackerHitResult};

/// What the view shows besides the plot, and what it still has to tell the application.
#[derive(Debug, Default)]
pub(crate) struct ViewState {
    pub(crate) tracker: Option<TrackerHitResult>,
    pub(crate) zoom_rectangle: Option<PlotterRect>,
    pub(crate) cursor: CursorType,
    /// True when the tracker or the zoom rectangle changed since the overlay was last drawn.
    pub(crate) overlay_changed: bool,
    /// Tracker changes for the application's callback (None: hidden), oldest first.
    pub(crate) tracker_events: Vec<Option<TrackerHitResult>>,
    /// A cursor change for the canvas element.
    pub(crate) cursor_changed: Option<CursorType>,
    /// Clipboard texts the controller asked for.
    pub(crate) clipboard: Vec<String>,
}

/// The view of one controller call: the model, the view's area and the state above.
pub(crate) struct LayerView<'a> {
    pub(crate) model: SharedPlotModel,
    pub(crate) client_area: PlotterRect,
    pub(crate) state: &'a mut ViewState,
}

impl PlotView for LayerView<'_> {
    fn actual_model(&self) -> Option<SharedPlotModel> {
        Some(self.model.clone())
    }

    fn client_area(&self) -> PlotterRect {
        self.client_area
    }

    fn show_tracker(&mut self, tracker_hit_result: TrackerHitResult) {
        if self.state.tracker.as_ref() != Some(&tracker_hit_result) {
            self.state.tracker = Some(tracker_hit_result.clone());
            self.state.overlay_changed = true;
            self.state.tracker_events.push(Some(tracker_hit_result));
        }
    }

    fn hide_tracker(&mut self) {
        if self.state.tracker.take().is_some() {
            self.state.overlay_changed = true;
            self.state.tracker_events.push(None);
        }
    }

    fn show_zoom_rectangle(&mut self, rectangle: PlotterRect) {
        if self.state.zoom_rectangle != Some(rectangle) {
            self.state.zoom_rectangle = Some(rectangle);
            self.state.overlay_changed = true;
        }
    }

    fn hide_zoom_rectangle(&mut self) {
        if self.state.zoom_rectangle.take().is_some() {
            self.state.overlay_changed = true;
        }
    }

    fn set_cursor_type(&mut self, cursor_type: CursorType) {
        if self.state.cursor != cursor_type {
            self.state.cursor = cursor_type;
            self.state.cursor_changed = Some(cursor_type);
        }
    }

    fn set_clipboard_text(&mut self, text: &str) {
        self.state.clipboard.push(text.to_string());
    }
}

/// The CSS cursor of a cursor type: Default "default", Pan "grabbing",
/// ZoomRectangle "crosshair", ZoomHorizontal "ew-resize", ZoomVertical "ns-resize".
pub fn css_cursor(cursor_type: CursorType) -> &'static str {
    match cursor_type {
        CursorType::Default => "default",
        CursorType::Pan => "grabbing",
        CursorType::ZoomRectangle => "crosshair",
        CursorType::ZoomHorizontal => "ew-resize",
        CursorType::ZoomVertical => "ns-resize",
    }
}
