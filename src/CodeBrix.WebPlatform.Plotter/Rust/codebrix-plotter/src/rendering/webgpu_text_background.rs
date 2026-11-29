//! TESTS ONLY: a host-side mirror of what the Animation crate's `CoverageBackground::Auto` finds
//! under a coverage text. The renderer notes the box of every draw of a frame; for a text it takes
//! (a) the TOPMOST earlier solid fill at least 90 % opaque that HOLDS the whole text - its colour
//! (draws that only cross the text are passed over: an outline, gridlines, series lines, other
//! text); (b) with something drawn under the text but no fill holding it, the tint correction; (c)
//! with nothing drawn under it, the renderer's backdrop (the page through a transparent canvas, a
//! PNG export's background). The renderer works this out on the GPU side, which the host cannot run
//! (`VectorScene::coverage_runs` reports only the background each run ASKS for: `Auto`); this
//! record of the WebGPU render context's own draws lets the host tests show which of the library's
//! texts lie on a box of its own (the model's background where the plot layer fills it, a legend's
//! or text annotation's box, the tracker's box). It works in CSS pixels with the text's measured box
//! and knows only the context's RECTANGLES as fills that can hold a text (the renderer: device
//! pixels, the glyphs' ink, any solid fill), so it mirrors the rule, not its last pixel.

use crate::{PlotterColor, PlotterRect};

/// The alpha (of 255) from which a solid rectangle counts as a text's background: 90 %.
const NEARLY_OPAQUE: u8 = 230;

/// What the mirror finds under a text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum On {
    /// A nearly opaque solid fill of this colour holds it.
    Fill([u8; 3]),
    /// Something is drawn under it, no fill holds it: the tint correction.
    Tint,
    /// Nothing is drawn under it: the renderer's backdrop.
    Backdrop,
}

/// The draws of one scene, as the renderer notes them.
#[derive(Clone, Debug, Default)]
pub(crate) struct DrawNotes {
    /// Each draw's box (CSS pixels), with its colour when it is a nearly opaque solid rectangle
    /// (the part of it its clip shows), in drawing order.
    draws: Vec<(PlotterRect, Option<[u8; 3]>)>,
    /// The rectangle the draw being made is (set by `draw_rectangle` just before its fill).
    pending: Option<(PlotterRect, [u8; 3])>,
}

impl DrawNotes {
    /// Forgets the draws (a new scene).
    pub(crate) fn clear(&mut self) {
        self.draws.clear();
        self.pending = None;
    }

    /// How many draws are noted.
    pub(crate) fn len(&self) -> usize {
        self.draws.len()
    }

    /// The fill about to be made is a rectangle in `fill`, `shown` being what its clip shows: a
    /// background when nearly opaque.
    pub(crate) fn rectangle_next(&mut self, shown: PlotterRect, fill: PlotterColor) {
        self.pending = (fill.a >= NEARLY_OPAQUE && shown.width > 0.0 && shown.height > 0.0).then_some((shown, [fill.r, fill.g, fill.b]));
    }

    /// Notes a draw whose box is `bounds` (CSS pixels).
    pub(crate) fn note(&mut self, bounds: PlotterRect) {
        match self.pending.take() {
            Some((shown, colour)) => self.draws.push((shown, Some(colour))),
            None => {
                if bounds.left.is_finite() && bounds.top.is_finite() && bounds.width.is_finite() && bounds.height.is_finite() {
                    self.draws.push((bounds, None));
                }
            }
        }
    }

    /// What lies under `text_box` (CSS pixels) by the rule (see the module's text).
    pub(crate) fn under(&self, text_box: PlotterRect) -> On {
        if let Some(c) = self.draws.iter().rev().find_map(|(r, c)| c.filter(|_| holds(*r, text_box))) {
            return On::Fill(c);
        }
        if self.draws.iter().any(|(r, _)| meets(*r, text_box)) {
            On::Tint
        } else {
            On::Backdrop
        }
    }
}

/// True when the two boxes overlap (share more than an edge).
fn meets(a: PlotterRect, b: PlotterRect) -> bool {
    a.left < b.right() && b.left < a.right() && a.top < b.bottom() && b.top < a.bottom()
}

/// True when `outer` holds `inner` (to a millionth of a CSS pixel).
fn holds(outer: PlotterRect, inner: PlotterRect) -> bool {
    const E: f64 = 1e-6;
    inner.left >= outer.left - E && inner.top >= outer.top - E && inner.right() <= outer.right() + E && inner.bottom() <= outer.bottom() + E
}

/// A text the WebGPU render context drew: the text, the rendering it was handed to the scene with,
/// what the mirror finds under its box and where its first glyph's pen lies exactly.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct DrawnText {
    pub(crate) text: String,
    pub(crate) rendering: codebrix_webgpu_animation::text::TextRendering,
    pub(crate) on: On,
    /// The exact device position of its first inked glyph's pen on the baseline.
    pub(crate) pen: Option<(f64, f64)>,
}
