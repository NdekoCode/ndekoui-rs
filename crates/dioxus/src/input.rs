//! The headless input: Base UI's `Input`, for Dioxus.
//!
//! ```ignore
//! use ndekoui_dioxus::input::Input as InputPrimitive;
//!
//! rsx! { InputPrimitive { r#type: "email", placeholder: "you@example.com" } }
//! ```

use dioxus::core::AttributeValue;
use dioxus::prelude::*;

use crate::field::{FieldContext, control_state_of};
use crate::labelable::{Labelable, use_labelable_id};

const ENTER: &str = "Enter";
const ARIA_DESCRIBEDBY: &str = "aria-describedby";

fn forward<T: 'static>(event: Event<T>, handler: Option<EventHandler<Event<T>>>) {
    let Some(handler) = handler else {
        return;
    };
    handler.call(event);
}

/// Base UI's `Input`: an `<input>` with an id, which a label can point at,
/// and `data-disabled` while it is disabled.
///
/// Inside a `Field`, it is the field's control: its label and messages name
/// and describe it, after the caller's own `aria-describedby`, it shows the
/// field's state attributes, and the field validates it on Enter, and on
/// blur or change as the field's mode says.
///
/// `value` makes the input show the caller's value, and `default_value`
/// gives the value it starts with. Dioxus passes events to a component
/// through its props, so the part takes the events a field needs. Other
/// attributes reach the element through `attributes`.
#[component]
pub fn Input(
    /// `id`, in place of the one the part makes.
    #[props(into)]
    id: Option<String>,
    /// Whether the input ignores the user.
    #[props(default)]
    disabled: bool,
    /// The value the input starts with, when the caller does not hold it.
    #[props(into)]
    default_value: Option<String>,
    /// The value the input shows, held by the caller.
    #[props(into)]
    value: Option<String>,
    /// Runs with the new value each time the user changes it.
    on_value_change: Option<EventHandler<String>>,
    /// The classes of the element.
    #[props(into)]
    class: Option<String>,
    oninput: Option<EventHandler<FormEvent>>,
    onchange: Option<EventHandler<FormEvent>>,
    onfocus: Option<EventHandler<FocusEvent>>,
    onblur: Option<EventHandler<FocusEvent>>,
    onkeydown: Option<EventHandler<KeyboardEvent>>,
    onkeyup: Option<EventHandler<KeyboardEvent>>,
    onclick: Option<EventHandler<MouseEvent>>,
    onpointerdown: Option<EventHandler<PointerEvent>>,
    onmounted: Option<EventHandler<MountedEvent>>,
    #[props(extends = GlobalAttributes, extends = input)] attributes: Vec<Attribute>,
) -> Element {
    let field = FieldContext::use_around();
    let labelable = Labelable::use_around();
    let held_value = value.clone();
    let chosen_id = use_labelable_id(id);
    let field_disabled = field.is_some_and(FieldContext::is_disabled);
    let is_disabled = field_disabled || disabled;
    let state = control_state_of(field, is_disabled);
    let labelled_by = labelable.and_then(Labelable::label_id);
    let (own_described_by, attributes) = split_described_by(attributes);
    let described_by = match labelable {
        Some(labelable) => labelable.described_by(own_described_by.as_deref()),
        None => own_described_by,
    };
    let starting_value = use_hook(|| default_value.clone());
    let first_value = value.or(starting_value.clone());
    // The value the input shows, for the field to validate: the caller's
    // when held, else the one the user last typed.
    let starting_shown = first_value.clone().unwrap_or_default();
    let mut shown_now = use_hook(|| CopyValue::new(starting_shown));
    if let Some(held) = &held_value {
        shown_now.set(held.clone());
    }
    let typed_now = shown_now.peek().clone();
    let shown_value = value_to_write(&held_value, &starting_value, typed_now);
    use_field_value(field, held_value.clone());
    use_drop(move || {
        if let Some(field) = field {
            field.forget_control();
        }
    });
    let is_held = held_value.is_some();
    // Drawing again writes the caller's value back, as React does with a
    // field it holds: a key the caller refused leaves no trace.
    let redraw = use_hook(dioxus::core::schedule_update);
    let change_value = move |event: FormEvent| {
        let typed = event.value();
        let is_cancelled = !event.default_action_enabled();
        if let Some(handler) = oninput {
            handler.call(event);
        }
        if let Some(handler) = on_value_change {
            handler.call(typed.clone());
        }
        shown_now.set(typed.clone());
        if is_held {
            redraw();
            return;
        }
        let Some(field) = field else {
            return;
        };
        let is_dirty = field.is_dirty_value(&typed);
        field.set_dirty(is_dirty);
        let is_filled = !typed.is_empty();
        field.set_filled(is_filled);
        if !is_cancelled {
            field.change(typed);
        }
    };
    let focus = move |event: FocusEvent| {
        let focuses_field = field.filter(|_| !is_disabled);
        if let Some(field) = focuses_field {
            field.set_focused(true);
        }
        forward(event, onfocus);
    };
    let blur = move |event: FocusEvent| {
        if let Some(field) = field {
            field.set_touched(true);
            field.set_focused(false);
            let validates = field.validates_on_blur();
            if validates {
                let shown = shown_now.peek().clone();
                field.commit(shown);
            }
        }
        forward(event, onblur);
    };
    let key_down = move |event: KeyboardEvent| {
        let key = event.key().to_string();
        let is_enter = key == ENTER;
        if is_enter {
            commit_on_enter(field, shown_now);
        }
        forward(event, onkeydown);
    };
    let mounted_id = chosen_id.clone();
    let mounted = move |event: MountedEvent| {
        if let Some(field) = field {
            let shown = shown_now.peek().clone();
            let is_filled = !shown.is_empty();
            field.set_filled(is_filled);
            field.register_control(mounted_id.clone(), shown);
        }
        forward(event, onmounted);
    };

    rsx! {
        input {
            id: chosen_id,
            class,
            disabled: is_disabled,
            "data-disabled": state.data_disabled(),
            "data-touched": state.data_touched(),
            "data-dirty": state.data_dirty(),
            "data-valid": state.data_valid(),
            "data-invalid": state.data_invalid(),
            "data-filled": state.data_filled(),
            "data-focused": state.data_focused(),
            "aria-labelledby": labelled_by,
            "aria-describedby": described_by,
            "aria-invalid": state.aria_invalid(false),
            value: shown_value,
            oninput: change_value,
            onchange: move |event| forward(event, onchange),
            onfocus: focus,
            onblur: blur,
            onkeydown: key_down,
            onkeyup: move |event| forward(event, onkeyup),
            onclick: move |event| forward(event, onclick),
            onpointerdown: move |event| forward(event, onpointerdown),
            onmounted: mounted,
            ..attributes,
        }
    }
}

/// The `value` written on each render. Dioxus writes `value` again on every
/// render, and writing nothing empties the input, so an input the caller
/// does not hold writes back what the user typed. It writes nothing while
/// it is empty and started without a value, as React's server markup does.
fn value_to_write(
    held: &Option<String>,
    starting: &Option<String>,
    typed: String,
) -> Option<String> {
    if held.is_some() {
        return held.clone();
    }
    let is_empty = typed.is_empty();
    let started_empty = starting.is_none();
    let writes_nothing = is_empty && started_empty;
    if writes_nothing {
        return None;
    }
    Some(typed)
}

/// Enter marks the field touched and validates the value the input shows.
fn commit_on_enter(field: Option<FieldContext>, shown_now: CopyValue<String>) {
    let Some(field) = field else {
        return;
    };
    field.set_touched(true);
    let shown = shown_now.peek().clone();
    field.commit(shown);
}

/// Follows the value a caller holds: a change makes the field dirty or
/// clean, validates it as its mode says, and tells whether it is filled.
fn use_field_value(field: Option<FieldContext>, value: Option<String>) {
    let mut previous = use_hook(|| CopyValue::new(value.clone()));
    // Effects run once the page has the render, and never on the server.
    let follow = use_reactive((&value,), move |(value,)| {
        let Some(field) = field else {
            return;
        };
        let before = previous.peek().clone();
        let has_changed = before != value;
        previous.set(value.clone());
        let Some(held) = value else {
            return;
        };
        let is_filled = !held.is_empty();
        field.set_filled(is_filled);
        if !has_changed {
            return;
        }
        let is_dirty = field.is_dirty_value(&held);
        field.set_dirty(is_dirty);
        field.change(held);
    });
    use_effect(follow);
}

/// The caller's `aria-describedby`, taken out of the other attributes, so
/// the field's own ids follow it.
fn split_described_by(attributes: Vec<Attribute>) -> (Option<String>, Vec<Attribute>) {
    let mut own = None;
    let mut others = Vec::with_capacity(attributes.len());
    for attribute in attributes {
        let is_described_by = attribute.name == ARIA_DESCRIBEDBY;
        if !is_described_by {
            others.push(attribute);
            continue;
        }
        if let AttributeValue::Text(text) = &attribute.value {
            own = Some(text.clone());
        }
    }
    (own, others)
}
