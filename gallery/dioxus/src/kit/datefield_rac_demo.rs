use dioxus::prelude::*;
use ndekoui_dioxus::aria_date_field::Label as AriaLabel;
use ndekoui_dioxus::date::use_today;

use crate::components::ui::datefield_rac::{DateField, DateInput, TimeField};
use crate::components::ui::label::LABEL_RECIPE;

#[component]
fn DateFields() -> Element {
    rsx! {
        div { class: "flex w-full max-w-xs flex-col gap-4",
            DateField { class: "flex flex-col gap-1.5",
                AriaLabel { class: LABEL_RECIPE, "Start date" }
                DateInput {}
            }
            TimeField { class: "flex flex-col gap-1.5",
                AriaLabel { class: LABEL_RECIPE, "Reminder time" }
                DateInput {}
            }
        }
    }
}

#[component]
pub fn DateFieldDemo() -> Element {
    let today = use_today();
    let is_known = today().is_some();
    if !is_known {
        return rsx! {
            div { class: "h-30 w-full max-w-xs", "aria-hidden": "true" }
        };
    }
    rsx! {
        DateFields {}
    }
}

pub fn render() -> Element {
    rsx! {
        DateFieldDemo {}
    }
}
