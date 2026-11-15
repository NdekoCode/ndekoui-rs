use dioxus::prelude::*;
use ndekoui_dioxus::icons::XIcon;

use crate::components::ui::button::{Button, ButtonVariant};

/// A grey pill with a cross icon for dismissing.
#[component]
pub fn Button06() -> Element {
    rsx! {
        Button { variant: ButtonVariant::Secondary,
            XIcon { class: "-ms-1 opacity-60" }
            "Dismiss"
        }
    }
}
