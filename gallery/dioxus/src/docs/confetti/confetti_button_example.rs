//! The button of ndekoui's Confetti page, as
//! `app/docs/confetti/confetti-button-example.tsx` draws it.

use dioxus::prelude::*;
use ndekoui_dioxus::icons::RocketIcon;

use crate::components::core::confetti::ConfettiButton;

#[component]
pub fn ConfettiButtonExample() -> Element {
    rsx! {
        ConfettiButton {
            RocketIcon {}
            "Publish release"
        }
    }
}
