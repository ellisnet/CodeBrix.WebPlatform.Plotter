//! `PlotElementCommon`: the members every axis, series, annotation and legend has (C# `Element`
//! and `PlotElement`), and `Selection`.

use std::any::Any;
use std::fmt;
use std::rc::Rc;

use super::ModelDefaults;
use crate::{EdgeRenderingMode, PlotterColor, PlotterColors, SelectionMode};

/// An application's own value attached to an element (C# `object Tag`): any type, shared.
#[derive(Clone)]
pub struct ElementTag(pub Rc<dyn Any>);

impl fmt::Debug for ElementTag {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ElementTag(..)")
    }
}

/// The members every plot element has (C# `PlotElement` and `Element`): its font, text colour,
/// edge rendering, tool tip, tag and selection. Each element family's common struct holds one
/// as its `element` field and DEREFERENCES to it, so `axis.font_size = 14.0` works directly.
///
/// The text members follow the crate's string rule: an empty `String` is C#'s `null` ("not
/// set": the model's default is used).
#[derive(Clone, Debug)]
pub struct PlotElementCommon {
    /// The font family; empty for the model's default font (C# `Font`, null by default).
    pub font: String,
    /// The font size; NaN for the model's default size (C# `FontSize`, NaN by default).
    pub font_size: f64,
    /// The font weight (C# `FontWeight`, 400 by default; see [`crate::FontWeights`]).
    pub font_weight: f64,
    /// The text colour; Automatic for the model's text colour (C# `TextColor`).
    pub text_color: PlotterColor,
    /// How edges are drawn (C# `EdgeRenderingMode`, Automatic by default).
    pub edge_rendering_mode: EdgeRenderingMode,
    /// The tool tip; empty for none (C# `ToolTip`).
    pub tool_tip: String,
    /// The application's own value (C# `Tag`).
    pub tag: Option<ElementTag>,
    /// True when the element can be selected (C# `Selectable`, true by default).
    pub selectable: bool,
    /// How much of the element can be selected at once (C# `SelectionMode`; All by default).
    pub selection_mode: SelectionMode,
    /// What is selected (C# `Element`'s selection state; use the methods below).
    pub selection: Selection,
}

impl Default for PlotElementCommon {
    fn default() -> PlotElementCommon {
        PlotElementCommon {
            font: String::new(),
            font_size: f64::NAN,
            font_weight: 400.0,
            text_color: PlotterColors::AUTOMATIC,
            edge_rendering_mode: EdgeRenderingMode::Automatic,
            tool_tip: String::new(),
            tag: None,
            selectable: true,
            selection_mode: SelectionMode::All,
            selection: Selection::default(),
        }
    }
}

impl PlotElementCommon {
    /// The font drawn with: the element's, else the model's default; `None` when both are empty
    /// (the render context's default font: the first font the application registered).
    pub fn actual_font<'a>(&'a self, defaults: &ModelDefaults<'a>) -> Option<&'a str> {
        if !self.font.is_empty() {
            Some(&self.font)
        } else if !defaults.default_font.is_empty() {
            Some(defaults.default_font)
        } else {
            None
        }
    }

    /// The font size drawn with: the element's, else the model's default (C# `ActualFontSize`).
    pub fn actual_font_size(&self, defaults: &ModelDefaults<'_>) -> f64 {
        if self.font_size.is_nan() {
            defaults.default_font_size
        } else {
            self.font_size
        }
    }

    /// The text colour drawn with: the element's, else the model's (C# `ActualTextColor`).
    pub fn actual_text_color(&self, defaults: &ModelDefaults<'_>) -> PlotterColor {
        self.text_color.get_actual_color(defaults.text_color)
    }

    /// The colour to draw the element with, considering selection (C#'s selectable colour):
    /// the model's selection colour while the WHOLE element is selected ([`Self::select`]), else
    /// `color`. An invisible colour stays invisible. Observed: a selected line series draws its
    /// line and legend symbol in the selection colour, a selected text annotation its text, a
    /// selected line annotation its line; selecting single items does not recolour the whole
    /// element (use [`Self::selectable_item_color`] per item).
    pub fn selectable_color(&self, color: PlotterColor, defaults: &ModelDefaults<'_>) -> PlotterColor {
        if self.selection.is_everything_selected() && color.is_visible() {
            defaults.selection_color
        } else {
            color
        }
    }

    /// The colour to draw one item with, considering selection: the selection colour while the
    /// item (or the whole element) is selected, else `color`.
    pub fn selectable_item_color(&self, color: PlotterColor, index: usize, defaults: &ModelDefaults<'_>) -> PlotterColor {
        if self.is_item_selected(index) && color.is_visible() {
            defaults.selection_color
        } else {
            color
        }
    }

    /// Selects the whole element (C# `Select()`).
    pub fn select(&mut self) {
        self.selection = Selection::everything();
    }

    /// Clears the selection (C# `Unselect()`).
    pub fn unselect(&mut self) {
        self.selection.clear();
    }

    /// Selects one item (C# `SelectItem(index)`): with selection mode `All` the whole element is
    /// selected, with `Single` the item replaces what was selected, with `Multiple` it is added.
    pub fn select_item(&mut self, index: usize) {
        match self.selection_mode {
            SelectionMode::All => self.select(),
            SelectionMode::Single => {
                self.selection.clear();
                self.selection.select(index, None);
            }
            SelectionMode::Multiple => self.selection.select(index, None),
        }
    }

    /// Unselects one item (C# `UnselectItem(index)`).
    pub fn unselect_item(&mut self, index: usize) {
        self.selection.unselect(index, None);
    }

    /// Clears the selection (C# `ClearSelection()`).
    pub fn clear_selection(&mut self) {
        self.selection.clear();
    }

    /// True when anything of the element is selected (C# `IsSelected()`).
    pub fn is_selected(&self) -> bool {
        self.selection.is_everything_selected() || !self.selection.items.is_empty()
    }

    /// True when the item is selected, or the whole element is (C# `IsItemSelected(index)`).
    pub fn is_item_selected(&self, index: usize) -> bool {
        self.selection.is_item_selected(index, None)
    }

    /// The selected items (C# `GetSelectedItems()`).
    pub fn get_selected_items(&self) -> Vec<usize> {
        self.selection.get_selected_items()
    }
}

/// One selected item (C# `Selection.SelectionItem`): an index and an optional feature number
/// (C# uses an `Enum` feature, e.g. a box plot's median; here the element's own number for it).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct SelectionItem {
    /// The item's index.
    pub index: usize,
    /// The feature of the item, if the element distinguishes features.
    pub feature: Option<u32>,
}

/// What of an element is selected (C# `Selection`): everything, or a list of items.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Selection {
    everything: bool,
    items: Vec<SelectionItem>,
}

impl Selection {
    /// A selection of everything (C# `Selection.Everything`).
    pub fn everything() -> Selection {
        Selection { everything: true, items: Vec::new() }
    }

    /// True when everything is selected (C# `IsEverythingSelected()`).
    pub fn is_everything_selected(&self) -> bool {
        self.everything
    }

    /// The selected item indices, in selection order (C# `GetSelectedItems()`).
    pub fn get_selected_items(&self) -> Vec<usize> {
        self.items.iter().map(|i| i.index).collect()
    }

    /// The selected item indices with a feature (C# `GetSelectedItems(feature)`).
    pub fn get_selected_items_with(&self, feature: Option<u32>) -> Vec<usize> {
        self.items.iter().filter(|i| i.feature == feature).map(|i| i.index).collect()
    }

    /// True when the item (with the feature) is selected, or everything is (C#
    /// `IsItemSelected(index, feature)`).
    pub fn is_item_selected(&self, index: usize, feature: Option<u32>) -> bool {
        self.everything || self.items.contains(&SelectionItem { index, feature })
    }

    /// Selects an item (C# `Select(index, feature)`).
    pub fn select(&mut self, index: usize, feature: Option<u32>) {
        let item = SelectionItem { index, feature };
        if !self.items.contains(&item) {
            self.items.push(item);
        }
    }

    /// Unselects an item (C# `Unselect(index, feature)`).
    pub fn unselect(&mut self, index: usize, feature: Option<u32>) {
        self.items.retain(|i| *i != SelectionItem { index, feature });
    }

    /// Clears the selection (C# `Clear()`).
    pub fn clear(&mut self) {
        self.everything = false;
        self.items.clear();
    }
}
