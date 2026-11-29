//! THE CUSTOM-ELEMENTS PAGE: a series, an axis and an annotation written in THIS APPLICATION against the plotter's
//! public traits only - the proof that an application can extend the plotter the way the .NET library's custom
//! series, axes and annotations do:
//!
//!   lollipop_series.rs     `LollipopSeries` (trait `Series`): its own items with a label each, the axis-range
//!                          contract, the automatic colour, drawing, the legend symbol, the tracker and the hit test
//!   sqrt_axis.rs           `SqrtAxis` (trait `Axis`, the defaults from `axes::defaults`): a square-root scale; pan,
//!                          zoom and reset are the trait's defaults through its own transform
//!   bracket_annotation.rs  `BracketAnnotation` (trait `Annotation`): a bracket over an x span with a text, hit-tested
//!
//! They sit in one plot with the library's own line series and legend, and work with the controller: pan, zoom,
//! the tracker (hover), reset (double-click). A click selects what is under the pointer (the model's hit test);
//! the page shows the tracker's text and what the hit test finds under the pointer.

mod bracket_annotation;
mod lollipop_series;
mod sqrt_axis;

use std::cell::RefCell;
use std::rc::Rc;

use codebrix_plotter::axes::{AxisPosition, LinearAxis};
use codebrix_plotter::browser::PlotCanvas;
use codebrix_plotter::legends::{Legend, LegendPlacement, LegendPosition};
use codebrix_plotter::series::LineSeries;
use codebrix_plotter::{DataPoint, ElementRef, HitTestArguments, HitTestResult, LineStyle, PlotController, PlotModel, PlotterColors, ScreenPoint, SharedPlotModel, TrackerHitResult};
use dioxus::prelude::*;

pub use bracket_annotation::BracketAnnotation;
pub use lollipop_series::{Lollipop, LollipopSeries};
pub use sqrt_axis::SqrtAxis;

use crate::fonts::{use_fonts, FontsPending};
use crate::pages::as_in_the_catalogue;

/// The months the lollipops stand on, and their values (spanning 0..10 000, so the square-root scale shows).
pub const REQUESTS: [(&str, f64); 12] = [
    ("Jan", 150.0),
    ("Feb", 420.0),
    ("Mar", 980.0),
    ("Apr", 1650.0),
    ("May", 2300.0),
    ("Jun", 3900.0),
    ("Jul", 4700.0),
    ("Aug", 6100.0),
    ("Sep", 8300.0),
    ("Oct", 640.0),
    ("Nov", 60.0),
    ("Dec", 9800.0),
];

/// The bracket's span (x), height (y) and text.
pub const BRACKET: (f64, f64, f64, &str) = (4.0, 6.0, 7000.0, "Q2 campaign");

/// The plot of the page: the custom lollipop series and the library's line series on a linear x axis and the custom
/// square-root y axis, the custom bracket annotation, a legend.
pub fn custom_model() -> PlotModel {
    let mut m = PlotModel { title: "Custom elements".into(), subtitle: "a lollipop series, a square-root axis and a bracket annotation, written in this application".into(), ..Default::default() };
    let mut x = LinearAxis::new(AxisPosition::Bottom);
    x.title = "Month".into();
    x.minimum = 0.0;
    x.maximum = 13.0;
    x.major_step = 1.0;
    x.major_gridline_style = LineStyle::Dot;
    m.axes.push(x);
    let mut y = SqrtAxis::new(AxisPosition::Left);
    y.axis.title = "Requests (square-root scale)".into();
    y.axis.major_gridline_style = LineStyle::Dot;
    y.axis.maximum_padding = 0.05;
    m.axes.push(y);
    let items = REQUESTS.iter().enumerate().map(|(i, (label, v))| Lollipop::new(i as f64 + 1.0, *v, *label)).collect();
    m.series.push(LollipopSeries::new("requests", items));
    // y = 70 x^2 is a straight line on the square-root axis.
    let mut trend = LineSeries::from_points((0..=26).map(|i| {
        let x = i as f64 / 2.0;
        DataPoint::new(x, 70.0 * x * x)
    }));
    trend.title = "70 x², straight on this axis".into();
    trend.color = PlotterColors::DARK_ORANGE;
    trend.line_style = LineStyle::Dash;
    m.series.push(trend);
    let (x0, x1, y, text) = BRACKET;
    m.annotations.push(BracketAnnotation::new(x0, x1, y, text));
    m.legends.push(Legend::new(LegendPosition::TopLeft, LegendPlacement::Inside));
    as_in_the_catalogue(m)
}

/// The tolerance of the page's hit test, in screen units.
pub const HIT_TOLERANCE: f64 = 4.0;

/// What the model's hit test finds topmost at a screen point, and its words for it.
pub fn hit_under(model: &PlotModel, point: ScreenPoint) -> (Option<HitTestResult>, String) {
    let hit = model.hit_test_first(&HitTestArguments::new(point, HIT_TOLERANCE));
    let words = match hit {
        None => "nothing".to_string(),
        Some(h) => match h.element {
            ElementRef::Series(i) => {
                let title = model.series.get(i).map(|s| s.common().title.clone()).unwrap_or_default();
                let label = model.series.get_as::<LollipopSeries>(i).and_then(|s| h.item.and_then(|k| s.items.get(k))).map(|it| format!(", item {}", it.label)).unwrap_or_default();
                format!("series \"{title}\"{label}")
            }
            ElementRef::Annotation(i) => match model.annotations.get_as::<BracketAnnotation>(i) {
                Some(b) => format!("the bracket \"{}\"", b.text),
                None => format!("annotation {i}"),
            },
            ElementRef::Legend(i) => format!("legend {i}"),
            ElementRef::Axis(i) => format!("axis {i}"),
        },
    };
    (hit, words)
}

/// Selects what a hit names (the whole element, or its item) after clearing the selection.
pub fn select_hit(model: &mut PlotModel, hit: Option<HitTestResult>) {
    model.clear_selection();
    if let Some(h) = hit {
        if let Some(e) = model.element_mut(h.element) {
            match h.item {
                Some(i) => e.select_item(i),
                None => e.select(),
            }
        }
    }
}

/// The page.
#[component]
pub fn CustomElementsPage() -> Element {
    let model = use_hook(|| SharedPlotModel::new(custom_model()));
    let controller = use_hook(|| Rc::new(RefCell::new(PlotController::new())));
    let mut tracker = use_signal(|| Option::<TrackerHitResult>::None);
    let mut under = use_signal(|| "nothing".to_string());
    let mut selected = use_signal(|| "nothing".to_string());
    let mut pressed_at = use_signal(|| Option::<(f64, f64)>::None);
    let Some(fonts) = use_fonts() else { return rsx! { FontsPending {} } };
    let on_move = {
        let model = model.clone();
        move |e: MouseEvent| {
            let p = e.element_coordinates();
            if let Some((_, words)) = model.try_read(|m| hit_under(m, ScreenPoint::new(p.x, p.y))) {
                under.set(words);
            }
        }
    };
    let on_click = {
        let model = model.clone();
        move |e: MouseEvent| {
            let p = e.element_coordinates();
            // A drag (a pan) ends in a click too: only a click where the button went down selects.
            let still = pressed_at().is_some_and(|(x, y)| (x - p.x).abs() < 3.0 && (y - p.y).abs() < 3.0);
            if !still {
                return;
            }
            let point = ScreenPoint::new(p.x, p.y);
            let words = model.try_update(|m| {
                let (hit, words) = hit_under(m, point);
                select_hit(m, hit);
                words
            });
            if let Ok(words) = words {
                selected.set(words);
                model.invalidate_plot(false);
            }
        }
    };
    let reset = {
        let model = model.clone();
        move |_| {
            model.update(|m| {
                m.reset_all_axes();
                m.clear_selection();
            });
            selected.set("nothing".to_string());
            model.invalidate_plot(false);
        }
    };
    rsx! {
        h1 { id: "page-title", class: "text-2xl font-semibold", "Custom elements" }
        p { class: "mt-1 max-w-4xl text-slate-600",
            "A series (lollipops, each with a label of its own), an axis (a square-root scale) and an annotation (a bracket with a text), all three written in this application against the plotter's public traits, beside the library's own line series and legend. Hover for the tracker, drag to pan, the wheel or Shift + drag to zoom, double-click to reset; a click selects what the hit test finds under the pointer."
        }
        div { class: "mt-2 flex flex-wrap items-center gap-3 text-sm",
            button { id: "custom-reset", class: "rounded border border-slate-300 px-3 py-1", onclick: reset, "Reset the axes and the selection" }
        }
        div {
            id: "custom-wrapper",
            class: "mt-3 w-[900px] rounded border border-slate-200",
            onmousemove: on_move,
            onmousedown: move |e: MouseEvent| {
                let p = e.element_coordinates();
                pressed_at.set(Some((p.x, p.y)));
            },
            onclick: on_click,
            PlotCanvas {
                model: model.clone(),
                fonts,
                controller: controller.clone(),
                on_tracker: move |hit: Option<TrackerHitResult>| tracker.set(hit),
                id: "custom-plot",
                label: "A plot of custom elements: a lollipop series on a square-root axis with a bracket annotation",
                class: "h-[520px] w-full",
                unavailable_class: "rounded border border-amber-400 bg-amber-50 p-4 text-amber-900",
            }
        }
        dl { class: "mt-2 grid max-w-4xl grid-cols-[10rem_1fr] gap-x-3 gap-y-1 font-mono text-sm text-slate-700",
            dt { "Tracker" }
            dd { id: "custom-tracker",
                match tracker() {
                    Some(hit) => hit.text.replace('\n', "  "),
                    None => "(no tracker)".to_string(),
                }
            }
            dt { "Under the pointer" }
            dd { id: "custom-under", "{under}" }
            dt { "Selected" }
            dd { id: "custom-selected", "{selected}" }
        }
    }
}
