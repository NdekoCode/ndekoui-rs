use leptos::prelude::*;
use ndekoui_leptos::icons::PlusIcon;

use crate::components::ui::button::{Button, ButtonVariant};

/// An add button that keeps only its icon on small screens.
#[component]
pub fn Button19() -> impl IntoView {
    view! {
        <Button variant=ButtonVariant::Outline class="aspect-square max-sm:p-0">
            <PlusIcon class="opacity-60 sm:-ms-1" />
            <span class="max-sm:sr-only">"Add item"</span>
        </Button>
    }
}
