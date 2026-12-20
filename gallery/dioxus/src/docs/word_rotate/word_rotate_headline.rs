//! The headline of ndekoui's Word rotate page, as
//! `app/docs/word-rotate/word-rotate-headline.tsx` draws it.

use dioxus::prelude::*;

use crate::components::core::word_rotate::WordRotate;

const DOCUMENTS: [&str; 4] = [
    "release notes",
    "weekly updates",
    "design reviews",
    "onboarding guides",
];

#[component]
pub fn WordRotateHeadline() -> Element {
    let documents = DOCUMENTS.map(str::to_string);

    rsx! {
        h3 { class: "text-foreground text-center text-2xl font-semibold text-balance sm:text-3xl",
            "Write "
            WordRotate {
                words: documents.to_vec(),
                class: "text-primary-ink",
                accessible_text: "release notes, weekly updates, design reviews and onboarding guides",
            }
            " people finish reading"
        }
    }
}
