use leptos::prelude::*;
use ndekoui_leptos::icons::{
    ChevronDownIcon, ChevronLeftIcon, ChevronRightIcon, ChevronUpIcon, CircleIcon,
};

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

/// Four icon buttons around a centre to pan a camera.
#[component]
pub fn Button53() -> impl IntoView {
    view! {
        <div class="inline-grid w-fit grid-cols-3 gap-1">
            <Button
                variant=ButtonVariant::Outline
                size=ButtonSize::Icon
                attr:aria-label="Pan camera up"
                class="col-start-2"
            >
                <ChevronUpIcon />
            </Button>
            <Button
                variant=ButtonVariant::Outline
                size=ButtonSize::Icon
                attr:aria-label="Pan camera left"
                class="col-start-1"
            >
                <ChevronLeftIcon />
            </Button>
            <div class="flex items-center justify-center" aria-hidden="true">
                <CircleIcon class="opacity-60" />
            </div>
            <Button
                variant=ButtonVariant::Outline
                size=ButtonSize::Icon
                attr:aria-label="Pan camera right"
            >
                <ChevronRightIcon />
            </Button>
            <Button
                variant=ButtonVariant::Outline
                size=ButtonSize::Icon
                attr:aria-label="Pan camera down"
                class="col-start-2"
            >
                <ChevronDownIcon />
            </Button>
        </div>
    }
}
