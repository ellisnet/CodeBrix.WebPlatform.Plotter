//! The plot model and the element machinery (C# `PlotModel`, `Model`, `Element`,
//! `PlotElement`, `ElementCollection<T>`, hit-testing, selection, the tracker result). Everything
//! here is re-exported at the crate root.

mod element;
mod element_collection;
mod hit_test;
mod plot_context;
mod plot_model;
mod plot_model_interaction;
mod plot_model_layout;
mod plot_model_polar;
mod plot_model_render;
mod plot_model_update;
mod plotter_error;

pub use element::{ElementTag, PlotElementCommon, Selection, SelectionItem};
pub use element_collection::{ElementCollection, ElementDowncast, IntoElement};
pub use hit_test::{ElementHit, ElementRef, HitTestArguments, HitTestResult, TrackerHitResult};
pub use plot_context::{ModelDefaults, PlotContext};
pub use plot_model::{PlotModel, PlotModelComputed, DEFAULT_COLORS};
pub use plotter_error::PlotterError;

#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_hit;
#[cfg(test)]
mod tests_layout;
#[cfg(test)]
mod tests_render;
