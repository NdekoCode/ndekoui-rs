//! The headless input: Base UI's `Input`, for Leptos.
//!
//! ```ignore
//! use ndekoui_leptos::input::Input as InputPrimitive;
//!
//! view! { <InputPrimitive attr:r#type="email" attr:placeholder="you@example.com" /> }
//! ```

use leptos::ev;
use leptos::html;
use leptos::prelude::*;

use crate::id::use_id;

const PRESENT: &str = "";

/// The value the markup starts with: the caller's, else the default.
fn starting_value_of(value: MaybeProp<String>, default_value: MaybeProp<String>) -> Option<String> {
    let held = value.get_untracked();
    held.or_else(|| default_value.get_untracked())
}

/// Shows the caller's value once it changes, when the caller holds it.
fn follow_value(node: NodeRef<html::Input>, value: MaybeProp<String>) {
    let Some(current) = value.get() else {
        return;
    };
    let Some(input) = node.get() else {
        return;
    };
    let shown = input.value();
    if shown == current {
        return;
    }
    input.set_value(&current);
}

/// Base UI's `Input`: an `<input>` with an id, which a label can point at,
/// and `data-disabled` while it is disabled.
///
/// `value` makes the input show the caller's value, and `default_value`
/// gives the value it starts with. Other attributes and events reach the
/// element through `attr:` and `on:`.
#[component]
pub fn Input(
    /// `id`, in place of the one the part makes.
    #[prop(into, optional)]
    id: MaybeProp<String>,
    /// Whether the input ignores the user.
    #[prop(into, optional)]
    disabled: Signal<bool>,
    /// The value the input starts with, when the caller does not hold it.
    #[prop(into, optional)]
    default_value: MaybeProp<String>,
    /// The value the input shows, held by the caller.
    #[prop(into, optional)]
    value: MaybeProp<String>,
    /// Runs with the new value each time the user changes it.
    #[prop(into, optional)]
    on_value_change: Option<Callback<String>>,
    /// The classes of the element.
    #[prop(into, optional)]
    class: MaybeProp<String>,
) -> impl IntoView {
    let fallback_id = use_id();
    let chosen_id = move || {
        let given = id.get();
        given.unwrap_or_else(|| fallback_id.clone())
    };
    let disabled_mark = move || {
        let is_disabled = disabled.get();
        is_disabled.then_some(PRESENT)
    };
    let starting_value = starting_value_of(value, default_value);
    let node = NodeRef::<html::Input>::new();
    Effect::new(move |_| follow_value(node, value));
    let change_value = move |event: ev::Event| {
        let Some(callback) = on_value_change else {
            return;
        };
        let typed = event_target_value(&event);
        callback.run(typed);
    };

    view! {
        <input
            node_ref=node
            id=chosen_id
            class=move || class.get()
            disabled=move || disabled.get()
            data-disabled=disabled_mark
            value=starting_value
            on:input=change_value
        />
    }
}
