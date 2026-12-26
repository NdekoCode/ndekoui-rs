use dioxus::prelude::*;
use ndekoui_dioxus::icons::{ArrowRightIcon, MailIcon};

use crate::components::ui::button::{Button, ButtonVariant};

#[component]
pub fn Button10() -> Element {
    rsx! {
        Button { variant: ButtonVariant::Secondary,
            MailIcon { class: "-ms-1 opacity-60" }
            "Email"
            ArrowRightIcon { class: "-me-1 opacity-60 transition-transform group-hover/button:translate-x-0.5" }
        }
    }
}
