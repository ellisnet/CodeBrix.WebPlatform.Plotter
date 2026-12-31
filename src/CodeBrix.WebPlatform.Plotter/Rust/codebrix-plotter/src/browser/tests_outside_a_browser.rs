//! The view outside a browser: what an application names on a page that is prepared as HTML is there
//! on the machine that prepares it, draws the waiting state and neither fails nor asks anybody.

use std::rc::Rc;

use codebrix_webgpu::{CanvasInput, GpuPending, ModifierKeys, WebGpuPending};
use codebrix_webgpu_animation::text::FontRegistry;
use dioxus::html::geometry::{ClientPoint, ElementPoint, PagePoint, ScreenPoint};
use dioxus::html::input_data::{MouseButton, MouseButtonSet};
use dioxus::html::{HasMouseData, InteractionElementOffset, InteractionLocation, Modifiers, ModifiersInteraction, PointerInteraction};
use dioxus::prelude::*;

use super::plot_layer_motion::LayerMotion;
use super::test_page::{Attaching, TestPage};
use super::*;
use crate::axes::{AxisPosition, LinearAxis};
use crate::series::LineSeries;
use crate::{DataPoint, DelegatePlotCommand, PlotController, PlotModel, PlotterKey, PlotterKeyEventArgs, SharedPlotModel};

/// A model as an application makes it in its component's first draw.
fn readings() -> SharedPlotModel {
    let mut m = PlotModel { title: "Temperature".into(), ..Default::default() };
    m.axes.push(LinearAxis::new(AxisPosition::Bottom));
    m.axes.push(LinearAxis::new(AxisPosition::Left));
    m.series.push(LineSeries::from_points([DataPoint::new(0.0, 18.0), DataPoint::new(60.0, 21.0)]));
    SharedPlotModel::new(m)
}

/// A page with a plot and nothing else said about it.
fn a_plot() -> Element {
    let model = use_hook(readings);
    let fonts = use_hook(FontRegistry::new);
    rsx! {
        h1 { "Weather" }
        PlotCanvas { model, fonts, class: "h-96 w-full" }
    }
}

/// A page with a plot whose place says what the plot shows.
fn a_plot_with_its_caption() -> Element {
    let model = use_hook(readings);
    let fonts = use_hook(FontRegistry::new);
    rsx! {
        PlotCanvas {
            model,
            fonts,
            class: "h-96 w-full",
            unavailable_class: "area",
            pending: rsx! {
                p { "Temperature over the last hour: from 18 to 21 degrees." }
                WebGpuPending { class: "area" }
            },
        }
    }
}

#[test]
fn a_plot_canvas_without_pending_is_an_empty_place() {
    //Arrange
    let mut page = TestPage::new(a_plot);
    let first = page.html();

    //Act
    page.settle();

    //Assert
    assert_eq!(first, "<h1>Weather</h1>");
    assert_eq!(page.html(), first, "nobody answers whether there is WebGPU");
}

#[test]
fn a_plot_canvas_shows_its_pending_element() {
    //Arrange
    fn page() -> Element {
        let model = use_hook(readings);
        let fonts = use_hook(FontRegistry::new);
        rsx! { PlotCanvas { model, fonts, pending: rsx! { WebGpuPending {} } } }
    }

    //Act
    let mut page = TestPage::new(page);
    page.settle();

    //Assert
    assert_eq!(page.html(), format!("<div id=\"webgpu-pending\"><h2>{}</h2><p>{}</p></div>", GpuPending::TITLE, GpuPending::TEXT));
}

#[test]
fn the_plots_caption_stands_beside_the_standard_text_and_nothing_has_an_inline_style() {
    //Act
    let html = TestPage::new(a_plot_with_its_caption).html();

    //Assert
    assert!(html.starts_with("<p>Temperature over the last hour: from 18 to 21 degrees.</p><div id=\"webgpu-pending\" class=\"area\">"), "{html}");
    assert!(!html.contains("style"), "{html}");
}

#[test]
fn a_page_that_is_being_attached_is_the_page_that_was_prepared() {
    for page in [a_plot, a_plot_with_its_caption] {
        //Arrange
        let mut prepared = TestPage::new(page);
        prepared.settle();
        let _attaching = Attaching::begin();

        //Act
        let mut attaching = TestPage::new(page);
        attaching.settle();

        //Assert
        assert_eq!(attaching.html(), prepared.html());
    }
}

#[test]
fn a_plot_canvas_takes_everything_an_application_gives_it() {
    //Arrange
    fn page() -> Element {
        let model = use_hook(readings);
        let fonts = use_hook(FontRegistry::new);
        let layer = use_hook(|| PlotLayer::interactive(model.clone(), fonts.clone(), PlotController::new()));
        let clock = use_hook(codebrix_webgpu::CanvasClock::new);
        let mut hits = use_signal(|| 0);
        rsx! {
            PlotCanvas {
                model,
                fonts,
                layers_above: vec![PlotLayer::new(readings(), FontRegistry::new()).handle()],
                layer,
                clock,
                on_tracker: move |_| hits += 1,
                on_layer: move |_| hits += 1,
                id: "readings",
                label: "Temperature",
            }
            p { "{hits}" }
        }
    }

    //Act
    let mut page = TestPage::new(page);
    page.settle();

    //Assert
    assert_eq!(page.html(), "<p>0</p>", "the canvas is not made, so nothing of it is called");
}

#[test]
fn the_properties_are_equal_only_with_the_same_pending_element() {
    //Arrange
    let (model, fonts) = (readings(), FontRegistry::new());
    let props = |pending: Option<Element>| PlotCanvasProps {
        model: model.clone(),
        fonts: fonts.clone(),
        controller: None,
        display_only: false,
        on_tracker: None,
        leave_wheel_to_page: false,
        layer: None,
        on_layer: None,
        layers_below: Vec::new(),
        layers_above: Vec::new(),
        class: String::new(),
        id: String::new(),
        label: String::new(),
        unavailable_class: String::new(),
        pending,
        clock: None,
        text_rendering: codebrix_webgpu_animation::text::TextRendering::COVERAGE,
    };
    let caption = || -> Element { rsx! { p { "From 18 to 21 degrees." } } };
    let (caption, other) = (caption(), caption());

    //Assert
    assert!(props(None) == props(None));
    assert!(props(Some(caption.clone())) == props(Some(caption.clone())));
    assert!(props(Some(caption.clone())) != props(None));
    assert!(props(Some(caption)) != props(Some(other)));
}

#[test]
fn a_download_is_an_error() {
    for offered in [offer_download(&[1, 2, 3], "plot.png", "image/png"), offer_text_download("<svg/>", "plot.svg", "image/svg+xml")] {
        assert_eq!(offered.unwrap_err().to_string(), "cannot offer the download: there is no window");
    }
}

#[test]
fn a_clipboard_text_is_refused_and_the_reason_kept() {
    //Arrange
    let layer = PlotLayer::interactive(readings(), FontRegistry::new(), PlotController::new());
    let copy = DelegatePlotCommand::new("Copy", |view, _, args: &mut PlotterKeyEventArgs| {
        view.set_clipboard_text("18 to 21");
        args.handled = true;
    });
    layer.controller().unwrap().borrow_mut().bind_key_down(PlotterKey::C, copy);
    let before = last_clipboard_error();

    //Act
    layer.frame_on_host(0.0, 600.0, 400.0);
    let handled = layer.handle_input(&CanvasInput::KeyDown { key: "c".into(), code: "KeyC".into(), repeat: false, modifiers: ModifierKeys::NONE });

    //Assert
    assert_eq!(before, None);
    assert!(handled);
    assert_eq!(last_clipboard_error().as_deref(), Some("there is no window"));
}

#[test]
fn the_reduced_motion_setting_is_not_known_and_counts_as_not_asked_for() {
    //Arrange
    let mut motion = LayerMotion::default();

    //Act
    let asked = motion.prefers_reduced_motion();
    motion.reduced_motion_override = Some(true);

    //Assert
    assert!(!asked);
    assert!(motion.prefers_reduced_motion(), "the application's own answer counts everywhere");
}

/// A mouse event of one button, as a renderer hands it to a listener.
struct Press(MouseButton);

impl InteractionLocation for Press {
    fn client_coordinates(&self) -> ClientPoint {
        ClientPoint::zero()
    }

    fn screen_coordinates(&self) -> ScreenPoint {
        ScreenPoint::zero()
    }

    fn page_coordinates(&self) -> PagePoint {
        PagePoint::zero()
    }
}

impl InteractionElementOffset for Press {
    fn element_coordinates(&self) -> ElementPoint {
        ElementPoint::zero()
    }
}

impl ModifiersInteraction for Press {
    fn modifiers(&self) -> Modifiers {
        Modifiers::empty()
    }
}

impl PointerInteraction for Press {
    fn trigger_button(&self) -> Option<MouseButton> {
        Some(self.0)
    }

    fn held_buttons(&self) -> MouseButtonSet {
        self.0.into()
    }
}

impl HasMouseData for Press {
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

fn press(button: MouseButton) -> MouseEvent {
    Event::new(Rc::new(MouseData::new(Press(button))), true)
}

#[test]
fn the_event_helpers_of_a_canvas_of_the_applications_own_decide_by_the_bindings() {
    //Arrange
    let layer = PlotLayer::interactive(readings(), FontRegistry::new(), PlotController::new());
    let kept_from_the_browser = |layer: &PlotLayer| {
        let menu = press(MouseButton::Secondary);
        layer.handle_context_menu(&menu);
        let extra = [MouseButton::Fourth, MouseButton::Fifth, MouseButton::Primary].map(|button| {
            let event = press(button);
            layer.handle_extra_button(&event);
            !event.default_action_enabled()
        });
        (!menu.default_action_enabled(), extra)
    };

    //Act
    let web = kept_from_the_browser(&layer);
    layer.controller().unwrap().borrow_mut().bind_desktop_defaults();
    let desktop = kept_from_the_browser(&layer);

    //Assert
    assert_eq!(web, (false, [false, false, false]));
    assert_eq!(desktop, (true, [true, true, false]));
}
