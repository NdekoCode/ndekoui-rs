use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{ArrowLeftIcon, ArrowRightIcon};
use ndekoui_dioxus::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
};
use ndekoui_dioxus::use_prefers_reduced_motion;

use crate::components::core::motion_number::MotionNumber;
use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::popover::{Popover, PopoverContent, PopoverTrigger, Side};

struct Tip {
    title: &'static str,
    description: &'static str,
}

const TIPS: [Tip; 5] = [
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
    Tip {
        title: "Keyboard shortcuts",
        description: "Press ⌘K to open the command palette, the arrow keys to move and Enter to run an action.",
    },
    Tip {
        title: "Stay updated",
        description: "Turn on notifications to hear about your projects, your team and the deadlines that matter.",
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

/// Tips with previous and next buttons and a step count.
#[component]
pub fn Popover06() -> Element {
    let mut tip_index = use_signal(|| 0);
    let should_reduce_motion = use_prefers_reduced_motion();
    let text_variants = text_variants_of(should_reduce_motion());
    let tip_number = tip_index() + 1;
    let is_first_tip = tip_index() == 0;
    let is_last_tip = tip_number == TIPS.len();
    let swap = use_swap(&tip_index(), |tip_index: &usize| *tip_index);
    let swap_rows = swap.rows();
    let class = cn(&[&button_variants(
        ButtonVariant::Outline,
        ButtonSize::Default,
    )]);
    let tip_number_value = tip_number as f64;
    let text = TIPS.len();
    let show_previous_tip = move |_| {
        if is_first_tip {
            return;
        }
        tip_index.set(tip_index() - 1);
    };
    let show_next_tip = move |_| {
        if is_last_tip {
            return;
        }
        tip_index.set(tip_index() + 1);
    };
    rsx! {
        Popover {
            PopoverTrigger { class, "Quick tour" }
            PopoverContent { side: Side::Top, class: "flex w-64 flex-col gap-3 p-3",
                AnimatedSize { content_class: "relative flex", aria_live: "polite",
                    for row in swap_rows {
                        SwapRow {
                            key: "{row.key}",
                            tip_index: row.item,
                            presence: row.presence,
                            motion: text_variants,
                        }
                    }
                }
                div { class: "flex items-center justify-between gap-2",
                    span { class: "text-muted-foreground flex text-xs tabular-nums",
                        MotionNumber { value: tip_number_value }
                        "/"
                        "{text}"
                    }
                    div { class: "flex gap-0.5",
                        Button {
                            variant: ButtonVariant::Ghost,
                            size: ButtonSize::IconSm,
                            onclick: show_previous_tip,
                            disabled: is_first_tip,
                            focusable_when_disabled: true,
                            aria_label: "Previous tip",
                            ArrowLeftIcon {
                            }
                        }
                        Button {
                            variant: ButtonVariant::Ghost,
                            size: ButtonSize::IconSm,
                            onclick: show_next_tip,
                            disabled: is_last_tip,
                            focusable_when_disabled: true,
                            aria_label: "Next tip",
                            ArrowRightIcon {
                            }
                        }
                    }
                }
            }
        }
    }
}

/// One value of the swap, entering and leaving its place.
#[component]
fn SwapRow(tip_index: usize, presence: PresenceRow, motion: PresenceMotion) -> Element {
    let presence = use_row_presence(presence, motion);
    let tip = &TIPS[tip_index];
    rsx! {
        div {
            class: "flex flex-col gap-1",
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            p { class: "font-medium", "{tip.title}" }
            p { class: "text-muted-foreground text-xs", "{tip.description}" }
        }
    }
}
