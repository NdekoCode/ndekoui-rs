//! How a field ties its parts to its control, as Base UI's
//! `LabelableProvider` does: the field's label points at the control's id,
//! and the field keeps the ids of its label, descriptions and errors.

use dioxus::prelude::*;

use crate::id::use_id;

/// What a field tells its label, its control and its messages: Base UI's
/// `LabelableContext`.
#[derive(Clone, Copy)]
pub(crate) struct Labelable {
    /// The id the label points at, which the control takes.
    control_id: Signal<String>,
    /// The id of the field's label.
    label_id: Signal<Option<String>>,
    /// The ids of the field's descriptions and shown errors.
    message_ids: Signal<Vec<String>>,
}

impl Labelable {
    /// The context a field provides to its parts: a hook.
    pub(crate) fn use_provide() -> Self {
        let made_id = use_id();
        let control_id = use_signal(move || made_id);
        let label_id = use_signal(|| None);
        let message_ids = use_signal(Vec::new);
        use_context_provider(move || Self {
            control_id,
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
}
