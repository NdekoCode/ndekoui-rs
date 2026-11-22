use dioxus::prelude::*;
use ndekoui_dioxus::icons::{EclipseIcon, XIcon};
use ndekoui_dioxus::motion::{
    CubicBezier, Length, PresenceMotion, Target, Transition, use_presence,
};
use ndekoui_dioxus::use_prefers_reduced_motion;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::status_orb::{StatusOrb, StatusOrbSize, StatusOrbTone};

const COLLAPSE_TRANSITION: Transition =
    Transition::tween(0.2, CubicBezier::new(0.2, 0.0, 0.0, 1.0));

const DISMISS_TRANSITION: Transition =
    Transition::tween(0.15, CubicBezier::new(0.2, 0.0, 0.0, 1.0));

const COLLAPSE_VARIANTS: PresenceMotion = PresenceMotion {
    initial: Target {
        height: Some(Length::Px(0.0)),
        opacity: Some(0.0),
        ..Target::NONE
    },
    animate: Target {
        height: Some(Length::Auto),
        opacity: Some(1.0),
        ..Target::NONE
    },
    exit: Target {
        height: Some(Length::Px(0.0)),
        opacity: Some(0.0),
        ..Target::NONE
    },
    transition: COLLAPSE_TRANSITION,
    delay: 0.0,
    exit_transition: DISMISS_TRANSITION,
    exit_delay: 0.0,
};

const FADE_VARIANTS: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        ..Target::NONE
    },
    exit: Target {
        opacity: Some(0.0),
        ..Target::NONE
    },
    transition: COLLAPSE_TRANSITION,
    delay: 0.0,
    exit_transition: DISMISS_TRANSITION,
    exit_delay: 0.0,
};

fn collapse_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    COLLAPSE_VARIANTS
}

/// A download button next to a learn more link.
#[component]
pub fn Banner07() -> Element {
    let mut is_visible = use_signal(|| true);
    let should_reduce_motion = use_prefers_reduced_motion();
    let collapse_variants = collapse_variants_of(should_reduce_motion());
    let presence = use_presence(is_visible(), collapse_variants);
    let dismiss = move |_| is_visible.set(false);
    rsx! {
        if presence.is_mounted() {
            div {
                class: "bg-primary/[0.06] hairline-ring ring-primary/15 dark:bg-primary/10 @container w-full overflow-hidden rounded-xl",
                style: presence.style(),
                "data-ndekoui-presence": presence.mark(),
                onmounted: move |event| presence.on_mounted(event),
                div { class: "flex gap-2 px-4 py-3 @xl:items-center @xl:py-2",
                    div { class: "flex grow gap-3 @xl:items-center",
                        StatusOrb {
                            tone: StatusOrbTone::Brand,
                            size: StatusOrbSize::Sm,
                            glyph: rsx! {
                                EclipseIcon { stroke_width: 2.25 }
                            },
                        }
                        div { class: "flex grow flex-col justify-between gap-3 @xl:flex-row @xl:items-center",
                            p { class: "py-0.5 text-[13px] leading-5",
                                "The desktop app is ready. Download it to keep working offline."
                            }
                            div { class: "flex flex-wrap gap-2",
                                Button { size: ButtonSize::Sm, "Download" }
                                Button {
                                    variant: ButtonVariant::Link,
                                    size: ButtonSize::Sm,
                                    href: "#",
                                    "Learn more"
                                }
                            }
                        }
                    }
                    Button {
                        variant: ButtonVariant::Ghost,
                        size: ButtonSize::IconSm,
                        class: "-my-0.5 -me-2 @xl:my-0",
                        aria_label: "Dismiss banner",
                        onclick: dismiss,
                        XIcon { class: "opacity-60" }
                    }
                }
            }
        }
    }
}
