use dioxus::prelude::*;
use ndekoui_dioxus::icons::{
    ArrowDownLeftIcon, ArrowLeftRightIcon, ArrowUpRightIcon, EyeIcon, EyeOffIcon,
};
use ndekoui_dioxus::toast;
use ndekoui_dioxus::toast::ToastOptions;

use crate::components::crypto_02::parts::chart::TrendChart;
use crate::components::crypto_02::parts::panel::{Illustrative, Panel};
use crate::components::crypto_02::parts::wallet::{
    TOKENS, WALLET_NAME, change_ink_of, percent_of, usd_of, value_of,
};
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::chat_motion::Swap;
use crate::components::segments::{Segment, Segments};

const WEEK: [f64; 7] = [3418.0, 3457.0, 3431.0, 3521.0, 3505.0, 3555.0, 0.0];

const MONTH: [f64; 10] = [
    3197.0, 3252.0, 3183.0, 3310.0, 3361.0, 3295.0, 3382.0, 3467.0, 3521.0, 0.0,
];

const YEAR: [f64; 12] = [
    2426.0, 2622.0, 2542.0, 2732.0, 2952.0, 2881.0, 2815.0, 3021.0, 3161.0, 3077.0, 3365.0, 0.0,
];

const MASK: &str = "••••••";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Span {
    Week,
    Month,
    Year,
}

fn span_from(value: &str) -> Span {
    match value {
        "week" => Span::Week,
        "year" => Span::Year,
        _ => Span::Month,
    }
}

fn value_of_span(span: Span) -> &'static str {
    match span {
        Span::Week => "week",
        Span::Month => "month",
        Span::Year => "year",
    }
}

fn words_of_span(span: Span) -> &'static str {
    match span {
        Span::Week => "this week",
        Span::Month => "this month",
        Span::Year => "this year",
    }
}

fn total_value() -> f64 {
    TOKENS.iter().map(value_of).sum()
}

fn history_of(span: Span) -> Vec<f64> {
    let mut history = match span {
        Span::Week => WEEK.to_vec(),
        Span::Month => MONTH.to_vec(),
        Span::Year => YEAR.to_vec(),
    };
    if let Some(last) = history.last_mut() {
        *last = total_value();
    }
    history
}

struct Move {
    amount: f64,
    percent: f64,
}

fn move_of(span: Span) -> Move {
    let history = history_of(span);
    let first = history.first().copied().unwrap_or(1.0);
    let amount = total_value() - first;
    let percent = amount / first * 100.0;
    Move { amount, percent }
}

fn move_words_of(span: Span) -> String {
    let change = move_of(span);
    let amount = usd_of(change.amount.abs());
    let percent = percent_of(change.percent);
    let period = words_of_span(span);
    format!("{percent} ({amount}) {period}")
}

fn chart_label_of(span: Span, is_hidden: bool) -> String {
    if is_hidden {
        return "Balance over the period, amounts hidden".to_string();
    }
    let words = move_words_of(span);
    format!("Balance over the period: {words}")
}

fn segments() -> Vec<Segment> {
    vec![
        Segment::new("week", "1W"),
        Segment::new("month", "1M"),
        Segment::new("year", "1Y"),
    ]
}

fn hide_label_of(is_hidden: bool) -> &'static str {
    if is_hidden {
        return "Show amounts";
    }
    "Hide amounts"
}

fn say(text: &'static str) {
    toast::message(text, ToastOptions::new());
}

#[component]
pub fn Crypto02() -> Element {
    let mut is_hidden = use_signal(|| false);
    let mut span = use_signal(|| Span::Month);
    let hidden = is_hidden();
    let current = span();
    let change = move_of(current);
    let ink = change_ink_of(change.amount);
    let glyph_key = hidden.to_string();
    let hide_label = hide_label_of(hidden);
    let total = usd_of(total_value());

    rsx! {
        Panel {
            title: WALLET_NAME,
            class: "max-w-sm",
            action: rsx! {
                Button {
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::IconSm,
                    aria_label: hide_label,
                    aria_pressed: "{hidden}",
                    class: "text-muted-foreground",
                    onclick: move |_| is_hidden.toggle(),
                    Swap { swap_key: glyph_key.clone(),
                        if hidden {
                            EyeOffIcon {}
                        } else {
                            EyeIcon {}
                        }
                    }
                }
            },
            div { class: "flex flex-col gap-1",
                Swap { swap_key: glyph_key, class: "text-3xl font-semibold tabular-nums",
                    if hidden {
                        span { "aria-label": "Amount hidden", "{MASK}" }
                    } else {
                        "{total}"
                    }
                }
                p { class: "text-xs tabular-nums",
                    if hidden {
                        span { class: "text-muted-foreground", "Amounts are hidden on this device" }
                    } else {
                        span { class: ink, {move_words_of(current)} }
                    }
                }
            }
            TrendChart {
                values: history_of(current),
                label: chart_label_of(current, hidden),
                class: "h-24",
            }
            div { class: "flex items-center justify-between gap-3",
                Segments {
                    value: value_of_span(current),
                    segments: segments(),
                    label: "Period",
                    on_value_change: move |value: String| span.set(span_from(&value)),
                }
                Illustrative {}
            }
            div { class: "grid grid-cols-3 gap-2",
                Button { size: ButtonSize::Lg, onclick: move |_| say("The send screen would open here"),
                    ArrowUpRightIcon {}
                    "Send"
                }
                Button {
                    variant: ButtonVariant::Outline,
                    size: ButtonSize::Lg,
                    onclick: move |_| say("The receive screen would open here"),
                    ArrowDownLeftIcon {}
                    "Receive"
                }
                Button {
                    variant: ButtonVariant::Outline,
                    size: ButtonSize::Lg,
                    onclick: move |_| say("The swap screen would open here"),
                    ArrowLeftRightIcon {}
                    "Swap"
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
