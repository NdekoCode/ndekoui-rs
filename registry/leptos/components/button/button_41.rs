use leptos::prelude::*;
use ndekoui_leptos::icons::ChevronLeftIcon;

use crate::components::ui::button::Button;

/// A primary pill with a tinted cap holding the back chevron.
#[component]
pub fn Button41() -> impl IntoView {
    view! {
        <Button class="ps-11">
            "Previous"
            <span
                class="bg-primary-foreground/15 pointer-events-none absolute inset-y-0 start-0 flex w-8 items-center justify-center rounded-s-full"
            >
                <ChevronLeftIcon class="opacity-60" />
            </span>
        </Button>
    }
}
