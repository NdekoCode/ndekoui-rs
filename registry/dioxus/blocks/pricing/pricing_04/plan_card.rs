use dioxus::prelude::*;
use ndekoui_dioxus::motion::{PresenceMotion, Target, Transition, use_presence};
use ndekoui_dioxus::{cn, use_prefers_reduced_motion};

use crate::components::core::motion_number::MotionNumber;
use crate::components::lib::motion_presets::EASE_OUT_STRONG;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chip::Chip;
use crate::components::ui::wash::Wash;

use super::data::Plan;
use super::volume_model::{PRICE_FORMAT, cost_of, format_price, format_rate, format_volume};

const CARD: &str = "relative isolate flex flex-col gap-5 rounded-xl p-5 transition-[translate,box-shadow] duration-300 ease-(--ease-out-strong)";

const RESTING_SURFACE: &str = "bg-card hairline-ring ring-border shadow-[0_1px_2px_rgb(0_0_0/0.04)] dark:bg-foreground/[0.03]";

const LIFTED_SURFACE: &str = "surface-brand -translate-y-1";

const CHIP_SHOWN: Target = Target {
    opacity: Some(1.0),
    scale: Some(1.0),
    ..Target::NONE
};

const CHIP_HIDDEN: Target = Target {
    opacity: Some(0.0),
    scale: Some(0.95),
    ..Target::NONE
};

const CHIP_FADE: Target = Target {
    opacity: Some(0.0),
    ..Target::NONE
};

const CHIP_TRANSITION: Transition = Transition::tween(0.18, EASE_OUT_STRONG);

const fn chip_motion_of(hidden: Target) -> PresenceMotion {
    PresenceMotion {
        initial: hidden,
        animate: CHIP_SHOWN,
        exit: hidden,
        transition: CHIP_TRANSITION,
        delay: 0.0,
        exit_transition: CHIP_TRANSITION,
        exit_delay: 0.0,
    }
}

const CHIP_MOTION: PresenceMotion = chip_motion_of(CHIP_HIDDEN);

const CHIP_FADE_MOTION: PresenceMotion = chip_motion_of(CHIP_FADE);

fn surface_of(is_cheapest: bool) -> &'static str {
    if is_cheapest {
        return LIFTED_SURFACE;
    }
    RESTING_SURFACE
}

fn action_variant_of(is_cheapest: bool) -> ButtonVariant {
    if is_cheapest {
        return ButtonVariant::Default;
    }
    ButtonVariant::Outline
}

fn chip_motion_for(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return CHIP_FADE_MOTION;
    }
    CHIP_MOTION
}

/// One plan priced for the volume of the sentence; the cheapest one lifts
/// out of the row.
#[component]
pub fn PlanCard(plan: &'static Plan, volume: f64, is_cheapest: bool) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let cost = cost_of(plan, volume);
    let price = cost.round();
    let base_price = format_price(plan.base_price);
    let included = format_volume(plan.included_requests);
    let rate = format_rate(plan.price_per_thousand);
    let chip_motion = chip_motion_for(should_reduce_motion());
    let chip_presence = use_presence(is_cheapest, chip_motion);
    let surface = surface_of(is_cheapest);
    let card_class = cn(&[CARD, surface]);
    rsx! {
        article { class: card_class,
            Wash { is_shown: is_cheapest }
            div { class: "flex flex-col gap-1",
                div { class: "flex min-h-5 items-center justify-between gap-2",
                    h3 { class: "text-sm font-medium", "{plan.name}" }
                    if chip_presence.is_mounted() {
                        span {
                            class: "inline-flex",
                            style: chip_presence.style(),
                            "data-ndekoui-presence": chip_presence.mark(),
                            onmounted: move |event| chip_presence.on_mounted(event),
                            Chip { "Cheapest for you" }
                        }
                    }
                }
                p { class: "text-muted-foreground text-[13px] text-pretty", "{plan.summary}" }
            }
            p { class: "flex items-baseline gap-1.5",
                MotionNumber {
                    value: price,
                    format: PRICE_FORMAT,
                    class: "text-4xl font-semibold",
                }
                span { class: "text-muted-foreground text-[13px]", "a month" }
            }
            ul { class: "text-muted-foreground flex flex-col gap-1 text-xs tabular-nums",
                li { "{base_price} base price" }
                li { "{included} requests included" }
                li { "{rate} per 1,000 after that" }
            }
            Button {
                size: ButtonSize::Lg,
                variant: action_variant_of(is_cheapest),
                href: "#",
                class: "mt-auto",
                "{plan.action}"
            }
        }
    }
}
