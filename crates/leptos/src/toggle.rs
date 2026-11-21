//! The headless toggle: Base UI's `Toggle`, for Leptos, a button that stays
//! pressed or released, alone or in a toggle group.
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

use leptos::context::Provider;
use leptos::ev;
use leptos::html;
use leptos::prelude::*;
use ndekoui_core::button::{
    ButtonElement, ButtonState, CompositeButtonState, KeyEvent, KeyResponse, PressEvent,
    button_attributes, composite_button_attributes, composite_key_down, composite_key_up, key_down,
    key_up, press,
};
use ndekoui_core::composite::item_tab_index;
use web_sys::HtmlElement;

use crate::button::{KeyReading, KeyRule, bool_text, handle_key, handle_press, presence};
use crate::composite::{CompositeItem, use_composite_item};
use crate::toggle_group::{ToggleGroupContext, use_toggle_group};
use crate::use_id;

/// Whether a toggle is pressed and disabled, for the parts its children
/// draw, as Base UI hands its `render` function the toggle's state.
#[derive(Clone, Copy)]
pub struct ToggleState {
    /// Whether the toggle is pressed.
    pub pressed: Signal<bool>,
    /// Whether the toggle ignores the user, on its own or with its group.
    pub disabled: Signal<bool>,
}

/// The state of the toggle that draws the calling component, when there is
/// one.
pub fn use_toggle_state() -> Option<ToggleState> {
    use_context::<ToggleState>()
}

/// The attributes of the toggle's `<button>`. In a group, the group gives
/// the `tabindex`, and the toggle is out of the tab order until it does.
#[derive(Clone, Copy, PartialEq)]
struct ToggleAttributes {
    button_type: Option<&'static str>,
    tab_index: i32,
    disabled: bool,
    aria_disabled: Option<bool>,
    data_disabled: bool,
}

/// Base UI's `Toggle`: a `<button>` that stays pressed or released, with
/// `aria-pressed` and `data-pressed` following its state.
///
/// On its own, it holds its own state from `default_pressed`, or follows
/// `pressed` when the caller holds it. In a `ToggleGroup`, it is pressed
/// while the group holds its `value`, the group's `disabled` disables it
/// too, and it shares the group's tab stop. The caller's handlers for
/// clicks, presses and keys go through the `on_*` props, so the part skips
/// them while disabled, as Base UI does; a click runs the caller's handler
/// before the toggle changes. Other events and attributes reach the
/// `<button>` through `on:` and `attr:`. The children can read the toggle's
/// state with `use_toggle_state`.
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
    /// The toggle's value in its group. Left out or empty, the toggle
    /// takes an id of its own.
    #[prop(into, optional)]
    value: MaybeProp<String>,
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
    let group = use_toggle_group();
    let is_in_group = group.is_some();
    let fallback_value = use_id();
    let toggle_value = Signal::derive(move || {
        let given = value.get();
        let named = given.filter(|name| is_named(name));
        named.unwrap_or_else(|| fallback_value.clone())
    });
    let own_pressed = RwSignal::new(default_pressed);
    let is_pressed = Signal::derive(move || pressed_now(group, toggle_value, pressed, own_pressed));
    let is_disabled = Signal::derive(move || {
        let own = disabled.get();
        let group_disabled = group_disables(group);
        own || group_disabled
    });
    let state = Signal::derive(move || ButtonState {
        disabled: is_disabled.get(),
        focusable_when_disabled: false,
    });
    let attributes = Memo::new(move |_| {
        let current = state.get();
        toggle_attributes(is_in_group, current)
    });
    let button_node = NodeRef::<html::Button>::new();
    let item = join_group(group, button_node, is_disabled);

    let type_value = move || attributes.get().button_type;
    let tab_index_value = move || tab_index_of(item, attributes);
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
        if let Some(group) = group {
            let current_value = toggle_value.get_untracked();
            group.press(current_value, next);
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
    let down_rule = key_down_rule(is_in_group);
    let key_down_handler = move |event: ev::KeyboardEvent| {
        let element = page_element(button_node);
        let reading = KeyReading {
            element: ButtonElement::Native,
            state: state.get_untracked(),
            page_element: element.as_ref(),
        };
        handle_key(reading, &event, on_key_down, down_rule);
    };
    let up_rule = key_up_rule(is_in_group);
    let key_up_handler = move |event: ev::KeyboardEvent| {
        let element = page_element(button_node);
        let reading = KeyReading {
            element: ButtonElement::Native,
            state: state.get_untracked(),
            page_element: element.as_ref(),
        };
        handle_key(reading, &event, on_key_up, up_rule);
    };
    let focus_handler = move |_: ev::FocusEvent| {
        take_tab_stop(item);
    };

    let toggle_state = ToggleState {
        pressed: is_pressed,
        disabled: is_disabled,
    };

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
            on:focus=focus_handler
        >
            // The toggle's children read it, and nothing beside the toggle.
            <Provider value=toggle_state>{children()}</Provider>
        </button>
    }
}

/// Base UI reads an empty value as no value.
fn is_named(value: &str) -> bool {
    !value.is_empty()
}

/// Whether the toggle is pressed: in a group, while the group holds its
/// value; on its own, as the caller or the toggle holds it.
fn pressed_now(
    group: Option<ToggleGroupContext>,
    value: Signal<String>,
    pressed: MaybeProp<bool>,
    own_pressed: RwSignal<bool>,
) -> bool {
    let Some(group) = group else {
        let held = pressed.get();
        return held.unwrap_or_else(|| own_pressed.get());
    };
    let current_value = value.get();
    group.holds(&current_value)
}

fn group_disables(group: Option<ToggleGroupContext>) -> bool {
    let Some(group) = group else {
        return false;
    };
    group.is_disabled()
}

/// The attributes Base UI gives the toggle's button: a button on its own,
/// or a button inside the group's composite.
fn toggle_attributes(is_in_group: bool, state: ButtonState) -> ToggleAttributes {
    if is_in_group {
        return group_attributes(state);
    }
    let attributes = button_attributes(ButtonElement::Native, state);
    ToggleAttributes {
        button_type: attributes.button_type,
        tab_index: attributes.tab_index,
        disabled: attributes.disabled,
        aria_disabled: attributes.aria_disabled,
        data_disabled: attributes.data_disabled,
    }
}

fn group_attributes(state: ButtonState) -> ToggleAttributes {
    let composite_state = composite_state_of(state);
    let attributes = composite_button_attributes(ButtonElement::Native, composite_state);
    // Out of the tab order until the group gives the tab stop.
    let tab_index = item_tab_index(false);
    ToggleAttributes {
        button_type: attributes.button_type,
        tab_index,
        disabled: attributes.disabled,
        aria_disabled: attributes.aria_disabled,
        data_disabled: attributes.data_disabled,
    }
}

/// A toggle leaves Base UI's `focusableWhenDisabled` out.
fn composite_state_of(state: ButtonState) -> CompositeButtonState {
    CompositeButtonState {
        disabled: state.disabled,
        focusable_when_disabled: None,
    }
}

/// The toggle joins its group's composite once the page has its button.
fn join_group(
    group: Option<ToggleGroupContext>,
    node: NodeRef<html::Button>,
    disabled: Signal<bool>,
) -> Option<CompositeItem> {
    let group = group?;
    let composite = group.composite();
    // Only a tab or a radio takes Base UI's first tab stop, never a toggle.
    let not_active = Signal::stored(false);
    let item = use_composite_item(composite, node, disabled, not_active);
    Some(item)
}

fn tab_index_of(item: Option<CompositeItem>, attributes: Memo<ToggleAttributes>) -> i32 {
    let Some(item) = item else {
        let current = attributes.get();
        return current.tab_index;
    };
    item.tab_index()
}

fn take_tab_stop(item: Option<CompositeItem>) {
    let Some(item) = item else {
        return;
    };
    item.take_tab_stop();
}

fn key_down_rule(is_in_group: bool) -> KeyRule {
    if is_in_group {
        return group_key_down;
    }
    key_down
}

fn key_up_rule(is_in_group: bool) -> KeyRule {
    if is_in_group {
        return group_key_up;
    }
    key_up
}

/// Space presses a toggle of a group as soon as it goes down.
fn group_key_down(element: ButtonElement, state: ButtonState, event: KeyEvent) -> KeyResponse {
    let composite_state = composite_state_of(state);
    composite_key_down(element, composite_state, event, false)
}

fn group_key_up(element: ButtonElement, state: ButtonState, event: KeyEvent) -> KeyResponse {
    let composite_state = composite_state_of(state);
    composite_key_up(element, composite_state, event)
}

fn page_element(button: NodeRef<html::Button>) -> Option<HtmlElement> {
    let native = button.get_untracked()?;
    Some(native.into())
}
