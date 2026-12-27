use dioxus::prelude::*;
use ndekoui_dioxus::cn;

use self::parts::panel::{FigureRow, ILLUSTRATIVE, Panel};
use self::parts::ticket::price_from;
use crate::components::animated_size::AnimatedSize;
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::field::{Field, FieldLabel};
use crate::components::input::Input;
use crate::components::slider::Slider;
use crate::components::sparkline::{figure_of, money_of};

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
fn FigureField(label: &'static str, value: String, on_change: EventHandler<String>) -> Element {
    let is_wrong = price_from(&value).is_none();
    rsx! {
        Field { invalid: is_wrong, class: "gap-0",
            FieldLabel { class: "mb-1.5", "{label}" }
            Input {
                inputmode: "decimal",
                autocomplete: "off",
                class: "tabular-nums",
                value,
                on_value_change: move |text: String| on_change.call(text),
            }
        }
    }
}

#[component]
fn SizingFacts(sizing: Sizing) -> Element {
    rsx! {
        div { class: "flex flex-col gap-4",
            div {
                p { class: "text-muted-foreground text-xs", "Position size" }
                p { class: "text-2xl leading-8 font-semibold tabular-nums", {share_words_of(sizing.shares)} }
            }
            div { class: "flex flex-col gap-1.5",
                div { "aria-hidden": "true", class: RAIL,
                    span { class: cn(&[RAIL_PART, "bg-destructive/70"]), style: loss_style_of(&sizing) }
                    span { class: cn(&[RAIL_PART, "border-card bg-success/70 border-l-2"]), style: gain_style_of(&sizing) }
                }
                div { class: "flex justify-between text-xs font-medium tabular-nums",
                    span { class: "text-destructive-ink", "Lose {money_of(sizing.loss)}" }
                    span { class: "text-success-foreground", "Gain {money_of(sizing.gain)}" }
                }
            }
            dl { class: "flex flex-col",
                FigureRow { label: "Reward for the risk", {ratio_words_of(sizing.ratio)} }
                FigureRow { label: "Cost of the position", {money_of(sizing.cost)} }
            }
            if sizing.is_capped {
                p { class: "text-warning-foreground text-xs text-pretty", {CAPPED} }
            }
        }
    }
}

#[component]
pub fn Trading16() -> Element {
    let mut entries = use_signal(first_entries);
    let shown = entries();
    let sizing = sizing_of(&shown);
    let is_first = shown == first_entries();
    rsx! {
        Panel {
            title: "Position size",
            note: ILLUSTRATIVE,
            class: "max-w-2xl",
            actions: rsx! {
                Button {
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::Sm,
                    disabled: is_first,
                    onclick: move |_| entries.set(first_entries()),
                    "Reset"
                }
            },
            div { class: "grid gap-6 px-4 pb-4 @lg:grid-cols-2",
                div { class: "flex flex-col gap-4",
                    FigureField {
                        label: "Account size",
                        value: shown.account.clone(),
                        on_change: move |text: String| entries.write().account = text,
                    }
                    div { class: "flex flex-col gap-2",
                        div { class: "flex justify-between text-[13px]",
                            span { class: "font-medium", "Risk on this trade" }
                            span { class: "font-medium tabular-nums", "{shown.risk:.2}%" }
                        }
                        Slider {
                            value: vec![shown.risk],
                            min: 0.25,
                            max: HIGHEST_RISK,
                            step: 0.25,
                            thumb_labels: vec!["Risk on this trade, in percent of the account".to_string()],
                            on_value_change: move |values: Vec<f64>| {
                                entries.write().risk = values.first().copied().unwrap_or(1.0);
                            },
                        }
                        p { class: risk_ink_of(shown.risk), {risk_words_of(shown.risk)} }
                    }
                    div { class: "grid grid-cols-3 gap-2",
                        FigureField {
                            label: "Entry",
                            value: shown.entry.clone(),
                            on_change: move |text: String| entries.write().entry = text,
                        }
                        FigureField {
                            label: "Stop",
                            value: shown.stop.clone(),
                            on_change: move |text: String| entries.write().stop = text,
                        }
                        FigureField {
                            label: "Target",
                            value: shown.target.clone(),
                            on_change: move |text: String| entries.write().target = text,
                        }
                    }
                }
                div { "aria-live": "polite", class: "bg-foreground/[0.03] rounded-lg p-4",
                    AnimatedSize {
                        match sizing {
                            Ok(sizing) => rsx! {
                                SizingFacts { sizing }
                            },
                            Err(problem) => rsx! {
                                p { class: PROBLEM, "{problem}" }
                            },
                        }
                    }
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
