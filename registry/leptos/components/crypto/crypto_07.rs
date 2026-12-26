use leptos::ev;
use leptos::prelude::*;

use crate::components::core::motion_number::MotionNumber;
use crate::components::crypto::parts::panel::{
    Callout, CalloutTone, DetailRow, Illustrative, Outcome, Panel, morph_state_of, orb_tone_of,
    use_work,
};
use crate::components::crypto::parts::wallet::{MONEY, usd_of};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Fold;
use crate::components::ui::morph_button::{MorphButton, MorphLabels};
use crate::components::ui::radio_group::{RadioGroup, RadioGroupItem};
use crate::components::ui::token_mark::{TokenMark, TokenMarkSize};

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

fn speed_choice(speed: &'static Speed) -> impl IntoView {
    view! {
        <label class=CHOICE>
            <RadioGroupItem value=speed.id />
            <span class="flex min-w-0 flex-1 flex-col">
                <span class="text-[13px] font-medium">{speed.name}</span>
                <span class="text-muted-foreground text-xs">{speed.wait}</span>
            </span>
            <span class="text-[13px] tabular-nums">{usd_of(speed.fee_usd)}</span>
        </label>
    }
}

#[component]
pub fn Crypto07() -> impl IntoView {
    let picked = RwSignal::new("normal".to_string());
    let is_confirming = RwSignal::new(false);
    let outcome = RwSignal::new(None::<bool>);
    let is_short = Signal::derive(move || is_short_of(&picked.get()));
    let fee = move || speed_of(&picked.get()).fee_usd;
    let total = Signal::derive(move || SENT_USD + fee());
    let state = Signal::derive(move || morph_state_of(is_confirming.get()));

    use_work(is_confirming, CONFIRM_MS, move || outcome.set(Some(true)));

    let reopen = Callback::new(move |_: ev::MouseEvent| outcome.set(None));
    let reject = Callback::new(move |_: ev::MouseEvent| outcome.set(Some(false)));
    let approve = Callback::new(move |_: ev::MouseEvent| is_confirming.set(true));

    let form = move || {
        let choices = SPEEDS.iter().map(speed_choice);
        view! {
            <div class="flex items-center gap-3">
                <TokenMark seed="TRN" badge="tarnway" size=TokenMarkSize::Lg />
                <div class="flex min-w-0 flex-col">
                    <span class="text-xl font-semibold tabular-nums">"12.5 TRN"</span>
                    <span class="text-muted-foreground truncate text-[13px]">
                        "to Ines Varga, on Tarnway"
                    </span>
                </div>
            </div>
            <RadioGroup
                attr:aria-label="Network fee"
                class="flex flex-col gap-1.5"
                value=picked
                disabled=is_confirming
                on_value_change=move |next: String| picked.set(next)
            >
                {choices.collect_view()}
            </RadioGroup>
            <div class="flex flex-col gap-2">
                <DetailRow label="Amount">{usd_of(SENT_USD)}</DetailRow>
                <DetailRow label="Network fee">{move || usd_of(fee())}</DetailRow>
                <DetailRow label="Total">
                    <MotionNumber value=total format=MONEY class="font-medium" />
                </DetailRow>
            </div>
            <Fold open=is_short>
                <Callout tone=CalloutTone::Danger>
                    {move || missing_words_of(&picked.get())}
                </Callout>
            </Fold>
            <div class="flex gap-2">
                <Button
                    variant=ButtonVariant::Outline
                    size=ButtonSize::Lg
                    disabled=is_confirming
                    on_click=reject
                >
                    "Reject"
                </Button>
                <MorphButton
                    state=state
                    labels=MorphLabels::new("Approve and send", "Approving", "Approved")
                    size=ButtonSize::Lg
                    disabled=is_short
                    class="flex-1"
                    on_click=approve
                />
            </div>
            <Illustrative text="Illustrative prices. An approved transfer cannot be undone." />
        }
    };
    let body = move || match outcome.get() {
        Some(is_sent) => {
            let title = outcome_title_of(is_sent);
            let text = outcome_words_of(is_sent, &picked.get_untracked());
            view! {
                <Outcome tone=orb_tone_of(is_sent) title=title text=text>
                    <Button variant=ButtonVariant::Outline on_click=reopen>
                        "Back to the review"
                    </Button>
                </Outcome>
            }
            .into_any()
        }
        None => form().into_any(),
    };
    let hint = Signal::derive(move || {
        let is_open = outcome.get().is_none();
        is_open.then(|| "Check who gets what before you approve.".to_string())
    });

    view! {
        <Panel title="Review the transaction" hint=hint>
            {body}
        </Panel>
    }
}
