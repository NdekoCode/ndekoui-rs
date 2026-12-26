use leptos::prelude::*;
use ndekoui_leptos::cn;

use crate::components::lib::recipes::CONTROL_RECIPE;

const TEXTAREA: &str =
    "field-sizing-content max-h-[12lh] min-h-16 resize-none px-2.5 py-2 leading-normal";

#[component]
pub fn Textarea(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] default_value: Option<String>,
    #[prop(into, optional)] value: Option<Signal<String>>,
    #[prop(into, optional)] on_value_change: Option<Callback<String>>,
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
