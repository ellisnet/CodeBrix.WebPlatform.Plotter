//! `PlotView`: the view contract the controller drives (C# `IView` + `IPlotView`).

use super::SharedPlotModel;
use crate::{CursorType, PlotterRect, TrackerHitResult};

/// What a view that shows a plot does for the controller (C# `IPlotView`, with its base
/// `IView`). The package's `PlotLayer` / `PlotCanvas` implement it; a developer hosting a model
/// another way implements it too. Commands and manipulators reach the model through
/// [`actual_model`](PlotView::actual_model) and tell the view what to show through the rest.
///
/// C# `IView.ActualController` has no twin: the controller is the value the view hands its
/// events to, and it passes itself to the commands.
///
/// The tracker and the zoom rectangle are DRAWN by the view (over the plot, in the canvas); the
/// cursor is the view element's cursor; clipboard text goes to the browser's clipboard, which may
/// refuse it (no user gesture, an insecure page) - then nothing else changes.
pub trait PlotView {
    /// The model shown (C# `ActualModel`); `None` while the view shows none.
    fn actual_model(&self) -> Option<SharedPlotModel>;

    /// The view's area, in screen units, with its top-left at (0, 0) when the plot fills the view
    /// (C# `ClientArea`).
    fn client_area(&self) -> PlotterRect;

    /// Asks for the plot to be drawn again (C# `InvalidatePlot(updateData = true)`): `true`
    /// when the data changed. By default it calls
    /// [`SharedPlotModel::invalidate_plot`] on the actual model, whose redraw request the view
    /// installed.
    fn invalidate_plot(&mut self, update_data: bool) {
        if let Some(model) = self.actual_model() {
            model.invalidate_plot(update_data);
        }
    }

    /// Shows the tracker for a hit (C# `ShowTracker(trackerHitResult)`). Nothing by default.
    fn show_tracker(&mut self, tracker_hit_result: TrackerHitResult) {
        let _ = tracker_hit_result;
    }

    /// Hides the tracker (C# `HideTracker()`). Nothing by default.
    fn hide_tracker(&mut self) {}

    /// Shows the zoom rectangle, in screen units (C# `ShowZoomRectangle(rectangle)`). Nothing by
    /// default.
    fn show_zoom_rectangle(&mut self, rectangle: PlotterRect) {
        let _ = rectangle;
    }

    /// Hides the zoom rectangle (C# `HideZoomRectangle()`). Nothing by default.
    fn hide_zoom_rectangle(&mut self) {}

    /// Sets the view's cursor (C# `SetCursorType(cursorType)`). Nothing by default.
    fn set_cursor_type(&mut self, cursor_type: CursorType) {
        let _ = cursor_type;
    }

    /// Puts text on the clipboard (C# `SetClipboardText(text)`). Nothing by default.
    fn set_clipboard_text(&mut self, text: &str) {
        let _ = text;
    }
}
