use ndekoui_gpui::prelude::*;

use crate::components::core::motion_number::MotionNumber;
use crate::components::crypto::parts::confirm::Confirm;
use crate::components::crypto::parts::panel::{
    Callout, DetailRow, Illustrative, Outcome, Panel, morph_state_of, use_work,
};
use crate::components::crypto::parts::wallet::{
    Token, amount_of, token_amount_of, token_of, usd_of,
};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::morph_button::{MorphButton, MorphLabels};
use crate::components::ui::segments::{Segment, Segments};
use crate::components::ui::slider::Slider;
use crate::components::ui::status_orb::StatusOrbTone;

const STAKE_MS: u64 = 1200;

#[derive(Debug, PartialEq, Clone)]
struct Lock {
    id: &'static str,
    label: &'static str,
    months: f64,
    rate: f64,
    exit: &'static str,
}

static LOCKS: [Lock; 3] = [
    Lock {
        id: "flexible",
        label: "Flexible",
        months: 12.0,
        rate: 1.8,
        exit: "Leave when you want, paid out in 2 days",
    },
    Lock {
        id: "quarter",
        label: "3 months",
        months: 3.0,
        rate: 2.6,
        exit: "Locked for 3 months, then paid out in 2 days",
    },
    Lock {
        id: "year",
        label: "12 months",
        months: 12.0,
        rate: 3.9,
        exit: "Locked for 12 months, no early exit",
    },
];

fn lock_of(id: &str) -> &'static Lock {
    let lock = LOCKS.iter().find(|lock| lock.id == id);
    lock.unwrap_or(&LOCKS[0])
}

fn lock_segments() -> Vec<Segment> {
    LOCKS
        .iter()
        .map(|lock| Segment::new(lock.id, lock.label))
        .collect()
}

fn token() -> &'static Token {
    token_of("TRN")
}

fn reward_of(amount: f64, lock: &Lock) -> f64 {
    let years = lock.months / 12.0;
    amount * lock.rate / 100.0 * years
}

fn reward_label_of(lock: &Lock) -> String {
    if lock.months < 12.0 {
        return "Estimated over 3 months".to_string();
    }
    "Estimated over 12 months".to_string()
}

fn rate_words_of(lock: &Lock) -> String {
    format!("{:.1}% a year, can change at any time", lock.rate)
}

fn stake_label_of(amount: f64) -> String {
    if amount <= 0.0 {
        return "Choose an amount".to_string();
    }
    let amount = token_amount_of(amount, "TRN");
    format!("Stake {amount}")
}

fn staked_words_of(amount: f64, lock: &Lock) -> String {
    let amount = token_amount_of(amount, "TRN");
    format!("{amount} is staked. {}.", lock.exit)
}

fn confirm_words_of(amount: f64, lock: &Lock) -> String {
    let amount = token_amount_of(amount, "TRN");
    format!("{amount} leaves your available balance. {}.", lock.exit)
}

pub struct Crypto12 {
    key: Key,
}

component!(Crypto12);
ndekoui_gpui::default_new!(Crypto12);

#[allow(dead_code)]
impl Crypto12 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Crypto12 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let amount = use_signal(window, cx, || 10.0_f64);
        let picked = use_signal(window, cx, || "flexible".to_string());
        let is_asking = use_signal(window, cx, || false);
        let is_staking = use_signal(window, cx, || false);
        let is_staked = use_signal(window, cx, || false);
        let lock = lock_of(&picked());
        let reward = reward_of(amount(), lock);

        use_work(window, cx, is_staking, STAKE_MS, {
            let is_staked = is_staked.clone();
            move || is_staked.set(true)
        });

        if is_staked() {
            return Panel::new()
                .title("Stake TRN")
                .child(
                    Outcome::new(StatusOrbTone::Success)
                        .title("Your stake is active")
                        .text(staked_words_of(amount(), lock))
                        .child(
                            Button::new()
                                .variant(ButtonVariant::Outline)
                                .on_click(move |_| is_staked.set(false))
                                .child("Stake more"),
                        ),
                )
                .into_any_element();
        }

        Panel::new()
            .title("Stake TRN")
            .hint("Lock tokens to help run the network and earn a share of its fees.")
            .child(
                Segments::new()
                    .value(picked())
                    .segments(lock_segments())
                    .label("Lock period")
                    .on_value_change({
                        let is_staking = is_staking.clone();
                        move |next: String| {
                            if !is_staking() {
                                picked.set(next);
                            }
                        }
                    }),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_3())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .items_baseline()
                                    .justify_between()
                                    .gap_3(),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_size(px(13.0)),
                                    )
                                    .child("Amount"),
                            )
                            .child(
                                MotionNumber::new()
                                    .look(
                                        Look::new()
                                            .text_2xl()
                                            .line_height(rems(2.0))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .tabular(),
                                    )
                                    .value(amount())
                                    .suffix(" TRN"),
                            ),
                    )
                    .child(
                        Slider::new()
                            .value(vec![amount()])
                            .min(0.0)
                            .max(token().balance)
                            .step(0.5)
                            .thumb_labels(vec!["Amount to stake".to_string()])
                            .disabled(is_staking())
                            .on_value_change({
                                let amount = amount.clone();
                                move |next: Vec<f64>| {
                                    let first = next.first().copied();
                                    amount.set(first.unwrap_or(0.0));
                                }
                            }),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .tabular(),
                            )
                            .child(
                                format!("{} TRN available", amount_of(token().balance)),
                            ),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .bg(theme().foreground.opacity(0.03))
                            .flex()
                            .flex_col()
                            .gap_2()
                            .rounded(theme().radius_lg)
                            .p_3(),
                    )
                    .child(
                        DetailRow::new()
                            .label(reward_label_of(lock))
                            .child(
                                div()
                                    .look(Look::new().font_weight(FontWeight::MEDIUM))
                                    .child(token_amount_of(reward, "TRN")),
                            ),
                    )
                    .child(
                        DetailRow::new()
                            .label("Worth today")
                            .child(usd_of(reward * token().price)),
                    )
                    .child(
                        DetailRow::new().label("Current rate").child(rate_words_of(lock)),
                    ),
            )
            .child(
                Callout::new()
                    .child(
                        "The reward is an estimate, never a promise. The price of TRN can fall while your tokens are locked.",
                    ),
            )
            .child(
                MorphButton::new()
                    .look(Look::new().w_full())
                    .state(morph_state_of(is_staking()))
                    .labels(
                        MorphLabels::new(stake_label_of(amount()), "Staking", "Staked"),
                    )
                    .size(ButtonSize::Lg)
                    .disabled(amount() <= 0.0)
                    .on_click({
                        let is_asking = is_asking.clone();
                        move |_| is_asking.set(true)
                    }),
            )
            .child(Illustrative::new().text("Illustrative rates and prices"))
            .child(
                Confirm::new()
                    .is_open(is_asking())
                    .title("Lock these tokens?")
                    .text(confirm_words_of(amount(), lock))
                    .action("Lock and stake")
                    .on_close(move |_| is_asking.set(false))
                    .on_confirm(move |_| is_staking.set(true)),
            )
            .into_any_element()
    }
}
