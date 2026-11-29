//! Host tests of the PNG output: the readback's row padding, the un-premultiplying of sRGB
//! target pixels, the clear colour of a background (a flat colour end to end), the encoding (read
//! back with the WebGpu package's decoder) and the exporter's sizes and scene. The GPU half runs
//! where a native adapter exists; the crate set compiles wgpu with its browser backend only, so on
//! the host it is SKIPPED with a note (the Animation crate's own GPU paths are likewise proven in
//! the browser, not on the host) - the self-test of the PlotterDemo sample runs it in Chrome.

use std::future::Future;
use std::pin::pin;
use std::task::{Context, Poll, Waker};

use codebrix_webgpu::{decode_png, wgpu};

use super::pixels::{encode_png, padded_bytes_per_row, srgb_to_linear, unpad_rows, unpremultiply_srgb, ROW_ALIGNMENT};
use super::readback::{clear_color, srgb_byte};
use super::PngExporter;
use crate::axes::{AxisPosition, LinearAxis};
use crate::rendering::{FontTextMeasurer, WebGpuRenderContext};
use crate::series::LineSeries;
use crate::{DataPoint, PlotModel, PlotterColor, PlotterColors};

/// Runs a future to its end on this thread (it must not wait on anything but polling).
fn block_on<F: Future>(future: F) -> F::Output {
    let mut future = pin!(future);
    let mut cx = Context::from_waker(Waker::noop());
    loop {
        if let Poll::Ready(v) = future.as_mut().poll(&mut cx) {
            return v;
        }
    }
}

fn model() -> PlotModel {
    let mut m = PlotModel { title: "Export".into(), background: PlotterColors::WHITE, ..Default::default() };
    m.axes.push(LinearAxis::new(AxisPosition::Bottom));
    m.axes.push(LinearAxis::new(AxisPosition::Left));
    m.series.push(LineSeries::from_points((0..50).map(|i| DataPoint::new(i as f64, (i as f64 * 0.2).sin()))));
    m
}

#[test]
fn rows_are_padded_to_256_bytes_and_unpadded_again() {
    assert_eq!(ROW_ALIGNMENT, 256);
    assert_eq!(padded_bytes_per_row(1), 256);
    assert_eq!(padded_bytes_per_row(64), 256);
    assert_eq!(padded_bytes_per_row(65), 512);
    assert_eq!(padded_bytes_per_row(800), 3328);
    let (w, h) = (3u32, 2u32);
    let padded = padded_bytes_per_row(w) as usize;
    let mut data = vec![0xEEu8; padded * h as usize];
    for y in 0..h as usize {
        for x in 0..(w * 4) as usize {
            data[y * padded + x] = (y * 100 + x) as u8;
        }
    }
    let rows = unpad_rows(&data, w, h, padded as u32);
    assert_eq!(rows.len(), 24);
    assert_eq!(&rows[..12], &(0..12).map(|x| x as u8).collect::<Vec<_>>()[..]);
    assert_eq!(&rows[12..], &(0..12).map(|x| (100 + x) as u8).collect::<Vec<_>>()[..]);
}

#[test]
fn a_flat_background_colour_survives_the_clear_the_encoding_and_the_unpremultiplying() {
    // The clear colour is linear light; the target encodes it to sRGB on write: the stored bytes
    // are the background's own (opaque, so un-premultiplying leaves them).
    for c in [PlotterColors::WHITE, PlotterColors::STEEL_BLUE, PlotterColor::from_rgb(1, 128, 254), PlotterColors::BLACK] {
        let clear = clear_color(c);
        let stored = [srgb_byte(clear.r), srgb_byte(clear.g), srgb_byte(clear.b), (clear.a * 255.0).round() as u8];
        let mut px = stored.to_vec();
        unpremultiply_srgb(&mut px);
        assert_eq!(px, vec![c.r, c.g, c.b, 255], "{c:?}");
    }
    assert_eq!(clear_color(PlotterColors::UNDEFINED), wgpu::Color::TRANSPARENT);
}

#[test]
fn see_through_pixels_are_unpremultiplied_in_linear_light() {
    // Half-transparent pure red as an sRGB target holds it: linear 1.0 x 0.5 encoded.
    let half = srgb_byte(0.5);
    let mut px = vec![half, 0, 0, 128, 10, 20, 30, 0, 9, 8, 7, 255];
    unpremultiply_srgb(&mut px);
    assert_eq!(&px[0..4], &[255, 0, 0, 128]);
    assert_eq!(&px[4..8], &[0, 0, 0, 0], "fully transparent pixels carry no colour");
    assert_eq!(&px[8..12], &[9, 8, 7, 255], "opaque pixels are unchanged");
    // A see-through background colour round-trips within one step.
    let c = PlotterColor::from_argb(100, 40, 160, 220);
    let clear = clear_color(c);
    let mut px = vec![srgb_byte(clear.r), srgb_byte(clear.g), srgb_byte(clear.b), (clear.a * 255.0).round() as u8];
    unpremultiply_srgb(&mut px);
    for (got, want) in px.iter().zip([c.r, c.g, c.b, c.a]) {
        assert!((*got as i32 - want as i32).abs() <= 2, "{px:?} vs {c:?}");
    }
    assert!((srgb_to_linear(1.0) - 1.0).abs() < 1e-6 && srgb_to_linear(0.0) == 0.0);
}

#[test]
fn the_png_encoding_decodes_to_the_same_pixels_and_carries_the_resolution() {
    let rgba: Vec<u8> = (0..(5 * 3 * 4)).map(|i| (i * 7) as u8).collect();
    let bytes = encode_png(5, 3, &rgba, Some(7559)).unwrap();
    assert_eq!(&bytes[..8], b"\x89PNG\r\n\x1a\n");
    assert!(bytes.windows(4).any(|w| w == b"sRGB") && bytes.windows(4).any(|w| w == b"pHYs"));
    let decoded = decode_png(&bytes).unwrap();
    assert_eq!((decoded.width, decoded.height), (5, 3));
    assert_eq!(decoded.rgba, rgba);
    assert!(encode_png(0, 3, &[], None).is_err());
    assert!(encode_png(2, 2, &[0; 15], None).is_err());
    // The exporter's own encoding: 96 dpi x scale.
    let image = crate::PlotterImage::from_rgba(1, 1, vec![1, 2, 3, 4]).unwrap();
    let file = PngExporter { scale: 2.0, ..PngExporter::new(1.0, 1.0) }.encode(&image).unwrap();
    let at = file.windows(4).position(|w| w == b"pHYs").unwrap() + 4;
    let ppu = u32::from_be_bytes([file[at], file[at + 1], file[at + 2], file[at + 3]]);
    assert_eq!(ppu, (192.0f64 / 0.0254).round() as u32);
}

#[test]
fn the_exporter_sizes_its_picture_by_the_scale_and_refuses_an_empty_one() {
    assert_eq!(PngExporter::new(800.0, 500.0).pixel_size().unwrap(), (800, 500));
    assert_eq!(PngExporter { scale: 2.0, ..PngExporter::new(800.0, 500.0) }.pixel_size().unwrap(), (1600, 1000));
    assert_eq!(PngExporter { scale: 1.5, ..PngExporter::new(101.0, 33.0) }.pixel_size().unwrap(), (152, 50));
    assert_eq!(PngExporter { scale: f64::NAN, ..PngExporter::new(10.0, 10.0) }.pixel_size().unwrap(), (10, 10), "a scale that is not a number counts as 1");
    assert!(PngExporter::new(0.0, 10.0).pixel_size().is_err());
    assert!(PngExporter::new(f64::NAN, 10.0).pixel_size().is_err());
    let d = PngExporter::default();
    assert_eq!((d.width, d.height, d.scale, d.background), (600.0, 400.0, 1.0, None));
    let m = model();
    assert_eq!(d.background_for(&m), PlotterColors::WHITE);
    assert_eq!(PngExporter { background: Some(PlotterColors::UNDEFINED), ..d }.background_for(&m), PlotterColors::UNDEFINED);
}

#[test]
fn recording_draws_the_updated_model_into_the_scene_at_the_scale() {
    let mut m = model();
    let exporter = PngExporter { scale: 2.0, ..PngExporter::new(400.0, 300.0) };
    let mut rc = WebGpuRenderContext::new(codebrix_webgpu_animation::text::FontRegistry::new());
    exporter.record(&mut m, &mut rc);
    assert_eq!(rc.pixel_ratio(), 2.0);
    let stats = rc.stats();
    assert!(stats.strokes + stats.sharp_strokes > 0 && !rc.scene().is_empty(), "{stats:?}");
    assert!(m.plot_area().width + m.plot_area().left <= 400.0, "laid out for the export's size");
    // No font: the text is left out and the model reports it (C#'s captured error).
    assert!(m.get_last_plot_error().is_some());
}

#[test]
fn the_gpu_export_runs_where_a_native_adapter_exists() {
    if wgpu::Instance::enabled_backend_features().is_empty() {
        println!("SKIPPED: this build of wgpu has no backend for the host (the crate set carries its browser backend only); the GPU export is proven by the PlotterDemo self-test in Chrome");
        return;
    }
    let Ok(gpu) = block_on(codebrix_webgpu::GpuContext::request()) else {
        println!("SKIPPED: no GPU adapter on this host");
        return;
    };
    let mut m = model();
    let exporter = PngExporter::new(64.0, 48.0);
    let measurer = FontTextMeasurer::new(codebrix_webgpu_animation::text::FontRegistry::new());
    let bytes = block_on(exporter.export(&gpu, &mut m, &measurer)).unwrap();
    let decoded = decode_png(&bytes).unwrap();
    assert_eq!((decoded.width, decoded.height), (64, 48));
    assert_eq!(&decoded.rgba[..4], &[255, 255, 255, 255]);
}
