//! Group "render": every plot of every registered gallery page is drawn - a frame drawn, no plot error, text and
//! lines in its scene.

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
                    let detail = format!("frames {}, scenes {}, {} texts, {} sharp + {} smooth strokes, {} fills; plot error: {}", stats.frames_drawn, stats.scenes_built, scene.texts, scene.sharp_strokes, scene.strokes, scene.fills, error.as_deref().unwrap_or("none"));
                    report.check(&name, verdict(error.is_none() && stats.frames_drawn >= 1 && scene.texts > 0 && scene.sharp_strokes + scene.strokes > 0, detail));
                }
            }
        }
    }
}
