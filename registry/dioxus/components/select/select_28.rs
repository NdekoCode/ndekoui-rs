use dioxus::prelude::*;

use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::select::{
    ItemLabel, Select, SelectContent, SelectItem, SelectTrigger, SelectValue,
};

struct Framework {
    value: &'static str,
    label: &'static str,
}

const FRAMEWORKS: [Framework; 4] = [
    Framework {
        value: "react",
        label: "React",
    },
    Framework {
        value: "nextjs",
        label: "Next.js",
    },
    Framework {
        value: "astro",
        label: "Astro",
    },
    Framework {
        value: "gatsby",
        label: "Gatsby",
    },
];

/// The label the trigger shows for one row's value.
fn framework_item_label(row: &Framework) -> ItemLabel {
    ItemLabel::new(row.value, row.label)
}

/// The labels the trigger shows for the values of `FRAMEWORKS`.
fn frameworks_item_labels() -> Vec<ItemLabel> {
    FRAMEWORKS.iter().map(framework_item_label).collect()
}

/// The label sits on the top edge of the trigger.
#[component]
pub fn Select28() -> Element {
    let items = frameworks_item_labels();
    rsx! {
        Field { class: "relative w-full max-w-xs",
            FieldLabel { class: "bg-card absolute start-1.5 top-0 z-10 -translate-y-1/2 px-1 text-xs",
                "Framework"
            }
            Select { items,
                SelectTrigger {
                    SelectValue { placeholder: "Pick a framework" }
                }
                SelectContent {
                    for framework in FRAMEWORKS.iter() {
                        SelectItem {
                            key: "{framework.value}",
                            value: "{framework.value}",
                            "{framework.label}"
                        }
                    }
                }
            }
        }
    }
}
