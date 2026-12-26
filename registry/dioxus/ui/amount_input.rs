use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::ArrowUpDownIcon;
use ndekoui_dioxus::input::Input as InputPrimitive;
use ndekoui_dioxus::number_format::{
    Currency, NumberFormat, NumberFormatOptions, NumberLocale, NumberStyle,
};

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

const ROOT: &str = "flex w-full min-w-0 flex-col items-center gap-2";

const LINE: &str = "flex max-w-full min-w-0 items-baseline justify-center gap-1.5 leading-tight font-semibold tabular-nums transition-[font-size] duration-150 ease-(--ease-out-strong)";

const FIELD: &str = "placeholder:text-muted-foreground/60 aria-invalid:text-destructive-ink max-w-full min-w-0 bg-transparent text-center outline-none disabled:opacity-50";

const UNIT: &str = "text-muted-foreground shrink-0 text-[0.45em] font-medium";

const TOOLS: &str = "flex flex-wrap items-center justify-center gap-1.5";

const FIAT_DECIMALS: u8 = 2;

const LARGEST_REM: f64 = 2.75;

const SMALLEST_REM: f64 = 1.125;

const ROOMY_CHARACTERS: f64 = 7.0;

const ROUNDING_SLACK: f64 = 1e-6;

const MONEY: NumberFormatOptions = NumberFormatOptions {
    style: NumberStyle::Currency(Currency::Usd),
    ..NumberFormatOptions::new()
};

pub fn number_of(text: &str) -> f64 {
    let parsed = text.parse::<f64>();
    parsed.unwrap_or(0.0)
}

pub fn plain_amount_of(value: f64, decimals: u8) -> String {
    let scale = 10_f64.powi(i32::from(decimals));
    let scaled = value * scale + ROUNDING_SLACK;
    let kept = scaled.floor() / scale;
    let places = usize::from(decimals);
    let text = format!("{kept:.places$}");
    if !text.contains('.') {
        return text;
    }
    let without_zeros = text.trim_end_matches('0');
    let trimmed = without_zeros.trim_end_matches('.');
    trimmed.to_string()
}

fn cleaned_of(typed: &str, decimals: u8) -> String {
    let limit = usize::from(decimals);
    let mut cleaned = String::new();
    let mut fraction: Option<usize> = None;
    for character in typed.replace(',', ".").chars() {
        if character == '.' {
            if fraction.is_some() {
                continue;
            }
            fraction = Some(0);
            cleaned.push(character);
            continue;
        }
        if !character.is_ascii_digit() {
            continue;
        }
        if let Some(count) = fraction {
            if count >= limit {
                continue;
            }
            fraction = Some(count + 1);
        }
        cleaned.push(character);
    }
    with_leading_zero(&cleaned)
}

fn with_leading_zero(cleaned: &str) -> String {
    if cleaned.is_empty() {
        return String::new();
    }
    let without_zeros = cleaned.trim_start_matches('0');
    let needs_zero = without_zeros.is_empty() || without_zeros.starts_with('.');
    if needs_zero {
        return format!("0{without_zeros}");
    }
    without_zeros.to_string()
}

fn token_text_of(fiat: &str, price: f64, decimals: u8) -> String {
    let amount = number_of(fiat);
    let is_empty = amount == 0.0 || price <= 0.0;
    if is_empty {
        return String::new();
    }
    plain_amount_of(amount / price, decimals)
}

fn fiat_text_of(token: &str, price: f64) -> String {
    let amount = number_of(token);
    if amount == 0.0 {
        return String::new();
    }
    plain_amount_of(amount * price, FIAT_DECIMALS)
}

fn shown_text_of(is_fiat: bool, value: &str, draft: &str, price: f64, decimals: u8) -> String {
    if !is_fiat {
        return value.to_string();
    }
    let drafted = token_text_of(draft, price, decimals);
    if drafted == value {
        return draft.to_string();
    }
    fiat_text_of(value, price)
}

fn field_decimals_of(is_fiat: bool, decimals: u8) -> u8 {
    if is_fiat {
        return FIAT_DECIMALS;
    }
    decimals
}

fn line_style_of(shown: &str) -> String {
    let count = shown.chars().count() as f64;
    let ratio = ROOMY_CHARACTERS / count.max(ROOMY_CHARACTERS);
    let size = LARGEST_REM * ratio;
    let bounded = size.max(SMALLEST_REM);
    format!("font-size:{bounded:.3}rem")
}

fn field_style_of(shown: &str) -> String {
    let count = shown.chars().count().max(1);
    format!("width:calc({count}ch + 2px)")
}

fn converted_of(is_fiat: bool, value: &str, symbol: &str, price: f64) -> String {
    if is_fiat {
        let amount = number_of(value);
        let text = plain_amount_of(amount, 6);
        return format!("{text} {symbol}");
    }
    let worth = number_of(value) * price;
    let format = NumberFormat::new(NumberLocale::EnUs, &MONEY);
    let Ok(format) = format else {
        return format!("${worth:.2}");
    };
    format.format(worth)
}

fn toggle_label_of(is_fiat: bool, symbol: &str) -> String {
    if is_fiat {
        return format!("Enter the amount in {symbol}");
    }
    "Enter the amount in dollars".to_string()
}

#[component]
pub fn AmountInput(
    #[props(into)] value: String,
    on_value_change: EventHandler<String>,
    #[props(into)] symbol: String,
    price: f64,
    balance: Option<f64>,
    #[props(default = 6)] decimals: u8,
    #[props(into, default = "Amount".to_string())] label: String,
    #[props(default)] invalid: bool,
    #[props(default)] disabled: bool,
    #[props(into)] aria_describedby: Option<String>,
    #[props(into)] class: Option<String>,
) -> Element {
    let mut is_fiat = use_signal(|| false);
    let mut draft = use_signal(String::new);
    let shown = shown_text_of(is_fiat(), &value, &draft(), price, decimals);
    let converted = converted_of(is_fiat(), &value, &symbol, price);
    let toggle_label = toggle_label_of(is_fiat(), &symbol);
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[ROOT, &caller_classes]);
    let line_style = line_style_of(&shown);
    let field_style = field_style_of(&shown);
    let toggle_value = value.clone();

    let change = move |typed: String| {
        let limit = field_decimals_of(is_fiat(), decimals);
        let cleaned = cleaned_of(&typed, limit);
        if !is_fiat() {
            on_value_change.call(cleaned);
            return;
        }
        let token = token_text_of(&cleaned, price, decimals);
        draft.set(cleaned);
        on_value_change.call(token);
    };
    let toggle = move |_| {
        let fiat = fiat_text_of(&toggle_value, price);
        draft.set(fiat);
        is_fiat.toggle();
    };
    let fill = move |_| {
        let Some(balance) = balance else {
            return;
        };
        let most = plain_amount_of(balance, decimals);
        on_value_change.call(most);
    };

    rsx! {
        div { "data-slot": "amount-input", class: classes,
            div { class: LINE, style: line_style,
                if is_fiat() {
                    span { "aria-hidden": "true", class: UNIT, "$" }
                }
                InputPrimitive {
                    class: FIELD,
                    style: field_style,
                    inputmode: "decimal",
                    autocomplete: "off",
                    placeholder: "0",
                    aria_label: label,
                    aria_invalid: "{invalid}",
                    aria_describedby,
                    disabled,
                    value: shown,
                    on_value_change: change,
                }
                if !is_fiat() {
                    span { "aria-hidden": "true", class: UNIT, "{symbol}" }
                }
            }
            div { class: TOOLS,
                Button {
                    r#type: "button",
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::Sm,
                    disabled,
                    aria_label: toggle_label,
                    onclick: toggle,
                    class: "text-muted-foreground tabular-nums",
                    ArrowUpDownIcon { class: "size-3.5" }
                    "{converted}"
                }
                if balance.is_some() {
                    Button {
                        r#type: "button",
                        variant: ButtonVariant::Secondary,
                        size: ButtonSize::Sm,
                        disabled,
                        aria_label: "Use the whole balance",
                        onclick: fill,
                        class: "rounded-md",
                        "Max"
                    }
                }
            }
        }
    }
}
