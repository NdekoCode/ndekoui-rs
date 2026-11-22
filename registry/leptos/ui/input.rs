use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::input::Input as InputPrimitive;

use crate::components::lib::recipes::{CONTROL_RECIPE, ControlSize};

const FILE_INPUT: &str = "file:me-2 file:inline-flex file:h-full file:border-0 file:bg-transparent file:text-[13px] file:font-medium file:text-foreground";

const SEARCH_INPUT: &str = "[&::-webkit-search-cancel-button]:appearance-none [&::-webkit-search-decoration]:appearance-none";

/// A text field on the shared control recipe, in three sizes. Its other
/// attributes, such as `type` and `placeholder`, reach the `<input>` through
/// `attr:`, and its events through `on:`. Inside a field, the field's
/// messages follow `aria_describedby` in its `aria-describedby`. `node_ref`
/// reaches the `<input>`, say to focus it.
#[component]
pub fn Input(
    #[prop(into, optional)] size: Signal<ControlSize>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] id: MaybeProp<String>,
    #[prop(into, optional)] disabled: Signal<bool>,
    #[prop(into, optional)] default_value: MaybeProp<String>,
    #[prop(into, optional)] value: MaybeProp<String>,
    #[prop(into, optional)] on_value_change: Option<Callback<String>>,
    #[prop(into, optional)] aria_describedby: MaybeProp<String>,
    #[prop(optional)] node_ref: Option<NodeRef<leptos::html::Input>>,
) -> impl IntoView {
    let classes = Signal::derive(move || {
        let chosen_size = size.get();
        let size_classes = chosen_size.class();
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&[
            CONTROL_RECIPE,
            size_classes,
            FILE_INPUT,
            SEARCH_INPUT,
            &caller_classes,
        ])
    });

    view! {
        <InputPrimitive
            class=classes
            id=id
            disabled=disabled
            default_value=default_value
            value=value
            nostrip:on_value_change=on_value_change
            aria_describedby=aria_describedby
            nostrip:node_ref=node_ref
            attr:data-slot="input"
        />
    }
}
