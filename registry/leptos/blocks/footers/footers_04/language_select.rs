use leptos::prelude::*;
use ndekoui_leptos::icons::GlobeIcon;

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

fn language_of(language: &'static Language) -> impl IntoView + use<> {
    let value = language.value;
    let text = language.label;
    view! { <SelectItem value=value>{text}</SelectItem> }
}

#[component]
pub fn LanguageSelect() -> impl IntoView {
    let languages = move || {
        let languages = LANGUAGES.iter().map(language_of);
        languages.collect_view()
    };
    let items = languages_item_labels();
    view! {
        <Select items=items default_value="en">
            <SelectTrigger size=ControlSize::Sm class="w-36" attr:aria-label="Language">
                <GlobeIcon class="text-muted-foreground size-3.5" />
                <SelectValue />
            </SelectTrigger>
            <SelectContent>{languages}</SelectContent>
        </Select>
    }
}
