use dioxus::prelude::*;
use ndekoui_dioxus::icons::XIcon;
use ndekoui_dioxus::motion::use_presence;
use ndekoui_dioxus::use_prefers_reduced_motion;

use crate::components::avatar::Avatar;
use crate::components::button::{Button, ButtonSize, ButtonVariant};

use self::parts::collapse::surface_collapse_of;

const LINK: &str = concat!(
    "text-foreground rounded-sm font-medium underline-offset-4 hover:underline ",
    "focus-visible:outline-none focus-visible:ring-[3px] focus-visible:ring-ring/25",
);

/// Who invited you to what, with Accept or Decline.
#[component]
pub fn Notification17() -> Element {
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
                Avatar { class: "size-9", seed: "Amara Okafor" }
                div { class: "flex grow flex-col gap-3",
                    div { class: "flex flex-col gap-1 text-[13px] leading-5",
                        p { class: "text-muted-foreground",
                            a { href: "#", class: LINK, "Amara Okafor" }
                            {" "}
                            "invited you to"
                            {" "}
                            a { href: "#", class: LINK, "Atlas Redesign" }
                            "."
                        }
                        p { class: "text-muted-foreground text-xs", "2 min ago" }
                    }
                    div { class: "flex gap-2",
                        Button { size: ButtonSize::Sm, onclick: dismiss, "Accept" }
                        Button {
                            size: ButtonSize::Sm,
                            variant: ButtonVariant::Outline,
                            onclick: dismiss,
                            "Decline"
                        }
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
