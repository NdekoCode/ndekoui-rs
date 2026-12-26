use dioxus::prelude::*;

use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::select::{
    ItemLabel, Select, SelectContent, SelectItem, SelectTrigger, SelectValue,
};

struct Framework {
    value: &'static str,
    label: &'static str,
    disabled: bool,
}

const FRAMEWORKS: [Framework; 4] = [
    Framework {
        value: "react",
        label: "React",
        disabled: true,
    },
    Framework {
        value: "nextjs",
        label: "Next.js",
        disabled: false,
    },
    Framework {
        value: "astro",
        label: "Astro",
        disabled: true,
    },
    Framework {
        value: "gatsby",
        label: "Gatsby",
        disabled: false,
    },
];

fn framework_item_label(row: &Framework) -> ItemLabel {
    ItemLabel::new(row.value, row.label)
}

fn frameworks_item_labels() -> Vec<ItemLabel> {
    FRAMEWORKS.iter().map(framework_item_label).collect()
}

#[component]
pub fn Select27() -> Element {
    let items = frameworks_item_labels();
    rsx! {
        Field { class: "w-full max-w-xs",
            FieldLabel { "Framework" }
            Select { items, default_value: "nextjs",
                SelectTrigger {
                    SelectValue { placeholder: "Pick a framework" }
                }
                SelectContent {
                    for framework in FRAMEWORKS.iter() {
                        SelectItem {
                            key: "{framework.value}",
                            value: "{framework.value}",
                            disabled: framework.disabled,
                            "{framework.label}"
                        }
                    }
                }
            }
        }
    }
}
