//! The React Aria date and time fields' demo, as
//! `app/kit/_demos/forms-live.tsx` draws it in ndekoui.

use leptos::prelude::*;
use ndekoui_leptos::aria_date_field::Label as AriaLabel;
use ndekoui_leptos::date::use_today;

use crate::components::ui::datefield_rac::{DateField, DateInput, TimeField};
use crate::components::ui::label::LABEL_RECIPE;

/// A date field and a time field, each with its label.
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

/// The fields, drawn once mounted: dates, locales and time zones differ
/// between the prerendered page and the visitor.
#[component]
pub fn DateFieldDemo() -> impl IntoView {
    let today = use_today();
    move || match today.get() {
        Some(_) => view! { <DateFields /> }.into_any(),
        None => view! { <div class="h-30 w-full max-w-xs" aria-hidden="true"></div> }.into_any(),
    }
}

/// The demo, for its tile on the kit page.
pub fn render() -> AnyView {
    view! { <DateFieldDemo /> }.into_any()
}
