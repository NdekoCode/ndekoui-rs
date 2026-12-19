pub mod countdown;
pub mod data;
pub mod perk_card;
pub mod perk_marks;

use leptos::prelude::*;
use ndekoui_leptos::icons::TicketPercentIcon;

use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};
use crate::components::lib::demonstration::{PRESS_LEAD_MS, spoken_unless, use_press};
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::live_duration::ClockGate;
use crate::components::ui::live_region::LiveRegion;

use self::countdown::Countdown;
use self::data::{
    CLAIMED_AT_LOAD, Claimed, DEMO_CLAIM, JOINS, OFFER, PERKS, Perk, PerkId, perk_of,
};
use self::perk_card::PerkCard;

const JOIN_EVERY_MS: f64 = 1300.0;

const PRESS_AFTER_MS: f64 = 1500.0;

const LOOP_AFTER_MS: f64 = 3600.0;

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

/// A launch offer with three perks, each with a capped number of spots: the
/// counts climb as other people join, a claim takes a spot and marks the
/// perk as yours, and a countdown shows when the offer ends.
#[component]
pub fn AiProduct04() -> impl IntoView {
    let claimed = RwSignal::new(CLAIMED_AT_LOAD);
    let mine = RwSignal::new(Vec::<PerkId>::new());
    let message = RwSignal::new(String::new());
    let (pressed, press) = use_press::<PerkId>();
    let join = move |id: PerkId, count: u32| {
        let current = claimed.get_untracked();
        let next = with_join(current, id, count);
        claimed.set(next);
    };
    let claim = Callback::new(move |id: PerkId| {
        let is_mine = mine.with_untracked(|list| list.contains(&id));
        let perk = perk_of(id);
        let count = claimed.with_untracked(|all| claimed_count_of(all, id));
        let is_full = count >= perk.cap;
        if is_mine || is_full {
            return;
        }
        join(id, 1);
        mine.update(|list| with_claim(list, id));
        let said = format!("{} claimed", perk.title);
        message.set(said);
    });
    let reset_demonstration = move || {
        claimed.set(CLAIMED_AT_LOAD);
        mine.set(Vec::new());
        message.set(String::new());
    };
    let mut steps = Vec::new();
    for entry in JOINS {
        let id = entry.id;
        let count = entry.count;
        let step = AutoplayStep::new(JOIN_EVERY_MS, move || join(id, count));
        steps.push(step);
    }
    let press_step = AutoplayStep::new(PRESS_AFTER_MS, move || press.run(DEMO_CLAIM));
    steps.push(press_step);
    let claim_step = AutoplayStep::new(PRESS_LEAD_MS as f64, move || claim.run(DEMO_CLAIM));
    steps.push(claim_step);
    let options = AutoplayOptions::new()
        .loop_after(LOOP_AFTER_MS)
        .on_reset(reset_demonstration);
    let autoplay = use_autoplay::<leptos::html::Section>(steps, options);
    let is_autoplaying = autoplay.is_autoplaying;
    let spoken = Signal::derive(move || {
        let is_demonstrating = is_autoplaying.get();
        let current = message.get();
        let said = spoken_unless(is_demonstrating, &current);
        said.to_string()
    });
    let perk_card_of = move |perk: &Perk| {
        let id = perk.id;
        let count = Signal::derive(move || claimed.with(|all| claimed_count_of(all, id)));
        let has_claimed = Signal::derive(move || mine.with(|list| list.contains(&id)));
        view! {
            <PerkCard
                perk=*perk
                claimed=count
                has_claimed=has_claimed
                pressed=pressed
                on_claim=claim
            />
        }
    };
    let cards = move || {
        let cards = PERKS.iter().map(perk_card_of);
        cards.collect_view()
    };
    view! {
        <ClockGate is_active=autoplay.is_in_view>
            <section node_ref=autoplay.node_ref class="@container">
                <div class="mx-auto flex max-w-6xl flex-col gap-10 px-4 py-16 @2xl:px-6 @2xl:py-24 @5xl:px-8">
                    <header class="flex flex-wrap items-end justify-between gap-x-6 gap-y-4">
                        <div class="flex max-w-2xl flex-col gap-3">
                            <p class="text-primary-ink flex items-center gap-1.5 text-[13px] font-medium">
                                <TicketPercentIcon class="size-4" />
                                {OFFER.product}
                                " "
                                {OFFER.label}
                            </p>
                            <h2 class="text-2xl font-semibold text-balance @2xl:text-3xl">
                                {OFFER.title}
                            </h2>
                            <p class="text-muted-foreground text-base text-pretty">{OFFER.lead}</p>
                        </div>
                        <div class="flex flex-wrap items-center gap-2">
                            <Countdown />
                            <Badge variant=BadgeVariant::Secondary>"Illustrative"</Badge>
                        </div>
                    </header>
                    <div class="grid gap-3 @3xl:grid-cols-3">{cards}</div>
                </div>
                <LiveRegion message=spoken />
            </section>
        </ClockGate>
    }
}
