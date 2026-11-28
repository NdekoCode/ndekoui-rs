use dioxus::prelude::*;

use crate::components::ui::field::{ErrorMatch, Field, FieldError, FieldLabel};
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

/// An invalid field with the message that says how to fix it.
#[component]
pub fn Select20() -> Element {
    let items = frameworks_item_labels();
    rsx! {
        Field { invalid: true, class: "w-full max-w-xs",
            FieldLabel { "Framework" }
            Select { items, default_value: "gatsby",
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
            FieldError { matching: ErrorMatch::Always,
                "Gatsby is not available on the free plan. Pick another framework."
            }
        }
    }
}
