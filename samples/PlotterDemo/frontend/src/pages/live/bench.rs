//! THE BENCHMARK of the live page (frame time against point count). For
//! 1, 2 and 4 traces at 1e3, 1e4, 1e5 and 1e6 points per trace, with the decimator on and off, and with the time
//! axis showing the whole window or only its newest 1 %, it draws frames of the live model into a texture of its own
//! (the Animation crate's `OffscreenRenderer`, on the page's GPU - no canvas, so no frame-rate cap hides a cost) and
//! times each part of a frame:
//!
//! - UPDATE: `model.update(true)` after the frame's samples were appended (0.5 % of the window per frame, so the
//!   geometry changes every frame as it does while streaming);
//! - BUILD: the model rendered into a `WebGpuRenderContext` (the plot's scene);
//! - RENDERER: `OffscreenRenderer::render` (the Animation renderer's CPU work: flattening, stroking, upload,
//!   encoding), with its own `build_ms` and `encode_ms`;
//! - GPU: from the submit until `on_submitted_work_done` reports the work finished;
//! - POINTS: what the scene recorded (the WebGPU context's `points`) and the renderer's tessellated vertices.
//!
//! Each configuration draws [`WARM_UP`] frames that are not counted, then [`FRAMES`] frames; a row holds their
//! MEDIANS. A configuration whose median frame takes more than [`UNUSABLE_MS`] ends its series: the larger point
//! counts of the same traces / decimator / view are skipped ("unusable").

use std::sync::{Arc, Mutex};

use codebrix_plotter::rendering::{RenderContext, WebGpuRenderContext};
use codebrix_plotter::{EdgeRenderingMode, PlotterColors, PlotterRect};
use codebrix_webgpu::{wgpu, GpuContext};
use codebrix_webgpu_animation::rendering::OffscreenRenderer;
use codebrix_webgpu_animation::text::FontRegistry;

use super::signals::{live_model, LiveSettings, LiveState};
use crate::web;

/// Frames drawn before the counted ones (the renderer's buffers and caches settle).
pub const WARM_UP: usize = 2;
/// Frames counted per configuration.
pub const FRAMES: usize = 7;
/// A median frame slower than this ends a series of point counts.
pub const UNUSABLE_MS: f64 = 1500.0;
/// The plot's size in CSS pixels (the gallery's).
pub const SIZE: (f64, f64) = (800.0, 500.0);

/// One configuration.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BenchConfig {
    /// Traces (line series).
    pub traces: usize,
    /// Points per trace in the window.
    pub points: usize,
    /// The decimator on.
    pub decimate: bool,
    /// The time axis shows this percentage of the window (100 or 1).
    pub view_percent: f64,
}

/// The medians of one configuration (milliseconds; counts as numbers).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BenchRow {
    /// Appending the frame's samples and moving the axes.
    pub append: f64,
    /// `model.update(true)`.
    pub update: f64,
    /// The plot rendered into the scene.
    pub build: f64,
    /// `OffscreenRenderer::render` measured around the call.
    pub renderer: f64,
    /// Its own `build_ms` (geometry: flattening, stroking, caching, batching).
    pub renderer_build: f64,
    /// Its own `encode_ms` (uploads, passes, draw calls).
    pub renderer_encode: f64,
    /// Submit until the GPU reported the work done.
    pub gpu: f64,
    /// The whole frame (update + build + renderer + GPU; the append not included).
    pub frame: f64,
    /// Points recorded into the scene.
    pub points_drawn: usize,
    /// Tessellated vertices.
    pub vertices: usize,
}

/// The outcome of a configuration.
#[derive(Clone, Debug, PartialEq)]
pub enum BenchOutcome {
    /// Measured.
    Measured(BenchRow),
    /// Not run: a smaller point count of the same series was already unusable.
    Skipped,
    /// Failed (the text says why).
    Failed(String),
}

/// The full matrix, in the order it runs (traces, then decimator, then view, then the point counts upwards).
pub fn full_matrix() -> Vec<BenchConfig> {
    let mut out = Vec::new();
    for traces in [1, 2, 4] {
        for decimate in [true, false] {
            for view_percent in [100.0, 1.0] {
                for points in [1_000, 10_000, 100_000, 1_000_000] {
                    out.push(BenchConfig { traces, points, decimate, view_percent });
                }
            }
        }
    }
    out
}

/// A short matrix that proves the benchmark runs (the self-test's default).
pub fn quick_matrix() -> Vec<BenchConfig> {
    [(1, 1_000, true), (1, 10_000, true), (4, 10_000, false)].into_iter().map(|(traces, points, decimate)| BenchConfig { traces, points, decimate, view_percent: 100.0 }).collect()
}

/// The table's header line.
pub const HEADER: &str = "traces | points/trace | decimator | view | update ms | build ms | renderer ms (geometry + encode) | GPU ms | frame ms | points drawn | vertices";

/// A table line of a configuration's outcome.
pub fn line(config: &BenchConfig, outcome: &BenchOutcome) -> String {
    let head = format!("{} | {} | {} | {}%", config.traces, config.points, if config.decimate { "on" } else { "off" }, config.view_percent);
    match outcome {
        BenchOutcome::Measured(r) => format!(
            "{head} | {:.2} | {:.2} | {:.2} ({:.2} + {:.2}) | {:.2} | {:.2} | {} | {}",
            r.update, r.build, r.renderer, r.renderer_build, r.renderer_encode, r.gpu, r.frame, r.points_drawn, r.vertices
        ),
        BenchOutcome::Skipped => format!("{head} | unusable: skipped (a smaller count took more than {UNUSABLE_MS} ms a frame)"),
        BenchOutcome::Failed(why) => format!("{head} | FAILED: {why}"),
    }
}

fn median(mut values: Vec<f64>) -> f64 {
    if values.is_empty() {
        return f64::NAN;
    }
    values.sort_by(|a, b| a.total_cmp(b));
    values[values.len() / 2]
}

/// Waits until the GPU has finished the work submitted so far; the time it reported that (performance.now()).
async fn work_done(queue: &wgpu::Queue) -> f64 {
    let done: Arc<Mutex<Option<f64>>> = Arc::new(Mutex::new(None));
    let set = done.clone();
    queue.on_submitted_work_done(move || {
        if let Ok(mut d) = set.lock() {
            *d = Some(web::now_ms());
        }
    });
    let give_up = web::now_ms() + 20_000.0;
    loop {
        if let Some(t) = done.lock().ok().and_then(|d| *d) {
            return t;
        }
        if web::now_ms() > give_up {
            return f64::NAN;
        }
        web::sleep_ms(0.0).await;
    }
}

/// The benchmark's drawing set-up: the GPU, the context, the renderer and the texture they draw into.
pub struct Bench {
    gpu: GpuContext,
    fonts: FontRegistry,
    renderer: OffscreenRenderer,
    view: wgpu::TextureView,
    width: u32,
    height: u32,
    ratio: f64,
}

impl Bench {
    /// A set-up on the page's GPU context, drawing at `ratio` device pixels per CSS pixel.
    pub fn new(gpu: GpuContext, fonts: FontRegistry, ratio: f64) -> Bench {
        let format = wgpu::TextureFormat::Rgba8UnormSrgb;
        let renderer = OffscreenRenderer::new(&gpu, format);
        let (width, height) = ((SIZE.0 * ratio).round() as u32, (SIZE.1 * ratio).round() as u32);
        let texture = gpu.device().create_texture(&wgpu::TextureDescriptor {
            label: Some("live benchmark"),
            size: wgpu::Extent3d { width, height, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
        Bench { gpu, fonts, renderer, view, width, height, ratio }
    }

    /// True when the renderer can time its own GPU work (the device has `TIMESTAMP_QUERY`); the benchmark's GPU
    /// column is the submit-to-done time either way.
    pub fn gpu_timing_supported(&self) -> bool {
        self.renderer.gpu_timing_supported()
    }

    /// Measures one configuration.
    pub async fn run(&mut self, config: BenchConfig) -> BenchOutcome {
        let settings = LiveSettings { sample_rate: config.points as f64, window_seconds: 1.0, decimate: config.decimate, traces: config.traces, view_percent: config.view_percent, ..LiveSettings::default() };
        let mut model = live_model(&settings);
        let mut state = LiveState::new(settings);
        let mut t = 1.0;
        state.restart(&mut model, settings, t);
        let mut context = WebGpuRenderContext::new(self.fonts.clone());
        let rect = PlotterRect::new(0.0, 0.0, SIZE.0, SIZE.1);
        let mut rows: Vec<BenchRow> = Vec::new();
        for frame in 0..WARM_UP + FRAMES {
            t += 0.005;
            let t0 = web::now_ms();
            state.advance_to(&mut model, t);
            state.set_axes(&mut model);
            let t1 = web::now_ms();
            model.update(true);
            let t2 = web::now_ms();
            context.begin(self.ratio);
            context.set_visible_area(Some(rect));
            // The host's part (as the plot layer): the model's background.
            context.draw_rectangle(rect, PlotterColors::WHITE, PlotterColors::UNDEFINED, 0.0, EdgeRenderingMode::PreferSharpness);
            model.render(&mut context, rect);
            let t3 = web::now_ms();
            if let Some(e) = model.get_last_plot_error() {
                return BenchOutcome::Failed(e.to_string());
            }
            let mut encoder = self.gpu.device().create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("live benchmark") });
            {
                let _clear = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                    label: Some("live benchmark clear"),
                    color_attachments: &[Some(wgpu::RenderPassColorAttachment { view: &self.view, depth_slice: None, resolve_target: None, ops: wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color::WHITE), store: wgpu::StoreOp::Store } })],
                    depth_stencil_attachment: None,
                    timestamp_writes: None,
                    occlusion_query_set: None,
                    multiview_mask: None,
                });
            }
            let stats = self.renderer.render(&self.gpu, &mut encoder, &self.view, self.width, self.height, context.scene());
            let t4 = web::now_ms();
            self.gpu.queue().submit([encoder.finish()]);
            let t5 = work_done(self.gpu.queue()).await;
            if frame >= WARM_UP {
                rows.push(BenchRow {
                    append: t1 - t0,
                    update: t2 - t1,
                    build: t3 - t2,
                    renderer: t4 - t3,
                    renderer_build: stats.build_ms,
                    renderer_encode: stats.encode_ms,
                    gpu: t5 - t4,
                    frame: t5 - t1,
                    points_drawn: context.stats().points,
                    vertices: stats.vertices,
                });
            }
            // Let the page breathe between frames.
            web::sleep_ms(0.0).await;
        }
        let m = |f: fn(&BenchRow) -> f64| median(rows.iter().map(f).collect());
        BenchOutcome::Measured(BenchRow {
            append: m(|r| r.append),
            update: m(|r| r.update),
            build: m(|r| r.build),
            renderer: m(|r| r.renderer),
            renderer_build: m(|r| r.renderer_build),
            renderer_encode: m(|r| r.renderer_encode),
            gpu: m(|r| r.gpu),
            frame: m(|r| r.frame),
            points_drawn: m(|r| r.points_drawn as f64) as usize,
            vertices: m(|r| r.vertices as f64) as usize,
        })
    }
}

/// Runs a matrix; `report` is called with each configuration's table line as soon as it is measured. The outcomes in
/// the matrix' order.
pub async fn run_matrix(bench: &mut Bench, matrix: &[BenchConfig], mut report: impl FnMut(&BenchConfig, &BenchOutcome)) -> Vec<(BenchConfig, BenchOutcome)> {
    let mut out: Vec<(BenchConfig, BenchOutcome)> = Vec::new();
    for config in matrix {
        let unusable_before = out.iter().any(|(c, o)| c.traces == config.traces && c.decimate == config.decimate && c.view_percent == config.view_percent && c.points < config.points && matches!(o, BenchOutcome::Measured(r) if r.frame > UNUSABLE_MS) || matches!(o, BenchOutcome::Skipped) && c.traces == config.traces && c.decimate == config.decimate && c.view_percent == config.view_percent);
        let outcome = if unusable_before { BenchOutcome::Skipped } else { bench.run(*config).await };
        report(config, &outcome);
        out.push((*config, outcome));
    }
    out
}
