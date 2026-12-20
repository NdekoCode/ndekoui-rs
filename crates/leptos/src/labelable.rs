use std::sync::atomic::{AtomicU64, Ordering};

use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use ndekoui_core::field::described_by;
use web_sys::{Element, HtmlInputElement};

use crate::id::use_id;

const LABEL_TAG: &str = "LABEL";
const FOR: &str = "for";
const ARIA_LABELLEDBY: &str = "aria-labelledby";
const ARIA_LABEL: &str = "aria-label";
const LABEL_ID_SUFFIX: &str = "-label";

pub(crate) fn label_by_input_label(control: &Element, input: &HtmlInputElement) {
    let has_name = has_own_name(control);
    if has_name {
        return;
    }
    let Some(label) = associated_label(input) else {
        return;
    };
    let label_id = id_of_label(&label, input);
    let _ = control.set_attribute(ARIA_LABELLEDBY, &label_id);
}

fn has_own_name(control: &Element) -> bool {
    let has_labelled_by = control.has_attribute(ARIA_LABELLEDBY);
    let aria_label = control.get_attribute(ARIA_LABEL);
    let label_text = aria_label.unwrap_or_default();
    let has_aria_label = !label_text.trim().is_empty();
    has_labelled_by || has_aria_label
}

fn associated_label(input: &HtmlInputElement) -> Option<Element> {
    let parent = input.parent_element();
    let wrapping = parent.filter(is_label);
    if wrapping.is_some() {
        return wrapping;
    }
    let following = following_label(input);
    if following.is_some() {
        return following;
    }
    let labels = input.labels()?;
    let first = labels.item(0)?;
    first.dyn_into::<Element>().ok()
}

fn following_label(input: &HtmlInputElement) -> Option<Element> {
    let control_id = input.id();
    if control_id.is_empty() {
        return None;
    }
    let next = input.next_element_sibling()?;
    let target = next.get_attribute(FOR);
    let points_at_input = target.as_deref() == Some(control_id.as_str());
    let is_pointing_label = is_label(&next) && points_at_input;
    is_pointing_label.then_some(next)
}

fn is_label(element: &Element) -> bool {
    element.tag_name() == LABEL_TAG
}

fn id_of_label(label: &Element, input: &HtmlInputElement) -> String {
    let current = label.id();
    if !current.is_empty() {
        return current;
    }
    let input_id = input.id();
    let made = format!("{input_id}{LABEL_ID_SUFFIX}");
    label.set_id(&made);
    made
}

static NEXT_SOURCE: AtomicU64 = AtomicU64::new(0);

#[derive(Clone, Copy)]
pub(crate) struct Labelable {
    control_id: RwSignal<String>,
    default_id: StoredValue<String>,
    registrations: StoredValue<Vec<(u64, String)>>,
    label_id: RwSignal<Option<String>>,
    message_ids: RwSignal<Vec<String>>,
}

impl Labelable {
    pub(crate) fn new() -> Self {
        let made_id = use_id();
        let control_id = RwSignal::new(made_id.clone());
        Self {
            control_id,
            default_id: StoredValue::new(made_id),
            registrations: StoredValue::new(Vec::new()),
            label_id: RwSignal::new(None),
            message_ids: RwSignal::new(Vec::new()),
        }
    }

    pub(crate) fn around() -> Option<Self> {
        use_context::<Self>()
    }

    pub(crate) fn control_id(self) -> String {
        self.control_id.get()
    }

    pub(crate) fn label_id(self) -> Option<String> {
        self.label_id.get()
    }

    pub(crate) fn described_by(self, own: Option<&str>) -> Option<String> {
        self.message_ids.with(|ids| described_by(own, ids))
    }

    pub(crate) fn set_label(self, id: String) {
        let _ = self.label_id.try_set(Some(id));
    }

    pub(crate) fn forget_label(self, id: &str) {
        let _ = self.label_id.try_update(|current| {
            let is_current = current.as_deref() == Some(id);
            if is_current {
                *current = None;
            }
        });
    }

    pub(crate) fn add_message(self, id: String) {
        let _ = self.message_ids.try_update(|ids| ids.push(id));
    }

    pub(crate) fn remove_message(self, id: &str) {
        let _ = self
            .message_ids
            .try_update(|ids| ids.retain(|known| known != id));
    }

    fn register_control_id(self, source: u64, id: Option<String>) {
        let _ = self
            .registrations
            .try_update_value(|registrations| registered(registrations, source, id));
        let Some(registrations) = self.registrations.try_get_value() else {
            return;
        };
        let Some(current) = self.control_id.try_get_untracked() else {
            return;
        };
        let next = next_control_id(&registrations, &current);
        let Some(chosen) = next else {
            return;
        };
        let _ = self.control_id.try_set(chosen);
    }

    fn reset_control_id(self) {
        let Some(registrations) = self.registrations.try_get_value() else {
            return;
        };
        let has_registrations = !registrations.is_empty();
        if has_registrations {
            return;
        }
        let Some(made_id) = self.default_id.try_get_value() else {
            return;
        };
        let _ = self.control_id.try_set(made_id);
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

pub(crate) fn use_labelable_id(id: MaybeProp<String>) -> Signal<String> {
    let made_id = use_id();
    let Some(labelable) = Labelable::around() else {
        return Signal::derive(move || {
            let given = id.get();
            given.unwrap_or_else(|| made_id.clone())
        });
    };
    let source = NEXT_SOURCE.fetch_add(1, Ordering::Relaxed);
    let had_own_id = StoredValue::new(false);
    Effect::new(move |_| {
        let given = id.get();
        let next = match given {
            Some(own) => Some(own),
            None if had_own_id.get_value() => Some(made_id.clone()),
            None => None,
        };
        let Some(chosen) = next else {
            labelable.reset_control_id();
            return;
        };
        had_own_id.set_value(true);
        labelable.register_control_id(source, Some(chosen));
    });
    on_cleanup(move || labelable.register_control_id(source, None));
    Signal::derive(move || labelable.control_id())
}
