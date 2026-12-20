use leptos::either::Either;
use leptos::ev;
use leptos::html;
use leptos::prelude::*;
use ndekoui_core::button::{
    ButtonElement, ButtonState, KeyEvent, KeyResponse, PressEvent, PressResponse,
    button_attributes, calls_key_handlers, key_down, key_up, press,
};
use web_sys::{EventTarget, HtmlElement, KeyboardEvent};

use crate::click::{Modifiers, click_with_modifiers};

const TRUE: &str = "true";
const FALSE: &str = "false";
const PRESENT: &str = "";

pub(crate) type KeyRule = fn(ButtonElement, ButtonState, KeyEvent) -> KeyResponse;

#[component]
pub fn Button(
    #[prop(into, optional)] disabled: Signal<bool>,
    #[prop(into, optional)] focusable_when_disabled: Signal<bool>,
    #[prop(into, optional)] href: MaybeProp<String>,
    #[prop(into, optional)] r#type: MaybeProp<String>,
    #[prop(into, optional)] role: MaybeProp<String>,
    #[prop(into, optional)] tabindex: MaybeProp<i32>,
    #[prop(into, optional)] aria_disabled: MaybeProp<bool>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] on_click: Option<Callback<ev::MouseEvent>>,
    #[prop(into, optional)] on_mouse_down: Option<Callback<ev::MouseEvent>>,
    #[prop(into, optional)] on_pointer_down: Option<Callback<ev::PointerEvent>>,
    #[prop(into, optional)] on_key_down: Option<Callback<ev::KeyboardEvent>>,
    #[prop(into, optional)] on_key_up: Option<Callback<ev::KeyboardEvent>>,
    children: Children,
) -> impl IntoView {
    let initial_href = href.get_untracked();
    let has_href = initial_href.is_some();
    let element = element_for(has_href);
    let state = Signal::derive(move || ButtonState {
        disabled: disabled.get(),
        focusable_when_disabled: focusable_when_disabled.get(),
    });
    let attributes = Memo::new(move |_| {
        let current = state.get();
        button_attributes(element, current)
    });
    let button_node = NodeRef::<html::Button>::new();
    let link_node = NodeRef::<html::A>::new();

    let type_value = move || {
        let base = attributes.get().button_type;
        caller_or(r#type.get(), base)
    };
    let role_value = move || {
        let base = attributes.get().role;
        caller_or(role.get(), base)
    };
    let tab_index_value = move || {
        let base = attributes.get().tab_index;
        let caller = tabindex.get();
        caller.unwrap_or(base)
    };
    let disabled_value = move || attributes.get().disabled;
    let aria_disabled_value = move || {
        let base = attributes.get().aria_disabled;
        let caller = aria_disabled.get();
        let value = caller.or(base);
        value.map(bool_text)
    };
    let data_disabled_value = move || {
        let is_disabled = attributes.get().data_disabled;
        presence(is_disabled)
    };
    let class_value = move || class.get();
    let href_value = move || href.get();

    let click = move |event: ev::MouseEvent| {
        let current = state.get_untracked();
        let response = press(current, PressEvent::Click);
        handle_press(response, event, on_click);
    };
    let mouse_down = move |event: ev::MouseEvent| {
        let current = state.get_untracked();
        let response = press(current, PressEvent::MouseDown);
        handle_press(response, event, on_mouse_down);
    };
    let pointer_down = move |event: ev::PointerEvent| {
        let current = state.get_untracked();
        let response = press(current, PressEvent::PointerDown);
        handle_press(response, event, on_pointer_down);
    };
    let key_down_handler = move |event: ev::KeyboardEvent| {
        let page_element = page_element(button_node, link_node);
        let reading = KeyReading {
            element,
            state: state.get_untracked(),
            page_element: page_element.as_ref(),
        };
        handle_key(reading, &event, on_key_down, key_down);
    };
    let key_up_handler = move |event: ev::KeyboardEvent| {
        let page_element = page_element(button_node, link_node);
        let reading = KeyReading {
            element,
            state: state.get_untracked(),
            page_element: page_element.as_ref(),
        };
        handle_key(reading, &event, on_key_up, key_up);
    };

    if element == ButtonElement::Link {
        return Either::Right(view! {
            <a
                node_ref=link_node
                href=href_value
                type=type_value
                role=role_value
                tabindex=tab_index_value
                aria-disabled=aria_disabled_value
                data-disabled=data_disabled_value
                class=class_value
                on:click=click
                on:mousedown=mouse_down
                on:pointerdown=pointer_down
                on:keydown=key_down_handler
                on:keyup=key_up_handler
            >
                {children()}
            </a>
        });
    }

    Either::Left(view! {
        <button
            node_ref=button_node
            type=type_value
            disabled=disabled_value
            role=role_value
            tabindex=tab_index_value
            aria-disabled=aria_disabled_value
            data-disabled=data_disabled_value
            class=class_value
            on:click=click
            on:mousedown=mouse_down
            on:pointerdown=pointer_down
            on:keydown=key_down_handler
            on:keyup=key_up_handler
        >
            {children()}
        </button>
    })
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

fn page_element(button: NodeRef<html::Button>, link: NodeRef<html::A>) -> Option<HtmlElement> {
    if let Some(anchor) = link.get_untracked() {
        return Some(anchor.into());
    }
    let native = button.get_untracked()?;
    Some(native.into())
}

pub(crate) fn handle_press<E>(response: PressResponse, event: E, handler: Option<Callback<E>>)
where
    E: AsRef<web_sys::Event> + 'static,
{
    if response.prevent_default {
        event.as_ref().prevent_default();
    }
    if !response.calls_handler {
        return;
    }
    let Some(handler) = handler else {
        return;
    };
    handler.run(event);
}

pub(crate) struct KeyReading<'a> {
    pub(crate) element: ButtonElement,
    pub(crate) state: ButtonState,
    pub(crate) page_element: Option<&'a HtmlElement>,
}

pub(crate) fn handle_key(
    reading: KeyReading,
    event: &KeyboardEvent,
    handler: Option<Callback<ev::KeyboardEvent>>,
    rule: KeyRule,
) {
    run_key_handler(reading.state, event, handler);
    let key = event.key();
    let on_element = starts_on(event, reading.page_element);
    let key_event = KeyEvent {
        key: &key,
        on_element,
        default_prevented: event.default_prevented(),
    };
    let response = rule(reading.element, reading.state, key_event);
    if response.prevent_default {
        event.prevent_default();
    }
    if !response.click {
        return;
    }
    let Some(page_element) = reading.page_element else {
        return;
    };
    let modifiers = Modifiers::of_key(event);
    click_with_modifiers(page_element, modifiers);
}

fn run_key_handler(
    state: ButtonState,
    event: &KeyboardEvent,
    handler: Option<Callback<ev::KeyboardEvent>>,
) {
    if !calls_key_handlers(state) {
        return;
    }
    let Some(handler) = handler else {
        return;
    };
    handler.run(event.clone());
}

fn starts_on(event: &KeyboardEvent, page_element: Option<&HtmlElement>) -> bool {
    let Some(page_element) = page_element else {
        return false;
    };
    let Some(target) = event.target() else {
        return false;
    };
    let element_target: &EventTarget = page_element.as_ref();
    target == *element_target
}
