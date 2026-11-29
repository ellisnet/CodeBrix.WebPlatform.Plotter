//! `ElementCollection<T>`: the four collections of a model (C# `ElementCollection<T>`).

use std::any::Any;
use std::fmt;
use std::ops::{Index, IndexMut};

/// Turns an element into the boxed trait object a collection holds, so that adding is one line:
/// `model.axes.push(LinearAxis::new(AxisPosition::Bottom))`. Every type implementing one of the
/// element traits gets this for free; a ready `Box<dyn Axis>` (or series, ...) works too.
pub trait IntoElement<T: ?Sized> {
    /// The element, boxed.
    fn into_element(self) -> Box<T>;
}

/// Typed access to the elements of a collection (implemented for the four element trait
/// objects).
pub trait ElementDowncast {
    /// The element as `Any`.
    fn element_as_any(&self) -> &dyn Any;
    /// The element as `Any`, mutable.
    fn element_as_any_mut(&mut self) -> &mut dyn Any;
}

/// A list of boxed elements (C# `ElementCollection<T>`): the type of `model.axes`,
/// `model.series`, `model.annotations` and `model.legends`. It has the usual list surface
/// (push, insert, remove, clear, len, indexing, iteration) and typed access by downcast
/// (`get_as::<LinearAxis>(0)`).
///
/// Elements are referred to by INDEX everywhere in the crate (hit-test results, the tracker,
/// resolved axes). The model resolves axis keys to indices in `update`; after changing a
/// collection call `update` again before rendering.
pub struct ElementCollection<T: ?Sized> {
    items: Vec<Box<T>>,
}

impl<T: ?Sized> Default for ElementCollection<T> {
    fn default() -> ElementCollection<T> {
        ElementCollection { items: Vec::new() }
    }
}

impl<T: ?Sized> fmt::Debug for ElementCollection<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "ElementCollection({} elements)", self.items.len())
    }
}

impl<T: ?Sized> ElementCollection<T> {
    /// An empty collection.
    pub fn new() -> ElementCollection<T> {
        ElementCollection::default()
    }

    /// Adds an element at the end (C# `Add`) and returns its index.
    pub fn push(&mut self, element: impl IntoElement<T>) -> usize {
        self.items.push(element.into_element());
        self.items.len() - 1
    }

    /// Inserts an element at an index (C# `Insert`); an index past the end appends.
    pub fn insert(&mut self, index: usize, element: impl IntoElement<T>) {
        let index = index.min(self.items.len());
        self.items.insert(index, element.into_element());
    }

    /// Removes and returns the element at an index (C# `RemoveAt`), or `None` past the end.
    pub fn remove(&mut self, index: usize) -> Option<Box<T>> {
        if index < self.items.len() {
            Some(self.items.remove(index))
        } else {
            None
        }
    }

    /// Removes every element (C# `Clear`).
    pub fn clear(&mut self) {
        self.items.clear();
    }

    /// The number of elements (C# `Count`).
    pub fn len(&self) -> usize {
        self.items.len()
    }

    /// True when there are no elements.
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    /// The element at an index, or `None`.
    pub fn get(&self, index: usize) -> Option<&T> {
        self.items.get(index).map(|b| &**b)
    }

    /// The element at an index, mutable, or `None`.
    pub fn get_mut(&mut self, index: usize) -> Option<&mut T> {
        self.items.get_mut(index).map(|b| &mut **b)
    }

    /// The elements in order.
    pub fn iter(&self) -> impl DoubleEndedIterator<Item = &T> + ExactSizeIterator {
        self.items.iter().map(|b| &**b)
    }

    /// The elements in order, mutable.
    pub fn iter_mut(&mut self) -> impl DoubleEndedIterator<Item = &mut T> + ExactSizeIterator {
        self.items.iter_mut().map(|b| &mut **b)
    }
}

impl<T: ?Sized + ElementDowncast> ElementCollection<T> {
    /// The element at an index as its concrete type, or `None` when it is another type or the
    /// index is past the end.
    pub fn get_as<E: 'static>(&self, index: usize) -> Option<&E> {
        self.get(index)?.element_as_any().downcast_ref::<E>()
    }

    /// The element at an index as its concrete type, mutable.
    pub fn get_as_mut<E: 'static>(&mut self, index: usize) -> Option<&mut E> {
        self.get_mut(index)?.element_as_any_mut().downcast_mut::<E>()
    }

    /// The index of the first element of a concrete type, if any.
    pub fn position_of<E: 'static>(&self) -> Option<usize> {
        self.iter().position(|e| e.element_as_any().is::<E>())
    }
}

impl<T: ?Sized> Index<usize> for ElementCollection<T> {
    type Output = T;
    /// The element at an index; panics past the end, as a `Vec` does (use `get` to avoid it).
    fn index(&self, index: usize) -> &T {
        &self.items[index]
    }
}

impl<T: ?Sized> IndexMut<usize> for ElementCollection<T> {
    fn index_mut(&mut self, index: usize) -> &mut T {
        &mut self.items[index]
    }
}
