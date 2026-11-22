use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{ArrowRightIcon, EclipseIcon, XIcon};
use ndekoui_leptos::motion::{
    CubicBezier, Length, PresenceMotion, Target, Transition, use_presence,
};
use ndekoui_leptos::use_prefers_reduced_motion;

use crate::components::lib::recipes::FOCUS_RING;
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

/// A feature banner that folds away when dismissed.
#[component]
pub fn Banner05() -> impl IntoView {
    let is_visible = RwSignal::new(true);
    let should_reduce_motion = use_prefers_reduced_motion();
    let collapse_variants = move || collapse_variants_of(should_reduce_motion.get());
    let presence = use_presence(
        Signal::derive(move || is_visible.get()),
        Signal::derive(collapse_variants),
    );
    let class = cn(&[
        "group text-primary-ink inline-flex w-fit items-center gap-1 rounded-sm text-[13px] leading-5 font-medium whitespace-nowrap",
        FOCUS_RING,
    ]);
    let dismiss = move |_| is_visible.set(false);
    view! {
        <Show when=move || presence.is_mounted()>
            <div
                class="bg-primary/[0.06] hairline-ring ring-primary/15 dark:bg-primary/10 @container w-full overflow-hidden rounded-xl"
                style=move || presence.style()
                node_ref=presence.node()
            >
                <div class="flex gap-2 px-4 py-3">
                    <div class="flex grow gap-3">
                        <StatusOrb
                            tone=StatusOrbTone::Brand
                            size=StatusOrbSize::Sm
                            glyph=|| view! { <EclipseIcon stroke_width=2.25 /> }
                        />
                        <div class="flex grow flex-col justify-between gap-2 py-0.5 @xl:flex-row">
                            <p class="text-[13px] leading-5">
                                "Saved views are here: keep your filters and reopen them in one click."
                            </p>
                            <a href="#" class=class.clone()>
                                "Learn more"
                                <ArrowRightIcon
                                    class="size-4 opacity-60 transition-transform group-hover:translate-x-0.5"
                                />
                            </a>
                        </div>
                    </div>
                    <Button
                        variant=ButtonVariant::Ghost
                        size=ButtonSize::IconSm
                        class="-my-0.5 -me-2"
                        attr:aria-label="Dismiss banner"
                        on_click=dismiss
                    >
                        <XIcon class="opacity-60" />
                    </Button>
                </div>
            </div>
        </Show>
    }
}
