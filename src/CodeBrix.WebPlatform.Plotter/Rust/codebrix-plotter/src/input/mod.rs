//! The input model (C#: event arguments, keys, mouse buttons, modifier keys and gestures, all in
//! the root `CodeBrix.Plotter` namespace): framework-independent values a view builds from its
//! own events. Everything here is re-exported at the crate root. The controller that acts on
//! them is in [`crate::PlotController`].

mod event_args;
mod gestures;
mod keys;

pub use event_args::{
    PlotterInputEventArgs, PlotterKeyEventArgs, PlotterMouseDownEventArgs, PlotterMouseEventArgs, PlotterMouseWheelEventArgs, PlotterTouchEventArgs,
};
pub use gestures::{
    PlotterInputGesture, PlotterKeyGesture, PlotterMouseDownGesture, PlotterMouseEnterGesture, PlotterMouseWheelGesture, PlotterShakeGesture,
    PlotterTouchGesture,
};
pub use keys::{PlotterKey, PlotterModifierKeys, PlotterMouseButton};

#[cfg(test)]
mod tests;
