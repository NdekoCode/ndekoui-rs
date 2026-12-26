use dioxus::prelude::*;

use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::select::{
    ItemLabel, Select, SelectContent, SelectItem, SelectTrigger, SelectValue,
};

const PRIORITIES: [(&str, &str); 4] = [
    ("Urgent", "urgent"),
    ("High", "high"),
    ("Medium", "medium"),
    ("Low", "low"),
];

fn priority_labels() -> Vec<ItemLabel> {
    PRIORITIES
        .iter()
        .map(|(label, value)| ItemLabel::new(*value, *label))
        .collect()
}

#[component]
pub fn SelectDemo() -> Element {
    rsx! {
        Field { class: "w-full max-w-xs",
            FieldLabel { "Priority" }
            Select { items: priority_labels(), default_value: "medium",
                SelectTrigger {
                    SelectValue { placeholder: "Pick a priority" }
                }
                SelectContent {
                    for (label, value) in PRIORITIES {
                        SelectItem { value, {label} }
                    }
                }
            }
        }
    }
}

pub fn render() -> Element {
    rsx! {
        SelectDemo {}
    }
}
