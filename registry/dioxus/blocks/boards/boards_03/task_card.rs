use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::dnd::use_draggable;
use ndekoui_dioxus::motion::{
    CubicBezier, LayoutSlide, PresenceMotion, SpringOptions, Target, Transition, TravelGroup,
    use_position_travel, use_presence,
};
use ndekoui_dioxus::use_prefers_reduced_motion;

use crate::components::ui::avatar::Avatar;

use super::data::{Card, LaneId};
use super::session::{column_of, lane_name_of, person_of};

const CARD_SURFACE: &str = "bg-card hairline-ring ring-border rounded-lg shadow-[0_1px_2px_rgb(0_0_0/0.04)] dark:bg-foreground/[0.04]";

const CARD_GRIP: &str = "focus-visible:ring-ring/25 cursor-grab touch-manipulation outline-none select-none focus-visible:ring-[3px] active:cursor-grabbing";

const EMPTY_SEAT: &str = "border-foreground/25 size-5 shrink-0 rounded-full border border-dashed";

/// motion's own transition for an opacity that names none.
pub const OPACITY_DEFAULT: Transition =
    Transition::tween(0.3, CubicBezier::new(0.25, 0.1, 0.35, 1.0));

/// motion's own spring for a position that names no transition.
const POSITION_DEFAULT: Transition = Transition::Spring(SpringOptions::physical(500.0, 25.0, 1.0));

const ARRIVAL: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        y: Some(4.0),
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        y: Some(0.0),
        opacity_transition: Some(OPACITY_DEFAULT),
        ..Target::NONE
    },
    exit: Target {
        opacity: Some(0.0),
        y: Some(4.0),
        ..Target::NONE
    },
    transition: POSITION_DEFAULT,
    delay: 0.0,
    exit_transition: POSITION_DEFAULT,
    exit_delay: 0.0,
};

const ARRIVAL_FADE: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        ..Target::NONE
    },
    ..ARRIVAL
};

const LIFT: Transition = Transition::spring(0.25, 0.0);

const AT_REST: Target = Target {
    scale: Some(1.0),
    ..Target::NONE
};

const LIFTED: PresenceMotion = PresenceMotion {
    initial: AT_REST,
    animate: Target {
        scale: Some(1.02),
        ..Target::NONE
    },
    exit: AT_REST,
    transition: LIFT,
    delay: 0.0,
    exit_transition: LIFT,
    exit_delay: 0.0,
};

const STILL: PresenceMotion = PresenceMotion {
    animate: AT_REST,
    transition: Transition::Instant,
    exit_transition: Transition::Instant,
    ..LIFTED
};

/// What a card needs to move: its layout group, as the `LayoutGroup`; the
/// slide of the cards that stay; and the travel's transition.
#[derive(Clone, Copy, PartialEq)]
pub struct CardMotion {
    pub group: TravelGroup,
    pub slide: LayoutSlide,
    pub travel: Transition,
}

fn first_name_of(name: &str) -> &str {
    let mut words = name.split(' ');
    words.next().unwrap_or_default()
}

fn card_label_of(card: &Card) -> String {
    let column = column_of(card.column).name;
    let holder = lane_name_of(card.assignee);
    format!("{} {}, {holder}, in {column}", card.number, card.title)
}

/// A card added here arrives once; every other card is already there,
/// whatever the view.
fn arrival_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return ARRIVAL_FADE;
    }
    ARRIVAL
}

fn lift_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return STILL;
    }
    LIFTED
}

fn dragging_class_of(is_dragging: bool) -> &'static str {
    if is_dragging {
        return "opacity-40";
    }
    ""
}

/// Shown from the first render, or, for an element that enters, once the
/// page has it.
fn use_shown_after_mount(enters: bool) -> bool {
    let mut is_shown = use_signal(move || !enters);
    // Effects run once the page has the render, and never on the server.
    use_effect(move || is_shown.set(true));
    is_shown()
}

/// Nobody holds these cards yet: an empty dashed seat, since no one is
/// there.
#[component]
pub fn LaneMark(lane: LaneId) -> Element {
    let Some(person) = person_of(lane) else {
        return rsx! {
            span { "aria-hidden": "true", class: EMPTY_SEAT }
        };
    };
    rsx! {
        Avatar { seed: person.name, class: "size-5" }
    }
}

/// The content of a card.
#[component]
fn CardBody(card: Card) -> Element {
    let holder = lane_name_of(card.assignee);
    let first_name = first_name_of(holder);
    rsx! {
        div { class: "flex flex-col gap-2 p-2.5",
            p { class: "line-clamp-2 text-[13px] leading-snug font-medium text-pretty",
                {card.title}
            }
            div { class: "flex items-center gap-2",
                span { class: "text-muted-foreground font-mono text-[11px] tabular-nums",
                    {card.number}
                }
                span { class: "ms-auto flex min-w-0 items-center gap-1.5",
                    LaneMark { lane: card.assignee }
                    span { class: "text-muted-foreground truncate text-xs", "{first_name}" }
                }
            }
        }
    }
}

/// A card keeps its layout id across columns, lanes and views, so it
/// glides to its new place. A card a person dropped takes a new one: it is
/// already where it was let go.
#[component]
pub fn TaskCard(card: Card, is_fresh: bool, motion: CardMotion) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let draggable = use_draggable(card.id.clone());
    let layout_id = format!("{}:{}", card.id, card.drops);
    let group = motion.group.part(&layout_id);
    let moved = use_position_travel(group, motion.travel);
    let arrival = arrival_of(should_reduce_motion());
    let is_shown = use_shown_after_mount(is_fresh);
    let presence = use_presence(is_shown, arrival);
    let label = card_label_of(&card);
    let is_dragging = draggable.is_dragging();
    let dragging_class = dragging_class_of(is_dragging);
    let class = cn(&[CARD_SURFACE, CARD_GRIP, dragging_class]);
    let slide = motion.slide;
    rsx! {
        div {
            style: presence.style(),
            "data-ndekoui-travel": moved.mark(),
            "data-ndekoui-slide-item": slide.mark(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event: MountedEvent| {
                moved.on_mounted(event.clone());
                slide.on_mounted(event.clone());
                presence.on_mounted(event);
            },
            div {
                "data-ndekoui-dnd": draggable.mark(),
                role: "button",
                tabindex: "0",
                "aria-disabled": "false",
                "aria-pressed": draggable.aria_pressed(),
                "aria-roledescription": "draggable",
                "aria-describedby": draggable.described_by(),
                "data-ndekoui-dnd-handle": draggable.handle_mark(),
                aria_label: label,
                class,
                CardBody { card }
            }
        }
    }
}

/// The card under the pointer: lifted on a raised surface while it
/// travels.
#[component]
pub fn OverlayCard(card: Card) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let lift = lift_of(should_reduce_motion());
    let is_lifted = use_shown_after_mount(true);
    let presence = use_presence(is_lifted, lift);
    rsx! {
        div {
            style: presence.style(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            class: "surface-raised cursor-grabbing rounded-lg",
            CardBody { card }
        }
    }
}
