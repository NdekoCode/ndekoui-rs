//! The button of ndekoui's Confetti page, as
//! `app/docs/confetti/confetti-button-example.tsx` draws it.

use leptos::prelude::*;
use ndekoui_leptos::icons::RocketIcon;

use crate::components::core::confetti::ConfettiButton;

#[component]
pub fn ConfettiButtonExample() -> impl IntoView {
    view! { <ConfettiButton><RocketIcon /> "Publish release"</ConfettiButton> }
}
