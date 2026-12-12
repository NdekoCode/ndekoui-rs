use leptos::prelude::*;
use ndekoui_leptos::aria_date_field::Label;
use ndekoui_leptos::icons::ClockIcon;

use crate::components::ui::datefield_rac::{DateInput, TimeField};
use crate::components::ui::label::LABEL_RECIPE;

/// A time field with a clock before its segments.
#[component]
pub fn Input38() -> impl IntoView {
    view! {
        <TimeField class="flex w-full max-w-xs flex-col gap-1.5">
            <Label class=LABEL_RECIPE>"Meeting time"</Label>
            <div class="relative">
                <span class="text-muted-foreground pointer-events-none absolute inset-y-0 start-0 z-10 flex w-8 items-center justify-center">
                    <ClockIcon class="size-4" />
                </span>
                <DateInput class="ps-8" />
            </div>
        </TimeField>
    }
}
