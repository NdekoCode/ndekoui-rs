use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::ArrowUpDownIcon;
use ndekoui_leptos::input::Input as InputPrimitive;
use ndekoui_leptos::number_format::{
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
    #[prop(into)] value: Signal<String>,
    #[prop(into)] on_value_change: Callback<String>,
    #[prop(into)] symbol: Signal<String>,
    #[prop(into)] price: Signal<f64>,
    #[prop(into, optional)] balance: MaybeProp<f64>,
    #[prop(default = 6)] decimals: u8,
    #[prop(into, default = "Amount".into())] label: Signal<String>,
    #[prop(into, optional)] invalid: Signal<bool>,
    #[prop(into, optional)] disabled: Signal<bool>,
    #[prop(into, optional)] aria_describedby: MaybeProp<String>,
    #[prop(into, optional)] class: MaybeProp<String>,
) -> impl IntoView {
    let is_fiat = RwSignal::new(false);
    let draft = RwSignal::new(String::new());
    let shown = Signal::derive(move || {
        let current = value.get();
        let drafted = draft.get();
        shown_text_of(is_fiat.get(), &current, &drafted, price.get(), decimals)
    });
    let converted = move || {
        let current = value.get();
        converted_of(is_fiat.get(), &current, &symbol.get(), price.get())
    };
    let toggle_label = move || toggle_label_of(is_fiat.get(), &symbol.get());
    let classes = move || {
        let caller_classes = class.get().unwrap_or_default();
        cn(&[ROOT, &caller_classes])
    };
    let line_style = move || line_style_of(&shown.get());
    let field_style = move || field_style_of(&shown.get());

    let change = move |typed: String| {
        let is_in_fiat = is_fiat.get_untracked();
        let limit = field_decimals_of(is_in_fiat, decimals);
        let cleaned = cleaned_of(&typed, limit);
        if !is_in_fiat {
            on_value_change.run(cleaned);
            return;
        }
        let token = token_text_of(&cleaned, price.get_untracked(), decimals);
        draft.set(cleaned);
        on_value_change.run(token);
    };
    let toggle = move |_: ev::MouseEvent| {
        let current = value.get_untracked();
        let fiat = fiat_text_of(&current, price.get_untracked());
        draft.set(fiat);
        is_fiat.update(|fiat| *fiat = !*fiat);
    };
    let fill = Callback::new(move |_: ev::MouseEvent| {
        let Some(balance) = balance.get_untracked() else {
            return;
        };
        let most = plain_amount_of(balance, decimals);
        on_value_change.run(most);
    });
    let fiat_unit = move || {
        is_fiat.get().then(|| {
            view! {
                <span aria-hidden="true" class=UNIT>
                    "$"
                </span>
            }
        })
    };
    let token_unit = move || {
        let is_token = !is_fiat.get();
        is_token.then(|| {
            view! {
                <span aria-hidden="true" class=UNIT>
                    {move || symbol.get()}
                </span>
            }
        })
    };

    view! {
        <div data-slot="amount-input" class=classes>
            <div class=LINE style=line_style>
                {fiat_unit}
                <InputPrimitive
                    class=FIELD
                    attr:style=field_style
                    attr:inputmode="decimal"
                    attr:autocomplete="off"
                    attr:placeholder="0"
                    attr:aria-label=move || label.get()
                    attr:aria-invalid=move || invalid.get().to_string()
                    aria_describedby=aria_describedby
                    disabled=disabled
                    value=shown
                    on_value_change=change
                />
                {token_unit}
            </div>
            <div class=TOOLS>
                <Button
                    r#type="button"
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::Sm
                    disabled=disabled
                    attr:aria-label=toggle_label
                    on_click=toggle
                    class="text-muted-foreground tabular-nums"
                >
                    <ArrowUpDownIcon class="size-3.5" />
                    {converted}
                </Button>
                <Show when=move || balance.get().is_some()>
                    <Button
                        r#type="button"
                        variant=ButtonVariant::Secondary
                        size=ButtonSize::Sm
                        disabled=disabled
                        attr:aria-label="Use the whole balance"
                        on_click=fill
                        class="rounded-md"
                    >
                        "Max"
                    </Button>
                </Show>
            </div>
        </div>
    }
}
