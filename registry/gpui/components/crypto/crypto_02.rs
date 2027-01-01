use ndekoui_gpui::icons::{
    ArrowDownLeftIcon, ArrowLeftRightIcon, ArrowUpRightIcon, EyeIcon, EyeOffIcon,
};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::toast;
use ndekoui_gpui::toast::ToastOptions;

use crate::components::crypto::parts::chart::TrendChart;
use crate::components::crypto::parts::panel::{Illustrative, Panel};
use crate::components::crypto::parts::wallet::{
    TOKENS, WALLET_NAME, change_ink_of, percent_of, usd_of, value_of,
};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::segments::{Segment, Segments};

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

#[derive(Clone)]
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

pub struct Crypto02 {
    key: Key,
}

component!(Crypto02);
ndekoui_gpui::default_new!(Crypto02);

#[allow(dead_code)]
impl Crypto02 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Crypto02 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let is_hidden = use_signal(window, cx, || false);
        let span = use_signal(window, cx, || Span::Month);
        let hidden = is_hidden();
        let current = span();
        let change = move_of(current);
        let ink = change_ink_of(change.amount);
        let glyph_key = hidden.to_string();
        let hide_label = hide_label_of(hidden);
        let total = usd_of(total_value());

        Panel::new()
            .look(Look::new().max_w_96())
            .title(WALLET_NAME)
            .action(
                Button::new()
                    .look(Look::new().text_color(theme().muted_foreground))
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::IconSm)
                    .aria_label(hide_label)
                    .aria_pressed(hidden)
                    .on_click(move |_| is_hidden.toggle())
                    .child(Swap::new().swap_key(glyph_key.clone()).content({
                        let hidden = hidden.clone();
                        move || {
                            if hidden {
                                EyeOffIcon::new().into_any_element()
                            } else {
                                EyeIcon::new().into_any_element()
                            }
                        }
                    }))
                    .into_any_element(),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_1())
                    .child(
                        Swap::new()
                            .look(
                                Look::new()
                                    .text_3xl()
                                    .line_height(rems(2.25))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .tabular(),
                            )
                            .swap_key(glyph_key)
                            .content({
                                let hidden = hidden.clone();
                                move || {
                                    if hidden {
                                        div()
                                            .look(Look::new())
                                            .aria_label("Amount hidden")
                                            .child(MASK)
                                            .into_any_element()
                                    } else {
                                        total.clone().into_any_element()
                                    }
                                }
                            }),
                    )
                    .child(
                        div()
                            .look(Look::new().text_xs().line_height(rems(1.0)).tabular())
                            .map(|parent| {
                                if hidden {
                                    return parent.child(
                                        div()
                                            .look(Look::new().text_color(theme().muted_foreground))
                                            .child("Amounts are hidden on this device"),
                                    );
                                }
                                parent.child(div().look(ink).child(move_words_of(current)))
                            }),
                    ),
            )
            .child(
                TrendChart::new(history_of(current))
                    .look(Look::new().h_24())
                    .label(chart_label_of(current, hidden)),
            )
            .child(
                div()
                    .look(Look::new().flex().items_center().justify_between().gap_3())
                    .child(
                        Segments::new()
                            .value(value_of_span(current))
                            .segments(segments())
                            .label("Period")
                            .on_value_change(move |value: String| span.set(span_from(&value))),
                    )
                    .child(Illustrative::new()),
            )
            .child(
                div()
                    .look(Look::new().grid().grid_cols(3).gap_2())
                    .child(
                        Button::new()
                            .size(ButtonSize::Lg)
                            .on_click(move |_| say("The send screen would open here"))
                            .child(ArrowUpRightIcon::new())
                            .child("Send"),
                    )
                    .child(
                        Button::new()
                            .variant(ButtonVariant::Outline)
                            .size(ButtonSize::Lg)
                            .on_click(move |_| say("The receive screen would open here"))
                            .child(ArrowDownLeftIcon::new())
                            .child("Receive"),
                    )
                    .child(
                        Button::new()
                            .variant(ButtonVariant::Outline)
                            .size(ButtonSize::Lg)
                            .on_click(move |_| say("The swap screen would open here"))
                            .child(ArrowLeftRightIcon::new())
                            .child("Swap"),
                    ),
            )
    }
}
