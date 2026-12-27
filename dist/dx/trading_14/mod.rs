use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::toast::{self, ToastAction, ToastOptions};

use self::parts::panel::{ILLUSTRATIVE, Panel};
use self::parts::ticket::Side;
use crate::components::animated_size::AnimatedSize;
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::slider::Slider;
use crate::components::sparkline::money_of;

const COUNT: usize = 5;

const BAR: &str = "flex h-3 w-full gap-0.5 overflow-hidden rounded-full";

const SLICE: &str = "h-full min-w-0 transition-[flex-grow] duration-200 ease-(--ease-out-strong) motion-reduce:transition-none";

const SMALLEST_TRADE: f64 = 1.0;

#[derive(Clone, Copy, Debug, PartialEq)]
struct Sleeve {
    name: &'static str,
    color: &'static str,
    value: f64,
}

const SLEEVES: [Sleeve; COUNT] = [
    Sleeve {
        name: "Large companies",
        color: "var(--series-1)",
        value: 21_480.0,
    },
    Sleeve {
        name: "Small companies",
        color: "var(--series-2)",
        value: 6_120.0,
    },
    Sleeve {
        name: "Government bonds",
        color: "var(--series-3)",
        value: 9_300.0,
    },
    Sleeve {
        name: "Property",
        color: "var(--series-4)",
        value: 3_840.0,
    },
    Sleeve {
        name: "Cash",
        color: "var(--series-5)",
        value: 3_260.0,
    },
];

const PLAN: [f64; COUNT] = [40.0, 15.0, 30.0, 10.0, 5.0];

type Shares = [f64; COUNT];

fn first_values() -> Shares {
    SLEEVES.map(|sleeve| sleeve.value)
}

fn sum_of(shares: &Shares) -> f64 {
    shares.iter().sum()
}

fn percent_of(value: f64, total: f64) -> f64 {
    value / total * 100.0
}

fn with_target(targets: Shares, index: usize, percent: f64) -> Shares {
    let mut next = targets;
    if let Some(target) = next.get_mut(index) {
        *target = percent;
    }
    next
}

fn filled_to_hundred(targets: Shares) -> Shares {
    let total = sum_of(&targets);
    if total <= 0.0 {
        return PLAN;
    }
    let mut next = targets.map(|target| (target / total * 100.0).floor());
    let missing = 100.0 - sum_of(&next);
    let mut widest = 0;
    for (index, share) in next.iter().enumerate() {
        if *share > next[widest] {
            widest = index;
        }
    }
    next[widest] += missing;
    next
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Trade {
    name: &'static str,
    side: Side,
    amount: f64,
}

fn trades_of(values: &Shares, targets: &Shares) -> Vec<Trade> {
    let total = sum_of(values);
    let mut trades = Vec::new();
    for (index, sleeve) in SLEEVES.iter().enumerate() {
        let wanted = targets[index] / 100.0 * total;
        let gap = wanted - values[index];
        let is_cash = index + 1 == COUNT;
        let is_small = gap.abs() < SMALLEST_TRADE;
        if is_cash || is_small {
            continue;
        }
        let mut side = Side::Buy;
        if gap < 0.0 {
            side = Side::Sell;
        }
        trades.push(Trade {
            name: sleeve.name,
            side,
            amount: gap.abs(),
        });
    }
    trades
}

fn settled_values_of(values: &Shares, targets: &Shares) -> Shares {
    let total = sum_of(values);
    targets.map(|target| target / 100.0 * total)
}

fn is_whole(targets: &Shares) -> bool {
    let gap = sum_of(targets) - 100.0;
    gap.abs() < 0.01
}

fn total_words_of(targets: &Shares) -> String {
    let total = sum_of(targets);
    let gap = 100.0 - total;
    let size = gap.abs();
    if size < 0.01 {
        return "Targets add up to 100%".to_string();
    }
    if gap > 0.0 {
        return format!("{size:.0}% left to assign");
    }
    format!("{size:.0}% too much")
}

fn total_class_of(is_whole: bool) -> &'static str {
    if is_whole {
        return "text-success-foreground text-[13px] font-medium tabular-nums";
    }
    "text-warning-foreground text-[13px] font-medium tabular-nums"
}

fn place_words_of(count: usize) -> String {
    if count == 0 {
        return "Nothing to trade".to_string();
    }
    if count == 1 {
        return "Place 1 trade".to_string();
    }
    format!("Place {count} trades")
}

fn slice_style_of(share: f64, color: &str) -> String {
    let grow = share.max(0.01);
    format!("flex-grow:{grow:.2};flex-basis:0;background-color:{color}")
}

fn bar_words_of(name: &str, shares: &Shares) -> String {
    let total = sum_of(shares).max(1.0);
    let mut parts = Vec::new();
    for (index, sleeve) in SLEEVES.iter().enumerate() {
        let label = sleeve.name;
        let percent = percent_of(shares[index], total);
        parts.push(format!("{label} {percent:.0}%"));
    }
    let list = parts.join(", ");
    format!("{name}: {list}")
}

#[component]
fn ShareBar(name: &'static str, shares: Shares) -> Element {
    rsx! {
        div { class: "flex items-center gap-3",
            span { class: "text-muted-foreground w-12 shrink-0 text-xs", "{name}" }
            div { role: "img", "aria-label": bar_words_of(name, &shares), class: BAR,
                for (index , sleeve) in SLEEVES.into_iter().enumerate() {
                    span {
                        key: "{sleeve.name}",
                        class: SLICE,
                        style: slice_style_of(shares[index], sleeve.color),
                    }
                }
            }
        }
    }
}

#[component]
pub fn Trading14() -> Element {
    let mut values = use_signal(first_values);
    let mut targets = use_signal(|| PLAN);
    let current = values();
    let wanted = targets();
    let total = sum_of(&current);
    let is_ready = is_whole(&wanted);
    let trades = trades_of(&current, &wanted);
    let trade_count = trades.len();
    let place = move |_: MouseEvent| {
        let before = values();
        let next = settled_values_of(&before, &targets());
        values.set(next);
        let undo = ToastAction::new("Undo", move |_| {
            let mut values = values;
            values.set(before);
        });
        let options = ToastOptions::new().action(undo);
        toast::success("Portfolio rebalanced", options);
    };
    rsx! {
        Panel {
            title: "Allocation",
            note: ILLUSTRATIVE,
            class: "max-w-lg",
            actions: rsx! {
                span { class: "text-sm font-semibold tabular-nums", {money_of(total)} }
            },
            div { class: "flex flex-col gap-2 px-4 pb-4",
                ShareBar { name: "Today", shares: current }
                ShareBar { name: "Target", shares: wanted }
            }
            ul { class: "flex flex-col gap-3 px-4 pb-4",
                for (index , sleeve) in SLEEVES.into_iter().enumerate() {
                    li { key: "{sleeve.name}", class: "flex flex-col gap-2",
                        div { class: "flex items-center gap-2 text-[13px]",
                            span {
                                "aria-hidden": "true",
                                class: "size-2 shrink-0 rounded-full",
                                style: "background-color:{sleeve.color}",
                            }
                            span { class: "min-w-0 flex-1 truncate font-medium", "{sleeve.name}" }
                            span { class: "text-muted-foreground tabular-nums",
                                "{percent_of(current[index], total):.1}% now"
                            }
                            span { class: "w-10 text-end font-medium tabular-nums", "{wanted[index]:.0}%" }
                        }
                        Slider {
                            value: vec![wanted[index]],
                            min: 0.0,
                            max: 100.0,
                            step: 1.0,
                            thumb_labels: vec![format!("Target for {}, in percent", sleeve.name)],
                            on_value_change: move |next: Vec<f64>| {
                                let percent = next.first().copied().unwrap_or(0.0);
                                let changed = with_target(targets(), index, percent);
                                targets.set(changed);
                            },
                        }
                    }
                }
            }
            div { class: "flex min-h-8 items-center justify-between gap-3 px-4",
                p { role: "status", class: total_class_of(is_ready), {total_words_of(&wanted)} }
                if !is_ready {
                    Button {
                        variant: ButtonVariant::Outline,
                        size: ButtonSize::Sm,
                        onclick: move |_| {
                            let next = filled_to_hundred(targets());
                            targets.set(next);
                        },
                        "Bring to 100%"
                    }
                }
            }
            AnimatedSize {
                if is_ready {
                    ul { class: "flex flex-col gap-1.5 px-4 pt-3",
                        for trade in trades {
                            li { key: "{trade.name}", class: "flex justify-between gap-3 text-[13px] tabular-nums",
                                span {
                                    span { class: cn(&["font-medium", trade.side.ink()]), "{trade.side.word()} " }
                                    "{trade.name}"
                                }
                                span { class: "font-medium", {money_of(trade.amount)} }
                            }
                        }
                    }
                }
            }
            div { class: "p-4",
                Button {
                    size: ButtonSize::Lg,
                    class: "w-full",
                    disabled: !is_ready || trade_count == 0,
                    onclick: place,
                    {place_words_of(trade_count)}
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
