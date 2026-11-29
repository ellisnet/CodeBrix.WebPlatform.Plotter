//! The interaction page: one plot with the controller - pan, zoom, the tracker and reset with the WEB bindings (the
//! default), the desktop preset one click away, and the "leave the wheel to the page" option. The tracker is drawn
//! in the canvas and also handed to the page (`on_tracker`), which shows its text below the plot.

use std::cell::RefCell;
use std::rc::Rc;

use codebrix_plotter::axes::{AxisCommon, AxisPosition, LinearAxis};
use codebrix_plotter::browser::PlotCanvas;
use codebrix_plotter::series::LineSeries;
use codebrix_plotter::{DataPoint, LineStyle, PlotController, PlotModel, SharedPlotModel, TrackerHitResult};
use dioxus::prelude::*;

use crate::fonts::{use_fonts, FontsPending};
use crate::pages::as_in_the_catalogue;

/// The plot of the interaction page: two series over linear axes with gridlines.
pub fn interaction_model() -> PlotModel {
    let mut m = PlotModel { title: "Pan, zoom and track".into(), subtitle: "drag, wheel, Shift + drag, double-click".into(), ..Default::default() };
    m.axes.push(LinearAxis { axis: AxisCommon { position: AxisPosition::Bottom, title: "x".into(), major_gridline_style: LineStyle::Solid, minor_gridline_style: LineStyle::Dot, ..Default::default() }, ..Default::default() });
    m.axes.push(LinearAxis { axis: AxisCommon { position: AxisPosition::Left, title: "y".into(), major_gridline_style: LineStyle::Solid, ..Default::default() }, ..Default::default() });
    for (title, phase) in [("sin(x)", 0.0), ("cos(x)", std::f64::consts::FRAC_PI_2)] {
        let mut s = LineSeries::from_points((0..=400).map(|i| {
            let x = i as f64 * 0.05;
            DataPoint::new(x, (x + phase).sin())
        }));
        s.title = title.into();
        m.series.push(s);
    }
    as_in_the_catalogue(m)
}

/// The page.
#[component]
pub fn InteractionPage() -> Element {
    let model = use_hook(|| SharedPlotModel::new(interaction_model()));
    let controller = use_hook(|| Rc::new(RefCell::new(PlotController::new())));
    let mut desktop = use_signal(|| false);
    let mut leave_wheel = use_signal(|| false);
    let mut tracker = use_signal(|| Option::<TrackerHitResult>::None);
    let Some(fonts) = use_fonts() else { return rsx! { FontsPending {} } };
    let toggle_bindings = {
        let controller = controller.clone();
        move |_| {
            let now_desktop = !desktop();
            if now_desktop {
                controller.borrow_mut().bind_desktop_defaults();
            } else {
                controller.borrow_mut().bind_web_defaults();
            }
            desktop.set(now_desktop);
        }
    };
    let reset = {
        let model = model.clone();
        move |_| {
            model.update(|m| m.reset_all_axes());
            model.invalidate_plot(false);
        }
    };
    let bindings = if desktop() { "desktop preset (the .NET table)" } else { "web bindings (the default)" };
    rsx! {
        h1 { id: "page-title", class: "text-2xl font-semibold", "Interaction" }
        div { class: "mt-2 flex flex-wrap items-center gap-3 text-sm",
            button { id: "toggle-bindings", class: "rounded bg-indigo-600 px-3 py-1 text-white", onclick: toggle_bindings,
                if desktop() { "Use the web bindings" } else { "Use the desktop preset" }
            }
            label { class: "flex items-center gap-1",
                input { id: "leave-wheel", r#type: "checkbox", checked: leave_wheel(), onchange: move |e: FormEvent| leave_wheel.set(e.checked()) }
                "Leave the wheel to the page (zoom with Ctrl + wheel)"
            }
            button { id: "reset-axes", class: "rounded border border-slate-300 px-3 py-1", onclick: reset, "Reset the axes" }
            span { id: "bindings-state", class: "text-slate-600", "Bindings: {bindings}" }
        }
        PlotCanvas {
            model: model.clone(),
            fonts,
            controller: controller.clone(),
            leave_wheel_to_page: leave_wheel(),
            on_tracker: move |hit: Option<TrackerHitResult>| tracker.set(hit),
            id: "interaction-plot",
            label: "An interactive plot: drag to pan, wheel to zoom, Shift + drag to zoom a rectangle, double-click to reset",
            class: "mt-3 h-[480px] w-full rounded border border-slate-200",
            unavailable_class: "mt-3 rounded border border-amber-400 bg-amber-50 p-4 text-amber-900",
        }
        p { id: "tracker-readout", class: "mt-2 min-h-6 font-mono text-sm text-slate-700",
            match tracker() {
                Some(hit) => hit.text.replace('\n', "  "),
                None => "(no tracker)".to_string(),
            }
        }
        if desktop() {
            ul { class: "mt-2 list-disc pl-6 text-sm text-slate-600",
                li { "Left button: snapping tracker; Ctrl: free tracker; Shift: points only" }
                li { "Right button or Alt + left: pan; middle button or Ctrl + right: zoom rectangle; their double-click: reset" }
                li { "Wheel: zoom (Ctrl: fine); arrows: pan; + / -, PageUp / PageDown: zoom; A or Home: reset" }
            }
        } else {
            ul { class: "mt-2 list-disc pl-6 text-sm text-slate-600",
                li { "Pointer over the plot: tracker; left drag: pan; Shift + left drag: zoom rectangle; double-click: reset" }
                li { "Wheel: zoom at the pointer (Ctrl: fine); touch: drag pans, pinch zooms, tap or hold tracks" }
                li { "With the canvas focused: arrows pan, + / - zoom, A or Home reset" }
            }
        }
    }
}
