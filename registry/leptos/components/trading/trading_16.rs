use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;

use super::parts::panel::{FigureRow, ILLUSTRATIVE, Panel};
use super::parts::ticket::price_from;
use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;
use crate::components::ui::slider::Slider;
use crate::components::ui::sparkline::{figure_of, money_of};

const HIGHEST_RISK: f64 = 3.0;

const CAUTION_RISK: f64 = 2.0;

const RAIL: &str = "relative h-2 w-full overflow-hidden rounded-full";

const RAIL_PART: &str = "absolute inset-y-0 transition-[left,width] duration-200 ease-(--ease-out-strong) motion-reduce:transition-none";

const PROBLEM: &str = "text-destructive-ink text-[13px] text-pretty transition-opacity duration-150 starting:opacity-0";

#[derive(Clone, Debug, PartialEq)]
struct Entries {
    account: String,
    entry: String,
    stop: String,
    target: String,
    risk: f64,
}

fn first_entries() -> Entries {
    Entries {
        account: "25000".to_string(),
        entry: "92.50".to_string(),
        stop: "88.00".to_string(),
        target: "104.00".to_string(),
        risk: 1.0,
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Sizing {
    shares: f64,
    cost: f64,
    loss: f64,
    gain: f64,
    ratio: f64,
    stop_part: f64,
    is_capped: bool,
}

fn sizing_of(entries: &Entries) -> Result<Sizing, &'static str> {
    let account = price_from(&entries.account).ok_or("Enter the size of the account")?;
    let entry = price_from(&entries.entry).ok_or("Enter an entry price above zero")?;
    let stop = price_from(&entries.stop).ok_or("Enter a stop price above zero")?;
    let target = price_from(&entries.target).ok_or("Enter a target price above zero")?;
    let distance = entry - stop;
    if distance == 0.0 {
        return Err("The stop has to differ from the entry");
    }
    let reach = target - entry;
    let is_same_way = distance.signum() == reach.signum();
    if !is_same_way || reach == 0.0 {
        return Err("The target sits on the other side of the entry from the stop");
    }
    let allowed_loss = account * entries.risk / 100.0;
    let wanted = (allowed_loss / distance.abs()).floor();
    let affordable = (account / entry).floor();
    let shares = wanted.min(affordable);
    if shares < 1.0 {
        return Err("One share already risks more than that");
    }
    let whole = distance.abs() + reach.abs();
    Ok(Sizing {
        shares,
        cost: shares * entry,
        loss: shares * distance.abs(),
        gain: shares * reach.abs(),
        ratio: reach.abs() / distance.abs(),
        stop_part: distance.abs() / whole * 100.0,
        is_capped: wanted > affordable,
    })
}

fn share_words_of(shares: f64) -> String {
    if shares == 1.0 {
        return "1 share".to_string();
    }
    let count = figure_of(shares, 0);
    format!("{count} shares")
}

fn risk_words_of(risk: f64) -> &'static str {
    if risk > CAUTION_RISK {
        return "Ten losses in a row would cost a fifth of the account or more.";
    }
    "Most plans keep this at 2% or less."
}

fn risk_ink_of(risk: f64) -> &'static str {
    if risk > CAUTION_RISK {
        return "text-warning-foreground text-xs text-pretty";
    }
    "text-muted-foreground text-xs text-pretty"
}

fn ratio_words_of(ratio: f64) -> String {
    format!("{ratio:.1} to 1")
}

fn loss_style_of(sizing: &Sizing) -> String {
    let width = sizing.stop_part;
    format!("left:0;width:{width:.2}%")
}

fn gain_style_of(sizing: &Sizing) -> String {
    let left = sizing.stop_part;
    let width = 100.0 - left;
    format!("left:{left:.2}%;width:{width:.2}%")
}

const CAPPED: &str = "The account buys fewer shares than the risk would allow.";

#[component]
fn FigureField(
    label: &'static str,
    #[prop(into)] value: Signal<String>,
    #[prop(into)] on_change: Callback<String>,
) -> impl IntoView {
    let is_wrong = Signal::derive(move || value.with(|value| price_from(value).is_none()));
    view! {
        <Field invalid=is_wrong class="gap-0">
            <FieldLabel class="mb-1.5">{label}</FieldLabel>
            <Input
                attr:inputmode="decimal"
                attr:autocomplete="off"
                class="tabular-nums"
                value=value
                on_value_change=on_change
            />
        </Field>
    }
}

#[component]
fn SizingFacts(#[prop(into)] sizing: Signal<Sizing>) -> impl IntoView {
    view! {
        <div class="flex flex-col gap-4">
            <div>
                <p class="text-muted-foreground text-xs">"Position size"</p>
                <p class="text-2xl leading-8 font-semibold tabular-nums">
                    {move || share_words_of(sizing.get().shares)}
                </p>
            </div>
            <div class="flex flex-col gap-1.5">
                <div aria-hidden="true" class=RAIL>
                    <span
                        class=cn(&[RAIL_PART, "bg-destructive/70"])
                        style=move || loss_style_of(&sizing.get())
                    ></span>
                    <span
                        class=cn(&[RAIL_PART, "border-card bg-success/70 border-l-2"])
                        style=move || gain_style_of(&sizing.get())
                    ></span>
                </div>
                <div class="flex justify-between text-xs font-medium tabular-nums">
                    <span class="text-destructive-ink">
                        "Lose " {move || money_of(sizing.get().loss)}
                    </span>
                    <span class="text-success-foreground">
                        "Gain " {move || money_of(sizing.get().gain)}
                    </span>
                </div>
            </div>
            <dl class="flex flex-col">
                <FigureRow label="Reward for the risk">
                    {move || ratio_words_of(sizing.get().ratio)}
                </FigureRow>
                <FigureRow label="Cost of the position">
                    {move || money_of(sizing.get().cost)}
                </FigureRow>
            </dl>
            <Show when=move || sizing.get().is_capped>
                <p class="text-warning-foreground text-xs text-pretty">{CAPPED}</p>
            </Show>
        </div>
    }
}

#[component]
pub fn Trading16() -> impl IntoView {
    let entries = RwSignal::new(first_entries());
    let sizing = Memo::new(move |_| entries.with(sizing_of));
    let is_first = Signal::derive(move || entries.with(|entries| *entries == first_entries()));
    let account = Signal::derive(move || entries.with(|entries| entries.account.clone()));
    let entry = Signal::derive(move || entries.with(|entries| entries.entry.clone()));
    let stop = Signal::derive(move || entries.with(|entries| entries.stop.clone()));
    let target = Signal::derive(move || entries.with(|entries| entries.target.clone()));
    let risk = Signal::derive(move || entries.with(|entries| entries.risk));
    let risk_values = Signal::derive(move || vec![risk.get()]);
    let risk_text = move || {
        let risk = risk.get();
        format!("{risk:.2}%")
    };
    let change_risk = move |values: Vec<f64>| {
        let risk = values.first().copied().unwrap_or(1.0);
        entries.update(|entries| entries.risk = risk);
    };
    let thumb_labels = vec!["Risk on this trade, in percent of the account".to_string()];
    let reset = move |_: ev::MouseEvent| entries.set(first_entries());
    let good_sizing = Memo::new(move |last: Option<&Option<Sizing>>| {
        let kept = last.copied().flatten();
        sizing.get().ok().or(kept)
    });
    let is_good = move || sizing.with(Result::is_ok);
    let problem = move || sizing.get().err().unwrap_or_default();
    let facts = move || {
        let first = good_sizing.get_untracked()?;
        let shown = Signal::derive(move || good_sizing.get().unwrap_or(first));
        Some(view! { <SizingFacts sizing=shown /> })
    };
    view! {
        <Panel
            title="Position size"
            note=ILLUSTRATIVE
            class="max-w-2xl"
            actions=move || {
                view! {
                    <Button
                        variant=ButtonVariant::Ghost
                        size=ButtonSize::Sm
                        disabled=is_first
                        on_click=reset
                    >
                        "Reset"
                    </Button>
                }
            }
        >
            <div class="grid gap-6 px-4 pb-4 @lg:grid-cols-2">
                <div class="flex flex-col gap-4">
                    <FigureField
                        label="Account size"
                        value=account
                        on_change=move |text: String| {
                            entries.update(|entries| entries.account = text)
                        }
                    />
                    <div class="flex flex-col gap-2">
                        <div class="flex justify-between text-[13px]">
                            <span class="font-medium">"Risk on this trade"</span>
                            <span class="font-medium tabular-nums">{risk_text}</span>
                        </div>
                        <Slider
                            value=risk_values
                            min=0.25
                            max=HIGHEST_RISK
                            step=0.25
                            thumb_labels=thumb_labels
                            on_value_change=change_risk
                        />
                        <p class=move || risk_ink_of(risk.get())>
                            {move || risk_words_of(risk.get())}
                        </p>
                    </div>
                    <div class="grid grid-cols-3 gap-2">
                        <FigureField
                            label="Entry"
                            value=entry
                            on_change=move |text: String| {
                                entries.update(|entries| entries.entry = text)
                            }
                        />
                        <FigureField
                            label="Stop"
                            value=stop
                            on_change=move |text: String| {
                                entries.update(|entries| entries.stop = text)
                            }
                        />
                        <FigureField
                            label="Target"
                            value=target
                            on_change=move |text: String| {
                                entries.update(|entries| entries.target = text)
                            }
                        />
                    </div>
                </div>
                <div aria-live="polite" class="bg-foreground/[0.03] rounded-lg p-4">
                    <AnimatedSize>
                        <Show
                            when=is_good
                            fallback=move || view! { <p class=PROBLEM>{problem}</p> }
                        >
                            {facts}
                        </Show>
                    </AnimatedSize>
                </div>
            </div>
        </Panel>
    }
}
