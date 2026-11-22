use dioxus::prelude::*;
use ndekoui_dioxus::icons::ClockIcon;
use ndekoui_dioxus::use_id;

use crate::components::ui::label::Label;
use crate::components::ui::select_native::SelectNative;

/// A clock icon sits at the start of the field.
#[component]
pub fn Select03() -> Element {
    let id = use_id();
    rsx! {
        div { class: "flex w-full max-w-xs flex-col gap-2",
            Label { r#for: "{id}", "Shift" }
            div { class: "group relative",
                SelectNative { id: "{id}", class: "ps-8",
                    option { value: "morning", "6:00 AM to 2:00 PM" }
                    option { value: "afternoon", "2:00 PM to 10:00 PM" }
                    option { value: "night", "10:00 PM to 6:00 AM" }
                }
                span { class: "text-muted-foreground pointer-events-none absolute inset-y-0 start-0 flex items-center ps-2.5 group-has-disabled:opacity-50",
                    ClockIcon { class: "size-4" }
                }
            }
        }
    }
}
