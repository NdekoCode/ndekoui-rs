use dioxus::prelude::*;
use ndekoui_dioxus::icons::{ChevronDownIcon, GitForkIcon};

use crate::components::ui::button::{Button, ButtonSize};

const SEGMENT: &str = "rounded-none first:rounded-s-full last:rounded-e-full focus-visible:z-10";

/// A primary fork button with a count and an options chevron.
#[component]
pub fn Button39() -> Element {
    rsx! {
        div { class: "inline-flex -space-x-px",
            Button { class: SEGMENT,
                GitForkIcon { class: "opacity-60" }
                "Fork"
                span { class: "bg-primary-foreground/15 text-primary-foreground ms-1 -me-1 inline-flex h-5 min-w-5 items-center justify-center rounded-[5px] px-1 text-[11px] font-medium tabular-nums",
                    "18"
                }
            }
            Button {
                size: ButtonSize::Icon,
                aria_label: "Options",
                class: SEGMENT,
                ChevronDownIcon {
                }
            }
        }
    }
}
