//! The toggle's demo, as `ToggleDemo` in `app/kit/_demos/actions-demos.tsx`
//! draws it in ndekoui.

use dioxus::prelude::*;
use ndekoui_dioxus::icons::{EyeIcon, PinIcon, StarIcon};

use crate::components::ui::toggle::{Toggle, ToggleVariant};

/// A pressed pin, an outlined favourite, and a toggle with a label.
#[component]
pub fn ToggleDemo() -> Element {
    rsx! {
        div { class: "flex flex-wrap items-center justify-center gap-2",
            Toggle { aria_label: "Pin to sidebar", default_pressed: true, PinIcon {} }
            Toggle {
                variant: ToggleVariant::Outline,
                aria_label: "Add to favourites",
                StarIcon {}
            }
            Toggle { variant: ToggleVariant::Outline,
                EyeIcon {}
                "Show archived"
            }
        }
    }
}

/// Draws the demo on its tile and its page.
pub fn render() -> Element {
    rsx! {
        ToggleDemo {}
    }
}
