use leptos::html::Div;
use leptos::prelude::*;
use leptos::web_sys::Element;
use ndekoui_leptos::cn;
use ndekoui_leptos::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
};
use ndekoui_leptos::popover::{
    PopoverArrow, PopoverDescription, PopoverPopup, PopoverPortal, PopoverPositioner, PopoverTitle,
};
use ndekoui_leptos::use_prefers_reduced_motion;

use crate::components::core::motion_number::MotionNumber;
use crate::components::lib::recipes::POPUP_TRANSITION;
use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::popover::{
    OpenChangeReason, POPOVER_GLIDE, Popover, PopoverTrigger, Side,
};

struct TourStep {
    title: &'static str,
    description: &'static str,
}

const TOUR_STEPS: [TourStep; 4] = [
    TourStep {
        title: "Your workspace",
        description: "This is your new workspace. Your projects, recent activity and settings all live here.",
    },
    TourStep {
        title: "Quick actions",
        description: "Use the toolbar above to create a project, invite a teammate or open the settings.",
    },
    TourStep {
        title: "Help center",
        description: "The support icon in the top right corner opens the help center and the documentation.",
    },
    TourStep {
        title: "Command palette",
        description: "Press ⌘K to open the command palette, the arrow keys to move and Enter to run an action.",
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

const TILE: &str = "bg-foreground/[0.04] text-muted-foreground flex size-10 items-center justify-center rounded-lg text-[13px] font-medium tabular-nums";
const POPUP: &str =
    "surface-raised flex w-64 flex-col gap-3 rounded-xl p-3 text-[13px] outline-none";
const ARROW: &str = "flex fill-popover stroke-border transition-[left,top,opacity] duration-[250ms,250ms,150ms] ease-(--ease-out-strong) starting:opacity-0 data-[side=bottom]:-top-[6px] data-[side=top]:-bottom-[6px] data-[side=top]:rotate-180 data-[side=left]:-right-[9px] data-[side=left]:rotate-90 data-[side=right]:-left-[9px] data-[side=right]:-rotate-90";

fn text_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    TEXT_VARIANTS
}

fn next_label_of(is_last_step: bool) -> &'static str {
    if is_last_step {
        return "Start over";
    }
    "Next"
}

fn side_of(step_index: usize) -> Side {
    let is_left_column = step_index.is_multiple_of(2);
    if is_left_column {
        return Side::Left;
    }
    Side::Right
}

/// A product tour: a popover that walks from tile to tile, each step
/// anchored to its own tile.
#[component]
pub fn Popover09() -> impl IntoView {
    let step_index = RwSignal::new(0_usize);
    let tiles: [NodeRef<Div>; 4] = std::array::from_fn(|_| NodeRef::new());
    let should_reduce_motion = use_prefers_reduced_motion();
    let text_variants = Signal::derive(move || text_variants_of(should_reduce_motion.get()));
    let step_number = move || step_index.get() + 1;
    let is_last_step = move || step_number() == TOUR_STEPS.len();
    let side = Signal::derive(move || side_of(step_index.get()));
    let anchor = Signal::derive_local(move || {
        let index = step_index.get();
        let tile = tiles[index].get();
        tile.map(Element::from)
    });
    let step_swap = use_swap(
        Signal::derive(move || step_index.get()),
        |step_index: &usize| *step_index,
    );
    let label_swap = use_swap(Signal::derive(is_last_step), |is_last: &bool| *is_last);
    let restart_when_opening =
        Callback::new(move |(is_open, _reason): (bool, OpenChangeReason)| {
            if !is_open {
                return;
            }
            step_index.set(0);
        });
    let show_next_step = move |_| {
        if is_last_step() {
            step_index.set(0);
            return;
        }
        step_index.set(step_index.get_untracked() + 1);
    };
    let step_number_value = Signal::derive(move || step_number() as f64);
    let step_count = TOUR_STEPS.len();
    let trigger_class = cn(&[&button_variants(
        ButtonVariant::Outline,
        ButtonSize::Default,
    )]);
    let positioner_class = cn(&["z-50", POPOVER_GLIDE]);
    let popup_class = cn(&[POPUP, POPUP_TRANSITION]);
    let tile_views = TOUR_STEPS
        .iter()
        .enumerate()
        .map(|(index, _tour_step)| {
            let number = index + 1;
            view! {
                <div node_ref=tiles[index] class=TILE>
                    {number}
                </div>
            }
        })
        .collect_view();
    let arrow = move || {
        side.track();
        view! {
            <PopoverArrow class=ARROW>
                <svg width="12" height="6" viewBox="0 0 12 6" aria-hidden="true">
                    <path d="M0 6 6 0l6 6Z" stroke="none" />
                    <polyline points="0,6 6,0.5 12,6" fill="none" stroke-width="1" />
                </svg>
            </PopoverArrow>
        }
    };
    let positioner_class = StoredValue::new(positioner_class);
    let popup_class = StoredValue::new(popup_class);
    view! {
        <Popover on_open_change=restart_when_opening>
            <div class="flex flex-col items-center gap-4">
                <div class="grid grid-cols-2 gap-4">{tile_views}</div>
                <PopoverTrigger class=trigger_class>"Start tour"</PopoverTrigger>
            </div>
            <PopoverPortal>
                <PopoverPositioner
                    anchor=anchor
                    side=side
                    side_offset=10.0
                    class=positioner_class.get_value()
                >
                    <PopoverPopup class=popup_class.get_value()>
                        <AnimatedSize content_class="relative flex" attr:aria-live="polite">
                            <For each=move || step_swap.rows() key=|row| row.key let:row>
                                <StepRow
                                    step_index=row.item
                                    presence=row.presence
                                    motion=text_variants
                                />
                            </For>
                        </AnimatedSize>
                        <div class="flex items-center justify-between gap-2">
                            <span class="text-muted-foreground flex text-xs tabular-nums">
                                <MotionNumber value=step_number_value />
                                "/"
                                {step_count}
                            </span>
                            <Button
                                variant=ButtonVariant::Link
                                size=ButtonSize::Sm
                                on_click=show_next_step
                                class="h-auto p-0 text-xs"
                            >
                                <For each=move || label_swap.rows() key=|row| row.key let:row>
                                    <LabelRow
                                        is_last_step=row.item
                                        presence=row.presence
                                        motion=text_variants
                                    />
                                </For>
                            </Button>
                        </div>
                        {arrow}
                    </PopoverPopup>
                </PopoverPositioner>
            </PopoverPortal>
        </Popover>
    }
}

/// One step of the swap, entering and leaving its place.
#[component]
fn StepRow(
    step_index: usize,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    let step = &TOUR_STEPS[step_index];
    let title = step.title;
    let description = step.description;
    view! {
        <div class="flex flex-col gap-1" style=move || presence.style() node_ref=presence.node()>
            <PopoverTitle class="font-medium">{title}</PopoverTitle>
            <PopoverDescription class="text-muted-foreground text-xs">
                {description}
            </PopoverDescription>
        </div>
    }
}

/// One label of the next button, entering and leaving its place.
#[component]
fn LabelRow(
    is_last_step: bool,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    let label = next_label_of(is_last_step);
    view! {
        <span class="flex" style=move || presence.style() node_ref=presence.node()>
            {label}
        </span>
    }
}
