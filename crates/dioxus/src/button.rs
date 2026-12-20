use dioxus::core::AttributeValue;
use dioxus::prelude::*;
use ndekoui_core::button::{
    ButtonElement, ButtonState, KeyEvent, KeyResponse, PressEvent, PressResponse,
    button_attributes, calls_key_handlers, key_down, key_up, press,
};

use crate::click::click_focused;

const TRUE: &str = "true";
const FALSE: &str = "false";
const PRESENT: &str = "";

pub(crate) type KeyRule = fn(ButtonElement, ButtonState, KeyEvent) -> KeyResponse;

fn sets_aria_disabled(attributes: &[Attribute]) -> bool {
    attributes.iter().any(gives_aria_disabled)
}

fn gives_aria_disabled(attribute: &Attribute) -> bool {
    let is_aria_disabled = attribute.name == "aria-disabled";
    let has_value = !matches!(attribute.value, AttributeValue::None);
    is_aria_disabled && has_value
}

#[component]
pub fn Button(
    #[props(default)] disabled: bool,
    #[props(default)] focusable_when_disabled: bool,
    #[props(into)] href: Option<String>,
    #[props(into)] r#type: Option<String>,
    #[props(into)] role: Option<String>,
    tabindex: Option<i32>,
    #[props(into)] class: Option<String>,
    onclick: Option<EventHandler<MouseEvent>>,
    onmousedown: Option<EventHandler<MouseEvent>>,
    onpointerdown: Option<EventHandler<PointerEvent>>,
    onkeydown: Option<EventHandler<KeyboardEvent>>,
    onkeyup: Option<EventHandler<KeyboardEvent>>,
    onpointerup: Option<EventHandler<PointerEvent>>,
    onpointerleave: Option<EventHandler<PointerEvent>>,
    onpointercancel: Option<EventHandler<PointerEvent>>,
    onfocus: Option<EventHandler<FocusEvent>>,
    onblur: Option<EventHandler<FocusEvent>>,
    oncontextmenu: Option<EventHandler<MouseEvent>>,
    onmounted: Option<EventHandler<MountedEvent>>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let has_href = href.is_some();
    let element = element_for(has_href);
    let state = ButtonState {
        disabled,
        focusable_when_disabled,
    };
    let base = button_attributes(element, state);
    let type_value = caller_or(r#type, base.button_type);
    let role_value = caller_or(role, base.role);
    let tab_index_value = tabindex.unwrap_or(base.tab_index);
    let caller_sets_aria_disabled = sets_aria_disabled(&attributes);
    let mut aria_disabled_value = base.aria_disabled.map(bool_text);
    if caller_sets_aria_disabled {
        aria_disabled_value = None;
    }
    let data_disabled_value = presence(base.data_disabled);

    let click = move |event: MouseEvent| {
        let response = press(state, PressEvent::Click);
        handle_press(response, event, onclick);
    };
    let mouse_down = move |event: MouseEvent| {
        let response = press(state, PressEvent::MouseDown);
        handle_press(response, event, onmousedown);
    };
    let pointer_down = move |event: PointerEvent| {
        let response = press(state, PressEvent::PointerDown);
        handle_press(response, event, onpointerdown);
    };
    let key_down_handler = move |event: KeyboardEvent| {
        handle_key(element, state, event, onkeydown, key_down);
    };
    let key_up_handler = move |event: KeyboardEvent| {
        handle_key(element, state, event, onkeyup, key_up);
    };

    if element == ButtonElement::Link {
        return rsx! {
            a {
                href,
                r#type: type_value,
                role: role_value,
                tabindex: tab_index_value,
                "aria-disabled": aria_disabled_value,
                "data-disabled": data_disabled_value,
                class,
                onclick: click,
                onmousedown: mouse_down,
                onpointerdown: pointer_down,
                onkeydown: key_down_handler,
                onkeyup: key_up_handler,
                onpointerup: move |event| forward(event, onpointerup),
                onpointerleave: move |event| forward(event, onpointerleave),
                onpointercancel: move |event| forward(event, onpointercancel),
                onfocus: move |event| forward(event, onfocus),
                onblur: move |event| forward(event, onblur),
                oncontextmenu: move |event| forward(event, oncontextmenu),
                onmounted: move |event| forward(event, onmounted),
                ..attributes,
                {children}
            }
        };
    }

    rsx! {
        button {
            r#type: type_value,
            disabled: base.disabled,
            role: role_value,
            tabindex: tab_index_value,
            "aria-disabled": aria_disabled_value,
            "data-disabled": data_disabled_value,
            class,
            onclick: click,
            onmousedown: mouse_down,
            onpointerdown: pointer_down,
            onkeydown: key_down_handler,
            onkeyup: key_up_handler,
            onpointerup: move |event| forward(event, onpointerup),
            onpointerleave: move |event| forward(event, onpointerleave),
            onpointercancel: move |event| forward(event, onpointercancel),
            onfocus: move |event| forward(event, onfocus),
            onblur: move |event| forward(event, onblur),
            oncontextmenu: move |event| forward(event, oncontextmenu),
            onmounted: move |event| forward(event, onmounted),
            ..attributes,
            {children}
        }
    }
}

fn element_for(has_href: bool) -> ButtonElement {
    if has_href {
        return ButtonElement::Link;
    }
    ButtonElement::Native
}

fn caller_or(caller: Option<String>, base: Option<&'static str>) -> Option<String> {
    if caller.is_some() {
        return caller;
    }
    base.map(String::from)
}

pub(crate) fn bool_text(value: bool) -> &'static str {
    if value {
        return TRUE;
    }
    FALSE
}

pub(crate) fn presence(is_present: bool) -> Option<&'static str> {
    if is_present {
        return Some(PRESENT);
    }
    None
}

pub(crate) fn forward<T: 'static>(event: Event<T>, handler: Option<EventHandler<Event<T>>>) {
    let Some(handler) = handler else {
        return;
    };
    handler.call(event);
}

pub(crate) fn handle_press<T: 'static>(
    response: PressResponse,
    event: Event<T>,
    handler: Option<EventHandler<Event<T>>>,
) {
    if response.prevent_default {
        event.prevent_default();
    }
    if !response.calls_handler {
        return;
    }
    forward(event, handler);
}

pub(crate) fn handle_key(
    element: ButtonElement,
    state: ButtonState,
    event: KeyboardEvent,
    handler: Option<EventHandler<KeyboardEvent>>,
    rule: KeyRule,
) {
    run_key_handler(state, &event, handler);
    let key = event.key();
    let key_text = key.to_string();
    let default_enabled = event.default_action_enabled();
    let key_event = KeyEvent {
        key: &key_text,
        on_element: true,
        default_prevented: !default_enabled,
    };
    let response = rule(element, state, key_event);
    if response.prevent_default {
        event.prevent_default();
    }
    if !response.click {
        return;
    }
    click_focused(&event);
}

fn run_key_handler(
    state: ButtonState,
    event: &KeyboardEvent,
    handler: Option<EventHandler<KeyboardEvent>>,
) {
    if !calls_key_handlers(state) {
        return;
    }
    forward(event.clone(), handler);
}
