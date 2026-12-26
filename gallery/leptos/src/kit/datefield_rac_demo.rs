use leptos::prelude::*;
use ndekoui_leptos::aria_date_field::Label as AriaLabel;
use ndekoui_leptos::date::use_today;

use crate::components::ui::datefield_rac::{DateField, DateInput, TimeField};
use crate::components::ui::label::LABEL_RECIPE;

#[component]
fn DateFields() -> impl IntoView {
    view! {
        <div class="flex w-full max-w-xs flex-col gap-4">
            <DateField class="flex flex-col gap-1.5">
                <AriaLabel class=LABEL_RECIPE>"Start date"</AriaLabel>
                <DateInput />
            </DateField>
            <TimeField class="flex flex-col gap-1.5">
                <AriaLabel class=LABEL_RECIPE>"Reminder time"</AriaLabel>
                <DateInput />
            </TimeField>
        </div>
    }
}

#[component]
pub fn DateFieldDemo() -> impl IntoView {
    let today = use_today();
    move || match today.get() {
        Some(_) => view! { <DateFields /> }.into_any(),
        None => view! { <div class="h-30 w-full max-w-xs" aria-hidden="true"></div> }.into_any(),
    }
}

pub fn render() -> AnyView {
    view! { <DateFieldDemo /> }.into_any()
}
