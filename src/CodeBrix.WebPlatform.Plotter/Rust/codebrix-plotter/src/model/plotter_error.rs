//! `PlotterError`: what goes wrong, said so that the reader knows what to do.

use std::fmt;

/// An error of the plotting library. Where C# throws, this crate returns a `Result` with one of
/// these; where C# CAPTURES an exception while a plot updates or renders, the model keeps one of
/// these for [`crate::PlotModel::get_last_plot_error`] (C# `GetLastPlotException`). The message
/// says what went wrong and what to do about it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlotterError {
    message: String,
}

impl PlotterError {
    /// An error with a message.
    pub fn new(message: impl Into<String>) -> PlotterError {
        PlotterError { message: message.into() }
    }

    /// The message.
    pub fn message(&self) -> &str {
        &self.message
    }
}

impl fmt::Display for PlotterError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for PlotterError {}
