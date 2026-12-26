use crate::components::core::text_scramble::TextScramble;
use dioxus::prelude::*;

#[component]
pub fn TextScrambleBasic() -> Element {
    rsx! {
        TextScramble {
            text: "Booking confirmed",
            class: "text-foreground font-mono text-sm uppercase",
        }
    }
}
