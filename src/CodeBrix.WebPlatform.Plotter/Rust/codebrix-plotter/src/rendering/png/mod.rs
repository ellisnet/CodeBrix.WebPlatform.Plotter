//! PNG output: [`PngExporter`] draws a model with the WebGPU render context into a
//! texture of its own through the Animation crate's `OffscreenRenderer`, reads it back with wgpu
//! and encodes it with the WebGpu package's `png` crate. The readback, the un-premultiplying and
//! the encoding are ours (no dependency offers an application-grade readback).

mod pixels;
mod png_exporter;
mod readback;

pub(crate) use pixels::encode_png;
pub use png_exporter::PngExporter;

#[cfg(test)]
mod tests_png;
