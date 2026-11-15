//! The toggle's demo, as `ToggleDemo` in `app/kit/_demos/actions-demos.tsx`
//! draws it in ndekoui.

use leptos::prelude::*;
use ndekoui_leptos::icons::{EyeIcon, PinIcon, StarIcon};

use crate::components::ui::toggle::{Toggle, ToggleVariant};

/// A pressed pin, an outlined favourite, and a toggle with a label.
#[component]
pub fn ToggleDemo() -> impl IntoView {
    view! {
        <div class="flex flex-wrap items-center justify-center gap-2">
            <Toggle attr:aria-label="Pin to sidebar" default_pressed=true>
                <PinIcon />
            </Toggle>
            <Toggle variant=ToggleVariant::Outline attr:aria-label="Add to favourites">
                <StarIcon />
            </Toggle>
            <Toggle variant=ToggleVariant::Outline>
                <EyeIcon />
                "Show archived"
            </Toggle>
        </div>
    }
}

/// Draws the demo on its tile and its page.
pub fn render() -> AnyView {
    view! { <ToggleDemo /> }.into_any()
}
