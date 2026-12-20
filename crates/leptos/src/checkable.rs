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

const VISUALLY_HIDDEN: &str = "clip-path:inset(50%);overflow:hidden;white-space:nowrap;border:0;padding:0;width:1px;height:1px;margin:0;position:fixed;top:0;left:0";

const VISUALLY_HIDDEN_INPUT: &str = "clip-path:inset(50%);overflow:hidden;white-space:nowrap;border:0;padding:0;width:1px;height:1px;margin:-1px;position:absolute";

const BUTTON_TAG: &str = "BUTTON";
const INPUT_TAG: &str = "INPUT";
const TYPE: &str = "type";
const SUBMIT: &str = "submit";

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

pub(crate) fn name_by_label(span: NodeRef<html::Span>, input: NodeRef<html::Input>) {
    let Some(control) = span.get() else {
        return;
    };
    let Some(hidden) = input.get() else {
        return;
    };
    label_by_input_label(&control, &hidden);
}

pub(crate) fn tell_change(handler: Option<Callback<bool>>, next: bool) {
    let Some(handler) = handler else {
        return;
    };
    handler.run(next);
}

pub(crate) fn show_state(input: &HtmlInputElement, is_checked: Signal<bool>) {
    let shown = is_checked.get_untracked();
    input.set_checked(shown);
}

fn starts_on(event: &KeyboardEvent, element: &HtmlElement) -> bool {
    let Some(target) = event.target() else {
        return false;
    };
    let element_target: &EventTarget = element.as_ref();
    target == *element_target
}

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
