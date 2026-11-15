use dioxus::prelude::*;
use ndekoui_dioxus::icons::SquareArrowOutUpRightIcon;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

const SEGMENT: &str = "rounded-none first:rounded-s-full last:rounded-e-full focus-visible:z-10";

/// A preview button joined to a button that opens the link.
#[component]
pub fn Button37() -> Element {
    rsx! {
        div { class: "inline-flex -space-x-px",
            Button { variant: ButtonVariant::Outline, class: SEGMENT, "Preview" }
            Button {
                variant: ButtonVariant::Outline,
                size: ButtonSize::Icon,
                aria_label: "Open link",
                class: SEGMENT,
                SquareArrowOutUpRightIcon {
                }
            }
        }
    }
}
