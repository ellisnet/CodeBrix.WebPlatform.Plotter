//! The pages, inside the one layout (`SiteLayout`). Gallery pages share ONE route (`/gallery/<slug>`) and come from
//! the registry in pages/mod.rs, so adding one needs no line here.

use dioxus::prelude::*;

use crate::custom::CustomElementsPage;
use crate::layout::SiteLayout;
use crate::pages::export::ExportPage;
use crate::pages::interaction::InteractionPage;
use crate::pages::animation::AnimationPage;
use crate::pages::live::LivePage;
use crate::pages::station::StationPage;
use crate::pages::text_rendering::TextRenderingPage;
use crate::selftest::SelfTest;
use crate::shell::{Gallery, GallerySlug, Home};

/// The pages.
#[derive(Clone, Debug, PartialEq, Routable)]
#[rustfmt::skip]
pub enum Route {
    #[layout(SiteLayout)]
        #[route("/")]
        Home {},
        #[route("/gallery/:slug")]
        Gallery { slug: GallerySlug },
        #[route("/station")]
        StationPage {},
        #[route("/custom")]
        CustomElementsPage {},
        #[route("/export")]
        ExportPage {},
        #[route("/interaction")]
        InteractionPage {},
        #[route("/live")]
        LivePage {},
        #[route("/animation")]
        AnimationPage {},
        #[route("/text")]
        TextRenderingPage {},
        #[route("/self-test")]
        SelfTest {},
}
