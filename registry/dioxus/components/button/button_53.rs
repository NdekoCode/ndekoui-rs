use dioxus::prelude::*;
use ndekoui_dioxus::icons::{
    ChevronDownIcon, ChevronLeftIcon, ChevronRightIcon, ChevronUpIcon, CircleIcon,
};

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

/// Four icon buttons around a centre to pan a camera.
#[component]
pub fn Button53() -> Element {
    rsx! {
        div { class: "inline-grid w-fit grid-cols-3 gap-1",
            Button {
                variant: ButtonVariant::Outline,
                size: ButtonSize::Icon,
                aria_label: "Pan camera up",
                class: "col-start-2",
                ChevronUpIcon {
                }
            }
            Button {
                variant: ButtonVariant::Outline,
                size: ButtonSize::Icon,
                aria_label: "Pan camera left",
                class: "col-start-1",
                ChevronLeftIcon {
                }
            }
            div {
                class: "flex items-center justify-center",
                aria_hidden: "true",
                CircleIcon { class: "opacity-60" }
            }
            Button {
                variant: ButtonVariant::Outline,
                size: ButtonSize::Icon,
                aria_label: "Pan camera right",
                ChevronRightIcon {
                }
            }
            Button {
                variant: ButtonVariant::Outline,
                size: ButtonSize::Icon,
                aria_label: "Pan camera down",
                class: "col-start-2",
                ChevronDownIcon {
                }
            }
        }
    }
}
