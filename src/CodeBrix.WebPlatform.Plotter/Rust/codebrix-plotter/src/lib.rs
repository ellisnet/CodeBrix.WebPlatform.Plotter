//! # codebrix-plotter
//!
//! Charts, graphs and plots for CodeBrix.WebPlatform frontends, drawn through WebGPU, with the
//! names and concepts of the .NET library CodeBrix.Plotter: a [`PlotModel`] holding
//! [axes](axes), [series](series), [annotations](annotations) and [legends](legends); its
//! update and layout; its rendering through ONE drawing trait,
//! [`RenderContext`](rendering::RenderContext); pan, zoom and reset; hit-testing and selection.
//!
//! ```
//! use codebrix_plotter::axes::{AxisPosition, LinearAxis};
//! use codebrix_plotter::rendering::RecordingRenderContext;
//! use codebrix_plotter::series::LineSeries;
//! use codebrix_plotter::{DataPoint, PlotModel, PlotterRect};
//!
//! let mut model = PlotModel { title: "Trigonometric functions".into(), ..Default::default() };
//! model.axes.push(LinearAxis::new(AxisPosition::Bottom));
//! model.axes.push(LinearAxis::new(AxisPosition::Left));
//! model.series.push(LineSeries::from_points((0..=400).map(|i| {
//!     let x = -10.0 + i as f64 * 0.05;
//!     DataPoint::new(x, x.sin())
//! })));
//! model.update(true);
//! let mut rc = RecordingRenderContext::new();
//! model.render(&mut rc, PlotterRect::new(0.0, 0.0, 800.0, 480.0));
//! ```
//!
//! THE MODULES follow the .NET namespaces: the crate root (value types, colours, palettes,
//! pens, the model), [`axes`], [`series`], [`annotations`], [`legends`], [`rendering`] (where
//! .NET has its Skia namespace) and [`utilities`] (the .NET format-string translators and the
//! date conversions). The input model and the controller - event arguments, gestures,
//! [`PlotCommands`], [`PlotController`] (default bindings: a web table; the .NET table is
//! [`PlotController::with_desktop_bindings`]), manipulators, the [`PlotView`] trait and the
//! [`SharedPlotModel`] handle - are in [`input`] and [`controller`] and, as in .NET's root
//! namespace, re-exported at the crate root. The view (`browser`) is the plot layer and the plot canvas component.
//!
//! THE C#-TO-RUST RULE (the family's): C# type names are kept; members are snake_case with the
//! same argument order; C# default arguments are option structs or `..Default::default()`; where
//! C# throws, Rust returns a `Result` or `Option` whose error says what to do. C# class
//! inheritance becomes a trait per element family ([`axes::Axis`], [`series::Series`],
//! [`annotations::Annotation`], [`legends::LegendBase`]) with the shared members in a common
//! struct each element holds and dereferences to. A C# `null` string is an empty `String`. NaN
//! keeps its C# meaning ("automatic" for axis ends and steps, "undefined" for a data point).
//!
//! Every module builds and is tested on the host. The core is browser-free; what `browser` asks of
//! the page (the cursor, the clipboard, downloads, the reduced-motion setting) has no answer outside a
//! browser, and the plot canvas component draws its waiting state there.

#![warn(missing_docs)]

pub mod animation;
pub mod annotations;
pub mod axes;
pub mod controller;
mod foundation;
mod graphics;
pub mod input;
pub mod legends;
mod model;
pub mod rendering;
pub mod series;
pub mod utilities;

pub use controller::*;
pub use foundation::*;
pub use graphics::*;
pub use input::*;
pub use model::*;

pub mod browser;
