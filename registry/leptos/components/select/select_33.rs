use leptos::prelude::*;

use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::select::{
    ItemLabel, Select, SelectContent, SelectItem, SelectTrigger, SelectValue,
};

struct Language {
    value: &'static str,
    label: &'static str,
}

const LANGUAGES: [Language; 3] = [
    Language {
        value: "javascript",
        label: "JavaScript",
    },
    Language {
        value: "python",
        label: "Python",
    },
    Language {
        value: "bash",
        label: "Bash",
    },
];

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

/// A muted prefix names the setting before its value.
#[component]
pub fn Select33() -> impl IntoView {
    let languages = move || {
        let languages = LANGUAGES.iter().map(language_of);
        languages.collect_view()
    };
    let items = languages_item_labels();
    view! {
        <Field class="w-full max-w-xs">
            <FieldLabel>"Code sample"</FieldLabel>
            <Select items=items default_value="javascript">
                <SelectTrigger>
                    <span class="flex min-w-0 flex-1 items-center gap-1">
                        <span class="text-muted-foreground shrink-0">"Language:"</span>
                        <SelectValue placeholder="Pick a language" />
                    </span>
                </SelectTrigger>
                <SelectContent>{languages}</SelectContent>
            </Select>
        </Field>
    }
}
