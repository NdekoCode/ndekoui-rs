use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::effect::start_interval;
use ndekoui_leptos::icons::{LayoutGridIcon, ZapIcon};
use ndekoui_leptos::motion::{
    CubicBezier, LayoutSlide, PresenceMotion, PresenceRow, Target, Transition, TravelGroup,
    use_layout_slide, use_row_presence, use_swap, use_travel, use_travel_group,
};
use ndekoui_leptos::use_prefers_reduced_motion;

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

fn person_avatar(person: Person, class: &'static str) -> impl IntoView + use<> {
    let name = person.name;
    view! { <Avatar class=class seed=name attr:role="img" attr:aria-label=name /> }
}

#[component]
fn BoardCardView(card: BoardCard, #[prop(optional)] is_moving: bool) -> impl IntoView {
    let class = cn(&[CARD, moving_look_of(is_moving)]);
    view! {
        <div class=class>
            <p class="line-clamp-2 text-xs leading-snug font-medium sm:text-[13px]">
                {card.title}
            </p>
            <div class="flex items-center justify-between gap-1">
                <Badge variant=BadgeVariant::Secondary class="text-muted-foreground">
                    {card.label}
                </Badge>
                {person_avatar(card.owner, "hidden size-5 sm:inline-flex")}
            </div>
        </div>
    }
}

#[component]
fn BoardHeader() -> impl IntoView {
    let people = PEOPLE
        .iter()
        .map(|person| person_avatar(*person, "ring-card size-6 ring-2"));
    let people = people.collect_view();
    view! {
        <div class="flex items-center gap-2.5 px-3 pt-3 sm:px-4 sm:pt-4">
            <span class="gem-plate flex size-6 items-center justify-center rounded-md [--gem:var(--primary)]">
                <LayoutGridIcon class="size-3.5" />
            </span>
            <p class="text-sm font-medium">{BOARD.title}</p>
            <Badge
                variant=BadgeVariant::Secondary
                class="text-muted-foreground hidden sm:inline-flex"
            >
                {BOARD.week}
            </Badge>
            <div class="ms-auto flex -space-x-1.5">{people}</div>
        </div>
    }
}

/// One status of the rule, entering and leaving its place.
#[component]
fn StatusRow(
    status: &'static str,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    view! {
        <p
            class="text-muted-foreground truncate text-xs"
            style=move || presence.style()
            node_ref=presence.node()
        >
            {status}
        </p>
    }
}

#[component]
fn RuleCard(has_rule_run: Signal<bool>) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let status = move || rule_status_of(has_rule_run.get());
    let swap = use_swap(Signal::derive(status), |status: &&'static str| *status);
    let swap_variants = move || swap_variants_of(should_reduce_motion.get());
    let swap_motion = Signal::derive(swap_variants);
    view! {
        <div class="surface-raised motion-safe:animate-float absolute right-4 -bottom-6 hidden w-64 items-center gap-3 rounded-xl p-3 sm:flex lg:right-8">
            <span class="keycap-3d text-muted-foreground flex size-8 shrink-0 items-center justify-center rounded-lg">
                <ZapIcon />
            </span>
            <div class="flex min-w-0 flex-1 flex-col gap-0.5">
                <p class="truncate text-[13px] font-medium">{RULE.trigger}</p>
                <For each=move || swap.rows() key=|row| row.key let:row>
                    <StatusRow status=row.item presence=row.presence motion=swap_motion />
                </For>
            </div>
            <Switch default_checked=true attr:aria-label="Rule is on" />
        </div>
    }
}

/// The moving card, which travels from the lane it left to the one that
/// holds it, as motion's `layoutId`.
#[component]
fn MovingCard(group: TravelGroup, transition: Signal<Transition>) -> impl IntoView {
    let travel = use_travel(group, transition);
    view! {
        <div node_ref=travel.node() class="relative z-10">
            <BoardCardView card=MOVING_CARD is_moving=true />
        </div>
    }
}

#[component]
fn LaneColumn(
    lane: &'static Lane,
    index: usize,
    moving_lane_index: RwSignal<usize>,
    group: TravelGroup,
    slide: LayoutSlide,
    transition: Signal<Transition>,
) -> impl IntoView {
    let holds_moving_card = Memo::new(move |_| moving_lane_index.get() == index);
    let count = move || lane_count_of(lane.cards.len(), holds_moving_card.get());
    let moving_card = move || {
        let holds = holds_moving_card.get();
        holds.then(|| view! { <MovingCard group=group transition=transition /> })
    };
    let cards = lane.cards.iter().map(move |card| {
        view! {
            <div node_ref=slide.item()>
                <BoardCardView card=*card />
            </div>
        }
    });
    let cards = cards.collect_view();
    view! {
        <div class="bg-foreground/[0.03] flex min-w-0 flex-col gap-2 rounded-lg p-1.5 sm:p-2">
            <div class="flex items-center justify-between gap-1 px-1 pt-0.5">
                <span class="truncate text-xs font-medium">{lane.title}</span>
                <Kbd>{count}</Kbd>
            </div>
            {moving_card}
            {cards}
        </div>
    }
}

/// A planning board whose card moves on to the next lane every few
/// seconds, the cards around it sliding to their new places, and the rule
/// card that posts once the card reaches Done. Still under reduced motion.
#[component]
pub fn BoardStage() -> impl IntoView {
    let moving_lane_index = RwSignal::new(0_usize);
    let should_reduce_motion = use_prefers_reduced_motion();
    let card_transition = move || card_transition_of(should_reduce_motion.get());
    let card_transition = Signal::derive(card_transition);
    let has_rule_run = Signal::derive(move || moving_lane_index.get() == DONE_LANE_INDEX);
    let group = use_travel_group();
    let slide = use_layout_slide();
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        if should_reduce_motion.get() {
            return;
        }
        let move_card = move || {
            let transition = card_transition.get_untracked();
            // Before the page shows the card in its next lane.
            slide.slide_on_change(transition, false);
            moving_lane_index.update(|index| *index = next_lane_index_of(*index));
        };
        let interval = start_interval(move_card, MOVE_INTERVAL_MS);
        on_cleanup(move || interval.clear());
    });
    let lanes = LANES.iter().enumerate().map(move |(index, lane)| {
        view! {
            <LaneColumn
                lane=lane
                index=index
                moving_lane_index=moving_lane_index
                group=group
                slide=slide
                transition=card_transition
            />
        }
    });
    let lanes = lanes.collect_view();
    view! {
        <div
            inert=true
            aria-hidden="true"
            class="bg-foreground/[0.025] relative rounded-2xl p-3 pb-10 sm:p-6 sm:pb-12"
        >
            <div class="bg-card hairline-ring ring-border dark:bg-foreground/[0.03] flex flex-col gap-3 rounded-xl shadow-[0_1px_2px_rgb(0_0_0/0.04),0_12px_32px_-16px_rgb(0_0_0/0.12)] sm:gap-4">
                <BoardHeader />
                <div class="grid grid-cols-3 gap-2 px-2 pb-2 sm:gap-3 sm:px-4 sm:pb-4">{lanes}</div>
            </div>
            <RuleCard has_rule_run=has_rule_run />
        </div>
    }
}
