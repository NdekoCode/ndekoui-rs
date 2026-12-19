use leptos::prelude::*;
use ndekoui_leptos::motion::{PresenceMotion, Target, Transition, use_presence};
use ndekoui_leptos::{cn, use_prefers_reduced_motion};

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
pub fn PlanCard(
    plan: &'static Plan,
    #[prop(into)] volume: Signal<f64>,
    #[prop(into)] is_cheapest: Signal<bool>,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let price = Signal::derive(move || {
        let cost = cost_of(plan, volume.get());
        cost.round()
    });
    let base_price = format_price(plan.base_price);
    let included = format_volume(plan.included_requests);
    let rate = format_rate(plan.price_per_thousand);
    let base_line = format!("{base_price} base price");
    let included_line = format!("{included} requests included");
    let rate_line = format!("{rate} per 1,000 after that");
    let chip_motion = Signal::derive(move || chip_motion_for(should_reduce_motion.get()));
    let chip_presence = use_presence(is_cheapest, chip_motion);
    let card_class = move || {
        let surface = surface_of(is_cheapest.get());
        cn(&[CARD, surface])
    };
    let action_variant = Signal::derive(move || action_variant_of(is_cheapest.get()));
    view! {
        <article class=card_class>
            <Wash is_shown=is_cheapest />
            <div class="flex flex-col gap-1">
                <div class="flex min-h-5 items-center justify-between gap-2">
                    <h3 class="text-sm font-medium">{plan.name}</h3>
                    <Show when=move || chip_presence.is_mounted()>
                        <span
                            class="inline-flex"
                            style=move || chip_presence.style()
                            node_ref=chip_presence.node()
                        >
                            <Chip>"Cheapest for you"</Chip>
                        </span>
                    </Show>
                </div>
                <p class="text-muted-foreground text-[13px] text-pretty">{plan.summary}</p>
            </div>
            <p class="flex items-baseline gap-1.5">
                <MotionNumber value=price format=PRICE_FORMAT class="text-4xl font-semibold" />
                <span class="text-muted-foreground text-[13px]">"a month"</span>
            </p>
            <ul class="text-muted-foreground flex flex-col gap-1 text-xs tabular-nums">
                <li>{base_line}</li>
                <li>{included_line}</li>
                <li>{rate_line}</li>
            </ul>
            <Button size=ButtonSize::Lg variant=action_variant href="#" class="mt-auto">
                {plan.action}
            </Button>
        </article>
    }
}
