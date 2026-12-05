use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
};
use ndekoui_leptos::use_prefers_reduced_motion;

use crate::components::core::motion_number::MotionNumber;
use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::popover::{Popover, PopoverContent, PopoverTrigger, Side};

struct Tip {
    title: &'static str,
    description: &'static str,
}

const TIPS: [Tip; 3] = [
    Tip {
        title: "Welcome to your dashboard",
        description: "This is your new workspace. Your projects, recent activity and settings all live here.",
    },
    Tip {
        title: "Quick actions",
        description: "Use the toolbar above to create a project, invite a teammate or open the settings.",
    },
    Tip {
        title: "Need help?",
        description: "The support icon in the top right corner opens the help center and the documentation.",
    },
];

const SWAP_TRANSITION: Transition = Transition::tween(0.15, CubicBezier::new(0.2, 0.0, 0.0, 1.0));

const TEXT_VARIANTS: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        blur: Some(2.0),
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        blur: Some(0.0),
        ..Target::NONE
    },
    exit: Target {
        opacity: Some(0.0),
        blur: Some(2.0),
        ..Target::NONE
    },
    transition: SWAP_TRANSITION,
    delay: 0.0,
    exit_transition: SWAP_TRANSITION,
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
    transition: SWAP_TRANSITION,
    delay: 0.0,
    exit_transition: SWAP_TRANSITION,
    exit_delay: 0.0,
};

fn text_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    TEXT_VARIANTS
}

fn next_label_of(is_last_tip: bool) -> &'static str {
    if is_last_tip {
        return "Start over";
    }
    "Next"
}

/// Short tips read one after another, then start over.
#[component]
pub fn Popover05() -> impl IntoView {
    let tip_index = RwSignal::new(0);
    let should_reduce_motion = use_prefers_reduced_motion();
    let text_variants = move || text_variants_of(should_reduce_motion.get());
    let tip_number = move || tip_index.get() + 1;
    let is_last_tip = move || tip_number() == TIPS.len();
    let next_label = move || next_label_of(is_last_tip());
    let swap = use_swap(
        Signal::derive(move || tip_index.get()),
        |tip_index: &usize| *tip_index,
    );
    let swap_motion = Signal::derive(text_variants);
    let swap_2 = use_swap(Signal::derive(next_label), |next_label: &&'static str| {
        *next_label
    });
    let swap_2_motion = Signal::derive(text_variants);
    let class = cn(&[&button_variants(
        ButtonVariant::Outline,
        ButtonSize::Default,
    )]);
    let tip_number_value = Signal::derive(move || tip_number() as f64);
    let text = TIPS.len();
    let show_next_tip = move |_| {
        if is_last_tip() {
            tip_index.set(0);
            return;
        }
        tip_index.set(tip_index.get_untracked() + 1);
    };
    view! {
        <Popover>
            <PopoverTrigger class=class>"Show tips"</PopoverTrigger>
            <PopoverContent side=Side::Top class="flex w-64 flex-col gap-3 p-3">
                <AnimatedSize content_class="relative flex" attr:aria-live="polite">
                    <For each=move || swap.rows() key=|row| row.key let:row>
                        <SwapRow tip_index=row.item presence=row.presence motion=swap_motion />
                    </For>
                </AnimatedSize>
                <div class="flex items-center justify-between gap-2">
                    <span class="text-muted-foreground flex text-xs tabular-nums">
                        <MotionNumber value=tip_number_value />
                        "/"
                        {text}
                    </span>
                    <Button
                        variant=ButtonVariant::Link
                        size=ButtonSize::Sm
                        on_click=show_next_tip
                        class="h-auto p-0 text-xs"
                    >
                        <For each=move || swap_2.rows() key=|row| row.key let:row>
                            <SwapRow2
                                next_label=row.item
                                presence=row.presence
                                motion=swap_2_motion
                            />
                        </For>
                    </Button>
                </div>
            </PopoverContent>
        </Popover>
    }
}

/// One value of the swap, entering and leaving its place.
#[component]
fn SwapRow(
    tip_index: usize,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    let tip = &TIPS[tip_index];
    let text = tip.title;
    let text_2 = tip.description;
    view! {
        <div class="flex flex-col gap-1" style=move || presence.style() node_ref=presence.node()>
            <p class="font-medium">{text}</p>
            <p class="text-muted-foreground text-xs">{text_2}</p>
        </div>
    }
}

/// One value of the swap, entering and leaving its place.
#[component]
fn SwapRow2(
    next_label: &'static str,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    view! {
        <span class="flex" style=move || presence.style() node_ref=presence.node()>
            {next_label}
        </span>
    }
}
