use std::sync::atomic::{AtomicU64, Ordering};

use dioxus::prelude::*;
use ndekoui_core::field::described_by;

use crate::id::use_id;

static NEXT_SOURCE: AtomicU64 = AtomicU64::new(0);

#[derive(Clone, Copy)]
pub(crate) struct Labelable {
    control_id: Signal<String>,
    default_id: CopyValue<String>,
    registrations: CopyValue<Vec<(u64, String)>>,
    label_id: Signal<Option<String>>,
    message_ids: Signal<Vec<String>>,
}

impl Labelable {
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

    pub(crate) fn use_around() -> Option<Self> {
        use_hook(try_consume_context::<Self>)
    }

    pub(crate) fn control_id(self) -> String {
        let id = self.control_id.read();
        id.clone()
    }

    pub(crate) fn label_id(self) -> Option<String> {
        let id = self.label_id.read();
        id.clone()
    }

    pub(crate) fn described_by(self, own: Option<&str>) -> Option<String> {
        let ids = self.message_ids.read();
        described_by(own, &ids)
    }

    pub(crate) fn set_label(self, id: String) {
        let mut label_id = self.label_id;
        if let Ok(mut current) = label_id.try_write() {
            *current = Some(id);
        }
    }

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

    pub(crate) fn add_message(self, id: String) {
        let mut message_ids = self.message_ids;
        if let Ok(mut ids) = message_ids.try_write() {
            ids.push(id);
        }
    }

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

fn next_control_id(registrations: &[(u64, String)], current: &str) -> Option<String> {
    let still_given = registrations.iter().any(|(_, id)| id == current);
    if still_given {
        return None;
    }
    let first = registrations.first();
    first.map(|(_, id)| id.clone())
}

pub(crate) fn use_labelable_id(id: Option<String>) -> String {
    let made_id = use_id();
    let labelable = Labelable::use_around();
    let source = use_hook(|| NEXT_SOURCE.fetch_add(1, Ordering::Relaxed));
    let had_own_id = use_hook(|| CopyValue::new(false));
    let fallback_id = made_id.clone();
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
