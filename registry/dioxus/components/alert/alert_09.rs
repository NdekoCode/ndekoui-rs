use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::ArrowRightIcon;

use crate::components::lib::recipes::FOCUS_RING;
use crate::components::ui::status_orb::{StatusOrb, StatusOrbSize, StatusOrbTone};

/// A warning card with a link that leads to the fix.
#[component]
pub fn Alert09() -> Element {
    let class = cn(&[
        "group text-primary-ink inline-flex items-center gap-1 rounded-sm text-[13px] leading-5 font-medium whitespace-nowrap",
        FOCUS_RING,
    ]);
    rsx! {
        div {
            role: "alert",
            class: "bg-card hairline-ring ring-border flex items-start gap-3 rounded-xl px-4 py-2.5 shadow-[0_1px_2px_rgb(0_0_0/0.04)]",
            StatusOrb { tone: StatusOrbTone::Warning, size: StatusOrbSize::Sm }
            div { class: "flex grow justify-between gap-3 py-0.5",
                p { class: "text-[13px] leading-5", "Some details are missing from your profile." }
                a { href: "#", class,
                    "Complete profile"
                    ArrowRightIcon { class: "size-4 opacity-60 transition-transform group-hover:translate-x-0.5" }
                }
            }
        }
    }
}
