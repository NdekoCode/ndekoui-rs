use gpui::Pixels;
use ndekoui_gpui::icons::ArrowUpDownIcon;
use ndekoui_gpui::number_format::{
    Currency, NumberFormat, NumberFormatOptions, NumberLocale, NumberStyle,
};
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::input::Input;

const FIAT_DECIMALS: u8 = 2;

const LARGEST_REM: f64 = 2.75;

const SMALLEST_REM: f64 = 1.125;

const ROOMY_CHARACTERS: f64 = 7.0;

const ROUNDING_SLACK: f64 = 1e-6;

const MONEY: NumberFormatOptions = NumberFormatOptions {
    style: NumberStyle::Currency(Currency::Usd),
    ..NumberFormatOptions::new()
};

const UNIT_SHARE: f32 = 0.45;

const CARET_ROOM: Pixels = px(2.0);

const USUAL_DIGIT_SHARE: f32 = 0.6;

const RESIZE_MS: u64 = 150;

fn root_look() -> Look {
    Look::new()
        .flex()
        .w_full()
        .min_w_0()
        .flex_col()
        .items_center()
        .gap_2()
}

fn line_look(size: Pixels) -> Look {
    Look::new()
        .flex()
        .max_w_full()
        .min_w_0()
        .items_baseline()
        .justify_center()
        .gap(px(6.0))
        .line_height(relative(1.25))
        .font_weight(FontWeight::SEMIBOLD)
        .tabular()
        .text_size(size)
        .transition(Moves::SIZE, RESIZE_MS, Curve::OutStrong)
}

fn field_look(size: Pixels, width: Pixels, is_invalid: bool) -> Look {
    let look = Look::new()
        .h_auto()
        .w(width)
        .max_w_full()
        .border_0()
        .p_0()
        .bg(transparent_black())
        .shadow_css(&[])
        .ring_width(px(0.0))
        .text_center()
        .text_size(size)
        .line_height(relative(1.25))
        .transition(Moves::SIZE, RESIZE_MS, Curve::OutStrong)
        .placeholder(|look| look.text_color(theme().muted_foreground.opacity(0.6)))
        .md(move |look| look.text_size(size))
        .focus_visible(|look| look.ring_width(px(0.0)))
        .dark(|look| look.bg(transparent_black()));
    if is_invalid {
        return look.text_color(theme().destructive_ink);
    }
    look
}

fn unit(size: Pixels, text: SharedString) -> impl IntoElement {
    let look = Look::new()
        .flex_shrink_0()
        .text_size(size * UNIT_SHARE)
        .font_weight(FontWeight::MEDIUM)
        .text_color(theme().muted_foreground)
        .transition(Moves::SIZE, RESIZE_MS, Curve::OutStrong);
    div().look(look).child(text)
}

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

fn text_size_of(shown: &str, window: &Window) -> Pixels {
    let count = shown.chars().count() as f64;
    let ratio = ROOMY_CHARACTERS / count.max(ROOMY_CHARACTERS);
    let size = LARGEST_REM * ratio;
    let bounded = size.max(SMALLEST_REM);
    window.rem_size() * bounded as f32
}

fn field_width_of(shown: &str, size: Pixels, window: &Window) -> Pixels {
    let mut font = window.text_style().font();
    font.weight = FontWeight::SEMIBOLD;
    let text_system = window.text_system();
    let font_id = text_system.resolve_font(&font);
    let digit = text_system.ch_advance(font_id, size);
    let digit = digit.unwrap_or(size * USUAL_DIGIT_SHARE);
    let count = shown.chars().count().max(1);
    digit * count as f32 + CARET_ROOM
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

pub struct AmountInput {
    key: Key,
    value: SharedString,
    on_value_change: Option<Callback<String>>,
    symbol: SharedString,
    price: f64,
    balance: Option<f64>,
    decimals: u8,
    label: SharedString,
    invalid: bool,
    disabled: bool,
    look: Look,
}

component!(AmountInput);
ndekoui_gpui::default_new!(AmountInput);

impl AmountInput {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            value: SharedString::default(),
            on_value_change: None,
            symbol: SharedString::default(),
            price: 0.0,
            balance: None,
            decimals: 6,
            label: SharedString::from("Amount"),
            invalid: false,
            disabled: false,
            look: Look::new(),
        }
    }

    pub fn value(mut self, value: impl Into<SharedString>) -> Self {
        self.value = value.into();
        self
    }

    pub fn on_value_change(mut self, on_value_change: impl Fn(String) + 'static) -> Self {
        self.on_value_change = Some(Callback::new(on_value_change));
        self
    }

    pub fn symbol(mut self, symbol: impl Into<SharedString>) -> Self {
        self.symbol = symbol.into();
        self
    }

    pub fn price(mut self, price: f64) -> Self {
        self.price = price;
        self
    }

    pub fn balance(mut self, balance: impl Into<Option<f64>>) -> Self {
        self.balance = balance.into();
        self
    }

    pub fn decimals(mut self, decimals: u8) -> Self {
        self.decimals = decimals;
        self
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }

    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl RenderOnce for AmountInput {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let is_fiat = use_signal(window, cx, || false);
        let draft = use_signal(window, cx, String::new);
        let price = self.price;
        let decimals = self.decimals;
        let disabled = self.disabled;
        let value = self.value;
        let symbol = self.symbol;
        let shows_fiat = is_fiat.get();
        let shown = shown_text_of(shows_fiat, &value, &draft.read(), price, decimals);
        let converted = converted_of(shows_fiat, &value, &symbol, price);
        let toggle_label = toggle_label_of(shows_fiat, &symbol);
        let size = text_size_of(&shown, window);
        let width = field_width_of(&shown, size, window);
        let on_value_change = self.on_value_change;
        let hand_value = Callback::new(move |next: String| {
            if let Some(on_value_change) = &on_value_change {
                on_value_change.call(next);
            }
        });
        let hand_typed = hand_value.clone();
        let change = move |typed: String| {
            let limit = field_decimals_of(shows_fiat, decimals);
            let cleaned = cleaned_of(&typed, limit);
            if !shows_fiat {
                hand_typed.call(cleaned);
                return;
            }
            let token = token_text_of(&cleaned, price, decimals);
            draft.set(cleaned);
            hand_typed.call(token);
        };
        let toggle = move |_| {
            draft.set(fiat_text_of(&value, price));
            is_fiat.toggle();
        };
        let dollar = shows_fiat.then(|| unit(size, SharedString::from("$")));
        let token = (!shows_fiat).then(|| unit(size, symbol));
        let field = Input::new()
            .look(field_look(size, width, self.invalid))
            .placeholder("0")
            .aria_label(self.label)
            .aria_invalid(self.invalid)
            .disabled(disabled)
            .value(shown)
            .on_value_change(change);
        let line = div()
            .look(line_look(size))
            .children(dollar)
            .child(field)
            .children(token);
        let toggle_button = Button::new()
            .r#type("button")
            .variant(ButtonVariant::Ghost)
            .size(ButtonSize::Sm)
            .disabled(disabled)
            .aria_label(toggle_label)
            .on_click(toggle)
            .look(Look::new().tabular().text_color(theme().muted_foreground))
            .child(ArrowUpDownIcon::new().look(Look::new().size(px(14.0))))
            .child(converted);
        let fill_button = self.balance.map(|balance| {
            let most = plain_amount_of(balance, decimals);
            Button::new()
                .r#type("button")
                .variant(ButtonVariant::Secondary)
                .size(ButtonSize::Sm)
                .disabled(disabled)
                .aria_label("Use the whole balance")
                .on_click(move |_| hand_value.call(most.clone()))
                .look(Look::new().rounded(theme().radius_md))
                .child("Max")
        });
        let tools = div()
            .flex()
            .flex_wrap()
            .items_center()
            .justify_center()
            .gap(px(6.0))
            .child(toggle_button)
            .children(fill_button);
        div()
            .look(cn([root_look(), self.look]))
            .child(line)
            .child(tools)
    }
}
