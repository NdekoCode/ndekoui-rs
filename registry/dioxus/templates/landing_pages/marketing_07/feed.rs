use dioxus::prelude::*;
use ndekoui_dioxus::icons::ChevronDownIcon;
use ndekoui_dioxus::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_presence_list, use_row_presence,
};
use ndekoui_dioxus::{cn, use_id, use_prefers_reduced_motion};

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

fn first_name_of(name: &'static str) -> &'static str {
    let mut words = name.split(' ');
    words.next().unwrap_or(name)
}

/// A person who owes a share, with the first name the chip shows.
fn owing_of(name: &&'static str) -> (&'static str, &'static str) {
    let name = *name;
    let first_name = first_name_of(name);
    (name, first_name)
}

/// One payment: the row says who paid what and how many ways it splits,
/// and opens on who owes their share.
#[component]
fn FeedRow(
    event: FeedEvent,
    is_open: bool,
    on_toggle: EventHandler<&'static str>,
    presence: PresenceRow,
    motion: PresenceMotion,
) -> Element {
    let presence = use_row_presence(presence, motion);
    let panel_id = use_id();
    let id = event.id;
    let turn = chevron_turn_of(is_open);
    let chevron_class = cn(&[CHEVRON, turn]);
    let owed_cents = share_cents_of(&event);
    let owed = money_of(owed_cents);
    let amount_cents = f64::from(event.amount_cents);
    let amount = money_of(amount_cents);
    let owing = event.owing.iter().map(owing_of);
    let owing: Vec<(&'static str, &'static str)> = owing.collect();
    let controls = panel_id.clone();
    rsx! {
        li {
            class: "overflow-hidden",
            style: presence.style(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |mounted| presence.on_mounted(mounted),
            div { class: "flex flex-col",
                button {
                    r#type: "button",
                    "aria-expanded": "{is_open}",
                    "aria-controls": controls,
                    onclick: move |_| on_toggle.call(id),
                    class: ROW_TOGGLE,
                    Avatar {
                        seed: event.payer,
                        role: "img",
                        aria_label: event.payer,
                        class: "size-8",
                    }
                    span { class: "flex min-w-0 flex-1 flex-col gap-0.5",
                        span { class: "truncate text-[13px] font-medium", "{event.payer} paid" }
                        span { class: "text-muted-foreground truncate text-xs", "{event.place}" }
                    }
                    span { class: "flex shrink-0 flex-col items-end gap-0.5",
                        span { class: "text-[13px] font-medium tabular-nums", "{amount}" }
                        span { class: "text-muted-foreground text-xs tabular-nums", "{event.ways} ways" }
                    }
                    ChevronDownIcon { class: chevron_class }
                }
                Fold { open: is_open, id: panel_id,
                    ul { class: "flex flex-wrap gap-2 px-3 ps-14 pb-3",
                        for (name, first_name) in owing {
                            li {
                                key: "{name}",
                                class: "bg-foreground/[0.05] flex items-center gap-1.5 rounded-full py-1 ps-1 pe-2.5 text-xs",
                                Avatar {
                                    seed: name,
                                    role: "img",
                                    aria_label: name,
                                    class: "size-5",
                                }
                                span { "{first_name}" }
                                Badge { variant: BadgeVariant::Warning, "owes {owed}" }
                            }
                        }
                    }
                }
            }
        }
    }
}

/// The group's payments as they come in: the month's total and your share
/// count up, and each new payment slides in at the top of the feed.
#[component]
pub fn Feed() -> Element {
    let feed = use_session(session());
    let kept = use_kept_height();
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = row_presence_of(should_reduce_motion());
    let state = feed.state();
    let events = shown_events_of(&state);
    let list = use_presence_list(&events, event_id_of, PresenceMode::Sync);
    let rows = list.rows();
    let spent_cents = spent_cents_of(&state);
    let spent = f64::from(spent_cents) / 100.0;
    let your_share_cents = your_share_cents_of(&state);
    let your_share = your_share_cents / 100.0;
    let group = lisbon();
    let total_label = FEED_SECTION.total_label.to_lowercase();
    rsx! {
        section {
            id: FEED_ANCHOR,
            class: "relative overflow-x-clip px-4 py-16 @sm:px-6 @sm:py-20 @5xl:px-8",
            PopShape {
                kind: ShapeKind::Square,
                series: SeriesSlot::Three,
                class: "top-12 right-6 size-10 -rotate-6 @3xl:top-20 @3xl:right-24 @3xl:size-14",
            }
            Reveal {
                class: "mx-auto max-w-6xl",
                group_class: "flex flex-col gap-8",
                SettleItem { class: "flex max-w-2xl flex-col gap-3",
                    h2 { class: "text-2xl font-semibold text-balance @2xl:text-3xl",
                        "{FEED_SECTION.title}"
                    }
                    p { class: "text-muted-foreground text-base text-pretty",
                        "{FEED_SECTION.description}"
                    }
                }
                SettleItem {
                    div {
                        "data-ndekoui-autoplay": feed.mark(),
                        "data-ndekoui-kept-height": kept.mark(),
                        onmounted: move |event| {
                            feed.on_mounted(event.clone());
                            kept.on_mounted(event);
                        },
                        class: "bg-foreground/[0.03] grid min-h-[34rem] gap-2 rounded-2xl p-2 @3xl:min-h-[26rem] @3xl:grid-cols-[minmax(0,2fr)_minmax(0,3fr)] @3xl:gap-3 @3xl:p-3",
                        div { class: PANEL,
                            div { class: "flex flex-col gap-1",
                                p { class: "text-muted-foreground text-xs",
                                    "{group.name}, {total_label}"
                                }
                                p { class: "text-4xl font-semibold tabular-nums",
                                    MotionNumber {
                                        value: spent,
                                        prefix: "$",
                                        format: CENTS_FORMAT,
                                    }
                                }
                            }
                            div { class: "flex items-end justify-between gap-3",
                                div { class: "flex flex-col gap-1",
                                    p { class: "text-muted-foreground text-xs",
                                        "{FEED_SECTION.your_share_label}"
                                    }
                                    p { class: "text-xl font-medium tabular-nums",
                                        MotionNumber {
                                            value: your_share,
                                            prefix: "$",
                                            format: CENTS_FORMAT,
                                        }
                                    }
                                }
                                div { class: "flex -space-x-1.5",
                                    for member in group.members.iter() {
                                        Avatar {
                                            key: "{member}",
                                            seed: *member,
                                            role: "img",
                                            aria_label: *member,
                                            class: "ring-card size-7 ring-2",
                                        }
                                    }
                                }
                            }
                            p { class: "text-muted-foreground text-xs", "{FEED_SECTION.note}" }
                        }
                        ul { class: LIST,
                            for row in rows {
                                FeedRow {
                                    key: "{row.key}",
                                    event: row.item.clone(),
                                    is_open: state.open_id == Some(row.key),
                                    on_toggle: move |id: &'static str| feed.act(FeedAction::Toggled { id }),
                                    presence: row.presence,
                                    motion,
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
