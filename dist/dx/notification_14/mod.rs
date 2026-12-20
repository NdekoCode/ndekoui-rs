use dioxus::prelude::*;
use ndekoui_dioxus::icons::XIcon;
use ndekoui_dioxus::motion::use_presence;
use ndekoui_dioxus::use_prefers_reduced_motion;

use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::status_orb::{StatusOrb, StatusOrbTone};

use self::parts::collapse::surface_collapse_of;

/// Planned maintenance with a link to the status page.
#[component]
pub fn Notification14() -> Element {
    let mut is_visible = use_signal(|| true);
    let should_reduce_motion = use_prefers_reduced_motion();
    let leave_variants = surface_collapse_of(should_reduce_motion());
    let presence = use_presence(is_visible(), leave_variants);
    let dismiss = move |_| is_visible.set(false);
    rsx! {
        if presence.is_mounted() {
            div {
                role: "status",
                class: "surface-raised flex w-full max-w-100 items-start gap-3 overflow-hidden rounded-2xl p-4",
                style: presence.style(),
                "data-ndekoui-presence": presence.mark(),
                onmounted: move |event| presence.on_mounted(event),
                StatusOrb { tone: StatusOrbTone::Info }
                div { class: "flex grow flex-col gap-3 pt-1.5",
                    div { class: "flex flex-col gap-1 text-[13px] leading-5",
                        p { class: "font-medium", "Maintenance on Sunday" }
                        p { class: "text-muted-foreground",
                            "The workspace is read-only from 02:00 to 03:00 UTC while we upgrade the database."
                        }
                    }
                    div { class: "flex gap-2",
                        Button { size: ButtonSize::Sm, "View status page" }
                    }
                }
                Button {
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::IconSm,
                    aria_label: "Dismiss notification",
                    class: "text-muted-foreground -me-1.5 -mt-1.5",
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
