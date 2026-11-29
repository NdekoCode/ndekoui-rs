use dioxus::prelude::*;
use ndekoui_dioxus::icons::GlobeIcon;

use crate::components::lib::recipes::ControlSize;
use crate::components::ui::select::{
    ItemLabel, Select, SelectContent, SelectItem, SelectTrigger, SelectValue,
};

use super::data::{LANGUAGES, Language};

/// The label the trigger shows for one row's value.
fn language_item_label(row: &Language) -> ItemLabel {
    ItemLabel::new(row.value, row.label)
}

/// The labels the trigger shows for the values of `LANGUAGES`.
fn languages_item_labels() -> Vec<ItemLabel> {
    LANGUAGES.iter().map(language_item_label).collect()
}

#[component]
pub fn LanguageSelect() -> Element {
    let items = languages_item_labels();
    rsx! {
        Select { items, default_value: "en",
            SelectTrigger {
                size: ControlSize::Sm,
                class: "w-36",
                aria_label: "Language",
                GlobeIcon { class: "text-muted-foreground size-3.5" }
                SelectValue {
                }
            }
            SelectContent {
                for language in LANGUAGES.iter() {
                    SelectItem { key: "{language.value}", value: "{language.value}", "{language.label}" }
                }
            }
        }
    }
}
