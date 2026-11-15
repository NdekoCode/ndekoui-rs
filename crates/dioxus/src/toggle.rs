//! The headless toggle: Base UI's `Toggle`, for Dioxus, a button that stays
//! pressed or released.
//!
//! ```ignore
//! use ndekoui_dioxus::toggle::Toggle as TogglePrimitive;
//!
//! rsx! {
//!     TogglePrimitive { default_pressed: true, aria_label: "Pin to sidebar", "Pin" }
//! }
//! ```

use dioxus::prelude::*;
use ndekoui_core::button::{
    ButtonElement, ButtonState, PressEvent, button_attributes, key_down, key_up, press,
};

use crate::button::{bool_text, forward, handle_key, handle_press, presence};

/// Whether a toggle is pressed and disabled, for the parts its children
/// draw, as Base UI hands its `render` function the toggle's state.
#[derive(Clone, Copy)]
pub struct ToggleState {
    /// Whether the toggle is pressed.
    pub pressed: Memo<bool>,
    /// Whether the toggle ignores the user.
    pub disabled: Memo<bool>,
}

/// The state of the toggle that draws the calling component, when there is
/// one.
pub fn use_toggle_state() -> Option<ToggleState> {
    try_use_context::<ToggleState>()
}

/// Base UI's `Toggle`: a `<button>` that stays pressed or released, with
/// `aria-pressed` and `data-pressed` following its state.
///
/// It holds its own state from `default_pressed`, or follows `pressed` when
/// the caller holds it. Dioxus passes events to a component through its
/// props, so the part takes the events the catalogue gives a toggle. It
/// skips the handlers of clicks, presses and keys while disabled, as Base UI
/// does; a click runs the caller's handler before the toggle changes. Other
/// attributes reach the `<button>` through `attributes`. The children can
/// read the toggle's state with `use_toggle_state`.
#[component]
pub fn Toggle(
    /// Whether the toggle is pressed, when the caller holds the state.
    pressed: Option<bool>,
    /// Whether the toggle starts pressed, when it holds its own state.
    #[props(default)]
    default_pressed: bool,
    /// Runs with the new state each time the user presses the toggle.
    on_pressed_change: Option<EventHandler<bool>>,
    /// Whether the toggle ignores the user.
    #[props(default)]
    disabled: bool,
    /// The classes of the `<button>`.
    #[props(into)]
    class: Option<String>,
    /// Runs on `click`, before the toggle changes, unless it is disabled.
    onclick: Option<EventHandler<MouseEvent>>,
    /// Runs on `mousedown`, unless the toggle is disabled.
    onmousedown: Option<EventHandler<MouseEvent>>,
    /// Runs on `pointerdown`, unless the toggle is disabled.
    onpointerdown: Option<EventHandler<PointerEvent>>,
    /// Runs on `keydown`, before the part, unless the toggle is disabled.
    onkeydown: Option<EventHandler<KeyboardEvent>>,
    /// Runs on `keyup`, before the part, unless the toggle is disabled.
    onkeyup: Option<EventHandler<KeyboardEvent>>,
    /// Runs on `focus`.
    onfocus: Option<EventHandler<FocusEvent>>,
    /// Runs on `blur`.
    onblur: Option<EventHandler<FocusEvent>>,
    /// Runs once the element is on the page, with a handle to it.
    onmounted: Option<EventHandler<MountedEvent>>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let mut own_pressed = use_signal(|| default_pressed);
    let is_pressed = use_memo(use_reactive((&pressed,), move |(held,)| {
        let own = own_pressed();
        held.unwrap_or(own)
    }));
    let is_disabled = use_memo(use_reactive((&disabled,), move |(disabled,)| disabled));
    use_context_provider(|| ToggleState {
        pressed: is_pressed,
        disabled: is_disabled,
    });

    let state = ButtonState {
        disabled,
        focusable_when_disabled: false,
    };
    let base = button_attributes(ButtonElement::Native, state);
    let aria_disabled_value = base.aria_disabled.map(bool_text);
    let data_disabled_value = presence(base.data_disabled);
    let current = is_pressed();
    let aria_pressed_value = bool_text(current);
    let data_pressed_value = presence(current);

    let click = move |event: MouseEvent| {
        let response = press(state, PressEvent::Click);
        if !response.calls_handler {
            handle_press(response, event, None);
            return;
        }
        forward(event, onclick);
        let next = !is_pressed();
        if let Some(handler) = on_pressed_change {
            handler.call(next);
        }
        own_pressed.set(next);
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
        handle_key(ButtonElement::Native, state, event, onkeydown, key_down);
    };
    let key_up_handler = move |event: KeyboardEvent| {
        handle_key(ButtonElement::Native, state, event, onkeyup, key_up);
    };

    rsx! {
        button {
            r#type: base.button_type,
            tabindex: base.tab_index,
            disabled: base.disabled,
            "aria-disabled": aria_disabled_value,
            "data-disabled": data_disabled_value,
            "aria-pressed": aria_pressed_value,
            "data-pressed": data_pressed_value,
            class,
            onclick: click,
            onmousedown: mouse_down,
            onpointerdown: pointer_down,
            onkeydown: key_down_handler,
            onkeyup: key_up_handler,
            onfocus: move |event| forward(event, onfocus),
            onblur: move |event| forward(event, onblur),
            onmounted: move |event| forward(event, onmounted),
            ..attributes,
            {children}
        }
    }
}
