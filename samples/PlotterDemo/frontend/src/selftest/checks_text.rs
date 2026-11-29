//! Group "text": the library's two text settings on the text-rendering page (pages/text_rendering) and the
//! coverage text's fallback, read from the Animation renderer's stats (`PlotLayer::last_render_stats`): the six plots
//! drawn with no plot error; the right column's texts drawn as coverage text (coverage glyphs, no fallback: every text
//! there is upright or a quarter turn), the left column's as outlines (no coverage glyph); a scene built again for a
//! still plot rasterises and uploads no glyph; labels turned by 45 degrees fall back to outlines while the -90 degree
//! axis title stays coverage text; the browser-text strips shown (the demo's fonts accepted as web fonts); and ON THE
//! PAGE (the composited page, read back by the test tool - see `ask_the_tool`): the partly covered text pixels of a
//! legend entry of the comparison page's coverage plot (inside the plot area, lines crossing behind the legend), of a
//! plot with no model background over the page's own colour, and of a plot with an opaque model background, lie on the
//! browser's blend line of text and background colour.

use std::cell::RefCell;

use codebrix_plotter::axes::{AxisCommon, AxisPosition, LinearAxis};
use codebrix_plotter::browser::{PlotCanvas, PlotLayer};
use codebrix_plotter::series::LineSeries;
use codebrix_plotter::{DataPoint, PlotModel, PlotterColor, PlotterColors, SharedPlotModel};
use dioxus::prelude::*;
use wasm_bindgen::JsCast;

use super::{verdict, wait_for, Report, Stage};
use crate::fonts::use_fonts;
use crate::pages::as_in_the_catalogue;
use crate::pages::text_rendering::{shown_plots, strip_id, Column, TextRenderingPage};
use crate::web;

/// True while the self-test shows the text-rendering page.
static TEXT_SHOWN: GlobalSignal<bool> = Signal::global(|| false);

/// The text-rendering page on the self-test page, while the group runs.
#[component]
pub fn TextStage() -> Element {
    rsx! {
        if TEXT_SHOWN() {
            TextRenderingPage {}
        }
    }
}

/// The page-level check's two plots: (the canvas element's id, the background the text lies over, the text's
/// colour). The first has NO model background: its text reaches the page's own colour (the element's
/// CSS background) through the transparent canvas. The second has an OPAQUE model background (filled in the layer).
pub const PAGE_TEXT_PLOTS: [(&str, [u8; 3], [u8; 3]); 2] = [("page-text-plot-page", [232, 238, 246], [20, 40, 140]), ("page-text-plot-model", [36, 40, 56], [250, 220, 120])];

/// The id of the input the test tool answers the page-level check in.
pub const PAGE_TEXT_ANSWER_ID: &str = "page-text-answer";

/// True while the page-level check's plots are shown.
static PAGE_TEXT_SHOWN: GlobalSignal<bool> = Signal::global(|| false);
/// The test tool's answer.
static PAGE_TEXT_ANSWER: GlobalSignal<String> = Signal::global(String::new);

thread_local! {
    static PAGE_TEXT_LAYERS: RefCell<Vec<PlotLayer>> = const { RefCell::new(Vec::new()) };
}

/// A plot of text only (a title and a subtitle; no axes, no plot-area border), in one colour, over `background`
/// (`None`: no model background).
fn text_only_model(text: [u8; 3], background: Option<[u8; 3]>) -> PlotModel {
    let colour = PlotterColor::from_rgb(text[0], text[1], text[2]);
    PlotModel {
        title: "Coverage text 1247 on the page".into(),
        subtitle: "partly covered pixels on the browser's blend line".into(),
        title_font_size: 22.0,
        subtitle_font_size: 15.0,
        title_color: colour,
        subtitle_color: colour,
        text_color: colour,
        plot_area_border_color: PlotterColors::UNDEFINED,
        background: background.map_or(PlotterColors::UNDEFINED, |b| PlotterColor::from_rgb(b[0], b[1], b[2])),
        default_font: "Roboto".into(),
        ..Default::default()
    }
}

/// The page-level check's plots and the input for the test tool's answer, while the check runs.
#[component]
pub fn PageTextStage() -> Element {
    rsx! {
        if PAGE_TEXT_SHOWN() {
            PageTextFonts {}
        }
        if PAGE_TEXT_SHOWN() || TEXT_SHOWN() {
            input { id: PAGE_TEXT_ANSWER_ID, r#type: "text", class: "mt-2 w-[1064px] border border-slate-300 px-2 py-1 text-xs", oninput: move |e: FormEvent| *PAGE_TEXT_ANSWER.write() = e.value() }
        }
    }
}

/// The stage once the fonts are in.
#[component]
fn PageTextFonts() -> Element {
    let Some(fonts) = use_fonts() else { return rsx! {} };
    rsx! { PageTextPlots { fonts } }
}

/// The two plots (made anew each time the stage shows) and the answer input.
#[component]
fn PageTextPlots(fonts: codebrix_webgpu_animation::text::FontRegistry) -> Element {
    let models = use_hook(|| {
        PAGE_TEXT_LAYERS.with(|l| l.borrow_mut().clear());
        [SharedPlotModel::new(text_only_model(PAGE_TEXT_PLOTS[0].2, None)), SharedPlotModel::new(text_only_model(PAGE_TEXT_PLOTS[1].2, Some(PAGE_TEXT_PLOTS[1].1)))]
    });
    let keep = |layer: PlotLayer| PAGE_TEXT_LAYERS.with(|l| l.borrow_mut().push(layer));
    rsx! {
        div { class: "mt-4 flex gap-6",
            // The page's own colour (232, 238, 246) behind the transparent canvas.
            PlotCanvas { model: models[0].clone(), fonts: fonts.clone(), display_only: true, on_layer: keep, id: PAGE_TEXT_PLOTS[0].0, label: "Text over the page", class: "h-[120px] w-[520px] bg-[#e8eef6]" }
            PlotCanvas { model: models[1].clone(), fonts: fonts.clone(), display_only: true, on_layer: keep, id: PAGE_TEXT_PLOTS[1].0, label: "Text over its model background", class: "h-[120px] w-[520px] bg-[#ffffff]" }
        }
    }
}

/// ASKS THE TEST TOOL to read the composited page. Only the browser's own compositing shows how a transparent canvas's
/// pixels land on the page, so the TEST TOOL reads it: the self-test focuses the answer input and logs `ACTION
/// page-text <element id>[@x,y,w,h] <background r,g,b> <text r,g,b> ...` (one triple per region; the element is a
/// canvas's own element, `<id>` of PlotCanvas, and the optional rectangle a part of it in CSS pixels); the tool reads
/// each region back through its debugging protocol (a screenshot of the page read as bytes - a probe, never compared
/// with any other image), finds the partly covered pixels (those between the background and the text colour) and
/// measures how far each lies from the browser's sRGB-value blend line `text * a + background * (1 - a)`, then types
/// its verdict into the input ("PASS ..." or "FAIL ..." with its numbers). Without a tool (a person at the page) no
/// answer comes: `None`.
async fn ask_the_tool(regions: &[String]) -> Option<String> {
    *PAGE_TEXT_ANSWER.write() = String::new();
    web::sleep_ms(100.0).await;
    if let Some(input) = web::element(PAGE_TEXT_ANSWER_ID).and_then(|e| e.dyn_into::<web_sys::HtmlElement>().ok()) {
        let _ = input.focus();
    }
    web::console_log(&format!("ACTION page-text {}", regions.join(" ")));
    let answered = wait_for(20.0, || PAGE_TEXT_ANSWER.peek().starts_with("PASS") || PAGE_TEXT_ANSWER.peek().starts_with("FAIL")).await;
    answered.then(|| PAGE_TEXT_ANSWER.peek().clone())
}

/// A legend entry of the comparison page's 12 px coverage plot (the legend inside the plot area over its gridlines and
/// lines, white at alpha 230 - nearly opaque - over the white model background; black text): its partly covered
/// pixels, read from the page in the legend's right part (its entries' text, away from the symbol lines), on the
/// browser's blend line of black over white.
async fn legend_check(report: &mut Report, plots: &[crate::pages::text_rendering::ShownPlot]) {
    let name = "text: on the page, a legend entry of the coverage plot (inside the plot area, lines crossing behind it) on the browser's blend line";
    let Some(plot) = plots.iter().find(|p| p.column == Column::Coverage && p.size == 12.0) else {
        report.check(name, Err("no 12 px coverage plot".to_string()));
        return;
    };
    let area = plot.layer.model().read(|m| m.legends.iter().next().map(|l| l.common().legend_area()));
    let Some(a) = area.filter(|a| a.width > 20.0 && a.height > 10.0) else {
        report.check(name, Err(format!("no legend area: {area:?}")));
        return;
    };
    let (x, y, w, h) = (a.left + a.width * 0.45, a.top + 3.0, a.width * 0.55 - 3.0, a.height - 6.0);
    let region = format!("text-coverage-12@{x:.0},{y:.0},{w:.0},{h:.0} 255,255,255 0,0,0");
    match ask_the_tool(std::slice::from_ref(&region)).await {
        None => report.check(name, Err("no answer from the test tool (it reads the composited page; see the sample's MAINTAINER-README)".to_string())),
        Some(answer) => report.check(name, verdict(answer.starts_with("PASS"), format!("{answer} (legend area {a:?}; region {region})"))),
    }
}

/// THE PAGE-LEVEL CHECK of plots without and with a model background (see `ask_the_tool`).
async fn page_text_check(report: &mut Report) {
    let name = "text: on the page, partly covered text pixels lie on the browser's blend line (a plot without and one with a model background)";
    *PAGE_TEXT_SHOWN.write() = true;
    let drawn = wait_for(10.0, || PAGE_TEXT_LAYERS.with(|l| l.borrow().len() == 2 && l.borrow().iter().all(|layer| layer.stats().frames_drawn > 0))).await;
    web::sleep_ms(300.0).await;
    let errors: Vec<String> = PAGE_TEXT_LAYERS.with(|l| l.borrow().iter().filter_map(|layer| layer.last_plot_error()).collect());
    if !drawn || !errors.is_empty() {
        report.check(name, Err(format!("plots drawn: {drawn}; plot errors: {errors:?}")));
        *PAGE_TEXT_SHOWN.write() = false;
        return;
    }
    let triples: Vec<String> = PAGE_TEXT_PLOTS.iter().map(|(id, b, c)| format!("{id} {},{},{} {},{},{}", b[0], b[1], b[2], c[0], c[1], c[2])).collect();
    let reply = ask_the_tool(&triples).await;
    let answered = reply.is_some();
    let answer = reply.unwrap_or_default();
    let coverage: Vec<String> = PAGE_TEXT_LAYERS.with(|l| l.borrow().iter().map(render_line).collect());
    let detail = format!("{answer} (renderers: {})", coverage.join("; "));
    report.check(name, if !answered { Err("no answer from the test tool (it reads the composited page; see the sample's MAINTAINER-README)".to_string()) } else { verdict(answer.starts_with("PASS"), detail) });
    *PAGE_TEXT_SHOWN.write() = false;
    web::sleep_ms(50.0).await;
}

/// What the renderer reported for a layer's last frame, as a line.
fn render_line(layer: &PlotLayer) -> String {
    match layer.last_render_stats() {
        Some(s) => format!("{} coverage glyphs, {} fallbacks, {} rasterised, {} B uploaded, {} atlas pages", s.coverage_glyphs, s.coverage_fallbacks, s.glyphs_rasterized, s.glyph_upload_bytes, s.glyph_atlas_pages),
        None => "no frame stats".to_string(),
    }
}

/// A plot whose bottom-axis labels are turned by 45 degrees and whose left axis has a title (turned by -90).
fn turned_labels_model() -> PlotModel {
    let mut m = PlotModel { title: "Turned labels".into(), ..Default::default() };
    m.axes.push(LinearAxis { axis: AxisCommon { position: AxisPosition::Bottom, title: "time (s)".into(), angle: 45.0, ..Default::default() }, ..Default::default() });
    m.axes.push(LinearAxis { axis: AxisCommon { position: AxisPosition::Left, title: "amplitude (V)".into(), ..Default::default() }, ..Default::default() });
    m.series.push(LineSeries::from_points((0..=100).map(|i| DataPoint::new(i as f64 * 0.1, (i as f64 * 0.1).sin()))));
    as_in_the_catalogue(m)
}

/// Runs the group.
pub async fn run(report: &mut Report, mut stage: Stage) {
    *TEXT_SHOWN.write() = true;
    let ready = wait_for(15.0, || {
        let plots = shown_plots();
        plots.len() == 6 && plots.iter().all(|p| p.layer.stats().frames_drawn > 0 && p.layer.last_render_stats().is_some())
    })
    .await;
    let plots = shown_plots();
    let errors: Vec<String> = plots.iter().filter_map(|p| p.layer.last_plot_error().map(|e| format!("{:?} {} px: {e}", p.column, p.size))).collect();
    report.check(
        "text: the page builds six plots with no plot error",
        verdict(ready && errors.is_empty(), format!("{} plots drawn ({} wanted); plot errors: {errors:?}", plots.iter().filter(|p| p.layer.stats().frames_drawn > 0).count(), 6)),
    );
    if !ready {
        *TEXT_SHOWN.write() = false;
        return;
    }

    // What each column drew, from the renderer's stats and the scene's.
    let mut lines = Vec::new();
    let mut ok = true;
    for p in &plots {
        let (scene, _) = p.layer.scene_stats();
        let Some(render) = p.layer.last_render_stats() else {
            ok = false;
            continue;
        };
        match p.column {
            Column::Outline => ok &= scene.texts > 0 && scene.coverage_texts == 0 && render.coverage_glyphs == 0 && render.coverage_fallbacks == 0 && render.glyph_atlas_pages == 0,
            Column::Coverage => ok &= scene.texts > 0 && scene.coverage_texts == scene.texts && render.coverage_glyphs > 0 && render.coverage_fallbacks == 0,
        }
        lines.push(format!("{:?} {} px: {} texts ({} as coverage text); {}", p.column, p.size, scene.texts, scene.coverage_texts, render_line(&p.layer)));
    }
    report.check("text: the right column draws coverage text (no fallback), the left outlines (no coverage glyph, no atlas)", verdict(ok, lines.join("; ")));

    // A still plot's scene built again: every glyph from the atlas, nothing rasterised or uploaded.
    let coverage: Vec<PlotLayer> = plots.iter().filter(|p| p.column == Column::Coverage).map(|p| p.layer.clone()).collect();
    let before: Vec<(u64, u64)> = coverage.iter().map(|l| (l.stats().scenes_built, l.stats().frames_drawn)).collect();
    for layer in &coverage {
        layer.invalidate();
    }
    let again = wait_for(8.0, || coverage.iter().zip(&before).all(|(l, (scenes, frames))| l.stats().scenes_built > *scenes && l.stats().frames_drawn > *frames)).await;
    let still = coverage.iter().all(|l| l.last_render_stats().is_some_and(|s| s.coverage_glyphs > 0 && s.glyphs_rasterized == 0 && s.glyph_upload_bytes == 0));
    let detail: Vec<String> = coverage.iter().map(render_line).collect();
    report.check("text: a still plot's scene built again rasterises and uploads no glyph", verdict(again && still, format!("built again: {again}; {}", detail.join("; "))));

    // The browser's own text under each row.
    let strips = wait_for(8.0, || [10.0, 12.0, 14.0].iter().all(|s| web::element(&strip_id(*s)).is_some())).await;
    let failure = web::element("browser-text-failed").and_then(|e| e.text_content()).unwrap_or_default();
    report.check("text: the browser-text strips show (the demo's fonts as web fonts)", verdict(strips, if strips { "three strips".to_string() } else { format!("missing; {failure}") }));
    legend_check(report, &plots).await;
    *TEXT_SHOWN.write() = false;
    web::sleep_ms(50.0).await;

    // Labels at 45 degrees: the renderer draws them as outlines (a fallback each); the rest stays coverage text.
    match stage.show(turned_labels_model(), None).await {
        None => report.check("text: labels at 45 degrees fall back to outlines", Err("no frame was drawn within 8 s".to_string())),
        Some((layer, _)) => {
            let (scene, _) = layer.scene_stats();
            let fell_back = layer.last_render_stats().is_some_and(|s| s.coverage_glyphs > 0 && s.coverage_fallbacks >= 3 && s.coverage_fallbacks < scene.coverage_texts);
            report.check(
                "text: labels at 45 degrees fall back to outlines, the -90 degree axis title and the rest stay coverage text",
                verdict(fell_back && layer.last_plot_error().is_none(), format!("{} texts ({} as coverage text); {}; plot error {:?}", scene.texts, scene.coverage_texts, render_line(&layer), layer.last_plot_error())),
            );
        }
    }

    page_text_check(report).await;
}
