use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::effect::{on_cleanup, start_interval, use_cleanup_effect};
use ndekoui_dioxus::icons::{LayoutGridIcon, ZapIcon};
use ndekoui_dioxus::motion::{
    CubicBezier, LayoutSlide, PresenceMotion, PresenceRow, Target, Transition, TravelGroup,
    use_layout_slide, use_row_presence, use_swap, use_travel, use_travel_group,
};
use ndekoui_dioxus::use_prefers_reduced_motion;

use crate::components::ui::avatar::Avatar;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::kbd::Kbd;
use crate::components::ui::switch::Switch;

use super::data::{BOARD, BoardCard, LANES, Lane, MOVING_CARD, PEOPLE, Person, RULE};

const MOVE_INTERVAL_MS: u64 = 2800;

const DONE_LANE_INDEX: usize = LANES.len() - 1;

const CARD_SPRING: Transition = Transition::spring(0.7, 0.12);

const INSTANT: Transition = Transition::Instant;

const SWAP_TRANSITION: Transition = Transition::tween(0.15, CubicBezier::new(0.2, 0.0, 0.0, 1.0));

const SWAP_VARIANTS: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        scale: Some(0.6),
        blur: Some(2.0),
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        scale: Some(1.0),
        blur: Some(0.0),
        ..Target::NONE
    },
    exit: Target {
        opacity: Some(0.0),
        scale: Some(0.6),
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

const CARD: &str = "bg-card dark:bg-foreground/[0.05] flex flex-col gap-2 rounded-lg p-2 shadow-[0_1px_2px_rgb(0_0_0/0.06)] sm:p-2.5";

const MOVING_CARD_LOOK: &str =
    "hairline-ring ring-primary/45 shadow-[0_10px_24px_-10px_rgb(0_0_0/0.22)]";

fn next_lane_index_of(index: usize) -> usize {
    let next = index + 1;
    next % LANES.len()
}

fn card_transition_of(should_reduce_motion: bool) -> Transition {
    if should_reduce_motion {
        return INSTANT;
    }
    CARD_SPRING
}

fn swap_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    SWAP_VARIANTS
}

fn lane_count_of(card_count: usize, holds_moving_card: bool) -> usize {
    if holds_moving_card {
        return card_count + 1;
    }
    card_count
}

fn rule_status_of(has_rule_run: bool) -> &'static str {
    if has_rule_run {
        return RULE.done;
    }
    RULE.waiting
}

fn moving_look_of(is_moving: bool) -> &'static str {
    if is_moving {
        return MOVING_CARD_LOOK;
    }
    ""
}

#[component]
fn PersonAvatar(person: Person, class: &'static str) -> Element {
    rsx! {
        Avatar {
            class,
            seed: person.name,
            role: "img",
            aria_label: person.name,
        }
    }
}

#[component]
fn BoardCardView(card: BoardCard, #[props(default)] is_moving: bool) -> Element {
    let class = cn(&[CARD, moving_look_of(is_moving)]);
    rsx! {
        div { class,
            p { class: "line-clamp-2 text-xs leading-snug font-medium sm:text-[13px]",
                "{card.title}"
            }
            div { class: "flex items-center justify-between gap-1",
                Badge {
                    variant: BadgeVariant::Secondary,
                    class: "text-muted-foreground",
                    "{card.label}"
                }
                PersonAvatar { person: card.owner, class: "hidden size-5 sm:inline-flex" }
            }
        }
    }
}

#[component]
fn BoardHeader() -> Element {
    rsx! {
        div { class: "flex items-center gap-2.5 px-3 pt-3 sm:px-4 sm:pt-4",
            span { class: "gem-plate flex size-6 items-center justify-center rounded-md [--gem:var(--primary)]",
                LayoutGridIcon { class: "size-3.5" }
            }
            p { class: "text-sm font-medium", "{BOARD.title}" }
            Badge {
                variant: BadgeVariant::Secondary,
                class: "text-muted-foreground hidden sm:inline-flex",
                "{BOARD.week}"
            }
            div { class: "ms-auto flex -space-x-1.5",
                for person in PEOPLE.iter() {
                    PersonAvatar {
                        key: "{person.name}",
                        person: *person,
                        class: "ring-card size-6 ring-2",
                    }
                }
            }
        }
    }
}

/// One status of the rule, entering and leaving its place.
#[component]
fn StatusRow(status: &'static str, presence: PresenceRow, motion: PresenceMotion) -> Element {
    let presence = use_row_presence(presence, motion);
    rsx! {
        p {
            class: "text-muted-foreground truncate text-xs",
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            "{status}"
        }
    }
}

#[component]
fn RuleCard(has_rule_run: bool) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let status = rule_status_of(has_rule_run);
    let swap = use_swap(&status, |status: &&'static str| *status);
    let swap_rows = swap.rows();
    let swap_variants = swap_variants_of(should_reduce_motion());
    rsx! {
        div { class: "surface-raised motion-safe:animate-float absolute right-4 -bottom-6 hidden w-64 items-center gap-3 rounded-xl p-3 sm:flex lg:right-8",
            span { class: "keycap-3d text-muted-foreground flex size-8 shrink-0 items-center justify-center rounded-lg",
                ZapIcon {}
            }
            div { class: "flex min-w-0 flex-1 flex-col gap-0.5",
                p { class: "truncate text-[13px] font-medium", "{RULE.trigger}" }
                for row in swap_rows {
                    StatusRow {
                        key: "{row.key}",
                        status: row.item,
                        presence: row.presence,
                        motion: swap_variants,
                    }
                }
            }
            Switch { default_checked: true, aria_label: "Rule is on" }
        }
    }
}

/// The moving card, which travels from the lane it left to the one that
/// holds it, as motion's `layoutId`.
#[component]
fn MovingCard(group: TravelGroup, transition: Transition) -> Element {
    let travel = use_travel(group, transition);
    rsx! {
        div {
            class: "relative z-10",
            "data-ndekoui-travel": travel.mark(),
            onmounted: move |event| travel.on_mounted(event),
            BoardCardView { card: MOVING_CARD, is_moving: true }
        }
    }
}

#[component]
fn LaneColumn(
    lane: &'static Lane,
    holds_moving_card: bool,
    group: TravelGroup,
    slide: LayoutSlide,
    transition: Transition,
) -> Element {
    let count = lane_count_of(lane.cards.len(), holds_moving_card);
    rsx! {
        div { class: "bg-foreground/[0.03] flex min-w-0 flex-col gap-2 rounded-lg p-1.5 sm:p-2",
            div { class: "flex items-center justify-between gap-1 px-1 pt-0.5",
                span { class: "truncate text-xs font-medium", "{lane.title}" }
                Kbd { "{count}" }
            }
            if holds_moving_card {
                MovingCard { group, transition }
            }
            for card in lane.cards.iter() {
                div {
                    key: "{card.id}",
                    "data-ndekoui-slide-item": slide.mark(),
                    onmounted: move |event| slide.on_mounted(event),
                    BoardCardView { card: *card }
                }
            }
        }
    }
}

/// A planning board whose card moves on to the next lane every few
/// seconds, the cards around it sliding to their new places, and the rule
/// card that posts once the card reaches Done. Still under reduced motion.
#[component]
pub fn BoardStage() -> Element {
    let mut moving_lane_index = use_signal(|| 0_usize);
    let should_reduce_motion = use_prefers_reduced_motion();
    let reduce = should_reduce_motion();
    let card_transition = card_transition_of(reduce);
    let current_lane_index = moving_lane_index();
    let has_rule_run = current_lane_index == DONE_LANE_INDEX;
    let group = use_travel_group();
    let slide = use_layout_slide();
    let layout = current_lane_index.to_string();
    // Before the render changes the page, the cards measure where they stand.
    slide.follow(&layout, &card_transition, reduce);
    use_cleanup_effect(move || {
        if should_reduce_motion() {
            return;
        }
        let move_card = move || {
            let next = next_lane_index_of(*moving_lane_index.peek());
            moving_lane_index.set(next);
        };
        let interval = start_interval(move_card, MOVE_INTERVAL_MS);
        on_cleanup(move || interval.clear());
    });
    rsx! {
        div {
            inert: true,
            "aria-hidden": "true",
            class: "bg-foreground/[0.025] relative rounded-2xl p-3 pb-10 sm:p-6 sm:pb-12",
            div { class: "bg-card hairline-ring ring-border dark:bg-foreground/[0.03] flex flex-col gap-3 rounded-xl shadow-[0_1px_2px_rgb(0_0_0/0.04),0_12px_32px_-16px_rgb(0_0_0/0.12)] sm:gap-4",
                BoardHeader {}
                div { class: "grid grid-cols-3 gap-2 px-2 pb-2 sm:gap-3 sm:px-4 sm:pb-4",
                    for (index, lane) in LANES.iter().enumerate() {
                        LaneColumn {
                            key: "{lane.id}",
                            lane,
                            holds_moving_card: index == current_lane_index,
                            group,
                            slide,
                            transition: card_transition,
                        }
                    }
                }
            }
            RuleCard { has_rule_run }
        }
    }
}
