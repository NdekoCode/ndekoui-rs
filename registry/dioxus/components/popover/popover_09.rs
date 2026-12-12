use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
};
use ndekoui_dioxus::popover::{
    PopoverArrow, PopoverDescription, PopoverPopup, PopoverPortal, PopoverPositioner, PopoverTitle,
};
use ndekoui_dioxus::position::{Anchor, use_anchor};
use ndekoui_dioxus::use_prefers_reduced_motion;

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
pub fn Popover09() -> Element {
    let mut step_index = use_signal(|| 0_usize);
    let tile_anchors: [Anchor; 4] = [use_anchor(), use_anchor(), use_anchor(), use_anchor()];
    let should_reduce_motion = use_prefers_reduced_motion();
    let text_variants = text_variants_of(should_reduce_motion());
    let current_step = step_index();
    let step_number = current_step + 1;
    let is_last_step = step_number == TOUR_STEPS.len();
    let side = side_of(current_step);
    let anchor = tile_anchors[current_step];
    let step_swap = use_swap(&current_step, |step_index: &usize| *step_index);
    let step_rows = step_swap.rows();
    let label_swap = use_swap(&is_last_step, |is_last: &bool| *is_last);
    let label_rows = label_swap.rows();
    let restart_when_opening = move |(is_open, _reason): (bool, OpenChangeReason)| {
        if !is_open {
            return;
        }
        step_index.set(0);
    };
    let show_next_step = move |_| {
        if is_last_step {
            step_index.set(0);
            return;
        }
        step_index.set(current_step + 1);
    };
    let step_number_value = step_number as f64;
    let step_count = TOUR_STEPS.len();
    let trigger_class = cn(&[&button_variants(
        ButtonVariant::Outline,
        ButtonSize::Default,
    )]);
    let positioner_class = cn(&["z-50", POPOVER_GLIDE]);
    let popup_class = cn(&[POPUP, POPUP_TRANSITION]);
    let side_key = side.as_str();
    rsx! {
        Popover { on_open_change: restart_when_opening,
            div { class: "flex flex-col items-center gap-4",
                div { class: "grid grid-cols-2 gap-4",
                    for (index, tile_anchor) in tile_anchors.into_iter().enumerate() {
                        div {
                            key: "{index}",
                            "data-ndekoui-anchor": tile_anchor.mark(),
                            onmounted: move |event| tile_anchor.on_mounted(event),
                            class: TILE,
                            "{index + 1}"
                        }
                    }
                }
                PopoverTrigger { class: trigger_class, "Start tour" }
            }
            PopoverPortal {
                PopoverPositioner {
                    anchor,
                    side,
                    side_offset: 10.0,
                    class: positioner_class,
                    PopoverPopup { class: popup_class,
                        AnimatedSize {
                            content_class: "relative flex",
                            aria_live: "polite",
                            for row in step_rows {
                                StepRow {
                                    key: "{row.key}",
                                    step_index: row.item,
                                    presence: row.presence,
                                    motion: text_variants,
                                }
                            }
                        }
                        div { class: "flex items-center justify-between gap-2",
                            span { class: "text-muted-foreground flex text-xs tabular-nums",
                                MotionNumber { value: step_number_value }
                                "/"
                                "{step_count}"
                            }
                            Button {
                                variant: ButtonVariant::Link,
                                size: ButtonSize::Sm,
                                onclick: show_next_step,
                                class: "h-auto p-0 text-xs",
                                for row in label_rows {
                                    LabelRow {
                                        key: "{row.key}",
                                        is_last_step: row.item,
                                        presence: row.presence,
                                        motion: text_variants,
                                    }
                                }
                            }
                        }
                        for arrow_side in [side_key] {
                            PopoverArrow { key: "{arrow_side}", class: ARROW,
                                svg {
                                    width: "12",
                                    height: "6",
                                    "viewBox": "0 0 12 6",
                                    "aria-hidden": "true",
                                    path { "d": "M0 6 6 0l6 6Z", stroke: "none" }
                                    polyline {
                                        points: "0,6 6,0.5 12,6",
                                        fill: "none",
                                        "stroke-width": "1",
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

/// One step of the swap, entering and leaving its place.
#[component]
fn StepRow(step_index: usize, presence: PresenceRow, motion: PresenceMotion) -> Element {
    let presence = use_row_presence(presence, motion);
    let step = &TOUR_STEPS[step_index];
    rsx! {
        div {
            class: "flex flex-col gap-1",
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            PopoverTitle { class: "font-medium", "{step.title}" }
            PopoverDescription { class: "text-muted-foreground text-xs", "{step.description}" }
        }
    }
}

/// One label of the next button, entering and leaving its place.
#[component]
fn LabelRow(is_last_step: bool, presence: PresenceRow, motion: PresenceMotion) -> Element {
    let presence = use_row_presence(presence, motion);
    let label = next_label_of(is_last_step);
    rsx! {
        span {
            class: "flex",
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            "{label}"
        }
    }
}
