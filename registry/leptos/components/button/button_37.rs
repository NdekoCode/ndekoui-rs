use leptos::prelude::*;
use ndekoui_leptos::icons::SquareArrowOutUpRightIcon;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

const SEGMENT: &str = "rounded-none first:rounded-s-full last:rounded-e-full focus-visible:z-10";

/// A preview button joined to a button that opens the link.
#[component]
pub fn Button37() -> impl IntoView {
    view! {
        <div class="inline-flex -space-x-px">
            <Button variant=ButtonVariant::Outline class=SEGMENT>"Preview"</Button>
            <Button
                variant=ButtonVariant::Outline
                size=ButtonSize::Icon
                attr:aria-label="Open link"
                class=SEGMENT
            >
                <SquareArrowOutUpRightIcon />
            </Button>
        </div>
    }
}
