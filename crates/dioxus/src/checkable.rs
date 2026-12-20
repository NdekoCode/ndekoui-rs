use dioxus::core::AttributeValue;
use dioxus::prelude::*;
use ndekoui_core::button::KeyEvent;
use ndekoui_core::checkable::{
    CheckableControl, CheckableState, checkable_key_down, checkable_key_up,
};

use crate::click::click_focused;

const VISUALLY_HIDDEN: &str = "clip-path:inset(50%);overflow:hidden;white-space:nowrap;border:0;padding:0;width:1px;height:1px;margin:0;position:fixed;top:0;left:0";

const VISUALLY_HIDDEN_INPUT: &str = "clip-path:inset(50%);overflow:hidden;white-space:nowrap;border:0;padding:0;width:1px;height:1px;margin:-1px;position:absolute";

const ARIA_LABELLEDBY: &str = "aria-labelledby";
const ARIA_LABEL: &str = "aria-label";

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

pub(crate) fn hidden_input_style(has_name: bool) -> &'static str {
    if has_name {
        return VISUALLY_HIDDEN_INPUT;
    }
    VISUALLY_HIDDEN
}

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

pub(crate) fn use_labelled_by(
    input_id: String,
    attributes: &[Attribute],
) -> Signal<Option<String>> {
    let mut labelled_by = use_signal(|| None::<String>);
    let is_named = has_own_name(attributes);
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

pub(crate) fn use_input_attributes(input_id: String, checked: bool, disabled: bool) {
    let starts_checked = use_hook(|| checked);
    use_effect(use_reactive(
        (&input_id, &disabled),
        move |(input_id, disabled)| {
            let script = document::eval(INPUT_ATTRIBUTES);
            let _ = script.send((input_id, starts_checked, disabled));
        },
    ));
}

pub(crate) fn tell_change(handler: Option<EventHandler<bool>>, next: bool) {
    let Some(handler) = handler else {
        return;
    };
    handler.call(next);
}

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
