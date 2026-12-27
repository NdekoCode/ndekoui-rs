use dioxus::prelude::*;
use ndekoui_dioxus::icons::ChevronDownIcon;

use crate::components::motion_number::MotionNumber;
use crate::components::crypto_19::parts::panel::{Illustrative, LINK_ROW, Panel};
use crate::components::crypto_19::parts::wallet::{
    MONEY, NETWORKS, TOKENS, Token, token_amount_of, usd_of, value_of,
};
use crate::components::chat_motion::Fold;
use crate::components::token_mark::{TokenMark, TokenMarkSize};

const SERIES: [&str; 4] = [
    "background-color:var(--series-1)",
    "background-color:var(--series-2)",
    "background-color:var(--series-3)",
    "background-color:var(--series-4)",
];

const SEGMENT: &str = "h-full min-w-1 cursor-pointer rounded-sm transition-opacity duration-150 outline-none focus-visible:ring-[3px] focus-visible:ring-ring/40 data-dimmed:opacity-30";

const DOT: &str = "size-2.5 shrink-0 rounded-[3px]";

fn tokens_on(id: &str) -> Vec<&'static Token> {
    TOKENS.iter().filter(|token| token.network == id).collect()
}

fn total_on(id: &str) -> f64 {
    tokens_on(id).iter().map(|token| value_of(token)).sum()
}

fn total() -> f64 {
    TOKENS.iter().map(value_of).sum()
}

fn share_of(id: &str) -> f64 {
    total_on(id) / total() * 100.0
}

fn share_words_of(id: &str) -> String {
    let share = share_of(id);
    format!("{share:.1}%")
}

fn segment_style_of(index: usize) -> String {
    let id = NETWORKS[index].id;
    let share = share_of(id);
    let color = SERIES[index];
    format!("{color};flex-grow:{share:.2};flex-basis:0")
}

fn segment_label_of(index: usize) -> String {
    let network = &NETWORKS[index];
    let share = share_words_of(network.id);
    format!("{}, {share}", network.name)
}

fn toggled(open: Option<usize>, index: usize) -> Option<usize> {
    let is_open = open == Some(index);
    if is_open {
        return None;
    }
    Some(index)
}

fn is_dimmed(open: Option<usize>, index: usize) -> bool {
    open.is_some_and(|open| open != index)
}

fn dimmed_of(open: Option<usize>, index: usize) -> Option<&'static str> {
    is_dimmed(open, index).then_some("")
}

fn shown_total_of(open: Option<usize>) -> f64 {
    let Some(index) = open else {
        return total();
    };
    total_on(NETWORKS[index].id)
}

fn shown_words_of(open: Option<usize>) -> String {
    let Some(index) = open else {
        return "On four networks".to_string();
    };
    format!("On {}", NETWORKS[index].name)
}

#[component]
fn NetworkGroup(index: usize, is_open: bool, on_toggle: EventHandler<usize>) -> Element {
    let network = &NETWORKS[index];
    rsx! {
        li {
            button {
                r#type: "button",
                "aria-expanded": "{is_open}",
                class: LINK_ROW,
                onclick: move |_| on_toggle.call(index),
                span { "aria-hidden": "true", class: DOT, style: SERIES[index] }
                span { class: "min-w-0 flex-1 truncate text-[13px] font-medium", "{network.name}" }
                span { class: "text-muted-foreground text-xs tabular-nums", {share_words_of(network.id)} }
                span { class: "w-20 text-end text-[13px] tabular-nums", {usd_of(total_on(network.id))} }
                ChevronDownIcon {
                    class: "text-muted-foreground size-4 shrink-0 transition-[rotate] duration-150 in-aria-expanded:rotate-180",
                }
            }
            Fold { open: is_open,
                ul { class: "flex flex-col gap-2 px-2.5 pt-1 pb-3 ps-8",
                    for token in tokens_on(network.id) {
                        li { key: "{token.symbol}", class: "flex items-center gap-2 text-[13px]",
                            TokenMark { seed: token.symbol, size: TokenMarkSize::Xs }
                            span { class: "min-w-0 flex-1 truncate", "{token.name}" }
                            span { class: "text-muted-foreground tabular-nums", {token_amount_of(token.balance, token.symbol)} }
                        }
                    }
                }
            }
        }
    }
}

#[component]
pub fn Crypto19() -> Element {
    let mut opened = use_signal(|| None::<usize>);
    let mut toggle = move |index: usize| {
        let next = toggled(opened(), index);
        opened.set(next);
    };

    rsx! {
        Panel { title: "Portfolio by network",
            div { class: "flex flex-col gap-0.5",
                MotionNumber {
                    value: shown_total_of(opened()),
                    format: MONEY,
                    class: "text-3xl font-semibold tabular-nums",
                }
                span { "aria-live": "polite", class: "text-muted-foreground text-xs", {shown_words_of(opened())} }
            }
            div { role: "group", aria_label: "Share of each network", class: "flex h-8 w-full gap-1",
                for index in 0..NETWORKS.len() {
                    button {
                        key: "{index}",
                        r#type: "button",
                        aria_label: segment_label_of(index),
                        "aria-pressed": (opened() == Some(index)).to_string(),
                        "data-dimmed": dimmed_of(opened(), index),
                        class: SEGMENT,
                        style: segment_style_of(index),
                        onclick: move |_| toggle(index),
                    }
                }
            }
            ul { class: "-mx-2.5 flex flex-col",
                for index in 0..NETWORKS.len() {
                    NetworkGroup {
                        key: "{index}",
                        index,
                        is_open: opened() == Some(index),
                        on_toggle: move |index: usize| toggle(index),
                    }
                }
            }
            Illustrative {}
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
