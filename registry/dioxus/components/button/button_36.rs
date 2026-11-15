use dioxus::prelude::*;
use ndekoui_dioxus::icons::QrCodeIcon;

use crate::components::ui::button::{Button, ButtonSize};

const SEGMENT: &str = "rounded-none first:rounded-s-full last:rounded-e-full focus-visible:z-10";

/// A primary sign in joined to a QR code button.
#[component]
pub fn Button36() -> Element {
    rsx! {
        div { class: "inline-flex -space-x-px",
            Button {
                size: ButtonSize::Icon,
                aria_label: "Sign in with a QR code",
                class: SEGMENT,
                QrCodeIcon {
                }
            }
            Button { class: SEGMENT, "Sign in" }
        }
    }
}
