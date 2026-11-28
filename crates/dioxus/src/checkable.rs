//! What the checkbox, the switch and the radio share in Dioxus: a `<span>`
//! that acts as a button, beside a hidden `<input>` that holds the value
//! for a form, as Base UI 1.9.0 draws them. Scripts reach the page, since
//! Dioxus desktop and mobile run Rust outside the webview.

use dioxus::core::AttributeValue;
use dioxus::prelude::*;
use ndekoui_core::button::KeyEvent;
use ndekoui_core::checkable::{
    CheckableControl, CheckableState, checkable_key_down, checkable_key_up,
};

use crate::click::click_focused;

/// Base UI's `visuallyHidden`: the input stays out of sight in a corner of
/// the viewport, so focusing it scrolls nothing.
const VISUALLY_HIDDEN: &str = "clip-path:inset(50%);overflow:hidden;white-space:nowrap;border:0;padding:0;width:1px;height:1px;margin:0;position:fixed;top:0;left:0";

/// Base UI's `visuallyHiddenInput`, for an input with a `name`, which a
/// form's validation bubble points at.
const VISUALLY_HIDDEN_INPUT: &str = "clip-path:inset(50%);overflow:hidden;white-space:nowrap;border:0;padding:0;width:1px;height:1px;margin:-1px;position:absolute";

const ARIA_LABELLEDBY: &str = "aria-labelledby";
const ARIA_LABEL: &str = "aria-label";

/// Clicks the default button of the form of the input whose id arrives,
/// once the key event has gone through the page, as Base UI's
/// `getDefaultFormSubmitter` finds it.
const SUBMIT_FORM: &str = r#"
const inputId = await dioxus.recv();
await Promise.resolve();
const form = document.getElementById(inputId)?.form;
if (form) {
  for (const candidate of form.elements) {
    const canSubmit = candidate.tagName === "BUTTON" || candidate.tagName === "INPUT";
    if (canSubmit && candidate.type === "submit") {
      candidate.click();
      break;
    }
  }
}
"#;

/// Answers with the id of the label of the input whose id arrives, as Base
/// UI's `useAriaLabelledBy` finds it: the `<label>` around the input, else
/// the `<label>` right after it that points at it, else the first of its
/// labels. A label without an id takes the input's id with `-label`.
const LABEL_OF_INPUT: &str = r#"
const inputId = await dioxus.recv();
const input = document.getElementById(inputId);
if (!input) {
  return null;
}
let label = null;
const parent = input.parentElement;
const next = input.nextElementSibling;
if (parent && parent.tagName === "LABEL") {
  label = parent;
} else if (next && next.tagName === "LABEL" && next.htmlFor === inputId) {
  label = next;
} else if (input.labels && input.labels.length > 0) {
  label = input.labels[0];
}
if (!label) {
  return null;
}
if (!label.id) {
  label.id = `${inputId}-label`;
}
return label.id;
"#;

/// Gives the hidden input whose id arrives the attributes React writes on
/// it: `checked=""` when the control starts checked (React's
/// `defaultChecked`, which `form.reset()` goes back to), and `disabled=""`
/// where Dioxus writes `disabled="true"`.
const INPUT_ATTRIBUTES: &str = r#"
const [inputId, startsChecked, disabled] = await dioxus.recv();
const input = document.getElementById(inputId);
if (!input) {
  return;
}
if (startsChecked) {
  input.setAttribute("checked", "");
}
if (disabled) {
  input.setAttribute("disabled", "");
} else {
  input.removeAttribute("disabled");
}
"#;

/// The style of the hidden input.
pub(crate) fn hidden_input_style(has_name: bool) -> &'static str {
    if has_name {
        return VISUALLY_HIDDEN_INPUT;
    }
    VISUALLY_HIDDEN
}

/// What the span does with a `keydown`: Space stops the page from
/// scrolling, and Enter does what the control's rule says. The span holds
/// no focusable element, so the key starts on it.
pub(crate) fn key_down_on_control(
    control: CheckableControl,
    state: CheckableState,
    event: &KeyboardEvent,
    input_id: &str,
) {
    let key = event.key();
    let key_text = key.to_string();
    let default_enabled = event.default_action_enabled();
    let key_event = KeyEvent {
        key: &key_text,
        on_element: true,
        default_prevented: !default_enabled,
    };
    let response = checkable_key_down(control, state.disabled, key_event);
    if response.prevent_default {
        event.prevent_default();
    }
    if response.click {
        click_focused(event);
    }
    if response.submits_form {
        submit_form_soon(input_id);
    }
}

/// What the span does with a `keyup`: releasing Space clicks it.
pub(crate) fn key_up_on_control(state: CheckableState, event: &KeyboardEvent) {
    let key = event.key();
    let key_text = key.to_string();
    let default_enabled = event.default_action_enabled();
    let key_event = KeyEvent {
        key: &key_text,
        on_element: true,
        default_prevented: !default_enabled,
    };
    let response = checkable_key_up(state.disabled, key_event);
    if response.prevent_default {
        event.prevent_default();
    }
    if response.click {
        click_focused(event);
    }
}

/// The id of the `<label>` of the hidden input `input_id`, which names the
/// span through `aria-labelledby`, unless the caller's `attributes` name it
/// already: a hook.
pub(crate) fn use_labelled_by(
    input_id: String,
    attributes: &[Attribute],
) -> Signal<Option<String>> {
    let mut labelled_by = use_signal(|| None::<String>);
    let is_named = has_own_name(attributes);
    // Effects run once the page has the render, and never on the server.
    use_effect(move || {
        if is_named {
            return;
        }
        let source = input_id.clone();
        spawn(async move {
            let found = label_of_input(source).await;
            labelled_by.set(found);
        });
    });
    labelled_by
}

/// Writes the `checked` and `disabled` attributes of the hidden input
/// `input_id` as React does, once the page has it and each time
/// `disabled` changes: a hook. `checked` is read on the first render only,
/// as React's `defaultChecked`; the input's `checked` property follows the
/// state through Dioxus.
pub(crate) fn use_input_attributes(input_id: String, checked: bool, disabled: bool) {
    let starts_checked = use_hook(|| checked);
    // Effects run once the page has the render, and never on the server.
    use_effect(use_reactive(
        (&input_id, &disabled),
        move |(input_id, disabled)| {
            let script = document::eval(INPUT_ATTRIBUTES);
            let _ = script.send((input_id, starts_checked, disabled));
        },
    ));
}

/// Runs the caller's handler, if any, with the control's new state.
pub(crate) fn tell_change(handler: Option<EventHandler<bool>>, next: bool) {
    let Some(handler) = handler else {
        return;
    };
    handler.call(next);
}

/// Whether the caller names the control: an `aria-labelledby`, or an
/// `aria-label` with text, which wins over any label.
fn has_own_name(attributes: &[Attribute]) -> bool {
    attributes.iter().any(names_control)
}

fn names_control(attribute: &Attribute) -> bool {
    let is_labelled_by = attribute.name == ARIA_LABELLEDBY;
    if is_labelled_by {
        return true;
    }
    let is_label = attribute.name == ARIA_LABEL;
    if !is_label {
        return false;
    }
    let AttributeValue::Text(text) = &attribute.value else {
        return false;
    };
    !text.trim().is_empty()
}

/// The id of the label of the input `input_id`, which names the span
/// through `aria-labelledby`. A renderer without scripts gives none.
async fn label_of_input(input_id: String) -> Option<String> {
    let finding = document::eval(LABEL_OF_INPUT);
    let sent = finding.send(input_id);
    sent.ok()?;
    let found = finding.join::<Option<String>>().await;
    found.ok().flatten()
}

fn submit_form_soon(input_id: &str) {
    let script = document::eval(SUBMIT_FORM);
    let _ = script.send(input_id);
}
