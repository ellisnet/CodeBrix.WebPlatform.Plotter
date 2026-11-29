//! `FontTextMeasurer`: text measured with the fonts the application registered in the Animation
//! crate's `FontRegistry` - the same registry the WebGPU render context draws with, so what is
//! measured is what is drawn.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use codebrix_webgpu_animation::text::{FontRegistry, MeasureTextOptions, TextLayoutEngine};

use crate::{PlotterError, PlotterSize};

/// Maps a plot element's font FAMILY and WEIGHT to the name of a font registered in the
/// registry (the twin of C#'s `TypefaceResolver` contract): `None` for the registry's first font.
/// While a measurer has a resolver it owns resolution completely; no system font is ever looked
/// up - the crate has no access to any.
pub type FontResolver = Rc<dyn Fn(&FontRegistry, Option<&str>, f64) -> Option<String>>;

/// Measures text in registered fonts (C# `IRenderContext.MeasureText` of the Skia context with a
/// typeface resolver). The width is the shaped advance (Animation's
/// `FontRegistry::measure_text`, kerning on), the widest line of a text with `\n` breaks; the
/// height is the lines' natural height (ascent + descent + line gap per line), which for Roboto
/// at 12 px is 14.0625 - the .NET library's value too.
///
/// Font resolution by default ([`FontTextMeasurer::new`]): the family as given (an empty or
/// missing family is the registry's first font); for a weight of 600 or more, a registered
/// `"<family> Bold"` when there is one - with no family, the bold face of the registry's FIRST
/// family (first font "Roboto": `"Roboto Bold"`), so a model whose `default_font` is empty still
/// draws its bold titles bold. Measuring and drawing (the WebGPU context, the SVG writer) resolve
/// through the same rule. A resolver closure replaces that rule ([`FontTextMeasurer::with_resolver`]).
///
/// SIZES ARE KEPT: a text measured once in a resolved font and size is not shaped again (a plot
/// measures every label at each layout, every frame it is rebuilt). Clones share the kept sizes;
/// registering another font in the registry starts them again.
#[derive(Clone)]
pub struct FontTextMeasurer {
    fonts: FontRegistry,
    resolver: Option<FontResolver>,
    sizes: Rc<RefCell<SizeCache>>,
}

/// How many measured sizes a measurer keeps before it starts again.
const SIZE_CACHE_LIMIT: usize = 4096;

/// The measured sizes, by text, resolved font and size bits; valid for one count of registered
/// fonts.
#[derive(Default)]
struct SizeCache {
    font_count: usize,
    sizes: HashMap<(String, Option<String>, u64), PlotterSize>,
    measured: u64,
}

impl std::fmt::Debug for FontTextMeasurer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("FontTextMeasurer").field("fonts", &self.fonts.get_registered_family_names()).field("resolver", &self.resolver.is_some()).finish()
    }
}

impl FontTextMeasurer {
    /// A measurer over a registry (a shared handle: fonts registered later are found too).
    pub fn new(fonts: FontRegistry) -> FontTextMeasurer {
        FontTextMeasurer { fonts, resolver: None, sizes: Rc::default() }
    }

    /// A measurer with a font resolver of the application's own.
    pub fn with_resolver(fonts: FontRegistry, resolver: FontResolver) -> FontTextMeasurer {
        FontTextMeasurer { fonts, resolver: Some(resolver), sizes: Rc::default() }
    }

    /// How many texts this measurer (and its clones) has really shaped to measure them; a size
    /// found among the kept ones does not count (tests, and a page that wants to know).
    pub fn measurements(&self) -> u64 {
        self.sizes.borrow().measured
    }

    /// The registry.
    pub fn fonts(&self) -> &FontRegistry {
        &self.fonts
    }

    /// The registered font name a family and weight resolve to (`None`: the registry's first
    /// font).
    pub fn resolve_family(&self, family: Option<&str>, weight: f64) -> Option<String> {
        if let Some(r) = &self.resolver {
            return r(&self.fonts, family, weight);
        }
        let family = family.filter(|f| !f.is_empty());
        if weight >= 600.0 {
            // No family: the registry's FIRST family (the default font) - its bold face.
            let base = match family {
                Some(f) => Some(f.to_string()),
                None => self.fonts.get_registered_family_names().into_iter().next(),
            };
            if let Some(bold) = base.map(|f| format!("{f} Bold")) {
                if self.fonts.contains(Some(&bold)) {
                    return Some(bold);
                }
            }
        }
        family.map(|f| f.to_string())
    }

    /// The size of `text` in a family, size and weight. Fails, with the registry's message,
    /// when no font is registered or the family is not.
    pub fn measure_text(&self, text: &str, family: Option<&str>, font_size: f64, font_weight: f64) -> Result<PlotterSize, PlotterError> {
        if text.is_empty() || !crate::foundation::is_positive(font_size) {
            return Ok(PlotterSize::EMPTY);
        }
        let name = self.resolve_family(family, font_weight);
        let key = (text.to_string(), name.clone(), font_size.to_bits());
        {
            let mut cache = self.sizes.borrow_mut();
            let count = self.fonts.count();
            if cache.font_count != count {
                cache.font_count = count;
                cache.sizes.clear();
            }
            if let Some(size) = cache.sizes.get(&key) {
                return Ok(*size);
            }
        }
        let size = self.measure_uncached(text, name, font_size)?;
        let mut cache = self.sizes.borrow_mut();
        cache.measured += 1;
        if cache.sizes.len() >= SIZE_CACHE_LIMIT {
            cache.sizes.clear();
        }
        cache.sizes.insert(key, size);
        Ok(size)
    }

    /// Shapes `text` to measure it (no kept size).
    fn measure_uncached(&self, text: &str, name: Option<String>, font_size: f64) -> Result<PlotterSize, PlotterError> {
        let options = MeasureTextOptions { family_name: name.clone(), ..Default::default() };
        let mut width = 0.0f64;
        for line in text.split('\n') {
            let w = self.fonts.measure_text(line, font_size as f32, &options).map_err(|e| PlotterError::new(format!("cannot measure text: {e}")))?;
            width = width.max(w as f64);
        }
        let layout = TextLayoutEngine::layout(&self.fonts, text, font_size as f32, name.as_deref(), None).map_err(|e| PlotterError::new(format!("cannot measure text: {e}")))?;
        Ok(PlotterSize::new(width, layout.height() as f64))
    }
}
