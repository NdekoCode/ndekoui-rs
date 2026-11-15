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
) -> impl IntoView {
    let classes = move || {
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&[CONTROL_RECIPE, TEXTAREA, &caller_classes])
    };

    view! { <textarea data-slot="textarea" class=classes>{default_value}</textarea> }
}
