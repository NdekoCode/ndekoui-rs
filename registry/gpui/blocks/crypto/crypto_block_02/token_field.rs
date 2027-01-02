#![allow(dead_code, reason = "each screen uses only some of the parts")]

use ndekoui_gpui::input::Input as InputPrimitive;
use ndekoui_gpui::prelude::*;

use crate::components::ui::amount_input::{number_of, plain_amount_of};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::popover::Align;
use crate::components::ui::select::{
    ItemLabel, Select, SelectContent, SelectItem, SelectTrigger, SelectValue,
};
use crate::components::ui::token_mark::{TokenMark, TokenMarkSize};

use super::wallet::{TOKENS, Token, token_amount_of, token_of, usd_of};

fn field_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.04))
        .flex()
        .flex_col()
        .gap_2()
        .rounded(theme().radius_lg)
        .p_3()
        .transition(Moves::SHADOW, 150, Curve::Default)
        .has_focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

fn amount_look() -> Look {
    Look::new()
        .min_w_0()
        .flex_1()
        .bg(transparent_black())
        .text_2xl()
        .line_height(rems(2.0))
        .font_weight(FontWeight::SEMIBOLD)
        .tabular()
        .placeholder(|look| look.text_color(theme().muted_foreground.opacity(0.6)))
}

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

pub struct TokenSelect {
    key: Key,
    symbol: &'static str,
    label: String,
    on_change: EventHandler<&'static str>,
}

component!(TokenSelect);
ndekoui_gpui::default_new!(TokenSelect);

#[allow(dead_code)]
impl TokenSelect {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            symbol: "",
            label: String::new(),
            on_change: Callback::new(|_| {}),
        }
    }

    pub fn symbol(mut self, symbol: &'static str) -> Self {
        self.symbol = symbol;
        self
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
        self
    }

    pub fn on_change(mut self, on_change: impl Fn(&'static str) + 'static) -> Self {
        self.on_change = Callback::new(on_change);
        self
    }
}

impl RenderOnce for TokenSelect {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            symbol,
            label,
            on_change,
            ..
        } = self;

        let change = move |picked: Option<String>| {
            let Some(picked) = picked else {
                return;
            };
            let token = token_of(&picked);
            on_change.call(token.symbol);
        };
        Select::new()
            .items(token_items())
            .value(Some(symbol.to_string()))
            .on_value_change(change)
            .child(
                SelectTrigger::new()
                    .look(Look::new().bg(theme().card).w_auto().flex_shrink_0())
                    .aria_label(label)
                    .child(TokenMark::new().seed(symbol).size(TokenMarkSize::Xs))
                    .child(SelectValue::new()),
            )
            .child(
                SelectContent::new()
                    .align(Align::End)
                    .children(TOKENS.iter().map(|token| {
                        SelectItem::new()
                            .key(token.symbol)
                            .value(token.symbol)
                            .label(token.symbol)
                            .child(TokenMark::new().seed(token.symbol).size(TokenMarkSize::Xs))
                            .child(token.symbol)
                    })),
            )
    }
}

pub struct TokenField {
    key: Key,
    label: String,
    symbol: &'static str,
    amount: String,
    on_token_change: EventHandler<&'static str>,
    on_amount_change: Option<EventHandler<String>>,
}

component!(TokenField);
ndekoui_gpui::default_new!(TokenField);

#[allow(dead_code)]
impl TokenField {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            label: String::new(),
            symbol: "",
            amount: String::new(),
            on_token_change: Callback::new(|_| {}),
            on_amount_change: None,
        }
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
        self
    }

    pub fn symbol(mut self, symbol: &'static str) -> Self {
        self.symbol = symbol;
        self
    }

    pub fn amount(mut self, amount: impl Into<String>) -> Self {
        self.amount = amount.into();
        self
    }

    pub fn on_token_change(mut self, on_token_change: impl Fn(&'static str) + 'static) -> Self {
        self.on_token_change = Callback::new(on_token_change);
        self
    }

    pub fn on_amount_change(mut self, on_amount_change: impl Fn(String) + 'static) -> Self {
        self.on_amount_change = Some(Callback::new(on_amount_change));
        self
    }
}

impl RenderOnce for TokenField {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            label,
            symbol,
            amount,
            on_token_change,
            on_amount_change,
            ..
        } = self;

        let token = token_of(symbol);
        let is_read_only = on_amount_change.is_none();
        let worth = usd_of(number_of(&amount) * token.price);
        let change_amount = {
            let on_amount_change = on_amount_change.clone();
            move |typed: String| {
                let Some(on_amount_change) = on_amount_change.clone() else {
                    return;
                };
                let cleaned = amount_text_of(&typed);
                on_amount_change.call(cleaned);
            }
        };
        let fill = {
            let token = token.clone();
            move |_| {
                let Some(on_amount_change) = on_amount_change.clone() else {
                    return;
                };
                let most = plain_amount_of(token.balance, 6);
                on_amount_change.call(most);
            }
        };
        div()
            .look(field_look())
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child(label.clone()),
            )
            .child(
                div()
                    .look(Look::new().flex().items_center().gap_2())
                    .child(
                        InputPrimitive::new()
                            .look(amount_look())
                            .placeholder("0")
                            .aria_label(format!("{label}, amount"))
                            .readonly(is_read_only)
                            .value(amount)
                            .on_value_change(change_amount),
                    )
                    .child(
                        TokenSelect::new()
                            .symbol(symbol)
                            .label(format!("{label}, token"))
                            .on_change(move |event| on_token_change.call(event)),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .flex()
                            .min_h_7()
                            .items_center()
                            .justify_between()
                            .gap_2()
                            .text_xs()
                            .line_height(rems(1.0))
                            .tabular(),
                    )
                    .child(div().child(worth))
                    .child(
                        div()
                            .look(Look::new().flex().items_center().gap_1())
                            .child(balance_words_of(token))
                            .when(!is_read_only, |parent| {
                                parent.child(
                                    Button::new()
                                        .variant(ButtonVariant::Ghost)
                                        .size(ButtonSize::Sm)
                                        .aria_label("Use the whole balance")
                                        .on_click(fill)
                                        .child("Max"),
                                )
                            }),
                    ),
            )
    }
}
