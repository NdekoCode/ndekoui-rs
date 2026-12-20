use dioxus::prelude::*;
use ndekoui_dioxus::icons::{ArrowRightIcon, UserRoundPlusIcon};

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use super::data::OPENING;

/// A seat nobody holds yet: the dashed slot is the one place in the grid
/// that invites an addition.
#[component]
pub fn OpeningCard() -> Element {
    rsx! {
        article { class: "hairline-border border-foreground/20 flex h-full flex-col items-start gap-4 rounded-xl border-dashed p-5",
            span { class: "keycap-3d text-muted-foreground flex size-12 items-center justify-center rounded-full",
                UserRoundPlusIcon {}
            }
            div { class: "flex flex-col gap-1",
                h3 { class: "text-sm font-medium", "{OPENING.title}" }
                p { class: "text-muted-foreground text-[13px] leading-5 text-pretty",
                    "{OPENING.text}"
                }
            }
            Button {
                variant: ButtonVariant::Outline,
                size: ButtonSize::Sm,
                href: OPENING.href,
                class: "mt-auto",
                "{OPENING.link_label}"
                ArrowRightIcon {}
            }
        }
    }
}
