//! The CPU side of the PNG output: the rows of a texture readback without their padding, the
//! texture's premultiplied sRGB-encoded pixels back to the picture-pixels form (straight alpha,
//! sRGB) and the PNG encoding (the WebGpu package's `png` crate). No GPU: host-tested.

use crate::PlotterError;

/// The byte alignment of one row in a texture-to-buffer copy (WebGPU's
/// `COPY_BYTES_PER_ROW_ALIGNMENT`).
pub(crate) const ROW_ALIGNMENT: u32 = 256;

/// The bytes one row of an RGBA8 texture `width` pixels wide takes in a readback buffer: four
/// bytes a pixel, rounded up to [`ROW_ALIGNMENT`].
pub(crate) fn padded_bytes_per_row(width: u32) -> u32 {
    (width * 4).div_ceil(ROW_ALIGNMENT) * ROW_ALIGNMENT
}

/// The tightly packed rows of a readback whose rows are `padded_row` bytes apart.
pub(crate) fn unpad_rows(data: &[u8], width: u32, height: u32, padded_row: u32) -> Vec<u8> {
    let row = (width * 4) as usize;
    let mut out = Vec::with_capacity(row * height as usize);
    for y in 0..height as usize {
        let start = y * padded_row as usize;
        if let Some(slice) = data.get(start..start + row) {
            out.extend_from_slice(slice);
        }
    }
    out
}

/// sRGB-encoded value (0..1) to linear light.
pub(crate) fn srgb_to_linear(c: f32) -> f32 {
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

/// Linear light (0..1) to the sRGB-encoded value.
pub(crate) fn linear_to_srgb(l: f32) -> f32 {
    if l <= 0.003_130_8 {
        l * 12.92
    } else {
        1.055 * l.powf(1.0 / 2.4) - 0.055
    }
}

/// Turns pixels as an sRGB render target holds them - LINEAR colour premultiplied by alpha, each
/// colour channel then sRGB-encoded by the view, alpha linear - into straight-alpha sRGB (the
/// picture-pixels form PNG files and the library's pictures use), in place. Opaque pixels are
/// unchanged; fully transparent ones become (0, 0, 0, 0).
pub(crate) fn unpremultiply_srgb(rgba: &mut [u8]) {
    let decode: Vec<f32> = (0..256).map(|v| srgb_to_linear(v as f32 / 255.0)).collect();
    for px in rgba.as_chunks_mut::<4>().0 {
        let a = px[3];
        if a == 255 {
            continue;
        }
        if a == 0 {
            *px = [0, 0, 0, 0];
            continue;
        }
        let alpha = a as f32 / 255.0;
        for c in &mut px[..3] {
            let straight = (decode[*c as usize] / alpha).min(1.0);
            *c = (linear_to_srgb(straight) * 255.0).round().clamp(0.0, 255.0) as u8;
        }
    }
}

/// A PNG file of straight-alpha sRGB RGBA pixels (8 bits a channel, an sRGB chunk; with
/// `pixels_per_meter`, a pHYs chunk saying the resolution).
pub(crate) fn encode_png(width: u32, height: u32, rgba: &[u8], pixels_per_meter: Option<u32>) -> Result<Vec<u8>, PlotterError> {
    if width == 0 || height == 0 || rgba.len() != width as usize * height as usize * 4 {
        return Err(PlotterError::new(format!("cannot encode a PNG file of {width} x {height} pixels from {} bytes (four bytes a pixel are needed)", rgba.len())));
    }
    let mut bytes = Vec::new();
    {
        let mut encoder = png::Encoder::new(&mut bytes, width, height);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        encoder.set_source_srgb(png::SrgbRenderingIntent::Perceptual);
        if let Some(ppm) = pixels_per_meter.filter(|p| *p > 0) {
            encoder.set_pixel_dims(Some(png::PixelDimensions { xppu: ppm, yppu: ppm, unit: png::Unit::Meter }));
        }
        let error = |e: png::EncodingError| PlotterError::new(format!("cannot encode the PNG file: {e}"));
        let mut writer = encoder.write_header().map_err(error)?;
        writer.write_image_data(rgba).map_err(error)?;
        writer.finish().map_err(error)?;
    }
    Ok(bytes)
}
