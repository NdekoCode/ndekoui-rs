use leptos::ev;
use leptos::prelude::*;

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
pub fn Crypto12() -> impl IntoView {
    let amount = RwSignal::new(10.0_f64);
    let picked = RwSignal::new("flexible".to_string());
    let is_asking = RwSignal::new(false);
    let is_staking = RwSignal::new(false);
    let is_staked = RwSignal::new(false);
    let lock = move || lock_of(&picked.get());
    let reward = move || reward_of(amount.get(), lock());
    let thumb = Signal::derive(move || vec![amount.get()]);
    let state = Signal::derive(move || morph_state_of(is_staking.get()));
    let labels =
        Signal::derive(move || MorphLabels::new(stake_label_of(amount.get()), "Staking", "Staked"));
    let has_none = Signal::derive(move || amount.get() <= 0.0);
    let reward_label = Signal::derive(move || reward_label_of(lock()));
    let confirm_words = Signal::derive(move || confirm_words_of(amount.get(), lock()));

    use_work(is_staking, STAKE_MS, move || is_staked.set(true));

    let ask = Callback::new(move |_: ev::MouseEvent| is_asking.set(true));
    let restart = Callback::new(move |_: ev::MouseEvent| is_staked.set(false));
    let change_lock = move |next: String| {
        if !is_staking.get_untracked() {
            picked.set(next);
        }
    };
    let change_amount = move |next: Vec<f64>| {
        let first = next.first().copied();
        amount.set(first.unwrap_or(0.0));
    };
    let form = move || {
        view! {
            <Segments
                value=picked
                segments=lock_segments()
                label="Lock period"
                on_value_change=change_lock
            />
            <div class="flex flex-col gap-3">
                <div class="flex items-baseline justify-between gap-3">
                    <span class="text-muted-foreground text-[13px]">"Amount"</span>
                    <MotionNumber
                        value=amount
                        suffix=" TRN"
                        class="text-2xl font-semibold tabular-nums"
                    />
                </div>
                <Slider
                    value=thumb
                    min=0.0
                    max=token().balance
                    step=0.5
                    thumb_labels=vec!["Amount to stake".to_string()]
                    disabled=is_staking
                    on_value_change=change_amount
                />
                <p class="text-muted-foreground text-xs tabular-nums">
                    {amount_of(token().balance)} " TRN available"
                </p>
            </div>
            <div class="bg-foreground/[0.03] flex flex-col gap-2 rounded-lg p-3">
                <DetailRow label=reward_label>
                    <span class="font-medium">{move || token_amount_of(reward(), "TRN")}</span>
                </DetailRow>
                <DetailRow label="Worth today">
                    {move || usd_of(reward() * token().price)}
                </DetailRow>
                <DetailRow label="Current rate">{move || rate_words_of(lock())}</DetailRow>
            </div>
            <Callout>
                "The reward is an estimate, never a promise. The price of TRN can fall while your tokens are locked."
            </Callout>
            <MorphButton
                state=state
                labels=labels
                size=ButtonSize::Lg
                class="w-full"
                disabled=has_none
                on_click=ask
            />
            <Illustrative text="Illustrative rates and prices" />
        }
    };
    let body = move || {
        if !is_staked.get() {
            return form().into_any();
        }
        let words = untrack(move || staked_words_of(amount.get(), lock()));
        view! {
            <Outcome tone=StatusOrbTone::Success title="Your stake is active" text=words>
                <Button variant=ButtonVariant::Outline on_click=restart>
                    "Stake more"
                </Button>
            </Outcome>
        }
        .into_any()
    };
    let hint = Signal::derive(move || {
        let is_open = !is_staked.get();
        is_open.then(|| {
            "Lock tokens to help run the network and earn a share of its fees.".to_string()
        })
    });

    view! {
        <Panel title="Stake TRN" hint=hint>
            {body}
            <Confirm
                is_open=is_asking
                title="Lock these tokens?"
                text=confirm_words
                action="Lock and stake"
                on_close=move |_: ()| is_asking.set(false)
                on_confirm=move |_: ()| is_staking.set(true)
            />
        </Panel>
    }
}
