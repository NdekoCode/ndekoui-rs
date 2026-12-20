use dioxus::prelude::*;
use ndekoui_dioxus::icons::XIcon;
use ndekoui_dioxus::motion::use_presence;
use ndekoui_dioxus::use_prefers_reduced_motion;

use crate::components::button::{Button, ButtonSize, ButtonVariant};

use self::parts::collapse::surface_collapse_of;

/// A consent notice where declining is as easy as accepting.
#[component]
pub fn Notification15() -> Element {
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
                div { class: "flex grow flex-col gap-3",
                    div { class: "flex flex-col gap-1 text-[13px] leading-5",
                        p { class: "font-medium", "We value your privacy" }
                        p { class: "text-muted-foreground",
                            "We use cookies to keep you signed in and to learn what to improve. You can refuse the ones that are not essential."
                        }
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
