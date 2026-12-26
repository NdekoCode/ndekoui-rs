#![allow(dead_code, reason = "each screen uses only some of the parts")]

use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::input::Input as InputPrimitive;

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
    #[prop(into)] symbol: Signal<&'static str>,
    #[prop(into)] label: String,
    #[prop(into)] on_change: Callback<&'static str>,
) -> impl IntoView {
    let picked = Signal::derive(move || Some(symbol.get().to_string()));
    let seed = Signal::derive(move || symbol.get().to_string());
    let change = move |picked: Option<String>| {
        let Some(picked) = picked else {
            return;
        };
        let token = token_of(&picked);
        on_change.run(token.symbol);
    };
    let options = move || {
        let items = TOKENS.iter().map(|token| {
            view! {
                <SelectItem value=token.symbol label=token.symbol>
                    <TokenMark seed=token.symbol size=TokenMarkSize::Xs />
                    {token.symbol}
                </SelectItem>
            }
        });
        items.collect_view()
    };
    view! {
        <Select items=token_items() value=picked on_value_change=change>
            <SelectTrigger attr:aria-label=label class="bg-card w-auto shrink-0">
                <TokenMark seed=seed size=TokenMarkSize::Xs />
                <SelectValue />
            </SelectTrigger>
            <SelectContent align=Align::End>{options}</SelectContent>
        </Select>
    }
}

#[component]
pub fn TokenField(
    #[prop(into)] label: String,
    #[prop(into)] symbol: Signal<&'static str>,
    #[prop(into)] amount: Signal<String>,
    #[prop(into)] on_token_change: Callback<&'static str>,
    #[prop(into, optional)] on_amount_change: Option<Callback<String>>,
) -> impl IntoView {
    let is_read_only = on_amount_change.is_none();
    let amount_label = format!("{label}, amount");
    let token_label = format!("{label}, token");
    let worth = move || {
        let token = token_of(symbol.get());
        let count = number_of(&amount.get());
        usd_of(count * token.price)
    };
    let balance = move || balance_words_of(token_of(symbol.get()));
    let change_amount = move |typed: String| {
        let Some(on_amount_change) = on_amount_change else {
            return;
        };
        let cleaned = amount_text_of(&typed);
        on_amount_change.run(cleaned);
    };
    let fill = Callback::new(move |_: ev::MouseEvent| {
        let Some(on_amount_change) = on_amount_change else {
            return;
        };
        let token = token_of(symbol.get_untracked());
        let most = plain_amount_of(token.balance, 6);
        on_amount_change.run(most);
    });
    let max_button = (!is_read_only).then(|| {
        view! {
            <Button
                variant=ButtonVariant::Ghost
                size=ButtonSize::Sm
                attr:aria-label="Use the whole balance"
                on_click=fill
            >
                "Max"
            </Button>
        }
    });
    view! {
        <div class=FIELD>
            <span class="text-muted-foreground text-xs">{label}</span>
            <div class="flex items-center gap-2">
                <InputPrimitive
                    attr:inputmode="decimal"
                    attr:autocomplete="off"
                    attr:placeholder="0"
                    attr:aria-label=amount_label
                    attr:readonly=is_read_only
                    class=AMOUNT
                    value=amount
                    on_value_change=change_amount
                />
                <TokenSelect symbol=symbol label=token_label on_change=on_token_change />
            </div>
            <div class="text-muted-foreground flex min-h-7 items-center justify-between gap-2 text-xs tabular-nums">
                <span>{worth}</span>
                <span class="flex items-center gap-1">{balance} {max_button}</span>
            </div>
        </div>
    }
}
