//! How a control takes its name and its description, as Base UI's
//! `LabelableProvider` and `useAriaLabelledBy` give them.
//!
//! A field provides a `Labelable`: its label points at the control's id,
//! and it keeps the ids of the field's label, descriptions and errors.
//!
//! A control drawn as a `<span>` takes its name from the `<label>` of its
//! hidden input: a label names only the native input it wraps or points
//! at, so the part finds that label and points the span's
//! `aria-labelledby` at it, giving the label an id when it has none.

use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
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

/// What a field tells its label, its control and its messages: Base UI's
/// `LabelableContext`.
#[derive(Clone, Copy)]
pub(crate) struct Labelable {
    /// The id the label points at, which the control takes.
    control_id: RwSignal<String>,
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
        let control_id = RwSignal::new(made_id);
        Self {
            control_id,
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
}
