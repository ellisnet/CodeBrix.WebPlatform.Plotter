//! The text side of the WebGPU render context: a text laid out ONCE per text, font, size and
//! alignment by the Animation crate's `TextLayoutEngine` (the shaping its text shapes use) and
//! kept - the layout itself (drawn as coverage text through `VectorScene::draw_text_layout`) and
//! its glyph outlines from the block's top left (drawn as outlines, and written by the SVG
//! context) - so that a still label costs no shaping from one rebuild of the plot to the next and
//! the renderer finds its glyphs and flattened geometry by the same key every time.

use std::collections::HashMap;
use std::rc::Rc;

use codebrix_webgpu_animation::kurbo::BezPath;
use codebrix_webgpu_animation::text::{TextAlign, TextLayoutEngine, TextLayoutOptions, TextLayoutResult};

use super::FontTextMeasurer;
use crate::{HorizontalAlignment, PlotterError, PlotterSize};

/// How many laid-out texts the cache keeps before it starts again (a plot shows tens of labels;
/// panning a date axis makes new ones).
const TEXT_CACHE_LIMIT: usize = 2048;

/// One laid-out text: the layout (CSS pixels, top-left origin), its glyph outlines from the
/// block's top left, the block's size AS MEASURED by the context's `FontTextMeasurer` (so that the
/// alignment of a drawn text uses exactly the size every layout decision of the plot was made with)
/// and the characters the font lacks.
pub(crate) struct LaidOutText {
    pub(crate) layout: Rc<TextLayoutResult>,
    pub(crate) outline: BezPath,
    pub(crate) size: PlotterSize,
    /// The text engine's own size of the block (tests compare it with the measured size).
    #[cfg(test)]
    pub(crate) layout_size: PlotterSize,
    pub(crate) missing: Vec<char>,
    pub(crate) family: String,
}

impl std::fmt::Debug for LaidOutText {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("LaidOutText").field("size", &self.size).field("missing", &self.missing).field("family", &self.family).finish_non_exhaustive()
    }
}

/// The key of a laid-out text: the text, the registered font it resolved to, the size's bits and
/// the line alignment.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
struct TextKey {
    text: String,
    family: Option<String>,
    size_bits: u64,
    align: i8,
}

/// The laid-out texts of a context.
#[derive(Debug, Default)]
pub(crate) struct TextCache {
    entries: HashMap<TextKey, Rc<LaidOutText>>,
}

impl TextCache {
    /// The laid-out text of `text` in a family, size, weight and line alignment, made once.
    pub(crate) fn get(&mut self, measurer: &FontTextMeasurer, text: &str, family: Option<&str>, size: f64, weight: f64, align: HorizontalAlignment) -> Result<Rc<LaidOutText>, PlotterError> {
        let resolved = measurer.resolve_family(family, weight);
        let key = TextKey { text: text.to_string(), family: resolved.clone(), size_bits: size.to_bits(), align: align as i8 };
        if let Some(found) = self.entries.get(&key) {
            return Ok(found.clone());
        }
        let measured = measurer.measure_text(text, family, size, weight)?;
        let options = TextLayoutOptions {
            align: match align {
                HorizontalAlignment::Left => TextAlign::Left,
                HorizontalAlignment::Center => TextAlign::Center,
                HorizontalAlignment::Right => TextAlign::Right,
            },
            ..Default::default()
        };
        let layout = TextLayoutEngine::layout(measurer.fonts(), text, size as f32, resolved.as_deref(), Some(&options)).map_err(|e| PlotterError::new(format!("cannot draw text: {e}")))?;
        let mut missing: Vec<char> = layout.missing_characters().iter().map(|m| m.character).collect();
        missing.dedup();
        let family_name = resolved.clone().unwrap_or_else(|| measurer.fonts().get_registered_family_names().into_iter().next().unwrap_or_default());
        let outline = layout.get_outline().bez_path().clone();
        #[cfg(test)]
        let layout_size = PlotterSize::new(layout.width() as f64, layout.height() as f64);
        let laid_out = Rc::new(LaidOutText {
            layout,
            outline,
            size: measured,
            #[cfg(test)]
            layout_size,
            missing,
            family: family_name,
        });
        if self.entries.len() >= TEXT_CACHE_LIMIT {
            self.entries.clear();
        }
        self.entries.insert(key, laid_out.clone());
        Ok(laid_out)
    }

    /// How many texts are kept.
    pub(crate) fn len(&self) -> usize {
        self.entries.len()
    }
}
