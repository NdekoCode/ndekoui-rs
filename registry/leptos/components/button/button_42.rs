use leptos::prelude::*;
use ndekoui_leptos::icons::ChevronRightIcon;

use crate::components::ui::button::Button;

/// A primary pill with a tinted cap holding the forward chevron.
#[component]
pub fn Button42() -> impl IntoView {
    view! {
        <Button class="pe-11">
            "Next"
            <span
                class="bg-primary-foreground/15 pointer-events-none absolute inset-y-0 end-0 flex w-8 items-center justify-center rounded-e-full"
            >
                <ChevronRightIcon class="opacity-60" />
            </span>
        </Button>
    }
}
