use dioxus::prelude::*;

use crate::components::motion_number::MotionNumber;
use crate::components::crypto_07::parts::panel::{
    Callout, CalloutTone, DetailRow, Illustrative, Outcome, Panel, morph_state_of, orb_tone_of,
    use_work,
};
use crate::components::crypto_07::parts::wallet::{MONEY, usd_of};
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::chat_motion::Fold;
use crate::components::morph_button::{MorphButton, MorphLabels};
use crate::components::radio_group::{RadioGroup, RadioGroupItem};
use crate::components::token_mark::{TokenMark, TokenMarkSize};

const CONFIRM_MS: u64 = 1400;

const SENT_USD: f64 = 602.5;

const BALANCE_USD: f64 = 605.0;

const CHOICE: &str = "bg-foreground/[0.03] has-data-checked:bg-foreground/[0.07] flex cursor-pointer items-center gap-3 rounded-lg p-3 transition-colors duration-150";

#[derive(Debug, PartialEq)]
struct Speed {
    id: &'static str,
    name: &'static str,
    wait: &'static str,
    fee_usd: f64,
}

static SPEEDS: [Speed; 3] = [
    Speed {
        id: "slow",
        name: "Slow",
        wait: "About 10 minutes",
        fee_usd: 0.42,
    },
    Speed {
        id: "normal",
        name: "Normal",
        wait: "About 2 minutes",
        fee_usd: 1.24,
    },
    Speed {
        id: "fast",
        name: "Fast",
        wait: "Under 20 seconds",
        fee_usd: 3.9,
    },
];

fn speed_of(id: &str) -> &'static Speed {
    let speed = SPEEDS.iter().find(|speed| speed.id == id);
    speed.unwrap_or(&SPEEDS[1])
}

fn is_short_of(id: &str) -> bool {
    let total = SENT_USD + speed_of(id).fee_usd;
    total > BALANCE_USD
}

fn missing_words_of(id: &str) -> String {
    let total = SENT_USD + speed_of(id).fee_usd;
    let missing = usd_of(total - BALANCE_USD);
    format!("You are {missing} short with this fee. Choose a slower one or send less.")
}

fn outcome_title_of(is_sent: bool) -> &'static str {
    if is_sent {
        return "Transaction sent";
    }
    "Transaction rejected"
}

fn outcome_words_of(is_sent: bool, id: &str) -> String {
    if is_sent {
        let wait = speed_of(id).wait;
        return format!(
            "The network has it. Expected time: {}.",
            wait.to_lowercase()
        );
    }
    "Nothing left your wallet and no fee was paid.".to_string()
}

#[component]
pub fn Crypto07() -> Element {
    let mut picked = use_signal(|| "normal".to_string());
    let mut is_confirming = use_signal(|| false);
    let mut outcome = use_signal(|| None::<bool>);
    let id = picked();
    let is_short = is_short_of(&id);
    let total = SENT_USD + speed_of(&id).fee_usd;

    use_work(is_confirming, CONFIRM_MS, move || outcome.set(Some(true)));

    let reopen = move |_| outcome.set(None);

    if let Some(is_sent) = outcome() {
        let title = outcome_title_of(is_sent);
        let text = outcome_words_of(is_sent, &id);
        return rsx! {
            Panel { title: "Review the transaction",
                Outcome { tone: orb_tone_of(is_sent), title, text,
                    Button { variant: ButtonVariant::Outline, onclick: reopen, "Back to the review" }
                }
            }
        };
    }

    rsx! {
        Panel { title: "Review the transaction", hint: "Check who gets what before you approve.",
            div { class: "flex items-center gap-3",
                TokenMark { seed: "TRN", badge: "tarnway", size: TokenMarkSize::Lg }
                div { class: "flex min-w-0 flex-col",
                    span { class: "text-xl font-semibold tabular-nums", "12.5 TRN" }
                    span { class: "text-muted-foreground truncate text-[13px]", "to Ines Varga, on Tarnway" }
                }
            }
            RadioGroup {
                aria_label: "Network fee",
                class: "flex flex-col gap-1.5",
                value: id.clone(),
                disabled: is_confirming(),
                on_value_change: move |next: String| picked.set(next),
                for speed in SPEEDS.iter() {
                    label { key: "{speed.id}", class: CHOICE,
                        RadioGroupItem { value: speed.id }
                        span { class: "flex min-w-0 flex-1 flex-col",
                            span { class: "text-[13px] font-medium", "{speed.name}" }
                            span { class: "text-muted-foreground text-xs", "{speed.wait}" }
                        }
                        span { class: "text-[13px] tabular-nums", {usd_of(speed.fee_usd)} }
                    }
                }
            }
            div { class: "flex flex-col gap-2",
                DetailRow { label: "Amount", {usd_of(SENT_USD)} }
                DetailRow { label: "Network fee", {usd_of(speed_of(&id).fee_usd)} }
                DetailRow { label: "Total",
                    MotionNumber { value: total, format: MONEY, class: "font-medium" }
                }
            }
            Fold { open: is_short,
                Callout { tone: CalloutTone::Danger, {missing_words_of(&id)} }
            }
            div { class: "flex gap-2",
                Button {
                    variant: ButtonVariant::Outline,
                    size: ButtonSize::Lg,
                    disabled: is_confirming(),
                    onclick: move |_| outcome.set(Some(false)),
                    "Reject"
                }
                MorphButton {
                    state: morph_state_of(is_confirming()),
                    labels: MorphLabels::new("Approve and send", "Approving", "Approved"),
                    size: ButtonSize::Lg,
                    disabled: is_short,
                    class: "flex-1",
                    onclick: move |_| is_confirming.set(true),
                }
            }
            Illustrative { text: "Illustrative prices. An approved transfer cannot be undone." }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
