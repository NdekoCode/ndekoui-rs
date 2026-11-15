//! The headless toggle: Base UI's `Toggle`, for Leptos, a button that stays
//! pressed or released.
//!
//! ```ignore
//! use ndekoui_leptos::toggle::Toggle as TogglePrimitive;
//!
//! view! {
//!     <TogglePrimitive default_pressed=true attr:aria-label="Pin to sidebar">
//!         "Pin"
//!     </TogglePrimitive>
//! }
//! ```

use leptos::ev;
use leptos::html;
use leptos::prelude::*;
use ndekoui_core::button::{
    ButtonElement, ButtonState, PressEvent, button_attributes, key_down, key_up, press,
};
use web_sys::HtmlElement;

use crate::button::{KeyReading, bool_text, handle_key, handle_press, presence};

/// Whether a toggle is pressed and disabled, for the parts its children
/// draw, as Base UI hands its `render` function the toggle's state.
#[derive(Clone, Copy)]
pub struct ToggleState {
    /// Whether the toggle is pressed.
    pub pressed: Signal<bool>,
    /// Whether the toggle ignores the user.
    pub disabled: Signal<bool>,
}

/// The state of the toggle that draws the calling component, when there is
/// one.
pub fn use_toggle_state() -> Option<ToggleState> {
    use_context::<ToggleState>()
}

/// Base UI's `Toggle`: a `<button>` that stays pressed or released, with
/// `aria-pressed` and `data-pressed` following its state.
///
/// It holds its own state from `default_pressed`, or follows `pressed` when
/// the caller holds it. The caller's handlers for clicks, presses and keys
/// go through the `on_*` props, so the part skips them while disabled, as
/// Base UI does; a click runs the caller's handler before the toggle
/// changes. Other events and attributes reach the `<button>` through `on:`
/// and `attr:`. The children can read the toggle's state with
/// `use_toggle_state`.
#[component]
pub fn Toggle(
    /// Whether the toggle is pressed, when the caller holds the state.
    #[prop(into, optional)]
    pressed: MaybeProp<bool>,
    /// Whether the toggle starts pressed, when it holds its own state.
    #[prop(optional)]
    default_pressed: bool,
    /// Runs with the new state each time the user presses the toggle.
    #[prop(into, optional)]
    on_pressed_change: Option<Callback<bool>>,
    /// Whether the toggle ignores the user.
    #[prop(into, optional)]
    disabled: Signal<bool>,
    /// The classes of the `<button>`.
    #[prop(into, optional)]
    class: MaybeProp<String>,
    /// Runs on `click`, before the toggle changes, unless it is disabled.
    #[prop(into, optional)]
    on_click: Option<Callback<ev::MouseEvent>>,
    /// Runs on `mousedown`, unless the toggle is disabled.
    #[prop(into, optional)]
    on_mouse_down: Option<Callback<ev::MouseEvent>>,
    /// Runs on `pointerdown`, unless the toggle is disabled.
    #[prop(into, optional)]
    on_pointer_down: Option<Callback<ev::PointerEvent>>,
    /// Runs on `keydown`, before the part, unless the toggle is disabled.
    #[prop(into, optional)]
    on_key_down: Option<Callback<ev::KeyboardEvent>>,
    /// Runs on `keyup`, before the part, unless the toggle is disabled.
    #[prop(into, optional)]
    on_key_up: Option<Callback<ev::KeyboardEvent>>,
    children: Children,
) -> impl IntoView {
    let own_pressed = RwSignal::new(default_pressed);
    let is_pressed = Signal::derive(move || {
        let held = pressed.get();
        held.unwrap_or_else(|| own_pressed.get())
    });
    let state = Signal::derive(move || ButtonState {
        disabled: disabled.get(),
        focusable_when_disabled: false,
    });
    let attributes = Memo::new(move |_| {
        let current = state.get();
        button_attributes(ButtonElement::Native, current)
    });
    let button_node = NodeRef::<html::Button>::new();

    let type_value = move || attributes.get().button_type;
    let tab_index_value = move || attributes.get().tab_index;
    let disabled_value = move || attributes.get().disabled;
    let aria_disabled_value = move || {
        let value = attributes.get().aria_disabled;
        value.map(bool_text)
    };
    let data_disabled_value = move || {
        let is_disabled = attributes.get().data_disabled;
        presence(is_disabled)
    };
    let aria_pressed_value = move || {
        let current = is_pressed.get();
        bool_text(current)
    };
    let data_pressed_value = move || {
        let current = is_pressed.get();
        presence(current)
    };
    let class_value = move || class.get();

    let toggle = move || {
        let current = is_pressed.get_untracked();
        let next = !current;
        if let Some(callback) = on_pressed_change {
            callback.run(next);
        }
        own_pressed.set(next);
    };
    let caller_click = on_click;
    let click_handler = Callback::new(move |event: ev::MouseEvent| {
        if let Some(handler) = caller_click {
            handler.run(event);
        }
        toggle();
    });
    let click = move |event: ev::MouseEvent| {
        let current = state.get_untracked();
        let response = press(current, PressEvent::Click);
        handle_press(response, event, Some(click_handler));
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
        let element = page_element(button_node);
        let reading = KeyReading {
            element: ButtonElement::Native,
            state: state.get_untracked(),
            page_element: element.as_ref(),
        };
        handle_key(reading, &event, on_key_down, key_down);
    };
    let key_up_handler = move |event: ev::KeyboardEvent| {
        let element = page_element(button_node);
        let reading = KeyReading {
            element: ButtonElement::Native,
            state: state.get_untracked(),
            page_element: element.as_ref(),
        };
        handle_key(reading, &event, on_key_up, key_up);
    };

    provide_context(ToggleState {
        pressed: is_pressed,
        disabled,
    });

    view! {
        <button
            node_ref=button_node
            type=type_value
            tabindex=tab_index_value
            disabled=disabled_value
            aria-disabled=aria_disabled_value
            data-disabled=data_disabled_value
            aria-pressed=aria_pressed_value
            data-pressed=data_pressed_value
            class=class_value
            on:click=click
            on:mousedown=mouse_down
            on:pointerdown=pointer_down
            on:keydown=key_down_handler
            on:keyup=key_up_handler
        >
            {children()}
        </button>
    }
}

fn page_element(button: NodeRef<html::Button>) -> Option<HtmlElement> {
    let native = button.get_untracked()?;
    Some(native.into())
}
