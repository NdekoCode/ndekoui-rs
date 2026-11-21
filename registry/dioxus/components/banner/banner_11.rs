use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::MailIcon;

use crate::components::lib::recipes::FOCUS_RING;
use crate::components::ui::status_orb::{StatusOrb, StatusOrbSize, StatusOrbTone};

/// A centred line that invites a newsletter subscription.
#[component]
pub fn Banner11() -> Element {
    let class = cn(&[
        "text-primary-ink rounded-sm font-medium underline underline-offset-4 hover:no-underline",
        FOCUS_RING,
    ]);
    rsx! {
        div { class: "bg-card hairline-ring ring-border w-full rounded-xl px-4 py-2.5 shadow-[0_1px_2px_rgb(0_0_0/0.04)]",
            div { class: "flex items-center justify-center gap-3",
                StatusOrb {
                    tone: StatusOrbTone::Brand,
                    size: StatusOrbSize::Sm,
                    glyph: rsx! {
                        MailIcon { stroke_width: 2.25 }
                    },
                }
                p { class: "text-[13px]",
                    "Subscribe to our newsletter and get 10% off your first order"
                    {" "}
                    span {
                        class: "text-muted-foreground mx-1",
                        aria_hidden: "true",
                        "·"
                    }
                    {" "}
                    a { href: "#", class, "Subscribe" }
                }
            }
        }
    }
}
