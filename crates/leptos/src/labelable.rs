//! How a control drawn as a `<span>` takes its name from a `<label>`, as
//! Base UI's `useAriaLabelledBy` gives it. A label names only the native
//! input it wraps or points at, so the part finds that label from its
//! hidden input and points the span's `aria-labelledby` at it, giving the
//! label an id when it has none.

use leptos::wasm_bindgen::JsCast;
use web_sys::{Element, HtmlInputElement};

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
