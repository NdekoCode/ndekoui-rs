//! `app/docs/text-scramble/text-scramble-in-view.tsx` of ndekoui.

use crate::components::core::text_scramble::TextScramble;
use dioxus::prelude::*;

#[component]
pub fn TextScrambleInView() -> Element {
    rsx! {
        div { class: "bg-card hairline-ring ring-border flex w-full max-w-xs flex-col gap-1 rounded-xl px-4 py-3 shadow-[0_1px_2px_rgb(0_0_0/0.04)]",
            TextScramble {
                text: "Release 4.2 is live",
                class: "text-foreground font-mono text-sm",
                start_on_view: true,
                stable_width: true,
                character_set: "0123456789ABCDEF",
            }
            TextScramble {
                text: "128 checks passed in 42 s",
                class: "text-muted-foreground font-mono text-xs",
                start_on_view: true,
                stable_width: true,
                delay: 0.4,
                character_set: "0123456789ABCDEF",
            }
        }
    }
}
