use dioxus::prelude::*;
use ndekoui_dioxus::icons::{ChevronDownIcon, PinIcon};

use crate::components::ui::button::{Button, ButtonSize};

const SEGMENT: &str = "rounded-none first:rounded-s-full last:rounded-e-full focus-visible:z-10";

/// A primary pinned button with an options chevron at its start.
#[component]
pub fn Button38() -> Element {
    rsx! {
        div { class: "inline-flex -space-x-px",
            Button {
                size: ButtonSize::Icon,
                aria_label: "Options",
                class: SEGMENT,
                ChevronDownIcon {
                }
            }
            Button { class: SEGMENT,
                PinIcon { class: "-ms-1 opacity-60" }
                "Pinned"
            }
        }
    }
}
