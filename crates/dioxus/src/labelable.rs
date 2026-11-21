//! How a control takes its name and its description inside a field, as
//! Base UI's `LabelableProvider` gives them: the field's label points at
//! the control's id, and the control lists the ids of the field's label,
//! descriptions and errors in its `aria-labelledby` and
//! `aria-describedby`. A control takes its id from `use_labelable_id`,
//! inside a field or not.

use std::sync::atomic::{AtomicU64, Ordering};

use dioxus::prelude::*;
use ndekoui_core::field::described_by;

use crate::id::use_id;

/// The number of the next control that registers its id.
static NEXT_SOURCE: AtomicU64 = AtomicU64::new(0);

/// What a field tells its label, its control and its messages: Base UI's
/// `LabelableContext`.
#[derive(Clone, Copy)]
pub(crate) struct Labelable {
    /// The id the label points at, which the control takes.
    control_id: Signal<String>,
    /// The id the field made, which the control takes unless it gives its
    /// own.
    default_id: CopyValue<String>,
    /// The ids the controls gave, in the order they registered.
    registrations: CopyValue<Vec<(u64, String)>>,
    /// The id of the field's label.
    label_id: Signal<Option<String>>,
    /// The ids of the field's descriptions and shown errors.
    message_ids: Signal<Vec<String>>,
}

impl Labelable {
    /// The context a field provides to its parts: a hook.
    pub(crate) fn use_provide() -> Self {
        let made_id = use_id();
        let starting_id = made_id.clone();
        let control_id = use_signal(move || starting_id);
        let default_id = use_hook(move || CopyValue::new(made_id));
        let registrations = use_hook(|| CopyValue::new(Vec::new()));
        let label_id = use_signal(|| None);
        let message_ids = use_signal(Vec::new);
        use_context_provider(move || Self {
            control_id,
            default_id,
            registrations,
            label_id,
            message_ids,
        })
    }

    /// The context of the field around the caller, if any: a hook.
    pub(crate) fn use_around() -> Option<Self> {
        use_hook(try_consume_context::<Self>)
    }

    /// The control's id, which the label points at.
    pub(crate) fn control_id(self) -> String {
        let id = self.control_id.read();
        id.clone()
    }

    /// The id of the field's label, once the label is in the page.
    pub(crate) fn label_id(self) -> Option<String> {
        let id = self.label_id.read();
        id.clone()
    }

    /// The control's `aria-describedby`: `own`, then the ids of the
    /// field's descriptions and shown errors.
    pub(crate) fn described_by(self, own: Option<&str>) -> Option<String> {
        let ids = self.message_ids.read();
        described_by(own, &ids)
    }

    /// Makes `id` the field's label, until `forget_label` takes it back.
    pub(crate) fn set_label(self, id: String) {
        let mut label_id = self.label_id;
        if let Ok(mut current) = label_id.try_write() {
            *current = Some(id);
        }
    }

    /// Forgets the label `id`, unless another label took its place.
    pub(crate) fn forget_label(self, id: &str) {
        let mut label_id = self.label_id;
        let Ok(current) = label_id.try_peek() else {
            return;
        };
        let is_current = current.as_deref() == Some(id);
        drop(current);
        if !is_current {
            return;
        }
        if let Ok(mut current) = label_id.try_write() {
            *current = None;
        }
    }

    /// Lists `id` among the messages that describe the control.
    pub(crate) fn add_message(self, id: String) {
        let mut message_ids = self.message_ids;
        if let Ok(mut ids) = message_ids.try_write() {
            ids.push(id);
        }
    }

    /// Takes `id` out of the messages that describe the control.
    pub(crate) fn remove_message(self, id: &str) {
        let mut message_ids = self.message_ids;
        let Ok(ids) = message_ids.try_peek() else {
            return;
        };
        let is_listed = ids.iter().any(|known| known == id);
        drop(ids);
        if !is_listed {
            return;
        }
        if let Ok(mut ids) = message_ids.try_write() {
            ids.retain(|known| known != id);
        }
    }

    /// Registers the id a control gives, or forgets it with `None`, as
    /// Base UI's `registerControlId`: the label keeps pointing at its
    /// current control while that one stays registered, else at the first
    /// registered one.
    fn register_control_id(self, source: u64, id: Option<String>) {
        let mut registrations = self.registrations;
        let Ok(mut held) = registrations.try_write() else {
            return;
        };
        registered(&mut held, source, id);
        let current_registrations = held.clone();
        drop(held);
        let mut control_id = self.control_id;
        let Ok(current) = control_id.try_peek() else {
            return;
        };
        let next = next_control_id(&current_registrations, &current);
        drop(current);
        let Some(chosen) = next else {
            return;
        };
        if let Ok(mut current) = control_id.try_write() {
            *current = chosen;
        }
    }

    /// Points the label back at the field's own id, once no control gives
    /// one.
    fn reset_control_id(self) {
        let Ok(held) = self.registrations.try_peek() else {
            return;
        };
        let has_registrations = !held.is_empty();
        drop(held);
        if has_registrations {
            return;
        }
        let Ok(made_id) = self.default_id.try_peek() else {
            return;
        };
        let chosen = made_id.clone();
        drop(made_id);
        let mut control_id = self.control_id;
        let Ok(current) = control_id.try_peek() else {
            return;
        };
        let is_current = *current == chosen;
        drop(current);
        if is_current {
            return;
        }
        if let Ok(mut current) = control_id.try_write() {
            *current = chosen;
        }
    }
}

/// Keeps the id `source` gives in its place among the registrations, adds
/// it at the end when new, or takes it out with `None`.
fn registered(registrations: &mut Vec<(u64, String)>, source: u64, id: Option<String>) {
    let place = registrations.iter().position(|(known, _)| *known == source);
    match (place, id) {
        (Some(index), Some(given)) => registrations[index].1 = given,
        (None, Some(given)) => registrations.push((source, given)),
        (Some(index), None) => {
            registrations.remove(index);
        }
        (None, None) => {}
    }
}

/// The id the label points at next: the current one while a control still
/// gives it, else the first registered, or no change when none is left.
fn next_control_id(registrations: &[(u64, String)], current: &str) -> Option<String> {
    let still_given = registrations.iter().any(|(_, id)| id == current);
    if still_given {
        return None;
    }
    let first = registrations.first();
    first.map(|(_, id)| id.clone())
}

/// The id of a control, as Base UI's `useLabelableId` gives it: outside a
/// field, `id`, else one the part makes; inside a field, the field's control
/// id, which takes `id` once the control is in the page, so the server
/// markup shows the field's own id, as React's does. It is a hook.
pub(crate) fn use_labelable_id(id: Option<String>) -> String {
    let made_id = use_id();
    let labelable = Labelable::use_around();
    let source = use_hook(|| NEXT_SOURCE.fetch_add(1, Ordering::Relaxed));
    let had_own_id = use_hook(|| CopyValue::new(false));
    let fallback_id = made_id.clone();
    // Effects run once the page has the render, and never on the server.
    let register = use_reactive((&id,), move |(id,)| {
        let Some(labelable) = labelable else {
            return;
        };
        let mut had_own_id = had_own_id;
        let has_had_own_id = *had_own_id.peek();
        let next = match id {
            Some(own) => Some(own),
            None if has_had_own_id => Some(fallback_id.clone()),
            None => None,
        };
        let Some(chosen) = next else {
            labelable.reset_control_id();
            return;
        };
        had_own_id.set(true);
        labelable.register_control_id(source, Some(chosen));
    });
    use_effect(register);
    use_drop(move || {
        if let Some(labelable) = labelable {
            labelable.register_control_id(source, None);
        }
    });
    let Some(labelable) = labelable else {
        return id.unwrap_or(made_id);
    };
    labelable.control_id()
}
