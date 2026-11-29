//! THE TEXT-RENDERING PAGE (/text): the maintainer's comparison of the library's two ways of drawing text, by eye.
//! The same plot - title, subtitle, both axes with titles and tick labels (the left axis title turned by -90
//! degrees), a legend of three lines, a text annotation - in two columns and three rows of default font size (10, 12
//! and 14 px; the title and subtitle scaled as the library's defaults relate, 18 and 14 at 12):
//!
//!   LEFT   `TextRendering::Outlines`: the glyph outlines filled by the vector renderer;
//!   RIGHT  the library's default, COVERAGE TEXT (`TextRendering::COVERAGE`): glyph masks rasterised once into the
//!          Animation crate's glyph atlas, on whole device pixels, edges corrected for the colour behind each text.
//!
//! The only difference between the columns is the `PlotCanvas` property `text_rendering`. Under each row, when the
//! browser accepted the demo's Roboto files as web fonts (web_fonts.rs), the same strings as ordinary HTML text in the
//! same font and size: the browser's own text as the yardstick. Every plot pans, zooms and tracks as the gallery's
//! plots do (the plain wheel scrolls the page, Ctrl + wheel zooms); the tracker's text follows each column's setting.

mod web_fonts;

use std::cell::RefCell;

use codebrix_plotter::annotations::TextAnnotation;
use codebrix_plotter::axes::{AxisCommon, AxisPosition, LinearAxis};
use codebrix_plotter::browser::{PlotCanvas, PlotLayer};
use codebrix_plotter::legends::{Legend, LegendPlacement, LegendPosition};
use codebrix_plotter::rendering::TextRendering;
use codebrix_plotter::series::LineSeries;
use codebrix_plotter::{DataPoint, LineStyle, PlotModel, PlotterColor, PlotterColors, SharedPlotModel};
use codebrix_webgpu_animation::text::FontRegistry;
use dioxus::prelude::*;

use crate::fonts::{use_fonts, FontsPending};
use crate::pages::as_in_the_catalogue;

/// One row of the grid: the default font size and the classes of the browser-text strip in that row's sizes (written
/// out whole so that the stylesheet generator finds them).
struct RowSpec {
    size: f64,
    text_class: &'static str,
    title_class: &'static str,
    subtitle_class: &'static str,
}

/// The rows: default font sizes 10, 12 and 14; the title 1.5 times and the subtitle 14/12 times the size.
const ROWS: [RowSpec; 3] = [
    RowSpec { size: 10.0, text_class: "text-[10px]", title_class: "text-[15px]", subtitle_class: "text-[11.6667px]" },
    RowSpec { size: 12.0, text_class: "text-[12px]", title_class: "text-[18px]", subtitle_class: "text-[14px]" },
    RowSpec { size: 14.0, text_class: "text-[14px]", title_class: "text-[21px]", subtitle_class: "text-[16.3333px]" },
];

/// The plot's strings as the browser-text strip shows them.
const TITLE: &str = "Signals over time";
const SUBTITLE: &str = "three lines, one annotation";
const X_TITLE: &str = "time (s)";
const Y_TITLE: &str = "amplitude (V)";
const TICKS: &str = "0   2   4   6   8   10   -1   0   1";
const LEGEND: [&str; 2] = ["sin(x)", "cos(x)"];
const ANNOTATION: &str = "peak of sin(x)";

/// A line's function of x.
type LineFunction = fn(f64) -> f64;

/// The plot of every cell, at a default font size (the y range leaves room for the annotation above the peak).
pub fn comparison_model(size: f64) -> PlotModel {
    let mut m = PlotModel { title: TITLE.into(), subtitle: SUBTITLE.into(), default_font_size: size, title_font_size: size * 1.5, subtitle_font_size: size * 14.0 / 12.0, ..Default::default() };
    m.axes.push(LinearAxis { axis: AxisCommon { position: AxisPosition::Bottom, title: X_TITLE.into(), major_gridline_style: LineStyle::Solid, ..Default::default() }, ..Default::default() });
    m.axes.push(LinearAxis { axis: AxisCommon { position: AxisPosition::Left, title: Y_TITLE.into(), minimum: -1.25, maximum: 1.5, major_gridline_style: LineStyle::Solid, ..Default::default() }, ..Default::default() });
    let lines: [(&str, LineFunction); 3] = [("sin(x)", f64::sin), ("cos(x)", f64::cos), ("e^{-x/4} sin(2x)", |x| (-x / 4.0).exp() * (2.0 * x).sin())];
    for (title, f) in lines {
        let mut s = LineSeries::from_points((0..=200).map(|i| {
            let x = i as f64 * 0.05;
            DataPoint::new(x, f(x))
        }));
        s.title = title.into();
        m.series.push(s);
    }
    let mut legend = Legend::new(LegendPosition::TopRight, LegendPlacement::Inside);
    legend.legend.legend_background = PlotterColor::from_argb(230, 255, 255, 255);
    legend.legend.legend_border = PlotterColors::LIGHT_GRAY;
    m.legends.push(legend);
    m.annotations.push(TextAnnotation::new(ANNOTATION, DataPoint::new(std::f64::consts::FRAC_PI_2, 1.0)));
    as_in_the_catalogue(m)
}

/// Which column a plot is in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Column {
    /// `TextRendering::Outlines`.
    Outline,
    /// The library's default, coverage text.
    Coverage,
}

impl Column {
    /// The column's text setting.
    pub fn text_rendering(self) -> TextRendering {
        match self {
            Column::Outline => TextRendering::Outlines,
            Column::Coverage => TextRendering::COVERAGE,
        }
    }
}

/// A plot of the page, once its canvas made its layer (the self-test reads them).
#[derive(Clone)]
pub struct ShownPlot {
    /// The column.
    pub column: Column,
    /// The row's default font size.
    pub size: f64,
    /// The plot's layer.
    pub layer: PlotLayer,
}

thread_local! {
    static SHOWN: RefCell<Vec<ShownPlot>> = const { RefCell::new(Vec::new()) };
}

/// The plots of the page shown last, as their layers came.
pub fn shown_plots() -> Vec<ShownPlot> {
    SHOWN.with(|s| s.borrow().clone())
}

/// The id of a row's browser-text strip (the self-test looks for them).
pub fn strip_id(size: f64) -> String {
    format!("browser-text-{size}")
}

/// The page.
#[component]
pub fn TextRenderingPage() -> Element {
    let Some(fonts) = use_fonts() else { return rsx! { FontsPending {} } };
    rsx! { TextComparison { fonts } }
}

/// One row's models (one per column: each canvas keeps its own layout state).
struct RowModels {
    outline: SharedPlotModel,
    coverage: SharedPlotModel,
}

/// The page once the fonts are in.
#[component]
fn TextComparison(fonts: FontRegistry) -> Element {
    let rows = use_hook(|| {
        SHOWN.with(|s| s.borrow_mut().clear());
        std::rc::Rc::new(ROWS.iter().map(|row| RowModels { outline: SharedPlotModel::new(comparison_model(row.size)), coverage: SharedPlotModel::new(comparison_model(row.size)) }).collect::<Vec<_>>())
    });
    let browser_fonts = use_resource(web_fonts::register_browser_fonts);
    let fonts_state = browser_fonts.read().clone();
    rsx! {
        h1 { id: "page-title", class: "text-2xl font-semibold", "Text rendering" }
        p { class: "mt-1 max-w-[1080px] text-sm text-slate-600",
            "The library's two ways of drawing text, side by side, for judging by eye. Left: TextRendering::Outlines, the glyph outlines filled by the vector renderer. "
            "Right: the library's default, coverage text: each glyph rasterised once into a glyph atlas at its size in device pixels and drawn as a mask on whole device pixels, its edges given a browser's weight over the colour behind the text. "
            "The columns differ only in the plot canvas's text_rendering property. "
            "Under each row, when the browser accepted the demo's Roboto files as web fonts, the same strings as the browser's own text, in the same font and size."
        }
        div { class: "mt-3 grid grid-cols-[520px_520px] gap-x-6",
            div { class: "text-sm text-slate-600", "outline text (TextRendering::Outlines)" }
            div { class: "text-sm text-slate-600", "coverage text (the library's default)" }
        }
        for (row, spec) in rows.iter().zip(ROWS.iter()) {
            div { key: "{spec.size}", class: "mt-4",
                div { class: "grid grid-cols-[520px_520px] gap-x-6 gap-y-1",
                    PlotCell { model: row.outline.clone(), fonts: fonts.clone(), column: Column::Outline, size: spec.size }
                    PlotCell { model: row.coverage.clone(), fonts: fonts.clone(), column: Column::Coverage, size: spec.size }
                    p { class: "text-xs text-slate-600", "outline text, {spec.size} px" }
                    p { class: "text-xs text-slate-600", "coverage text, {spec.size} px" }
                }
                match &fonts_state {
                    Some(Ok(())) => rsx! {
                        div { id: strip_id(spec.size), class: "mt-1 w-[1064px] border border-slate-200 bg-white px-3 py-2 text-black leading-normal",
                            div { class: "text-[10px] text-slate-500 font-sans", "browser text, {spec.size} px, the same Roboto files:" }
                            div { class: "flex flex-wrap items-baseline gap-x-6",
                                span { class: "font-['PlotterDemoRobotoBold'] {spec.title_class}", "{TITLE}" }
                                span { class: "font-['PlotterDemoRoboto'] {spec.subtitle_class}", "{SUBTITLE}" }
                                span { class: "font-['PlotterDemoRoboto'] {spec.text_class}", "{X_TITLE}" }
                                span { class: "font-['PlotterDemoRoboto'] {spec.text_class}", "{Y_TITLE}" }
                                span { class: "whitespace-pre font-['PlotterDemoRoboto'] {spec.text_class}", "{TICKS}" }
                                for entry in LEGEND {
                                    span { class: "font-['PlotterDemoRoboto'] {spec.text_class}", "{entry}" }
                                }
                                span { class: "font-['PlotterDemoRoboto'] {spec.text_class}",
                                    "e"
                                    sup { "-x/4" }
                                    " sin(2x)"
                                }
                                span { class: "font-['PlotterDemoRoboto'] {spec.text_class}", "{ANNOTATION}" }
                            }
                        }
                    },
                    Some(Err(message)) => rsx! {
                        p { id: "browser-text-failed", class: "mt-1 text-xs text-amber-800", "No browser-text strip: {message}" }
                    },
                    None => rsx! {},
                }
            }
        }
    }
}

/// One plot of the grid.
#[component]
fn PlotCell(model: SharedPlotModel, fonts: FontRegistry, column: Column, size: f64) -> Element {
    let which = match column {
        Column::Outline => "outline",
        Column::Coverage => "coverage",
    };
    let on_layer = move |layer: PlotLayer| SHOWN.with(|s| s.borrow_mut().push(ShownPlot { column, size, layer }));
    rsx! {
        PlotCanvas {
            model,
            fonts,
            text_rendering: column.text_rendering(),
            leave_wheel_to_page: true,
            on_layer,
            id: "text-{which}-{size}",
            label: "The comparison plot, {which} text, {size} px",
            class: "h-[340px] w-[520px] border border-slate-200",
            unavailable_class: "rounded border border-amber-400 bg-amber-50 p-4 text-amber-900",
        }
    }
}
