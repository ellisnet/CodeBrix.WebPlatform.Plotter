//! The GPU side of the PNG output: a `VectorScene` drawn by the Animation crate's
//! `OffscreenRenderer` into a texture of our own, and read back with wgpu (copy the texture into
//! a buffer, map it, wait for the mapping) - no package this crate depends on offers an
//! application-grade readback.

use std::future::Future;
use std::pin::Pin;
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll, Waker};

use codebrix_webgpu::{wgpu, GpuContext};
use codebrix_webgpu_animation::rendering::{OffscreenRenderer, VectorScene};

use super::pixels::{padded_bytes_per_row, srgb_to_linear, unpad_rows, unpremultiply_srgb};
use crate::{PlotterColor, PlotterError};

/// The texture format of the export: the sRGB form, as a canvas draws (so the exported pixels are
/// the live plot's pixels: linear blending, sRGB-encoded on write).
pub(crate) const EXPORT_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8UnormSrgb;

/// The clear colour of a straight-alpha sRGB background as an sRGB target takes it: linear light,
/// premultiplied by its alpha.
pub(crate) fn clear_color(background: PlotterColor) -> wgpu::Color {
    if background.is_invisible() {
        return wgpu::Color::TRANSPARENT;
    }
    let a = background.a as f64 / 255.0;
    let lin = |c: u8| srgb_to_linear(c as f32 / 255.0) as f64 * a;
    wgpu::Color { r: lin(background.r), g: lin(background.g), b: lin(background.b), a }
}

/// The sRGB byte a linear value is written as (tests compare a flat colour end to end).
#[cfg(test)]
pub(crate) fn srgb_byte(linear: f64) -> u8 {
    (super::pixels::linear_to_srgb(linear as f32) * 255.0).round() as u8
}

/// The state shared with wgpu's mapping callback.
#[derive(Default)]
struct MapState {
    result: Option<Result<(), String>>,
    waker: Option<Waker>,
}

/// Resolves when the buffer's mapping callback has run (in a browser by itself; natively after
/// the device was polled).
struct Mapped {
    state: Arc<Mutex<MapState>>,
}

impl Future for Mapped {
    type Output = Result<(), String>;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        let mut state = self.state.lock().unwrap_or_else(|e| e.into_inner());
        match state.result.take() {
            Some(result) => Poll::Ready(result),
            None => {
                state.waker = Some(cx.waker().clone());
                Poll::Pending
            }
        }
    }
}

/// Draws `scene` (device pixels) over a `width` x `height` texture cleared to `background`, reads
/// the texture back and returns its pixels in the picture-pixels form (tightly packed RGBA,
/// straight alpha, sRGB, top row first). `renderer` must have been made for [`EXPORT_FORMAT`] on
/// `gpu`.
pub(crate) async fn render_and_read(gpu: &GpuContext, renderer: &mut OffscreenRenderer, scene: &VectorScene, width: u32, height: u32, background: PlotterColor) -> Result<Vec<u8>, PlotterError> {
    let device = gpu.device();
    let limit = device.limits().max_texture_dimension_2d;
    if width == 0 || height == 0 || width > limit || height > limit {
        return Err(PlotterError::new(format!("cannot export a picture of {width} x {height} pixels: each side must be 1 to {limit} pixels on this device (make the size or the scale smaller)")));
    }
    // Two scopes: the GPU running out of memory for the export's texture or buffer (a large size
    // or scale) is reported as plainly as a validation error. Popped in reverse order.
    let memory_scope = device.push_error_scope(wgpu::ErrorFilter::OutOfMemory);
    let scope = device.push_error_scope(wgpu::ErrorFilter::Validation);
    let size = wgpu::Extent3d { width, height, depth_or_array_layers: 1 };
    let texture = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("codebrix-plotter export"),
        size,
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: EXPORT_FORMAT,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
    });
    let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
    let padded_row = padded_bytes_per_row(width);
    let buffer = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("codebrix-plotter export readback"),
        size: padded_row as u64 * height as u64,
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("codebrix-plotter export") });
    {
        // The renderer LOADS the view: the background is our clear.
        let _clear = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("codebrix-plotter export clear"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &view,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations { load: wgpu::LoadOp::Clear(clear_color(background)), store: wgpu::StoreOp::Store },
            })],
            ..Default::default()
        });
    }
    renderer.render(gpu, &mut encoder, &view, width, height, scene);
    encoder.copy_texture_to_buffer(
        wgpu::TexelCopyTextureInfo { texture: &texture, mip_level: 0, origin: wgpu::Origin3d::ZERO, aspect: wgpu::TextureAspect::All },
        wgpu::TexelCopyBufferInfo { buffer: &buffer, layout: wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(padded_row), rows_per_image: Some(height) } },
        size,
    );
    gpu.queue().submit([encoder.finish()]);
    let state = Arc::new(Mutex::new(MapState::default()));
    {
        let state = state.clone();
        buffer.slice(..).map_async(wgpu::MapMode::Read, move |result| {
            let mut s = state.lock().unwrap_or_else(|e| e.into_inner());
            s.result = Some(result.map_err(|e| e.to_string()));
            if let Some(waker) = s.waker.take() {
                waker.wake();
            }
        });
    }
    let validation = scope.pop();
    let memory = memory_scope.pop();
    // Natively a mapping finishes only when the device is polled (a browser answers by itself).
    #[cfg(not(target_arch = "wasm32"))]
    let _ = device.poll(wgpu::PollType::wait_indefinitely());
    if let Some(error) = validation.await {
        return Err(PlotterError::new(format!("the GPU refused the export: {error}")));
    }
    if let Some(error) = memory.await {
        return Err(PlotterError::new(format!("the GPU has no memory for an export of {width} x {height} pixels (make the size or the scale smaller): {error}")));
    }
    Mapped { state }.await.map_err(|e| PlotterError::new(format!("cannot read the exported picture back from the GPU: {e}")))?;
    let mut pixels = {
        let mapped = buffer.slice(..).get_mapped_range().map_err(|e| PlotterError::new(format!("cannot read the exported picture back from the GPU: {e}")))?;
        unpad_rows(&mapped, width, height, padded_row)
    };
    buffer.unmap();
    unpremultiply_srgb(&mut pixels);
    Ok(pixels)
}
