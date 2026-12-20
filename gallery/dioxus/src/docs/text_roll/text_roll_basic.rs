//! `app/docs/text-roll/text-roll-basic.tsx` of ndekoui.

use crate::components::core::text_roll::TextRoll;
use dioxus::prelude::*;

#[component]
pub fn TextRollBasic() -> Element {
    rsx! {
        TextRoll { text: "ndekoui", class: "text-foreground text-4xl" }
    }
}
