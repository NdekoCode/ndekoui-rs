use leptos::prelude::*;
use ndekoui_leptos::aria_date_field::Label;

use crate::components::ui::datefield_rac::{DateInput, TimeField};
use crate::components::ui::label::LABEL_RECIPE;

/// A time of day typed segment by segment: hour, minute and period.
#[component]
pub fn Input37() -> impl IntoView {
    view! {
        <TimeField class="flex w-full max-w-xs flex-col gap-1.5">
            <Label class=LABEL_RECIPE>"Meeting time"</Label>
            <DateInput />
        </TimeField>
    }
}
