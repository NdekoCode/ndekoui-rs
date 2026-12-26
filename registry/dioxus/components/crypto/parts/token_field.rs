#![allow(dead_code, reason = "each screen uses only some of the parts")]

use dioxus::prelude::*;
use ndekoui_dioxus::input::Input as InputPrimitive;

use crate::components::crypto::parts::wallet::{TOKENS, Token, token_amount_of, token_of, usd_of};
use crate::components::ui::amount_input::{number_of, plain_amount_of};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::popover::Align;
use crate::components::ui::select::{
    ItemLabel, Select, SelectContent, SelectItem, SelectTrigger, SelectValue,
};
use crate::components::ui::token_mark::{TokenMark, TokenMarkSize};

const FIELD: &str = "bg-foreground/[0.04] has-[input:focus-visible]:ring-ring/25 flex flex-col gap-2 rounded-lg p-3 transition-shadow duration-150 has-[input:focus-visible]:ring-[3px]";

const AMOUNT: &str = "placeholder:text-muted-foreground/60 min-w-0 flex-1 bg-transparent text-2xl font-semibold tabular-nums outline-none";

const TOKEN_DECIMALS: usize = 6;

pub fn token_items() -> Vec<ItemLabel> {
    TOKENS
        .iter()
        .map(|token| ItemLabel::new(token.symbol, token.symbol))
        .collect()
}

pub fn amount_text_of(typed: &str) -> String {
    let mut cleaned = String::new();
    let mut decimals: Option<usize> = None;
    for character in typed.replace(',', ".").chars() {
        let starts_fraction = character == '.' && decimals.is_none();
        if starts_fraction {
            decimals = Some(0);
            cleaned.push(character);
            continue;
        }
        if !character.is_ascii_digit() {
            continue;
        }
        if let Some(count) = decimals {
            if count >= TOKEN_DECIMALS {
                continue;
            }
            decimals = Some(count + 1);
        }
        cleaned.push(character);
    }
    cleaned
}

fn balance_words_of(token: &Token) -> String {
    let balance = token_amount_of(token.balance, token.symbol);
    format!("Balance {balance}")
}

#[component]
pub fn TokenSelect(
    symbol: &'static str,
    #[props(into)] label: String,
    on_change: EventHandler<&'static str>,
) -> Element {
    let change = move |picked: Option<String>| {
        let Some(picked) = picked else {
            return;
        };
        let token = token_of(&picked);
        on_change.call(token.symbol);
    };
    rsx! {
        Select {
            items: token_items(),
            value: Some(symbol.to_string()),
            on_value_change: change,
            SelectTrigger { aria_label: label, class: "bg-card w-auto shrink-0",
                TokenMark { seed: symbol, size: TokenMarkSize::Xs }
                SelectValue {}
            }
            SelectContent { align: Align::End,
                for token in TOKENS.iter() {
                    SelectItem {
                        key: "{token.symbol}",
                        value: token.symbol,
                        label: token.symbol,
                        TokenMark { seed: token.symbol, size: TokenMarkSize::Xs }
                        "{token.symbol}"
                    }
                }
            }
        }
    }
}

#[component]
pub fn TokenField(
    #[props(into)] label: String,
    symbol: &'static str,
    #[props(into)] amount: String,
    on_token_change: EventHandler<&'static str>,
    on_amount_change: Option<EventHandler<String>>,
) -> Element {
    let token = token_of(symbol);
    let is_read_only = on_amount_change.is_none();
    let worth = usd_of(number_of(&amount) * token.price);
    let change_amount = move |typed: String| {
        let Some(on_amount_change) = on_amount_change else {
            return;
        };
        let cleaned = amount_text_of(&typed);
        on_amount_change.call(cleaned);
    };
    let fill = move |_| {
        let Some(on_amount_change) = on_amount_change else {
            return;
        };
        let most = plain_amount_of(token.balance, 6);
        on_amount_change.call(most);
    };
    rsx! {
        div { class: FIELD,
            span { class: "text-muted-foreground text-xs", "{label}" }
            div { class: "flex items-center gap-2",
                InputPrimitive {
                    inputmode: "decimal",
                    autocomplete: "off",
                    placeholder: "0",
                    aria_label: "{label}, amount",
                    readonly: is_read_only,
                    class: AMOUNT,
                    value: amount,
                    on_value_change: change_amount,
                }
                TokenSelect { symbol, label: "{label}, token", on_change: on_token_change }
            }
            div { class: "text-muted-foreground flex min-h-7 items-center justify-between gap-2 text-xs tabular-nums",
                span { "{worth}" }
                span { class: "flex items-center gap-1",
                    {balance_words_of(token)}
                    if !is_read_only {
                        Button {
                            variant: ButtonVariant::Ghost,
                            size: ButtonSize::Sm,
                            aria_label: "Use the whole balance",
                            onclick: fill,
                            "Max"
                        }
                    }
                }
            }
        }
    }
}
