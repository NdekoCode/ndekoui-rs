use dioxus::prelude::*;
use ndekoui_dioxus::{cn, use_id};

use crate::components::motion_number::MotionNumber;
use crate::components::crypto_16::parts::panel::{Callout, DetailRow, Illustrative, Panel};
use crate::components::crypto_16::parts::wallet::{MONEY, usd_of};
use crate::components::badge::{Badge, BadgeVariant};
use crate::components::chat_motion::Fold;
use crate::components::label::Label;
use crate::components::slider::Slider;
use crate::components::switch::Switch;

const FEES: [f64; 12] = [
    0.62, 0.48, 0.44, 0.71, 1.35, 1.9, 2.4, 2.15, 1.72, 1.24, 0.96, 0.8,
];

const NOW: usize = 9;

const TALLEST: f64 = 2.6;

const BAR: &str =
    "group/bar flex h-full min-w-0 flex-1 cursor-default items-end rounded-sm outline-none";

const BAR_FILL: &str = "group-focus-visible/bar:ring-ring/40 w-full rounded-sm transition-[background-color] duration-150 group-focus-visible/bar:ring-[3px]";

struct Action {
    name: &'static str,
    weight: f64,
}

const ACTIONS: [Action; 3] = [
    Action {
        name: "Send a token",
        weight: 1.0,
    },
    Action {
        name: "Swap",
        weight: 3.4,
    },
    Action {
        name: "Bridge",
        weight: 5.1,
    },
];

fn hour_of(index: usize) -> String {
    let hour = index * 2;
    format!("{hour:02}:00")
}

fn cheapest() -> usize {
    let mut best = 0;
    for (index, fee) in FEES.iter().enumerate() {
        if *fee < FEES[best] {
            best = index;
        }
    }
    best
}

fn level_of(fee: f64) -> &'static str {
    if fee < 0.8 {
        return "Calm";
    }
    if fee < 1.8 {
        return "Usual";
    }
    "Busy"
}

fn variant_of(fee: f64) -> BadgeVariant {
    match level_of(fee) {
        "Calm" => BadgeVariant::Success,
        "Busy" => BadgeVariant::Warning,
        _ => BadgeVariant::Secondary,
    }
}

fn height_of(fee: f64) -> String {
    let share = fee / TALLEST * 100.0;
    format!("height:{share:.1}%")
}

fn fill_of(is_shown: bool) -> &'static str {
    if is_shown {
        return "bg-primary";
    }
    "bg-foreground/15"
}

fn bar_label_of(index: usize) -> String {
    let hour = hour_of(index);
    let fee = usd_of(FEES[index]);
    format!("{hour}, {fee}")
}

fn when_words_of(index: usize) -> String {
    if index == NOW {
        return "Right now".to_string();
    }
    format!("At {}", hour_of(index))
}

fn advice() -> String {
    let best = cheapest();
    let hour = hour_of(best);
    let fee = usd_of(FEES[best]);
    format!("Cheapest around {hour}, near {fee}.")
}

fn alert_words_of(limit: f64) -> String {
    let limit = usd_of(limit);
    format!("Tell me when a transfer costs under {limit}")
}

#[component]
pub fn Crypto16() -> Element {
    let mut shown = use_signal(|| NOW);
    let mut limit = use_signal(|| 0.6_f64);
    let mut is_watching = use_signal(|| false);
    let switch_id = use_id();
    let fee = FEES[shown()];

    rsx! {
        Panel {
            title: "Network fees",
            hint: "Tarnway, a simple transfer, today",
            action: rsx! {
                Badge { variant: variant_of(fee), {level_of(fee)} }
            },
            div { class: "flex items-baseline justify-between gap-3",
                MotionNumber { value: fee, format: MONEY, class: "text-3xl font-semibold tabular-nums" }
                span { class: "text-muted-foreground text-xs tabular-nums", {when_words_of(shown())} }
            }
            div { class: "flex flex-col gap-1.5",
                div {
                    role: "group",
                    aria_label: "Fee every two hours",
                    class: "flex h-24 items-end gap-1",
                    onmouseleave: move |_| shown.set(NOW),
                    for (index, fee) in FEES.into_iter().enumerate() {
                        button {
                            key: "{index}",
                            r#type: "button",
                            aria_label: bar_label_of(index),
                            class: BAR,
                            onmouseenter: move |_| shown.set(index),
                            onfocus: move |_| shown.set(index),
                            onclick: move |_| shown.set(index),
                            span { class: cn(&[BAR_FILL, fill_of(index == shown())]), style: height_of(fee) }
                        }
                    }
                }
                div { class: "text-muted-foreground flex justify-between text-xs tabular-nums",
                    span { "00:00" }
                    span { "12:00" }
                    span { "22:00" }
                }
            }
            div { class: "flex flex-col gap-2",
                for action in ACTIONS {
                    DetailRow { key: "{action.name}", label: action.name, {usd_of(fee * action.weight)} }
                }
            }
            Callout { {advice()} }
            div { class: "flex flex-col gap-3",
                div { class: "flex items-center justify-between gap-3",
                    Label { r#for: "{switch_id}", class: "leading-snug font-normal", {alert_words_of(limit())} }
                    Switch {
                        id: "{switch_id}",
                        checked: is_watching(),
                        on_checked_change: move |next: bool| is_watching.set(next),
                    }
                }
                Fold { open: is_watching(),
                    div { class: "px-2 py-1.5",
                        Slider {
                            value: vec![limit()],
                            min: 0.3,
                            max: 1.2,
                            step: 0.1,
                            thumb_labels: vec!["Fee limit".to_string()],
                            on_value_change: move |next: Vec<f64>| {
                                let first = next.first().copied();
                                limit.set(first.unwrap_or(0.6));
                            },
                        }
                    }
                }
            }
            Illustrative { text: "Illustrative fees" }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
