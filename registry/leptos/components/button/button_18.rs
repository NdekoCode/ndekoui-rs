use leptos::prelude::*;
use ndekoui_leptos::icons::ChevronDownIcon;

use crate::components::ui::avatar::Avatar;
use crate::components::ui::button::{Button, ButtonVariant};

/// An avatar with a chevron, ready to open an account menu.
#[component]
pub fn Button18() -> impl IntoView {
    view! {
        <Button
            variant=ButtonVariant::Ghost
            class="h-auto p-0 hover:bg-transparent"
            attr:aria-label="Open account menu"
        >
            <Avatar seed="Keith Kennedy" />
            <ChevronDownIcon class="opacity-60" />
        </Button>
    }
}
