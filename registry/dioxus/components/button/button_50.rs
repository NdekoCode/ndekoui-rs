use dioxus::prelude::*;
use ndekoui_dioxus::icons::ChevronLeftIcon;

use crate::components::ui::button::{Button, ButtonVariant};

/// A link-style button with a back chevron.
#[component]
pub fn Button50() -> Element {
    rsx! {
        Button { variant: ButtonVariant::Link, class: "gap-1",
            ChevronLeftIcon { class: "opacity-60" }
            "Go back"
        }
    }
}
