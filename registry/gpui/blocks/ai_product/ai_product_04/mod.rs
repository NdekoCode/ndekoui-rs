pub mod countdown;
pub mod data;
pub mod perk_card;
pub mod perk_marks;

use ndekoui_gpui::icons::TicketPercentIcon;
use ndekoui_gpui::prelude::*;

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

fn join(state: OfferState, id: PerkId, count: u32) {
    let claimed = state.claimed;
    let current = *claimed.peek();
    let next = with_join(current, id, count);
    claimed.set(next);
}

fn claim(state: OfferState, id: PerkId) {
    let is_mine = state.mine.peek().contains(&id);
    let perk = perk_of(id);
    let count = claimed_count_of(&state.claimed.peek(), id);
    let is_full = count >= perk.cap;
    if is_mine || is_full {
        return;
    }
    join(state, id, 1);
    let mine = state.mine;
    with_claim(&mut mine.write(), id);
    let message = state.message;
    let said = format!("{} claimed", perk.title);
    message.set(said);
}

fn reset_demonstration(state: OfferState) {
    let claimed = state.claimed;
    claimed.set(CLAIMED_AT_LOAD);
    let mine = state.mine;
    mine.set(Vec::new());
    let message = state.message;
    message.set(String::new());
}

pub struct AiProduct04 {
    key: Key,
}

component!(AiProduct04);
ndekoui_gpui::default_new!(AiProduct04);

#[allow(dead_code)]
impl AiProduct04 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for AiProduct04 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = OfferState {
            claimed: use_signal(window, cx, || CLAIMED_AT_LOAD),
            mine: use_signal(window, cx, Vec::new),
            message: use_signal(window, cx, String::new),
        };
        let (pressed, press) = use_press::<PerkId>(window, cx);
        let mut steps = Vec::new();
        for entry in JOINS {
            let id = entry.id;
            let count = entry.count;
            let step = AutoplayStep::new(JOIN_EVERY_MS, {
                let state = state.clone();
                move || join(state, id, count)
            });
            steps.push(step);
        }
        let press_step = AutoplayStep::new(PRESS_AFTER_MS, move || press.call(DEMO_CLAIM));
        steps.push(press_step);
        let claim_step = AutoplayStep::new(PRESS_LEAD_MS as f64, {
            let state = state.clone();
            move || claim(state, DEMO_CLAIM)
        });
        steps.push(claim_step);
        let options = AutoplayOptions::new().loop_after(LOOP_AFTER_MS).on_reset({
            let state = state.clone();
            move || reset_demonstration(state)
        });
        let autoplay = use_autoplay(window, cx, steps, options);
        let message = state.message.read().clone();
        let spoken = spoken_unless(autoplay.is_autoplaying(), &message);
        let claimed = *state.claimed.read();
        let mine = state.mine.read().clone();
        let pressed_now = pressed();
        ClockGate::new().is_active(autoplay.is_in_view()).child(
            div()
                .look(Look::new().container())
                .child(
                    div()
                        .look(
                            Look::new()
                                .mx_auto()
                                .flex()
                                .max_w(rems(72.0))
                                .flex_col()
                                .gap_10()
                                .px_4()
                                .py_16()
                                .at_container(px(672.0), |look| look.px_6().py_24())
                                .at_container(px(1024.0), |look| look.px_8()),
                        )
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .flex()
                                        .flex_wrap()
                                        .items_end()
                                        .justify_between()
                                        .gap_x_6()
                                        .gap_y_4(),
                                )
                                .child(
                                    div()
                                        .look(
                                            Look::new().flex().max_w(rems(42.0)).flex_col().gap_3(),
                                        )
                                        .child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .text_color(theme().primary_ink)
                                                        .flex()
                                                        .items_center()
                                                        .gap_1p5()
                                                        .text_size(px(13.0))
                                                        .font_weight(FontWeight::MEDIUM),
                                                )
                                                .child(
                                                    TicketPercentIcon::new()
                                                        .look(Look::new().size_4()),
                                                )
                                                .child(format!(
                                                    "{} {}",
                                                    OFFER.product, OFFER.label
                                                )),
                                        )
                                        .child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .text_2xl()
                                                        .line_height(rems(2.0))
                                                        .font_weight(FontWeight::SEMIBOLD)
                                                        .balance()
                                                        .at_container(px(672.0), |look| {
                                                            look.text_3xl().line_height(rems(2.25))
                                                        }),
                                                )
                                                .child(OFFER.title),
                                        )
                                        .child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .text_color(theme().muted_foreground)
                                                        .text_base()
                                                        .line_height(rems(1.5)),
                                                )
                                                .child(OFFER.lead),
                                        ),
                                )
                                .child(
                                    div()
                                        .look(Look::new().flex().flex_wrap().items_center().gap_2())
                                        .child(Countdown::new())
                                        .child(
                                            Badge::new()
                                                .variant(BadgeVariant::Secondary)
                                                .child("Illustrative"),
                                        ),
                                ),
                        )
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .grid()
                                        .gap_3()
                                        .at_container(px(768.0), |look| look.grid_cols(3)),
                                )
                                .children(PERKS.into_iter().map(|perk| {
                                    PerkCard::new(perk)
                                        .key(perk.title)
                                        .claimed(claimed_count_of(&claimed, perk.id))
                                        .has_claimed(mine.contains(&perk.id))
                                        .is_pressed(pressed_now == Some(perk.id))
                                        .on_claim({
                                            let state = state.clone();
                                            move |id: PerkId| claim(state, id)
                                        })
                                })),
                        ),
                )
                .child(LiveRegion::new().message(spoken.to_string()))
                .child(autoplay.probe()),
        )
    }
}
