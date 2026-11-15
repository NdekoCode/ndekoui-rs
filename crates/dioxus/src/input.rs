//! The headless input: Base UI's `Input`, for Dioxus.
//!
//! ```ignore
//! use ndekoui_dioxus::input::Input as InputPrimitive;
//!
//! rsx! { InputPrimitive { r#type: "email", placeholder: "you@example.com" } }
//! ```

use dioxus::prelude::*;

use crate::id::use_id;

const PRESENT: &str = "";

fn forward<T: 'static>(event: Event<T>, handler: Option<EventHandler<Event<T>>>) {
    let Some(handler) = handler else {
        return;
    };
    handler.call(event);
}

/// Base UI's `Input`: an `<input>` with an id, which a label can point at,
/// and `data-disabled` while it is disabled.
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
    let fallback_id = use_id();
    let chosen_id = id.unwrap_or(fallback_id);
    let disabled_mark = disabled.then_some(PRESENT);
    let starting_value = use_hook(|| default_value.clone());
    let shown_value = value.or(starting_value);
    let change_value = move |event: FormEvent| {
        let typed = event.value();
        if let Some(handler) = oninput {
            handler.call(event);
        }
        if let Some(handler) = on_value_change {
            handler.call(typed);
        }
    };

    rsx! {
        input {
            id: chosen_id,
            class,
            disabled,
            "data-disabled": disabled_mark,
            value: shown_value,
            oninput: change_value,
            onchange: move |event| forward(event, onchange),
            onfocus: move |event| forward(event, onfocus),
            onblur: move |event| forward(event, onblur),
            onkeydown: move |event| forward(event, onkeydown),
            onkeyup: move |event| forward(event, onkeyup),
            onclick: move |event| forward(event, onclick),
            onpointerdown: move |event| forward(event, onpointerdown),
            onmounted: move |event| forward(event, onmounted),
            ..attributes,
        }
    }
}
