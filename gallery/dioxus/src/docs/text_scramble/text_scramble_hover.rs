//! `app/docs/text-scramble/text-scramble-hover.tsx` of ndekoui.

use crate::components::core::text_scramble::{TextScramble, TextScrambleAs};
use crate::components::ui::button::{Button, ButtonVariant};
use dioxus::prelude::*;

const LINKS: [&str; 4] = ["Docs", "Components", "Templates", "Change log"];

#[component]
pub fn TextScrambleHover() -> Element {
    rsx! {
        nav { "aria-label": "Site", class: "flex flex-wrap items-center gap-1",
            for label in LINKS {
                Button {
                    key: "{label}",
                    variant: ButtonVariant::Ghost,
                    href: "#",
                    class: "text-muted-foreground",
                    TextScramble {
                        text: label,
                        r#as: TextScrambleAs::Span,
                        trigger: false,
                        replay_on_hover: true,
                        stable_width: true,
                        duration: 0.4,
                        speed: 0.03,
                    }
                }
            }
        }
    }
}
