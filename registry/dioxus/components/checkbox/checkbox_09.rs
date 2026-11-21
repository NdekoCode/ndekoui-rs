use dioxus::prelude::*;
use ndekoui_dioxus::use_id;

use crate::components::ui::checkbox::Checkbox;
use crate::components::ui::label::Label;

struct Event {
    value: &'static str,
    label: &'static str,
}

const EVENTS: [Event; 3] = [
    Event {
        value: "comments",
        label: "Comments",
    },
    Event {
        value: "mentions",
        label: "Mentions",
    },
    Event {
        value: "status",
        label: "Status changes",
    },
];

/// Three checkboxes in a column for picking notifications.
#[component]
pub fn Checkbox09() -> Element {
    let id = use_id();
    rsx! {
        div {
            role: "group",
            aria_label: "Notify me about",
            class: "grid gap-3",
            {
                EVENTS
                    .iter()
                    .map(|event| {
                        let item_id = format!("{id}-{}", event.value);
                        rsx! {
                            div { key: "{event.value}", class: "flex items-center gap-2",
                                Checkbox { id: "{item_id}", value: "{event.value}" }
                                Label { r#for: "{item_id}", "{event.label}" }
                            }
                        }
                    })
            }
        }
    }
}
