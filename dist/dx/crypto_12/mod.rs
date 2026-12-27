use dioxus::prelude::*;

use crate::components::motion_number::MotionNumber;
use crate::components::crypto_12::parts::confirm::Confirm;
use crate::components::crypto_12::parts::panel::{
    Callout, DetailRow, Illustrative, Outcome, Panel, morph_state_of, use_work,
};
use crate::components::crypto_12::parts::wallet::{
    Token, amount_of, token_amount_of, token_of, usd_of,
};
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::morph_button::{MorphButton, MorphLabels};
use crate::components::segments::{Segment, Segments};
use crate::components::slider::Slider;
use crate::components::status_orb::StatusOrbTone;

const STAKE_MS: u64 = 1200;

#[derive(Debug, PartialEq)]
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

#[component]
pub fn Crypto12() -> Element {
    let mut amount = use_signal(|| 10.0_f64);
    let mut picked = use_signal(|| "flexible".to_string());
    let mut is_asking = use_signal(|| false);
    let mut is_staking = use_signal(|| false);
    let mut is_staked = use_signal(|| false);
    let lock = lock_of(&picked());
    let reward = reward_of(amount(), lock);

    use_work(is_staking, STAKE_MS, move || is_staked.set(true));

    if is_staked() {
        return rsx! {
            Panel { title: "Stake TRN",
                Outcome {
                    tone: StatusOrbTone::Success,
                    title: "Your stake is active",
                    text: staked_words_of(amount(), lock),
                    Button { variant: ButtonVariant::Outline, onclick: move |_| is_staked.set(false), "Stake more" }
                }
            }
        };
    }

    rsx! {
        Panel {
            title: "Stake TRN",
            hint: "Lock tokens to help run the network and earn a share of its fees.",
            Segments {
                value: picked(),
                segments: lock_segments(),
                label: "Lock period",
                on_value_change: move |next: String| {
                    if !is_staking() {
                        picked.set(next);
                    }
                },
            }
            div { class: "flex flex-col gap-3",
                div { class: "flex items-baseline justify-between gap-3",
                    span { class: "text-muted-foreground text-[13px]", "Amount" }
                    MotionNumber { value: amount(), suffix: " TRN", class: "text-2xl font-semibold tabular-nums" }
                }
                Slider {
                    value: vec![amount()],
                    min: 0.0,
                    max: token().balance,
                    step: 0.5,
                    thumb_labels: vec!["Amount to stake".to_string()],
                    disabled: is_staking(),
                    on_value_change: move |next: Vec<f64>| {
                        let first = next.first().copied();
                        amount.set(first.unwrap_or(0.0));
                    },
                }
                p { class: "text-muted-foreground text-xs tabular-nums",
                    "{amount_of(token().balance)} TRN available"
                }
            }
            div { class: "bg-foreground/[0.03] flex flex-col gap-2 rounded-lg p-3",
                DetailRow { label: reward_label_of(lock),
                    span { class: "font-medium", {token_amount_of(reward, "TRN")} }
                }
                DetailRow { label: "Worth today", {usd_of(reward * token().price)} }
                DetailRow { label: "Current rate", {rate_words_of(lock)} }
            }
            Callout {
                "The reward is an estimate, never a promise. The price of TRN can fall while your tokens are locked."
            }
            MorphButton {
                state: morph_state_of(is_staking()),
                labels: MorphLabels::new(stake_label_of(amount()), "Staking", "Staked"),
                size: ButtonSize::Lg,
                class: "w-full",
                disabled: amount() <= 0.0,
                onclick: move |_| is_asking.set(true),
            }
            Illustrative { text: "Illustrative rates and prices" }
            Confirm {
                is_open: is_asking(),
                title: "Lock these tokens?",
                text: confirm_words_of(amount(), lock),
                action: "Lock and stake",
                on_close: move |_| is_asking.set(false),
                on_confirm: move |_| is_staking.set(true),
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
