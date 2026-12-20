use dioxus::prelude::*;
use ndekoui_dioxus::icons::{RadioIcon, XIcon};
use ndekoui_dioxus::motion::use_presence;
use ndekoui_dioxus::use_prefers_reduced_motion;

use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::status_orb::{StatusOrb, StatusOrbTone};

use self::parts::collapse::surface_collapse_of;

/// An upcoming live event with a reminder button.
#[component]
pub fn Notification18() -> Element {
    let mut is_visible = use_signal(|| true);
    let should_reduce_motion = use_prefers_reduced_motion();
    let leave_variants = surface_collapse_of(should_reduce_motion());
    let presence = use_presence(is_visible(), leave_variants);
    let dismiss = move |_| is_visible.set(false);
    rsx! {
        if presence.is_mounted() {
            div {
                role: "status",
                class: "surface-raised flex w-full max-w-100 items-center gap-3 overflow-hidden rounded-2xl py-3 ps-4 pe-2",
                style: presence.style(),
                "data-ndekoui-presence": presence.mark(),
                onmounted: move |event| presence.on_mounted(event),
                StatusOrb {
                    tone: StatusOrbTone::Brand,
                    glyph: rsx! {
                        RadioIcon { stroke_width: 2.25 }
                    },
                }
                div { class: "flex grow items-center justify-between gap-4",
                    div { class: "flex flex-col gap-0.5",
                        p { class: "text-[13px] leading-5 font-medium", "Live in 27 hours" }
                        p { class: "text-muted-foreground text-xs", "November 20 at 8:00 PM" }
                    }
                    Button { size: ButtonSize::Sm, "Notify me" }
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
