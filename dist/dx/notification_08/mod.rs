use dioxus::prelude::*;
use ndekoui_dioxus::icons::{ArrowRightIcon, XIcon};
use ndekoui_dioxus::motion::use_presence;
use ndekoui_dioxus::use_prefers_reduced_motion;

use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::status_orb::{StatusOrb, StatusOrbSize, StatusOrbTone};

use self::parts::collapse::surface_collapse_of;

const LINK: &str = concat!(
    "group text-primary-ink inline-flex items-center gap-1 rounded-sm text-[13px] leading-5 font-medium whitespace-nowrap ",
    "focus-visible:outline-none focus-visible:ring-[3px] focus-visible:ring-ring/25",
);

/// The info notice with a link to read more.
#[component]
pub fn Notification08() -> Element {
    let mut is_visible = use_signal(|| true);
    let should_reduce_motion = use_prefers_reduced_motion();
    let leave_variants = surface_collapse_of(should_reduce_motion());
    let presence = use_presence(is_visible(), leave_variants);
    let dismiss = move |_| is_visible.set(false);
    rsx! {
        if presence.is_mounted() {
            div {
                role: "status",
                class: "surface-raised flex w-full max-w-100 items-center gap-3 overflow-hidden rounded-2xl py-2.5 ps-3.5 pe-2",
                style: presence.style(),
                "data-ndekoui-presence": presence.mark(),
                onmounted: move |event| presence.on_mounted(event),
                StatusOrb { tone: StatusOrbTone::Info, size: StatusOrbSize::Sm }
                div { class: "flex grow items-center justify-between gap-4",
                    p { class: "text-[13px] leading-5",
                        "Billing moves to the first of each month from June."
                    }
                    a { href: "#", class: LINK,
                        "Learn more"
                        ArrowRightIcon { class: "size-4 opacity-60 transition-transform group-hover:translate-x-0.5" }
                    }
                }
                Button {
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::IconSm,
                    aria_label: "Dismiss notification",
                    class: "text-muted-foreground",
                    onclick: dismiss,
                    XIcon {
                    }
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
