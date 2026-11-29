//! `PlotterImage`: decoded pixels for image annotations and the render context's `draw_image`.

use std::rc::Rc;

/// A picture as DECODED pixels (the role of C#'s `PlotterImage`): width, height and RGBA bytes,
/// straight alpha, rows top to bottom. Cloning is cheap (the pixels are shared).
///
/// The C# type decodes PNG, BMP and JPEG itself; here the crate carries no codecs of its own:
/// the application decodes PNG and JPEG files with codebrix-webgpu's decoders (`decode_png`,
/// `decode_jpeg`), or any decoder of its own, and hands the pixels over with
/// [`PlotterImage::from_rgba`]. BMP is not offered.
#[derive(Clone, Debug, PartialEq)]
pub struct PlotterImage {
    width: u32,
    height: u32,
    pixels: Rc<Vec<u8>>,
}

impl PlotterImage {
    /// A picture from RGBA bytes (straight alpha, `width * height * 4` of them). Refused, with
    /// a message, when the byte count does not match the size.
    pub fn from_rgba(width: u32, height: u32, pixels: Vec<u8>) -> Result<PlotterImage, crate::PlotterError> {
        let expected = width as usize * height as usize * 4;
        if pixels.len() != expected {
            return Err(crate::PlotterError::new(format!(
                "a {width} x {height} picture needs {expected} RGBA bytes, but {} were given",
                pixels.len()
            )));
        }
        Ok(PlotterImage { width, height, pixels: Rc::new(pixels) })
    }

    /// The width in pixels (C# `Width`).
    pub fn width(&self) -> u32 {
        self.width
    }

    /// The height in pixels (C# `Height`).
    pub fn height(&self) -> u32 {
        self.height
    }

    /// The RGBA bytes, straight alpha, rows top to bottom.
    pub fn pixels(&self) -> &[u8] {
        &self.pixels
    }

    /// True when two images share the same pixel buffer (a renderer can cache an upload by it).
    pub fn shares_pixels_with(&self, other: &PlotterImage) -> bool {
        Rc::ptr_eq(&self.pixels, &other.pixels)
    }
}
