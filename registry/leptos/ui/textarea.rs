use leptos::prelude::*;
use ndekoui_leptos::cn;

use crate::components::lib::recipes::CONTROL_RECIPE;

const TEXTAREA: &str =
    "field-sizing-content max-h-[12lh] min-h-16 resize-none px-2.5 py-2 leading-normal";

/// A field that grows with its content, up to twelve lines. Its other
/// attributes reach the `<textarea>` through `attr:`, and its events
/// through `on:`.
#[component]
pub fn Textarea(
    #[prop(into, optional)] class: MaybeProp<String>,
    /// The text the field starts with.
    #[prop(into, optional)]
    default_value: Option<String>,
    /// The text the field shows, for a field the caller controls.
    #[prop(into, optional)]
    value: Option<Signal<String>>,
    /// Runs with the field's text each time the user changes it.
    #[prop(into, optional)]
    on_value_change: Option<Callback<String>>,
) -> impl IntoView {
    let classes = move || {
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&[CONTROL_RECIPE, TEXTAREA, &caller_classes])
    };

    let Some(value) = value else {
        return view! { <textarea data-slot="textarea" class=classes>{default_value}</textarea> }
            .into_any();
    };
    // The server writes the starting text as the field's content, as React
    // does; the field's own value follows `value` from then on.
    let starting_text = value.get_untracked();
    let on_input = move |event: leptos::ev::Event| {
        let text = event_target_value(&event);
        let Some(on_value_change) = on_value_change else {
            return;
        };
        on_value_change.run(text);
    };
    view! {
        <textarea data-slot="textarea" class=classes prop:value=value on:input=on_input>
            {starting_text}
        </textarea>
    }
    .into_any()
}
