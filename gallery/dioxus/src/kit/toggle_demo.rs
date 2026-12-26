use dioxus::prelude::*;
use ndekoui_dioxus::icons::{EyeIcon, PinIcon, StarIcon};

use crate::components::ui::toggle::{Toggle, ToggleVariant};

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

pub fn render() -> Element {
    rsx! {
        ToggleDemo {}
    }
}
