pub mod countdown;
pub mod data;
pub mod perk_card;
pub mod perk_marks;

use dioxus::prelude::*;
use ndekoui_dioxus::icons::TicketPercentIcon;

use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};
use crate::components::lib::demonstration::{PRESS_LEAD_MS, spoken_unless, use_press};
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::live_duration::ClockGate;
use crate::components::ui::live_region::LiveRegion;

use self::countdown::Countdown;
use self::data::{CLAIMED_AT_LOAD, Claimed, DEMO_CLAIM, JOINS, OFFER, PERKS, PerkId, perk_of};
use self::perk_card::PerkCard;

const JOIN_EVERY_MS: f64 = 1300.0;

const PRESS_AFTER_MS: f64 = 1500.0;

const LOOP_AFTER_MS: f64 = 3600.0;

/// What the demonstration and the claim buttons change.
#[derive(Clone, Copy)]
struct OfferState {
    claimed: Signal<Claimed>,
    mine: Signal<Vec<PerkId>>,
    message: Signal<String>,
}

fn claimed_count_of(claimed: &Claimed, id: PerkId) -> u32 {
    let index = id.index();
    claimed[index]
}

fn with_join(claimed: Claimed, id: PerkId, count: u32) -> Claimed {
    let perk = perk_of(id);
    let index = id.index();
    let total = claimed[index] + count;
    let mut joined = claimed;
    joined[index] = total.min(perk.cap);
    joined
}

fn with_claim(mine: &mut Vec<PerkId>, id: PerkId) {
    let is_mine = mine.contains(&id);
    if is_mine {
        return;
    }
    mine.push(id);
}

/// Other people take `count` spots of a perk, up to its cap.
fn join(state: OfferState, id: PerkId, count: u32) {
    let mut claimed = state.claimed;
    let current = *claimed.peek();
    let next = with_join(current, id, count);
    claimed.set(next);
}

/// Claims one spot of a perk for the reader, unless it is theirs already
/// or full.
fn claim(state: OfferState, id: PerkId) {
    let is_mine = state.mine.peek().contains(&id);
    let perk = perk_of(id);
    let count = claimed_count_of(&state.claimed.peek(), id);
    let is_full = count >= perk.cap;
    if is_mine || is_full {
        return;
    }
    join(state, id, 1);
    let mut mine = state.mine;
    with_claim(&mut mine.write(), id);
    let mut message = state.message;
    let said = format!("{} claimed", perk.title);
    message.set(said);
}

fn reset_demonstration(state: OfferState) {
    let mut claimed = state.claimed;
    claimed.set(CLAIMED_AT_LOAD);
    let mut mine = state.mine;
    mine.set(Vec::new());
    let mut message = state.message;
    message.set(String::new());
}

/// A launch offer with three perks, each with a capped number of spots: the
/// counts climb as other people join, a claim takes a spot and marks the
/// perk as yours, and a countdown shows when the offer ends.
#[component]
pub fn AiProduct04() -> Element {
    let state = OfferState {
        claimed: use_signal(|| CLAIMED_AT_LOAD),
        mine: use_signal(Vec::new),
        message: use_signal(String::new),
    };
    let (pressed, press) = use_press::<PerkId>();
    let mut steps = Vec::new();
    for entry in JOINS {
        let id = entry.id;
        let count = entry.count;
        let step = AutoplayStep::new(JOIN_EVERY_MS, move || join(state, id, count));
        steps.push(step);
    }
    let press_step = AutoplayStep::new(PRESS_AFTER_MS, move || press.call(DEMO_CLAIM));
    steps.push(press_step);
    let claim_step = AutoplayStep::new(PRESS_LEAD_MS as f64, move || claim(state, DEMO_CLAIM));
    steps.push(claim_step);
    let options = AutoplayOptions::new()
        .loop_after(LOOP_AFTER_MS)
        .on_reset(move || reset_demonstration(state));
    let autoplay = use_autoplay(steps, options);
    let message = state.message.read().clone();
    let spoken = spoken_unless(autoplay.is_autoplaying(), &message);
    let claimed = *state.claimed.read();
    let mine = state.mine.read().clone();
    let pressed_now = pressed();
    rsx! {
        ClockGate { is_active: autoplay.is_in_view(),
            section {
                "data-ndekoui-autoplay": autoplay.mark(),
                onmounted: move |event| autoplay.on_mounted(event),
                class: "@container",
                div { class: "mx-auto flex max-w-6xl flex-col gap-10 px-4 py-16 @2xl:px-6 @2xl:py-24 @5xl:px-8",
                    header { class: "flex flex-wrap items-end justify-between gap-x-6 gap-y-4",
                        div { class: "flex max-w-2xl flex-col gap-3",
                            p { class: "text-primary-ink flex items-center gap-1.5 text-[13px] font-medium",
                                TicketPercentIcon { class: "size-4" }
                                "{OFFER.product} {OFFER.label}"
                            }
                            h2 { class: "text-2xl font-semibold text-balance @2xl:text-3xl",
                                "{OFFER.title}"
                            }
                            p { class: "text-muted-foreground text-base text-pretty",
                                "{OFFER.lead}"
                            }
                        }
                        div { class: "flex flex-wrap items-center gap-2",
                            Countdown {}
                            Badge { variant: BadgeVariant::Secondary, "Illustrative" }
                        }
                    }
                    div { class: "grid gap-3 @3xl:grid-cols-3",
                        for perk in PERKS {
                            PerkCard {
                                key: "{perk.title}",
                                perk,
                                claimed: claimed_count_of(&claimed, perk.id),
                                has_claimed: mine.contains(&perk.id),
                                is_pressed: pressed_now == Some(perk.id),
                                on_claim: move |id: PerkId| claim(state, id),
                            }
                        }
                    }
                }
                LiveRegion { message: spoken }
            }
        }
    }
}
