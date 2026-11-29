//! SVG output: [`SvgRenderContext`], a browser-free [`RenderContext`](super::RenderContext)
//! that writes what a plot draws as an SVG document's text, and [`SvgExporter`], which draws a
//! whole model with it (the twins of the .NET library's dependency-free SVG writer and exporter).
//! Text is written as `<text>` naming the font family or, as an option, as glyph outlines
//! ([`SvgTextMode`]). Plain string writing with escaping; no XML library.

mod svg_exporter;
mod svg_render_context;
mod svg_writer;

pub use svg_exporter::SvgExporter;
pub use svg_render_context::{SvgRenderContext, SvgTextMode};

#[cfg(test)]
mod tests_svg;
#[cfg(test)]
mod tests_svg_models;
#[cfg(test)]
mod xml_check;
