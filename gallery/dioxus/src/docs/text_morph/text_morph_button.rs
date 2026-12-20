//! `app/docs/text-morph/text-morph-button.tsx` of ndekoui.

use crate::components::core::text_morph::TextMorph;
use crate::components::ui::button::{Button, ButtonSize};
use dioxus::prelude::*;

fn next_label_of(label: &str) -> &'static str {
    if label == "Continue" {
        return "Confirm";
    }
    "Continue"
}

#[component]
pub fn TextMorphButton() -> Element {
    let mut text = use_signal(|| "Continue");

    rsx! {
        Button {
            size: ButtonSize::Lg,
            class: "w-[120px]",
            onclick: move |_| text.set(next_label_of(text())),
            TextMorph { text: text() }
        }
    }
}
