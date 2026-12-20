use dioxus::prelude::*;
use ndekoui_dioxus::icons::XIcon;
use ndekoui_dioxus::motion::use_presence;
use ndekoui_dioxus::use_prefers_reduced_motion;

use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::status_orb::{StatusOrb, StatusOrbSize, StatusOrbTone};

use self::parts::collapse::surface_collapse_of;

const TEXT_ACTION: &str = "h-auto px-0 text-[13px] leading-5";

/// A sent message with View and Undo as links.
#[component]
pub fn Notification10() -> Element {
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
                StatusOrb { tone: StatusOrbTone::Success, size: StatusOrbSize::Sm }
                div { class: "flex grow items-center justify-between gap-4",
                    p { class: "text-[13px] leading-5", "Message sent" }
                    div { class: "flex items-center gap-1.5 whitespace-nowrap",
                        Button {
                            variant: ButtonVariant::Link,
                            size: ButtonSize::Sm,
                            class: TEXT_ACTION,
                            "View"
                        }
                        span {
                            aria_hidden: "true",
                            class: "text-muted-foreground",
                            "·"
                        }
                        Button {
                            variant: ButtonVariant::Link,
                            size: ButtonSize::Sm,
                            class: TEXT_ACTION,
                            onclick: dismiss,
                            "Undo"
                        }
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
