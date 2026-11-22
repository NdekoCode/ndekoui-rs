use dioxus::prelude::*;
use ndekoui_dioxus::use_id;

use crate::components::ui::label::Label;
use crate::components::ui::radio_group::{RadioGroup, RadioGroupItem};

struct VisibilityOption {
    value: &'static str,
    label: &'static str,
}

const VISIBILITY_OPTIONS: [VisibilityOption; 3] = [
    VisibilityOption {
        value: "everyone",
        label: "Everyone",
    },
    VisibilityOption {
        value: "members",
        label: "Members only",
    },
    VisibilityOption {
        value: "private",
        label: "Only me",
    },
];

/// Three options stacked, one of them always picked.
#[component]
pub fn Radio01() -> Element {
    let id = use_id();
    rsx! {
        RadioGroup { default_value: "everyone", aria_label: "Project visibility",
            {
                VISIBILITY_OPTIONS
                    .iter()
                    .map(|option| {
                        let item_id = format!("{id}-{}", option.value);
                        rsx! {
                            div { key: "{option.value}", class: "flex items-center gap-2",
                                RadioGroupItem { value: "{option.value}", id: "{item_id}" }
                                Label { r#for: "{item_id}", "{option.label}" }
                            }
                        }
                    })
            }
        }
    }
}
