use leptos::prelude::*;
use ndekoui_leptos::icons::{ChevronDownIcon, PinIcon};

use crate::components::ui::button::{Button, ButtonSize};

const SEGMENT: &str = "rounded-none first:rounded-s-full last:rounded-e-full focus-visible:z-10";

/// A primary pinned button with an options chevron at its start.
#[component]
pub fn Button38() -> impl IntoView {
    view! {
        <div class="inline-flex -space-x-px">
            <Button size=ButtonSize::Icon attr:aria-label="Options" class=SEGMENT>
                <ChevronDownIcon />
            </Button>
            <Button class=SEGMENT>
                <PinIcon class="-ms-1 opacity-60" />
                "Pinned"
            </Button>
        </div>
    }
}
