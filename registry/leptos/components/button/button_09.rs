use leptos::prelude::*;
use ndekoui_leptos::icons::ArrowRightIcon;

use crate::components::ui::button::Button;

/// A primary pill whose arrow nudges forward on hover.
#[component]
pub fn Button09() -> impl IntoView {
    view! {
        <Button>
            "Continue"
            <ArrowRightIcon
                class="-me-1 opacity-60 transition-transform group-hover/button:translate-x-0.5"
            />
        </Button>
    }
}
