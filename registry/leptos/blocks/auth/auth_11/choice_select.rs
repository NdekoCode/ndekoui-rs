use leptos::prelude::*;
use ndekoui_leptos::cn;

use crate::components::ui::select::{
    ItemLabel, Select, SelectContent, SelectItem, SelectTrigger, SelectValue,
};

fn labels_of(options: &'static [&'static str]) -> Vec<ItemLabel> {
    let labels = options
        .iter()
        .map(|option| ItemLabel::new(option.to_string(), *option));
    labels.collect()
}

fn option_view(option: &'static str) -> impl IntoView {
    view! { <SelectItem value=option>{option}</SelectItem> }
}

#[component]
pub fn ChoiceSelect(
    #[prop(into)] label: Signal<String>,
    options: &'static [&'static str],
    #[prop(into)] value: Signal<String>,
    #[prop(into)] on_change: Callback<String>,
    #[prop(into, optional)] is_locked: Signal<bool>,
    #[prop(optional)] class: &'static str,
) -> impl IntoView {
    let picked = Signal::derive(move || Some(value.get()));
    let change = move |next: Option<String>| {
        if let Some(next) = next {
            on_change.run(next);
        }
    };
    let items = move || {
        let items = options.iter().copied().map(option_view);
        items.collect_view()
    };
    view! {
        <Select items=labels_of(options) value=picked on_value_change=change>
            <SelectTrigger attr:aria-label=label disabled=is_locked class=cn(&["w-full", class])>
                <SelectValue />
            </SelectTrigger>
            <SelectContent>{items}</SelectContent>
        </Select>
    }
}
