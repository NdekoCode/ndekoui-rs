use dioxus::prelude::*;
use ndekoui_dioxus::use_id;

use crate::components::ui::checkbox::Checkbox;
use crate::components::ui::label::Label;

/// A checkbox with a quiet sublabel and a line of help under it.
#[component]
pub fn Checkbox11() -> Element {
    let id = use_id();
    let description_id = format!("{id}-description");
    rsx! {
        div { class: "flex items-start gap-2",
            Checkbox { id: "{id}", aria_describedby: "{description_id}" }
            div { class: "grid grow gap-1.5",
                Label { r#for: "{id}",
                    "Weekly digest"
                    {" "}
                    span { class: "text-muted-foreground text-xs leading-[inherit] font-normal",
                        "(Recommended)"
                    }
                }
                p {
                    id: "{description_id}",
                    class: "text-muted-foreground text-xs",
                    "A summary of what moved in your projects, every Monday."
                }
            }
        }
    }
}
