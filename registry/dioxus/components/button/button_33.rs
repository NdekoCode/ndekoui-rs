use dioxus::prelude::*;
use ndekoui_dioxus::icons::{EllipsisIcon, FilesIcon, FilmIcon};

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

const SEGMENT: &str = "rounded-none first:rounded-s-full last:rounded-e-full focus-visible:z-10";

/// Files, media and a more button joined into one pill.
#[component]
pub fn Button33() -> Element {
    rsx! {
        div { class: "inline-flex -space-x-px",
            Button { variant: ButtonVariant::Outline, class: SEGMENT,
                FilesIcon { class: "-ms-1 opacity-60" }
                "Files"
            }
            Button { variant: ButtonVariant::Outline, class: SEGMENT,
                FilmIcon { class: "-ms-1 opacity-60" }
                "Media"
            }
            Button {
                variant: ButtonVariant::Outline,
                size: ButtonSize::Icon,
                aria_label: "More options",
                class: SEGMENT,
                EllipsisIcon {
                }
            }
        }
    }
}
