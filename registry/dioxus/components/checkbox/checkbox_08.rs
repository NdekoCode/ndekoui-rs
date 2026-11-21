use dioxus::prelude::*;
use ndekoui_dioxus::use_id;

use crate::components::ui::checkbox::Checkbox;
use crate::components::ui::label::Label;

struct Framework {
    value: &'static str,
    label: &'static str,
}

const FRAMEWORKS: [Framework; 3] = [
    Framework {
        value: "react",
        label: "React",
    },
    Framework {
        value: "next",
        label: "Next.js",
    },
    Framework {
        value: "astro",
        label: "Astro",
    },
];

/// Three checkboxes side by side.
#[component]
pub fn Checkbox08() -> Element {
    let id = use_id();
    rsx! {
        div { role: "group", aria_label: "Frameworks", class: "flex gap-6",
            {
                FRAMEWORKS
                    .iter()
                    .map(|framework| {
                        let item_id = format!("{id}-{}", framework.value);
                        rsx! {
                            div { key: "{framework.value}", class: "flex items-center gap-2",
                                Checkbox { id: "{item_id}", value: "{framework.value}" }
                                Label { r#for: "{item_id}", "{framework.label}" }
                            }
                        }
                    })
            }
        }
    }
}
