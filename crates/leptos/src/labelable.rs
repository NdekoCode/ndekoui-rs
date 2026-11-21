//! How a control takes its name and its description, as Base UI's
//! `LabelableProvider` and `useAriaLabelledBy` give them.
//!
//! A field provides a `Labelable`: its label points at the control's id,
//! and the control lists the ids of the field's label, descriptions and
//! errors in its `aria-labelledby` and `aria-describedby`. A control takes
//! its id from `use_labelable_id`, inside a field or not.
//!
//! A control drawn as a `<span>` takes its name from the `<label>` of its
//! hidden input: a label names only the native input it wraps or points
//! at, so the part finds that label and points the span's
//! `aria-labelledby` at it, giving the label an id when it has none.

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

/// Points `control`'s `aria-labelledby` at the label of its hidden `input`,
/// unless the control already has a name of its own. Run it once both are
/// in the page: the server markup has no such attribute, as React's has
/// none.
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

/// Whether the control is named by its caller: an `aria-labelledby`, or an
/// `aria-label` with text, which wins over any label.
fn has_own_name(control: &Element) -> bool {
    let has_labelled_by = control.has_attribute(ARIA_LABELLEDBY);
    let aria_label = control.get_attribute(ARIA_LABEL);
    let label_text = aria_label.unwrap_or_default();
    let has_aria_label = !label_text.trim().is_empty();
    has_labelled_by || has_aria_label
}

/// The label of the input: the `<label>` around it, else the `<label>`
/// right after it that points at it, else the first of its labels.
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

/// The label's id, which it takes from the input's when it has none.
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

/// The number of the next control that registers its id.
static NEXT_SOURCE: AtomicU64 = AtomicU64::new(0);

/// What a field tells its label, its control and its messages: Base UI's
/// `LabelableContext`.
#[derive(Clone, Copy)]
pub(crate) struct Labelable {
    /// The id the label points at, which the control takes.
    control_id: RwSignal<String>,
    /// The id the field made, which the control takes unless it gives its
    /// own.
    default_id: StoredValue<String>,
    /// The ids the controls gave, in the order they registered.
    registrations: StoredValue<Vec<(u64, String)>>,
    /// The id of the field's label.
    label_id: RwSignal<Option<String>>,
    /// The ids of the field's descriptions and shown errors.
    message_ids: RwSignal<Vec<String>>,
}

impl Labelable {
    /// The context a field gives its parts through a `Provider`. Call it
    /// once in the field's body.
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

    /// The context of the field around the caller, if any.
    pub(crate) fn around() -> Option<Self> {
        use_context::<Self>()
    }

    /// The control's id, which the label points at.
    pub(crate) fn control_id(self) -> String {
        self.control_id.get()
    }

    /// The id of the field's label, once the label is in the page.
    pub(crate) fn label_id(self) -> Option<String> {
        self.label_id.get()
    }

    /// The control's `aria-describedby`: `own`, then the ids of the
    /// field's descriptions and shown errors.
    pub(crate) fn described_by(self, own: Option<&str>) -> Option<String> {
        self.message_ids.with(|ids| described_by(own, ids))
    }

    /// Makes `id` the field's label, until `forget_label` takes it back.
    pub(crate) fn set_label(self, id: String) {
        let _ = self.label_id.try_set(Some(id));
    }

    /// Forgets the label `id`, unless another label took its place.
    pub(crate) fn forget_label(self, id: &str) {
        let _ = self.label_id.try_update(|current| {
            let is_current = current.as_deref() == Some(id);
            if is_current {
                *current = None;
            }
        });
    }

    /// Lists `id` among the messages that describe the control.
    pub(crate) fn add_message(self, id: String) {
        let _ = self.message_ids.try_update(|ids| ids.push(id));
    }

    /// Takes `id` out of the messages that describe the control.
    pub(crate) fn remove_message(self, id: &str) {
        let _ = self
            .message_ids
            .try_update(|ids| ids.retain(|known| known != id));
    }

    /// Registers the id a control gives, or forgets it with `None`, as
    /// Base UI's `registerControlId`: the label keeps pointing at its
    /// current control while that one stays registered, else at the first
    /// registered one.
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

    /// Points the label back at the field's own id, once no control gives
    /// one.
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
/// markup shows the field's own id, as React's does. Call it once in the
/// control's body.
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
    // Effects run after mount, and never on the server.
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
