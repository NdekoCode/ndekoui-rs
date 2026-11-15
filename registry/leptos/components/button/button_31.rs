use leptos::prelude::*;
use ndekoui_leptos::icons::{FlipHorizontalIcon, FlipVerticalIcon};

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

const SEGMENT: &str = "rounded-none first:rounded-s-full last:rounded-e-full focus-visible:z-10";

/// Two joined icon buttons to flip horizontally or vertically.
#[component]
pub fn Button31() -> impl IntoView {
    view! {
        <div class="inline-flex -space-x-px">
            <Button
                variant=ButtonVariant::Outline
                size=ButtonSize::Icon
                attr:aria-label="Flip horizontal"
                class=SEGMENT
            >
                <FlipHorizontalIcon />
            </Button>
            <Button
                variant=ButtonVariant::Outline
                size=ButtonSize::Icon
                attr:aria-label="Flip vertical"
                class=SEGMENT
            >
                <FlipVerticalIcon />
            </Button>
        </div>
    }
}
