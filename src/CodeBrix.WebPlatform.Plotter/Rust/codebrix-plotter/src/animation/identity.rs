//! Matching the animator's per-element state to the model's series and axes by IDENTITY.
//!
//! THE RULE. The first time the animations see a series or an axis they give it an identity
//! (kept in its computed state). A transition, an axis animation and "what this axis showed" stay
//! with that element wherever it moves in its collection: removing a series leaves the others'
//! state alone, reordering series or axes starts nothing. An element without a known identity (a
//! new one) is matched BY INDEX to the state of an element that is no longer in the collection,
//! when both are of the same type - the fall-back for an application that builds its elements
//! anew at every update; anything else starts fresh (a new series comes in from its entrance
//! start, a new axis - or an axis of another type, such as a logarithmic axis put where a linear
//! one was - shows its own range at once).

use std::any::{Any, TypeId};
use std::collections::HashSet;

use super::animator::{next_element_id, AxisTrack, SeriesTrack};
use crate::PlotModel;

/// A per-element slot of the animator.
trait Slot {
    fn id(&self) -> u64;
    fn set_id(&mut self, id: u64);
    fn type_id(&self) -> TypeId;
    fn fresh(id: u64, type_id: TypeId) -> Self;
}

impl Slot for SeriesTrack {
    fn id(&self) -> u64 {
        self.id
    }
    fn set_id(&mut self, id: u64) {
        self.id = id;
    }
    fn type_id(&self) -> TypeId {
        self.type_id
    }
    fn fresh(id: u64, type_id: TypeId) -> SeriesTrack {
        SeriesTrack::new(id, type_id)
    }
}

impl Slot for AxisTrack {
    fn id(&self) -> u64 {
        self.id
    }
    fn set_id(&mut self, id: u64) {
        self.id = id;
    }
    fn type_id(&self) -> TypeId {
        self.type_id
    }
    fn fresh(id: u64, type_id: TypeId) -> AxisTrack {
        AxisTrack { id, type_id, animation: None, displayed: None }
    }
}

/// True when the slots already belong to the elements (their identities, in order): the usual
/// case, checked at every frame without making anything.
fn in_order<S: Slot>(slots: &[S], ids: impl ExactSizeIterator<Item = u64>) -> bool {
    slots.len() == ids.len() && slots.iter().zip(ids).all(|(s, id)| id != 0 && s.id() == id)
}

/// The slots for the elements `current` ((identity, type) in collection order), taken from `old`
/// by THE RULE, and the identity each element must carry from now on.
fn match_slots<S: Slot>(old: Vec<S>, current: &[(u64, TypeId)]) -> (Vec<S>, Vec<u64>) {
    // An identity seen twice (an element cloned with its computed state) counts once: the first keeps it.
    let mut seen = HashSet::with_capacity(current.len());
    let ids: Vec<u64> = current.iter().map(|&(id, _)| if id != 0 && seen.insert(id) { id } else { 0 }).collect();
    let mut old: Vec<Option<S>> = old.into_iter().map(Some).collect();
    let mut slots: Vec<Option<S>> = (0..current.len()).map(|_| None).collect();
    // By identity.
    for (i, &id) in ids.iter().enumerate() {
        if id == 0 {
            continue;
        }
        if let Some(j) = old.iter().position(|s| s.as_ref().is_some_and(|s| s.id() == id)) {
            slots[i] = old[j].take();
        }
    }
    // By index, for an element without a known identity, from an element that is gone (same type).
    for i in 0..current.len() {
        if slots[i].is_some() {
            continue;
        }
        let fits = old.get(i).and_then(|s| s.as_ref()).is_some_and(|s| s.type_id() == current[i].1 && !seen.contains(&s.id()));
        if fits {
            slots[i] = old[i].take();
        }
    }
    let mut carry = Vec::with_capacity(current.len());
    let slots = slots
        .into_iter()
        .enumerate()
        .map(|(i, slot)| {
            let mut slot = slot.unwrap_or_else(|| S::fresh(0, current[i].1));
            if slot.id() == 0 || slot.id() != ids[i] {
                // A fresh slot, or one matched by index: the element gets an identity of its own.
                let id = if ids[i] != 0 && slot.id() == 0 { ids[i] } else { next_element_id() };
                slot.set_id(id);
            }
            carry.push(slot.id());
            slot
        })
        .collect();
    (slots, carry)
}

impl PlotModel {
    /// Gives the animator one series slot per series, matched by identity (THE RULE above).
    pub(crate) fn sync_series_tracks(&mut self) {
        if in_order(&self.computed.animation.series, self.series.iter().map(|s| s.common().computed.animation_id)) {
            return;
        }
        let current: Vec<(u64, TypeId)> = self.series.iter().map(|s| (s.common().computed.animation_id, Any::type_id(s.as_any()))).collect();
        let an = &mut self.computed.animation;
        let (slots, ids) = match_slots(std::mem::take(&mut an.series), &current);
        an.series = slots;
        for (s, id) in self.series.iter_mut().zip(ids) {
            s.common_mut().computed.animation_id = id;
        }
    }

    /// Gives the animator one axis slot per axis, matched by identity and type (THE RULE above).
    pub(crate) fn sync_axis_tracks(&mut self) {
        if in_order(&self.computed.animation.axes, self.axes.iter().map(|a| a.common().computed.animation_id)) {
            return;
        }
        let current: Vec<(u64, TypeId)> = self.axes.iter().map(|a| (a.common().computed.animation_id, Any::type_id(a.as_any()))).collect();
        let an = &mut self.computed.animation;
        let (slots, ids) = match_slots(std::mem::take(&mut an.axes), &current);
        an.axes = slots;
        for (a, id) in self.axes.iter_mut().zip(ids) {
            a.common_mut().computed.animation_id = id;
        }
    }
}
