use dioxus::prelude::*;
use ndekoui_dioxus::aria_date_field::Label;
use ndekoui_dioxus::icons::ClockIcon;

use crate::components::ui::datefield_rac::{DateInput, TimeField};
use crate::components::ui::label::LABEL_RECIPE;

/// A time field with a clock after its segments.
#[component]
pub fn Input39() -> Element {
    rsx! {
        TimeField { class: "flex w-full max-w-xs flex-col gap-1.5",
            Label { class: LABEL_RECIPE, "Meeting time" }
            div { class: "relative",
                DateInput { class: "pe-8" }
                span { class: "text-muted-foreground pointer-events-none absolute inset-y-0 end-0 z-10 flex w-8 items-center justify-center",
                    ClockIcon { class: "size-4" }
                }
            }
        }
    }
}
