use dioxus::prelude::*;
use ndekoui_dioxus::cn;

use crate::components::ui::select::{
    ItemLabel, Select, SelectContent, SelectItem, SelectTrigger, SelectValue,
};

fn labels_of(options: &'static [&'static str]) -> Vec<ItemLabel> {
    let labels = options
        .iter()
        .map(|option| ItemLabel::new(option.to_string(), *option));
    labels.collect()
}

#[component]
pub fn ChoiceSelect(
    #[props(into)] label: String,
    options: &'static [&'static str],
    #[props(into)] value: String,
    on_change: EventHandler<String>,
    #[props(default)] is_locked: bool,
    #[props(into)] class: Option<String>,
) -> Element {
    let extra = class.unwrap_or_default();
    let classes = cn(&["w-full", &extra]);
    let change = move |next: Option<String>| {
        if let Some(next) = next {
            on_change.call(next);
        }
    };
    rsx! {
        Select {
            items: labels_of(options),
            value: Some(value),
            on_value_change: change,
            SelectTrigger { aria_label: label, disabled: is_locked, class: classes,
                SelectValue {}
            }
            SelectContent {
                for option in options.iter().copied() {
                    SelectItem { key: "{option}", value: option, "{option}" }
                }
            }
        }
    }
}
