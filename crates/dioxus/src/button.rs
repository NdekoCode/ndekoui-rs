//! The headless button: Base UI's `Button`, for Dioxus.
//!
//! ```ignore
//! use ndekoui_dioxus::button::Button as ButtonPrimitive;
//!
//! rsx! { ButtonPrimitive { onclick: move |_| save(), "Save" } }
//! ```

use dioxus::prelude::*;
use ndekoui_core::button::{
    ButtonElement, ButtonState, KeyEvent, KeyResponse, PressEvent, PressResponse,
    button_attributes, calls_key_handlers, key_down, key_up, press,
};

const TRUE: &str = "true";
const FALSE: &str = "false";
const PRESENT: &str = "";

/// Dispatches a click on the focused element, with the modifier keys of the
/// key event, as Base UI does: a click a keyboard makes has no pointer type
/// and a `detail` of 0. The four values arrive in order.
const CLICK_FOCUSED: &str = r#"
const [shiftKey, ctrlKey, altKey, metaKey] = await dioxus.recv();
const target = document.activeElement;
if (target) {
  const init = { bubbles: true, cancelable: true, composed: true, detail: 0, pointerType: "", shiftKey, ctrlKey, altKey, metaKey };
  target.dispatchEvent(new PointerEvent("click", init));
}
"#;

pub(crate) type KeyRule = fn(ButtonElement, ButtonState, KeyEvent) -> KeyResponse;

/// Base UI's `Button`: a `<button>`, or an `<a>` when `href` is given, as
/// Base UI draws `nativeButton={false} render={<a href />}`.
///
/// Dioxus passes events to a component through its props, so the part takes
/// every event the catalogue gives a button. It skips the handlers of clicks,
/// presses and keys while disabled, as Base UI does, and passes the others
/// on. Other attributes reach the element through `attributes`.
#[component]
pub fn Button(
    /// Whether the button ignores the user.
    #[props(default)]
    disabled: bool,
    /// Whether a disabled button stays in the tab order, announced as
    /// disabled.
    #[props(default)]
    focusable_when_disabled: bool,
    /// The address of a link drawn as a button.
    #[props(into)]
    href: Option<String>,
    /// `type`, in place of `button`.
    #[props(into)]
    r#type: Option<String>,
    /// `role`, in place of the one Base UI gives.
    #[props(into)]
    role: Option<String>,
    /// `tabindex`, in place of the one Base UI gives.
    tabindex: Option<i32>,
    /// The classes of the element.
    #[props(into)]
    class: Option<String>,
    /// Runs on `click`, unless the button is disabled.
    onclick: Option<EventHandler<MouseEvent>>,
    /// Runs on `mousedown`, unless the button is disabled.
    onmousedown: Option<EventHandler<MouseEvent>>,
    /// Runs on `pointerdown`, unless the button is disabled.
    onpointerdown: Option<EventHandler<PointerEvent>>,
    /// Runs on `keydown`, before the part, unless the button is disabled.
    onkeydown: Option<EventHandler<KeyboardEvent>>,
    /// Runs on `keyup`, before the part, unless the button is disabled.
    onkeyup: Option<EventHandler<KeyboardEvent>>,
    /// Runs on `pointerup`.
    onpointerup: Option<EventHandler<PointerEvent>>,
    /// Runs on `pointerleave`.
    onpointerleave: Option<EventHandler<PointerEvent>>,
    /// Runs on `pointercancel`.
    onpointercancel: Option<EventHandler<PointerEvent>>,
    /// Runs on `focus`.
    onfocus: Option<EventHandler<FocusEvent>>,
    /// Runs on `blur`.
    onblur: Option<EventHandler<FocusEvent>>,
    /// Runs on `contextmenu`.
    oncontextmenu: Option<EventHandler<MouseEvent>>,
    /// Runs once the element is on the page, with a handle to it.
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
    let aria_disabled_value = base.aria_disabled.map(bool_text);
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

/// Runs the caller's handler first, as Base UI does, so it can prevent the
/// default action, then applies the part's response.
///
/// Dioxus does not say whether a key event started on the element or inside
/// it, so the part reads it as starting on the element, and a click goes to
/// the focused element, which is the one the key event reached.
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

fn click_focused(event: &KeyboardEvent) {
    let modifiers = event.modifiers();
    let pressed = [
        modifiers.shift(),
        modifiers.ctrl(),
        modifiers.alt(),
        modifiers.meta(),
    ];
    let script = document::eval(CLICK_FOCUSED);
    let _ = script.send(pressed);
}
