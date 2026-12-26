use leptos::prelude::*;
use ndekoui_leptos::aria_date_field::{Granularity, HourCycle, Label};

use crate::components::ui::datefield_rac::{DateField, DateInput};
use crate::components::ui::label::LABEL_RECIPE;

#[component]
pub fn Input40() -> impl IntoView {
    view! {
        <DateField
            class="flex w-full max-w-xs flex-col gap-1.5"
            granularity=Granularity::Minute
            hour_cycle=HourCycle::TwentyFour
        >
            <Label class=LABEL_RECIPE>"Publish at"</Label>
            <DateInput />
        </DateField>
    }
}
