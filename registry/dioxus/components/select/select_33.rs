use dioxus::prelude::*;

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

/// A muted prefix names the setting before its value.
#[component]
pub fn Select33() -> Element {
    let items = languages_item_labels();
    rsx! {
        Field { class: "w-full max-w-xs",
            FieldLabel { "Code sample" }
            Select { items, default_value: "javascript",
                SelectTrigger {
                    span { class: "flex min-w-0 flex-1 items-center gap-1",
                        span { class: "text-muted-foreground shrink-0", "Language:" }
                        SelectValue { placeholder: "Pick a language" }
                    }
                }
                SelectContent {
                    for language in LANGUAGES.iter() {
                        SelectItem {
                            key: "{language.value}",
                            value: "{language.value}",
                            "{language.label}"
                        }
                    }
                }
            }
        }
    }
}
