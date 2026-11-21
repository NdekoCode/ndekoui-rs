use dioxus::prelude::*;
use ndekoui_dioxus::use_id;

use crate::components::ui::checkbox::Checkbox;
use crate::components::ui::label::Label;

/// An agreement checkbox with a link to the terms in its label.
#[component]
pub fn Checkbox07() -> Element {
    let id = use_id();
    rsx! {
        div { class: "flex items-center gap-2",
            Checkbox { id: "{id}" }
            Label { r#for: "{id}",
                span {
                    "I agree to the"
                    {" "}
                    a {
                        href: "#",
                        class: "text-primary-ink focus-visible:ring-ring/25 rounded-sm underline underline-offset-2 outline-none focus-visible:ring-[3px]",
                        "terms of service"
                    }
                }
            }
        }
    }
}
