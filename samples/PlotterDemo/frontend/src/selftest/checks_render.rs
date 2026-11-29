//! Group "render": every plot of every registered gallery page is drawn - a frame drawn, no plot error, text and
//! lines in its scene, every text handed to the renderer as coverage text (the library's default) - and on the first
//! gallery page the renderer reports coverage glyphs drawn from its glyph atlas.

use super::{verdict, Report, Stage};
use crate::pages::PAGES;
use crate::web;

/// Runs the group.
pub async fn run(report: &mut Report, mut stage: Stage) {
    for page in PAGES.iter() {
        for entry in page.plots.iter() {
            let name = format!("render {}/{}", page.slug, entry.id);
            match stage.show((entry.build)(), None).await {
                None => {
                    let unavailable = web::element("webgpu-unavailable").is_some();
                    report.check(&name, Err(if unavailable { "WebGPU is not available in this browser (the message shows)".to_string() } else { "no frame was drawn within 8 s".to_string() }));
                }
                Some((layer, _model)) => {
                    let stats = layer.stats();
                    let (scene, _) = layer.scene_stats();
                    let error = layer.last_plot_error();
                    let detail = format!("frames {}, scenes {}, {} texts ({} as coverage text), {} sharp + {} smooth strokes, {} fills; plot error: {}", stats.frames_drawn, stats.scenes_built, scene.texts, scene.coverage_texts, scene.sharp_strokes, scene.strokes, scene.fills, error.as_deref().unwrap_or("none"));
                    report.check(&name, verdict(error.is_none() && stats.frames_drawn >= 1 && scene.texts > 0 && scene.coverage_texts == scene.texts && scene.sharp_strokes + scene.strokes > 0, detail));
                }
            }
        }
    }
    // Coverage text in use on a gallery page: the renderer drew glyph masks from its atlas.
    let (page, entry) = (&PAGES[0], &PAGES[0].plots[0]);
    let name = format!("render: coverage text in use on {}/{} (the renderer's stats)", page.slug, entry.id);
    match stage.show((entry.build)(), None).await {
        None => report.check(&name, Err("no frame was drawn within 8 s".to_string())),
        Some((layer, _model)) => {
            let render = layer.last_render_stats();
            let ok = render.is_some_and(|s| s.coverage_glyphs > 0 && s.glyph_atlas_pages > 0 && s.glyph_atlas_bytes > 0);
            let detail = match render {
                Some(s) => format!("{} coverage glyphs, {} fallbacks, {} rasterised, {} atlas pages ({} B), {} B uploaded", s.coverage_glyphs, s.coverage_fallbacks, s.glyphs_rasterized, s.glyph_atlas_pages, s.glyph_atlas_bytes, s.glyph_upload_bytes),
                None => "no frame stats".to_string(),
            };
            report.check(&name, verdict(ok && layer.last_plot_error().is_none(), detail));
        }
    }
}
