use leptos::html::Div;
use leptos::prelude::*;
use ndekoui_leptos::icons::ChevronDownIcon;
use ndekoui_leptos::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_presence_list, use_row_presence,
};
use ndekoui_leptos::{cn, use_id, use_prefers_reduced_motion};

use crate::components::core::motion_number::MotionNumber;
use crate::components::hooks::use_kept_height::use_kept_height;
use crate::components::hooks::use_session::use_session;
use crate::components::lib::agent_run::SeriesSlot;
use crate::components::lib::motion_presets::row_presence_of;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::chat_motion::Fold;
use crate::components::ui::settle::SettleItem;

use super::data::{FEED_ANCHOR, FEED_SECTION, FeedEvent, GROUP_CARDS, GroupCard};
use super::feed_session::{
    FeedAction, session, shown_events_of, spent_cents_of, your_share_cents_of,
};
use super::money::{CENTS_FORMAT, money_of};
use super::pop_shape::{PopShape, ShapeKind};
use super::reveal::Reveal;

const ROW_TOGGLE: &str = "hover:bg-foreground/[0.03] focus-visible:ring-ring/25 flex w-full items-center gap-3 rounded-xl p-3 text-start transition-colors outline-none focus-visible:ring-[3px] focus-visible:ring-inset";

const CHEVRON: &str = "text-muted-foreground size-4 shrink-0 transition-transform duration-200 ease-(--ease-out-strong)";

const PANEL: &str = "bg-card hairline-ring ring-border dark:bg-foreground/[0.04] flex flex-col justify-between gap-6 rounded-xl p-5 shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const LIST: &str = "bg-card hairline-ring ring-border dark:bg-foreground/[0.04] flex flex-col rounded-xl p-1 shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

/// The group the feed follows: the first card.
fn lisbon() -> &'static GroupCard {
    &GROUP_CARDS[0]
}

fn event_id_of(event: &FeedEvent) -> &'static str {
    event.id
}

/// What each of the others owes for a payment, in cents.
fn share_cents_of(event: &FeedEvent) -> f64 {
    let amount = f64::from(event.amount_cents);
    let ways = f64::from(event.ways);
    let share = amount / ways;
    share.round()
}

fn chevron_turn_of(is_open: bool) -> &'static str {
    if is_open {
        return "rotate-180";
    }
    ""
}

fn first_name_of(name: &str) -> &str {
    let mut words = name.split(' ');
    words.next().unwrap_or(name)
}

fn owing_chip_of(name: &&'static str, owed: &str) -> impl IntoView + use<> {
    let name = *name;
    let first_name = first_name_of(name);
    let owed = owed.to_string();
    view! {
        <li class="bg-foreground/[0.05] flex items-center gap-1.5 rounded-full py-1 ps-1 pe-2.5 text-xs">
            <Avatar seed=name attr:role="img" attr:aria-label=name class="size-5" />
            <span>{first_name}</span>
            <Badge variant=BadgeVariant::Warning>"owes " {owed}</Badge>
        </li>
    }
}

fn member_avatar_of(member: &&'static str) -> impl IntoView + use<> {
    let member = *member;
    view! { <Avatar seed=member attr:role="img" attr:aria-label=member class="ring-card size-7 ring-2" /> }
}

/// One payment: the row says who paid what and how many ways it splits,
/// and opens on who owes their share.
#[component]
fn FeedRow(
    event: FeedEvent,
    open_id: Signal<Option<&'static str>>,
    on_toggle: Callback<&'static str>,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    let panel_id = use_id();
    let id = event.id;
    let is_open = Signal::derive(move || open_id.get() == Some(id));
    let expanded = move || is_open.get().to_string();
    let chevron_class = Signal::derive(move || {
        let turn = chevron_turn_of(is_open.get());
        cn(&[CHEVRON, turn])
    });
    let owed_cents = share_cents_of(&event);
    let owed = money_of(owed_cents);
    let amount_cents = f64::from(event.amount_cents);
    let amount = money_of(amount_cents);
    let chips = event.owing.iter().map(|name| owing_chip_of(name, &owed));
    let chips = chips.collect_view();
    let controls = panel_id.clone();
    view! {
        <li class="overflow-hidden" style=move || presence.style() node_ref=presence.node()>
            <div class="flex flex-col">
                <button
                    type="button"
                    aria-expanded=expanded
                    aria-controls=controls
                    on:click=move |_| on_toggle.run(id)
                    class=ROW_TOGGLE
                >
                    <Avatar
                        seed=event.payer
                        attr:role="img"
                        attr:aria-label=event.payer
                        class="size-8"
                    />
                    <span class="flex min-w-0 flex-1 flex-col gap-0.5">
                        <span class="truncate text-[13px] font-medium">{event.payer} " paid"</span>
                        <span class="text-muted-foreground truncate text-xs">{event.place}</span>
                    </span>
                    <span class="flex shrink-0 flex-col items-end gap-0.5">
                        <span class="text-[13px] font-medium tabular-nums">{amount}</span>
                        <span class="text-muted-foreground text-xs tabular-nums">
                            {event.ways} " ways"
                        </span>
                    </span>
                    <ChevronDownIcon class=chevron_class />
                </button>
                <Fold open=is_open id=panel_id>
                    <ul class="flex flex-wrap gap-2 px-3 ps-14 pb-3">{chips}</ul>
                </Fold>
            </div>
        </li>
    }
}

/// The group's payments as they come in: the month's total and your share
/// count up, and each new payment slides in at the top of the feed.
#[component]
pub fn Feed() -> impl IntoView {
    let feed = use_session::<Div, _, _>(session());
    let state = feed.state;
    let act = feed.act;
    let root = feed.node_ref;
    use_kept_height(root);
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = Signal::derive(move || row_presence_of(should_reduce_motion.get()));
    let events = Signal::derive(move || state.with(shown_events_of));
    let rows = use_presence_list(events, event_id_of, PresenceMode::Sync);
    let open_id = Signal::derive(move || state.with(|state| state.open_id));
    let spent = Signal::derive(move || {
        let cents = state.with(spent_cents_of);
        f64::from(cents) / 100.0
    });
    let your_share = Signal::derive(move || {
        let cents = state.with(your_share_cents_of);
        cents / 100.0
    });
    let toggle_row = Callback::new(move |id: &'static str| act.run(FeedAction::Toggled { id }));
    let group = lisbon();
    let total_label = FEED_SECTION.total_label.to_lowercase();
    // Built inside the reveal, so the avatars see its context.
    let avatars = move || {
        let avatars = group.members.iter().map(member_avatar_of);
        avatars.collect_view()
    };
    view! {
        <section
            id=FEED_ANCHOR
            class="relative overflow-x-clip px-4 py-16 @sm:px-6 @sm:py-20 @5xl:px-8"
        >
            <PopShape
                kind=ShapeKind::Square
                series=SeriesSlot::Three
                class="top-12 right-6 size-10 -rotate-6 @3xl:top-20 @3xl:right-24 @3xl:size-14"
            />
            <Reveal class="mx-auto max-w-6xl" group_class="flex flex-col gap-8">
                <SettleItem class="flex max-w-2xl flex-col gap-3">
                    <h2 class="text-2xl font-semibold text-balance @2xl:text-3xl">
                        {FEED_SECTION.title}
                    </h2>
                    <p class="text-muted-foreground text-base text-pretty">
                        {FEED_SECTION.description}
                    </p>
                </SettleItem>
                <SettleItem>
                    <div
                        node_ref=root
                        class="bg-foreground/[0.03] grid min-h-[34rem] gap-2 rounded-2xl p-2 @3xl:min-h-[26rem] @3xl:grid-cols-[minmax(0,2fr)_minmax(0,3fr)] @3xl:gap-3 @3xl:p-3"
                    >
                        <div class=PANEL>
                            <div class="flex flex-col gap-1">
                                <p class="text-muted-foreground text-xs">
                                    {group.name} ", " {total_label}
                                </p>
                                <p class="text-4xl font-semibold tabular-nums">
                                    <MotionNumber value=spent prefix="$" format=CENTS_FORMAT />
                                </p>
                            </div>
                            <div class="flex items-end justify-between gap-3">
                                <div class="flex flex-col gap-1">
                                    <p class="text-muted-foreground text-xs">
                                        {FEED_SECTION.your_share_label}
                                    </p>
                                    <p class="text-xl font-medium tabular-nums">
                                        <MotionNumber
                                            value=your_share
                                            prefix="$"
                                            format=CENTS_FORMAT
                                        />
                                    </p>
                                </div>
                                <div class="flex -space-x-1.5">{avatars}</div>
                            </div>
                            <p class="text-muted-foreground text-xs">{FEED_SECTION.note}</p>
                        </div>
                        <ul class=LIST>
                            <For each=move || rows.rows() key=|row| row.key let:row>
                                <FeedRow
                                    event=row.item
                                    open_id=open_id
                                    on_toggle=toggle_row
                                    presence=row.presence
                                    motion=motion
                                />
                            </For>
                        </ul>
                    </div>
                </SettleItem>
            </Reveal>
        </section>
    }
}
