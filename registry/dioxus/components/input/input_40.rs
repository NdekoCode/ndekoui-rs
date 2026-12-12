use dioxus::prelude::*;
use ndekoui_dioxus::aria_date_field::{Granularity, HourCycle, Label};

use crate::components::ui::datefield_rac::{DateField, DateInput};
use crate::components::ui::label::LABEL_RECIPE;

/// A day and a time to the minute, on a 24-hour clock.
#[component]
pub fn Input40() -> Element {
    rsx! {
        DateField {
            class: "flex w-full max-w-xs flex-col gap-1.5",
            granularity: Granularity::Minute,
            hour_cycle: HourCycle::TwentyFour,
            Label { class: LABEL_RECIPE, "Publish at" }
            DateInput {}
        }
    }
}
