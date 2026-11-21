use dioxus::prelude::*;
use ndekoui_dioxus::use_id;

use crate::components::ui::checkbox::Checkbox;
use crate::components::ui::label::Label;

/// A label, a sublabel and a description with the box at the end.
#[component]
pub fn Checkbox13() -> Element {
    let id = use_id();
    let description_id = format!("{id}-description");
    rsx! {
        div { class: "flex w-full items-start gap-2",
            Checkbox {
                id: "{id}",
                aria_describedby: "{description_id}",
                class: "order-1",
            }
            div { class: "grid grow gap-1.5",
                Label { r#for: "{id}",
                    "Share usage data"
                    {" "}
                    span { class: "text-muted-foreground text-xs leading-[inherit] font-normal",
                        "(Optional)"
                    }
                }
                p {
                    id: "{description_id}",
                    class: "text-muted-foreground text-xs",
                    "Helps us find slow screens. Project content is never sent."
                }
            }
        }
    }
}
