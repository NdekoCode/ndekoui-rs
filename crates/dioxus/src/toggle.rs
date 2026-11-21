//! The headless toggle: Base UI's `Toggle`, for Dioxus, a button that stays
//! pressed or released, alone or in a toggle group.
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
    ButtonElement, ButtonState, CompositeButtonState, KeyEvent, KeyResponse, PressEvent,
    button_attributes, composite_button_attributes, composite_key_down, composite_key_up, key_down,
    key_up, press,
};
use ndekoui_core::composite::item_tab_index;

use crate::button::{KeyRule, bool_text, forward, handle_key, handle_press, presence};
use crate::composite::{CompositeItem, use_composite_item};
use crate::toggle_group::{ToggleGroupContext, use_toggle_group};
use crate::use_id;

/// Whether a toggle is pressed and disabled, for the parts its children
/// draw, as Base UI hands its `render` function the toggle's state.
#[derive(Clone, Copy)]
pub struct ToggleState {
    /// Whether the toggle is pressed.
    pub pressed: Memo<bool>,
    /// Whether the toggle ignores the user, on its own or with its group.
    pub disabled: Memo<bool>,
}

/// The state of the toggle that draws the calling component, when there is
/// one.
pub fn use_toggle_state() -> Option<ToggleState> {
    try_use_context::<ToggleState>()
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
/// too, and it shares the group's tab stop. Dioxus passes events to a
/// component through its props, so the part takes the events the catalogue
/// gives a toggle. It skips the handlers of clicks, presses and keys while
/// disabled, as Base UI does; a click runs the caller's handler before the
/// toggle changes. Other attributes reach the `<button>` through
/// `attributes`. The children can read the toggle's state with
/// `use_toggle_state`.
#[component]
pub fn Toggle(
    /// Whether the toggle is pressed, when the caller holds the state.
    pressed: Option<bool>,
    /// Whether the toggle starts pressed, when it holds its own state.
    #[props(default)]
    default_pressed: bool,
    /// Runs with the new state each time the user presses the toggle.
    on_pressed_change: Option<EventHandler<bool>>,
    /// The toggle's value in its group. Left out or empty, the toggle
    /// takes an id of its own.
    #[props(into)]
    value: Option<String>,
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
    let group = use_toggle_group();
    let is_in_group = group.is_some();
    let fallback_value = use_id();
    let toggle_value = value_or_id(value, fallback_value);
    let mut own_pressed = use_signal(|| default_pressed);
    let held_value = toggle_value.clone();
    let is_pressed = use_memo(use_reactive(
        (&pressed, &held_value),
        move |(pressed, held_value)| pressed_now(group, &held_value, pressed, own_pressed),
    ));
    let group_disabled = group_disables(group);
    let is_disabled = disabled || group_disabled;
    let disabled_state = use_memo(use_reactive((&is_disabled,), move |(is_disabled,)| {
        is_disabled
    }));
    use_context_provider(|| ToggleState {
        pressed: is_pressed,
        disabled: disabled_state,
    });
    let composite = group.map(ToggleGroupContext::composite);
    // Only a tab or a radio takes Base UI's first tab stop, never a toggle.
    let item = use_composite_item(composite, is_disabled, false);

    let state = ButtonState {
        disabled: is_disabled,
        focusable_when_disabled: false,
    };
    let base = toggle_attributes(is_in_group, state);
    let tab_index_value = tab_index_of(item, base);
    let mark_value = mark_of(item);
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
        if let Some(group) = group {
            let pressed_value = toggle_value.clone();
            group.press(pressed_value, next);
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
    let down_rule = key_down_rule(is_in_group);
    let key_down_handler = move |event: KeyboardEvent| {
        handle_key(ButtonElement::Native, state, event, onkeydown, down_rule);
    };
    let up_rule = key_up_rule(is_in_group);
    let key_up_handler = move |event: KeyboardEvent| {
        handle_key(ButtonElement::Native, state, event, onkeyup, up_rule);
    };
    let focus_handler = move |event: FocusEvent| {
        take_tab_stop(item);
        forward(event, onfocus);
    };
    let mounted_handler = move |event: MountedEvent| {
        join_on_mount(item, event.clone());
        forward(event, onmounted);
    };

    rsx! {
        button {
            r#type: base.button_type,
            tabindex: tab_index_value,
            disabled: base.disabled,
            "aria-disabled": aria_disabled_value,
            "data-disabled": data_disabled_value,
            "aria-pressed": aria_pressed_value,
            "data-pressed": data_pressed_value,
            "data-ndekoui-composite": mark_value,
            class,
            onclick: click,
            onmousedown: mouse_down,
            onpointerdown: pointer_down,
            onkeydown: key_down_handler,
            onkeyup: key_up_handler,
            onfocus: focus_handler,
            onblur: move |event| forward(event, onblur),
            onmounted: mounted_handler,
            ..attributes,
            {children}
        }
    }
}

/// The toggle's value, or its id when the value is left out or empty, as
/// Base UI reads an empty value as none.
fn value_or_id(value: Option<String>, id: String) -> String {
    let named = value.filter(|name| is_named(name));
    named.unwrap_or(id)
}

fn is_named(value: &str) -> bool {
    !value.is_empty()
}

/// Whether the toggle is pressed: in a group, while the group holds its
/// value; on its own, as the caller or the toggle holds it.
fn pressed_now(
    group: Option<ToggleGroupContext>,
    value: &str,
    pressed: Option<bool>,
    own_pressed: Signal<bool>,
) -> bool {
    let Some(group) = group else {
        let own = own_pressed();
        return pressed.unwrap_or(own);
    };
    group.holds(value)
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

fn tab_index_of(item: Option<CompositeItem>, attributes: ToggleAttributes) -> i32 {
    let Some(item) = item else {
        return attributes.tab_index;
    };
    item.tab_index()
}

fn mark_of(item: Option<CompositeItem>) -> Option<String> {
    let item = item?;
    item.mark()
}

fn take_tab_stop(item: Option<CompositeItem>) {
    let Some(item) = item else {
        return;
    };
    item.take_tab_stop();
}

fn join_on_mount(item: Option<CompositeItem>, event: MountedEvent) {
    let Some(item) = item else {
        return;
    };
    item.on_mounted(event);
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
