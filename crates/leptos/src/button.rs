//! The headless button: Base UI's `Button`, for Leptos.
//!
//! ```ignore
//! use ndekoui_leptos::button::Button as ButtonPrimitive;
//!
//! view! { <ButtonPrimitive on_click=move |_| save()>"Save"</ButtonPrimitive> }
//! ```

use leptos::either::Either;
use leptos::ev;
use leptos::html;
use leptos::prelude::*;
use ndekoui_core::button::{
    ButtonElement, ButtonState, KeyEvent, KeyResponse, PressEvent, PressResponse,
    button_attributes, calls_key_handlers, key_down, key_up, press,
};
use web_sys::{EventTarget, HtmlElement, KeyboardEvent, PointerEvent, PointerEventInit};

const CLICK: &str = "click";
const TRUE: &str = "true";
const FALSE: &str = "false";
const PRESENT: &str = "";
const NO_POINTER: &str = "";

pub(crate) type KeyRule = fn(ButtonElement, ButtonState, KeyEvent) -> KeyResponse;

/// Base UI's `Button`: a `<button>`, or an `<a>` when `href` is given, as
/// Base UI draws `nativeButton={false} render={<a href />}`.
///
/// The caller's handlers for clicks, presses and keys go through the
/// `on_*` props, so the part skips them while disabled, as Base UI does.
/// Other events and attributes reach the element through `on:` and `attr:`.
#[component]
pub fn Button(
    /// Whether the button ignores the user.
    #[prop(into, optional)]
    disabled: Signal<bool>,
    /// Whether a disabled button stays in the tab order, announced as
    /// disabled.
    #[prop(into, optional)]
    focusable_when_disabled: Signal<bool>,
    /// The address of a link drawn as a button. The element is chosen when
    /// the button is created.
    #[prop(into, optional)]
    href: MaybeProp<String>,
    /// `type`, in place of `button`.
    #[prop(into, optional)]
    r#type: MaybeProp<String>,
    /// `role`, in place of the one Base UI gives.
    #[prop(into, optional)]
    role: MaybeProp<String>,
    /// `tabindex`, in place of the one Base UI gives.
    #[prop(into, optional)]
    tabindex: MaybeProp<i32>,
    /// The classes of the element.
    #[prop(into, optional)]
    class: MaybeProp<String>,
    /// Runs on `click`, unless the button is disabled.
    #[prop(into, optional)]
    on_click: Option<Callback<ev::MouseEvent>>,
    /// Runs on `mousedown`, unless the button is disabled.
    #[prop(into, optional)]
    on_mouse_down: Option<Callback<ev::MouseEvent>>,
    /// Runs on `pointerdown`, unless the button is disabled.
    #[prop(into, optional)]
    on_pointer_down: Option<Callback<ev::PointerEvent>>,
    /// Runs on `keydown`, before the part, unless the button is disabled.
    #[prop(into, optional)]
    on_key_down: Option<Callback<ev::KeyboardEvent>>,
    /// Runs on `keyup`, before the part, unless the button is disabled.
    #[prop(into, optional)]
    on_key_up: Option<Callback<ev::KeyboardEvent>>,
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
        let value = attributes.get().aria_disabled;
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

/// What the key handlers read besides the event.
pub(crate) struct KeyReading<'a> {
    pub(crate) element: ButtonElement,
    pub(crate) state: ButtonState,
    pub(crate) page_element: Option<&'a HtmlElement>,
}

/// Runs the caller's handler first, as Base UI does, so it can prevent the
/// default action, then applies the part's response.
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
    click_with_modifiers(page_element, event);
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

/// Whether the event started on the element itself. The target is compared
/// with the element, since `currentTarget` is not the element when Leptos
/// delegates events.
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

/// Clicks the element with the modifier keys of the key event, as Base UI
/// does: a click a keyboard makes has no pointer type and a `detail` of 0.
fn click_with_modifiers(page_element: &HtmlElement, source: &KeyboardEvent) {
    let init = PointerEventInit::new();
    init.set_bubbles(true);
    init.set_cancelable(true);
    init.set_composed(true);
    init.set_detail(0);
    init.set_pointer_type(NO_POINTER);
    init.set_shift_key(source.shift_key());
    init.set_ctrl_key(source.ctrl_key());
    init.set_alt_key(source.alt_key());
    init.set_meta_key(source.meta_key());
    let Ok(click) = PointerEvent::new_with_event_init_dict(CLICK, &init) else {
        return;
    };
    let _ = page_element.dispatch_event(&click);
}
