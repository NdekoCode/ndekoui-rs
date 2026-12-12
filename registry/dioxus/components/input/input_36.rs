use dioxus::prelude::*;
use ndekoui_dioxus::aria_date_field::Label;

use crate::components::ui::datefield_rac::{DateField, DateInput};
use crate::components::ui::label::LABEL_RECIPE;

/// A day typed segment by segment: month, day and year.
#[component]
pub fn Input36() -> Element {
    rsx! {
        DateField { class: "flex w-full max-w-xs flex-col gap-1.5",
            Label { class: LABEL_RECIPE, "Start date" }
            DateInput {}
        }
    }
}
