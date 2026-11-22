//! What the checkbox, the switch and the radio share in Leptos: a `<span>`
//! that acts as a button, beside a hidden `<input>` that holds the value
//! for a form, as Base UI 1.9.0 draws them.

use js_sys::Reflect;
use leptos::html;
use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos::wasm_bindgen::{JsCast, JsValue};
use ndekoui_core::button::KeyEvent;
use ndekoui_core::checkable::{
    CheckableControl, CheckableState, checkable_key_down, checkable_key_up,
};
use web_sys::{
    Event, EventTarget, HtmlElement, HtmlFormElement, HtmlInputElement, KeyboardEvent, MouseEvent,
};

use crate::click::{Modifiers, click_with_modifiers};
use crate::labelable::label_by_input_label;

/// Base UI's `visuallyHidden`: the input stays out of sight in a corner of
/// the viewport, so focusing it scrolls nothing.
const VISUALLY_HIDDEN: &str = "clip-path:inset(50%);overflow:hidden;white-space:nowrap;border:0;padding:0;width:1px;height:1px;margin:0;position:fixed;top:0;left:0";

/// Base UI's `visuallyHiddenInput`, for an input with a `name`, which a
/// form's validation bubble points at.
const VISUALLY_HIDDEN_INPUT: &str = "clip-path:inset(50%);overflow:hidden;white-space:nowrap;border:0;padding:0;width:1px;height:1px;margin:-1px;position:absolute";

const BUTTON_TAG: &str = "BUTTON";
const INPUT_TAG: &str = "INPUT";
const TYPE: &str = "type";
const SUBMIT: &str = "submit";

/// The style of the hidden input.
pub(crate) fn hidden_input_style(has_name: bool) -> &'static str {
    if has_name {
        return VISUALLY_HIDDEN_INPUT;
    }
    VISUALLY_HIDDEN
}

/// What the span does with a `keydown`: Space stops the page from
/// scrolling, and Enter does what the control's rule says.
pub(crate) fn key_down_on_control(
    control: CheckableControl,
    state: CheckableState,
    event: &KeyboardEvent,
    span: &HtmlElement,
    input: Option<HtmlInputElement>,
) {
    let key = event.key();
    let on_element = starts_on(event, span);
    let key_event = KeyEvent {
        key: &key,
        on_element,
        default_prevented: event.default_prevented(),
    };
    let response = checkable_key_down(control, state.disabled, key_event);
    if response.prevent_default {
        event.prevent_default();
    }
    if response.click {
        let modifiers = Modifiers::of_key(event);
        click_with_modifiers(span, modifiers);
    }
    if response.submits_form {
        submit_form_soon(input);
    }
}

/// What the span does with a `keyup`: releasing Space clicks it.
pub(crate) fn key_up_on_control(state: CheckableState, event: &KeyboardEvent, span: &HtmlElement) {
    let key = event.key();
    let on_element = starts_on(event, span);
    let key_event = KeyEvent {
        key: &key,
        on_element,
        default_prevented: event.default_prevented(),
    };
    let response = checkable_key_up(state.disabled, key_event);
    if response.prevent_default {
        event.prevent_default();
    }
    if !response.click {
        return;
    }
    let modifiers = Modifiers::of_key(event);
    click_with_modifiers(span, modifiers);
}

/// What the span does with a click: it clicks the hidden input, whose own
/// change moves the state, and cancels its own click, so a `<label>` around
/// it does not click the input a second time.
pub(crate) fn click_on_control(
    state: CheckableState,
    event: &MouseEvent,
    input: Option<&HtmlInputElement>,
) {
    event.prevent_default();
    let ignores_click = state.ignores_clicks();
    if ignores_click {
        return;
    }
    let Some(input) = input else {
        return;
    };
    let modifiers = Modifiers::of_mouse(event);
    click_with_modifiers(input, modifiers);
}

/// The state the hidden input's `change` asks for, unless a handler
/// prevented it or the control is read-only.
pub(crate) fn changed_checked(
    event: &Event,
    state: CheckableState,
    input: &HtmlInputElement,
) -> Option<bool> {
    if event.default_prevented() {
        return None;
    }
    if state.read_only {
        event.prevent_default();
        return None;
    }
    let next = input.checked();
    Some(next)
}

/// Names the control by its label once both elements are in the page.
pub(crate) fn name_by_label(span: NodeRef<html::Span>, input: NodeRef<html::Input>) {
    let Some(control) = span.get() else {
        return;
    };
    let Some(hidden) = input.get() else {
        return;
    };
    label_by_input_label(&control, &hidden);
}

/// Runs the caller's handler, if any, with the control's new state.
pub(crate) fn tell_change(handler: Option<Callback<bool>>, next: bool) {
    let Some(handler) = handler else {
        return;
    };
    handler.run(next);
}

/// Shows the control's state on the hidden input, which the browser ticked
/// or cleared on its own, as React does for a controlled input: a caller
/// that holds the state and keeps it puts the input back.
pub(crate) fn show_state(input: &HtmlInputElement, is_checked: Signal<bool>) {
    let shown = is_checked.get_untracked();
    input.set_checked(shown);
}

/// Whether the event started on the element itself. The target is compared
/// with the element, since `currentTarget` is not the element when Leptos
/// delegates events.
fn starts_on(event: &KeyboardEvent, element: &HtmlElement) -> bool {
    let Some(target) = event.target() else {
        return false;
    };
    let element_target: &EventTarget = element.as_ref();
    target == *element_target
}

/// Clicks the default button of the input's form once the key event has
/// gone through the page, as the browser does when Enter is pressed in a
/// text field.
fn submit_form_soon(input: Option<HtmlInputElement>) {
    let Some(input) = input else {
        return;
    };
    let form = input.form();
    spawn_local(async move {
        let Some(form) = form else {
            return;
        };
        let Some(submitter) = default_submitter(&form) else {
            return;
        };
        submitter.click();
    });
}

/// The first submit button among the form's controls, as Base UI's
/// `getDefaultFormSubmitter` finds it.
fn default_submitter(form: &HtmlFormElement) -> Option<HtmlElement> {
    let controls = form.elements();
    let count = controls.length();
    for index in 0..count {
        let Some(candidate) = controls.item(index) else {
            continue;
        };
        let is_submitter = is_submit_button(&candidate);
        if is_submitter {
            return candidate.dyn_into::<HtmlElement>().ok();
        }
    }
    None
}

fn is_submit_button(candidate: &web_sys::Element) -> bool {
    let tag = candidate.tag_name();
    let is_button = tag == BUTTON_TAG;
    let is_input = tag == INPUT_TAG;
    let can_submit = is_button || is_input;
    if !can_submit {
        return false;
    }
    let key = JsValue::from_str(TYPE);
    let found = Reflect::get(candidate, &key);
    let kind = found.ok().and_then(|value| value.as_string());
    kind.as_deref() == Some(SUBMIT)
}
