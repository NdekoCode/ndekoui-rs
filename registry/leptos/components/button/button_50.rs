use leptos::prelude::*;
use ndekoui_leptos::icons::ChevronLeftIcon;

use crate::components::ui::button::{Button, ButtonVariant};

#[component]
pub fn Button50() -> impl IntoView {
    view! {
        <Button variant=ButtonVariant::Link class="gap-1">
            <ChevronLeftIcon class="opacity-60" />
            "Go back"
        </Button>
    }
}
