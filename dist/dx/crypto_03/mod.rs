use dioxus::prelude::*;
use ndekoui_dioxus::icons::{CoinsIcon, RefreshCwIcon, SearchIcon};
use ndekoui_dioxus::{cn, use_id};

use crate::components::crypto_03::parts::panel::{EmptyNote, Illustrative, Panel, use_work};
use crate::components::crypto_03::parts::wallet::{
    TOKENS, Token, change_ink_of, network_of, percent_of, token_amount_of, usd_of, value_of,
};
use crate::components::words::{count_of, noun_of};
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::input::Input;
use crate::components::label::Label;
use crate::components::live_region::LiveRegion;
use crate::components::skeleton::Skeleton;
use crate::components::switch::Switch;
use crate::components::token_mark::TokenMark;

const LOAD_MS: u64 = 900;

const SMALL_BALANCE_USD: f64 = 5.0;

const SKELETON_ROWS: [&str; 4] = ["first", "second", "third", "fourth"];

fn matches_search(token: &Token, search: &str) -> bool {
    let wanted = search.trim().to_lowercase();
    let name = token.name.to_lowercase();
    let symbol = token.symbol.to_lowercase();
    name.contains(&wanted) || symbol.contains(&wanted)
}

fn shown_tokens(search: &str, hides_small: bool) -> Vec<&'static Token> {
    let mut shown: Vec<&'static Token> = TOKENS
        .iter()
        .filter(|token| matches_search(token, search))
        .filter(|token| !hides_small || value_of(token) >= SMALL_BALANCE_USD)
        .collect();
    shown.sort_by(|first, second| value_of(second).total_cmp(&value_of(first)));
    shown
}

fn small_count() -> usize {
    TOKENS
        .iter()
        .filter(|token| value_of(token) < SMALL_BALANCE_USD)
        .count()
}

fn small_hint() -> String {
    let count = small_count();
    let noun = noun_of(count, "token", None);
    format!("{count} {noun} under $5")
}

fn summary_of(shown: &[&'static Token]) -> String {
    let total = shown
        .iter()
        .fold(0.0, |total, token| total + value_of(token));
    let tokens = count_of(shown.len(), "token", None);
    let worth = usd_of(total);
    format!("{tokens}, {worth}")
}

#[component]
fn TokenRow(token: &'static Token) -> Element {
    let network = network_of(token.network);
    let worth = usd_of(value_of(token));
    let amount = token_amount_of(token.balance, token.symbol);
    rsx! {
        li { class: "flex items-center gap-3 px-1 py-2 transition-opacity duration-200 starting:opacity-0",
            TokenMark { seed: token.symbol, badge: network.id }
            div { class: "flex min-w-0 flex-1 flex-col",
                span { class: "truncate text-[13px] font-medium", "{token.name}" }
                span { class: "text-muted-foreground truncate text-xs", "{network.name}" }
            }
            div { class: "flex flex-col items-end tabular-nums",
                span { class: "text-[13px] font-medium", "{worth}" }
                span { class: "text-muted-foreground text-xs", "{amount}" }
            }
            span { class: cn(&["w-14 text-end text-xs tabular-nums max-sm:hidden", change_ink_of(token.change)]),
                {percent_of(token.change)}
            }
        }
    }
}

#[component]
fn LoadingRow() -> Element {
    rsx! {
        li { class: "flex items-center gap-3 px-1 py-2",
            Skeleton { class: "size-8 rounded-full" }
            div { class: "flex flex-1 flex-col gap-1.5",
                Skeleton { class: "h-3 w-24" }
                Skeleton { class: "h-2.5 w-16" }
            }
            Skeleton { class: "h-3 w-14" }
        }
    }
}

#[component]
pub fn Crypto03() -> Element {
    let mut search = use_signal(String::new);
    let mut hides_small = use_signal(|| true);
    let mut is_loading = use_signal(|| false);
    let switch_id = use_id();
    let shown = shown_tokens(&search(), hides_small());
    let is_empty = shown.is_empty();
    let summary = summary_of(&shown);

    use_work(is_loading, LOAD_MS, move || {});

    let clear = move |_| {
        search.set(String::new());
        hides_small.set(false);
    };

    rsx! {
        Panel {
            title: "Tokens",
            hint: summary.clone(),
            action: rsx! {
                Button {
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::IconSm,
                    aria_label: "Refresh the balances",
                    disabled: is_loading(),
                    class: "text-muted-foreground",
                    onclick: move |_| is_loading.set(true),
                    RefreshCwIcon { class: "size-4" }
                }
            },
            div { class: "relative",
                SearchIcon { class: "text-muted-foreground pointer-events-none absolute start-2.5 top-1/2 size-4 -translate-y-1/2" }
                Input {
                    r#type: "search",
                    aria_label: "Search a token",
                    placeholder: "Search a token",
                    class: "ps-8",
                    value: search(),
                    on_value_change: move |value: String| search.set(value),
                }
            }
            div { class: "flex items-center justify-between gap-3",
                Label { r#for: "{switch_id}", class: "font-normal", "Hide small balances" }
                div { class: "flex items-center gap-2",
                    span { class: "text-muted-foreground text-xs", {small_hint()} }
                    Switch {
                        id: "{switch_id}",
                        checked: hides_small(),
                        on_checked_change: move |next: bool| hides_small.set(next),
                    }
                }
            }
            if is_loading() {
                ul { "aria-busy": "true", "aria-label": "Loading the balances", class: "flex flex-col",
                    for row in SKELETON_ROWS {
                        LoadingRow { key: "{row}" }
                    }
                }
            } else if is_empty {
                EmptyNote {
                    icon: rsx! {
                        CoinsIcon {}
                    },
                    title: "No token matches",
                    hint: "Check the spelling, or show the small balances too.",
                    Button { variant: ButtonVariant::Outline, onclick: clear, "Show every token" }
                }
            } else {
                ul { class: "flex flex-col",
                    for token in shown {
                        TokenRow { key: "{token.symbol}", token }
                    }
                }
            }
            Illustrative { text: "Illustrative prices and 24 hour changes" }
            LiveRegion { message: summary }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
