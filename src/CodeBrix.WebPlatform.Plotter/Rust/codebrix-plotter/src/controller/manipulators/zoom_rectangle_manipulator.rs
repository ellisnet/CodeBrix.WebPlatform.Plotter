//! `ZoomRectangleManipulator`: a drag that draws a rectangle and zooms to it.

use super::{deref_to_plot_manipulator, ManipulatorBase, PlotManipulator};
use crate::controller::{axis_actions, PlotView};
use crate::input::PlotterMouseEventArgs;
use crate::{CursorType, PlotterRect};

/// Draws a zoom rectangle while the pointer is dragged and zooms the axes under its start to it
/// when released (C# `ZoomRectangleManipulator`, bound by `PlotCommands::zoom_rectangle`). An
/// axis that cannot zoom (or is missing) makes the rectangle span the plot area in its direction;
/// a rectangle of 10 units or less in either direction zooms nothing. The cursor is
/// `ZoomRectangle`, or `ZoomVertical` / `ZoomHorizontal` when the start found no x / y axis (over
/// an axis, outside the plot area). As observed in .NET, the rectangle is not clipped to the
/// plot area.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ZoomRectangleManipulator {
    /// The axes and start position.
    pub manipulator: PlotManipulator,
    /// What the manipulator found and shows; read through the getters.
    pub computed: ZoomRectangleManipulatorComputed,
}

/// The state of a [`ZoomRectangleManipulator`] (read through its getters).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ZoomRectangleManipulatorComputed {
    pub(crate) is_zoom_enabled: bool,
    pub(crate) zoom_rectangle: PlotterRect,
}
deref_to_plot_manipulator!(ZoomRectangleManipulator);

impl ZoomRectangleManipulator {
    /// A zoom-rectangle manipulator (C# `new ZoomRectangleManipulator(plotView)`).
    pub fn new() -> ZoomRectangleManipulator {
        ZoomRectangleManipulator::default()
    }

    /// True when an axis under the start allows zooming (C# `IsZoomEnabled`).
    pub fn is_zoom_enabled(&self) -> bool {
        self.computed.is_zoom_enabled
    }

    /// The rectangle shown now.
    pub fn zoom_rectangle(&self) -> PlotterRect {
        self.computed.zoom_rectangle
    }

    fn cursor_type(&self) -> CursorType {
        match (self.manipulator.x_axis().is_some(), self.manipulator.y_axis().is_some()) {
            (false, _) => CursorType::ZoomVertical,
            (true, false) => CursorType::ZoomHorizontal,
            (true, true) => CursorType::ZoomRectangle,
        }
    }
}

impl ManipulatorBase<PlotterMouseEventArgs> for ZoomRectangleManipulator {
    fn started(&mut self, view: &mut dyn PlotView, e: &mut PlotterMouseEventArgs) {
        let Some(model) = view.actual_model() else { return };
        {
            let m = model.borrow();
            self.manipulator.assign_axes(&m, e.position);
            self.computed.is_zoom_enabled = self.manipulator.any_zoom_enabled(&m);
        }
        if !self.computed.is_zoom_enabled {
            return;
        }
        self.computed.zoom_rectangle = PlotterRect::new(e.position.x, e.position.y, 0.0, 0.0);
        view.show_zoom_rectangle(self.computed.zoom_rectangle);
        view.set_cursor_type(self.cursor_type());
        e.handled = true;
    }

    fn delta(&mut self, view: &mut dyn PlotView, e: &mut PlotterMouseEventArgs) {
        if !self.computed.is_zoom_enabled {
            return;
        }
        let Some(model) = view.actual_model() else { return };
        let rect = {
            let m = model.borrow();
            let pa = m.plot_area();
            let start = self.manipulator.start_position();
            let mut left = start.x.min(e.position.x);
            let mut width = (start.x - e.position.x).abs();
            let mut top = start.y.min(e.position.y);
            let mut height = (start.y - e.position.y).abs();
            if !PlotManipulator::zoom_enabled(&m, self.manipulator.x_axis()) {
                left = pa.left;
                width = pa.width;
            }
            if !PlotManipulator::zoom_enabled(&m, self.manipulator.y_axis()) {
                top = pa.top;
                height = pa.height;
            }
            PlotterRect::new(left, top, width, height)
        };
        self.computed.zoom_rectangle = rect;
        view.show_zoom_rectangle(rect);
        e.handled = true;
    }

    fn completed(&mut self, view: &mut dyn PlotView, e: &mut PlotterMouseEventArgs) {
        if !self.computed.is_zoom_enabled {
            return;
        }
        view.set_cursor_type(CursorType::Default);
        view.hide_zoom_rectangle();
        let r = self.computed.zoom_rectangle;
        if r.width > 10.0 && r.height > 10.0 {
            let Some(model) = view.actual_model() else { return };
            {
                let mut m = model.borrow_mut();
                let p0 = self.manipulator.inverse_transform(&m, r.left, r.top);
                let p1 = self.manipulator.inverse_transform(&m, r.right(), r.bottom());
                let x = self.manipulator.x_axis().filter(|_| PlotManipulator::zoom_enabled(&m, self.manipulator.x_axis()));
                let y = self.manipulator.y_axis().filter(|_| PlotManipulator::zoom_enabled(&m, self.manipulator.y_axis()));
                axis_actions::zoom_axes_to(&mut m, x, y, p0, p1);
            }
            view.invalidate_plot(true);
        }
        e.handled = true;
    }

    /// A cancelled drag hides the rectangle and zooms nothing.
    fn cancelled(&mut self, view: &mut dyn PlotView, e: &mut PlotterMouseEventArgs) {
        if !self.computed.is_zoom_enabled {
            return;
        }
        view.set_cursor_type(CursorType::Default);
        view.hide_zoom_rectangle();
        e.handled = true;
    }
}
