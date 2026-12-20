//! The neutral card of ndekoui's Magic Card page, as
//! `app/docs/magic-card/magic-card-neutral.tsx` draws it.

use dioxus::prelude::*;
use ndekoui_dioxus::icons::ShieldCheckIcon;

use crate::components::core::magic_card::{MagicCard, MagicCardTint};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

#[component]
pub fn MagicCardNeutral() -> Element {
    rsx! {
        div { class: "w-full max-w-sm p-6",
            MagicCard {
                tint: MagicCardTint::Neutral,
                proximity: 160.0,
                class: "p-5",
                span { class: "keycap-3d text-muted-foreground flex size-9 items-center justify-center rounded-lg",
                    ShieldCheckIcon { class: "size-4" }
                }
                h3 { class: "mt-4 text-sm font-medium", "Two-step sign in" }
                p { class: "text-muted-foreground mt-1 text-[13px]",
                    "Ask for a code from an authenticator app each time someone signs in from a new device"
                }
                Button {
                    variant: ButtonVariant::Outline,
                    size: ButtonSize::Sm,
                    class: "mt-4",
                    "Turn on"
                }
            }
        }
    }
}
