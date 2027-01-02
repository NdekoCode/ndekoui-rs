use gpui::Role;
use ndekoui_gpui::prelude::*;

use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::slider::Slider;
use crate::components::ui::sparkline::money_of;

use super::parts::panel::{FigureRow, ILLUSTRATIVE, Panel};

const HOLDINGS_VALUE: f64 = 48_200.0;

const FIRST_LOAN: f64 = 27_500.0;

const REQUIRED_SHARE: f64 = 0.3;

const DEPOSIT: f64 = 2_500.0;

const DEEPEST_FALL: f64 = 40.0;

const WATCH_AT: f64 = 75.0;

fn track_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.07))
        .relative()
        .h_2p5()
        .w_full()
        .overflow_hidden()
        .rounded_full()
}

fn fill_look() -> Look {
    Look::new()
        .absolute()
        .inset_0()
        .origin(0.0, 0.5)
        .rounded_full()
        .transition(Moves::MOVE | Moves::COLORS, 200, Curve::OutStrong)
        .motion_reduce(|look| look.no_transition())
}

fn note_look() -> Look {
    Look::new()
        .rounded(theme().radius_md)
        .px_3()
        .py_2()
        .text_size(px(13.0))
        .tabular()
        .transition(Moves::COLORS, 200, Curve::Default)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Health {
    Safe,
    Watch,
    Called,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Account {
    holdings: f64,
    loan: f64,
}

impl Account {
    fn after(fall: f64, loan: f64) -> Self {
        let holdings = HOLDINGS_VALUE * (1.0 - fall / 100.0);
        Self { holdings, loan }
    }

    fn equity(&self) -> f64 {
        self.holdings - self.loan
    }

    fn required(&self) -> f64 {
        self.holdings * REQUIRED_SHARE
    }

    fn used(&self) -> f64 {
        let equity = self.equity();
        if equity <= 0.0 {
            return 100.0;
        }
        (self.required() / equity * 100.0).min(100.0)
    }

    fn missing(&self) -> f64 {
        (self.required() - self.equity()).max(0.0)
    }

    fn health(&self) -> Health {
        if self.missing() > 0.0 {
            return Health::Called;
        }
        if self.used() >= WATCH_AT {
            return Health::Watch;
        }
        Health::Safe
    }
}

fn call_fall_of(loan: f64) -> f64 {
    let floor_value = loan / (1.0 - REQUIRED_SHARE);
    let left = floor_value / HOLDINGS_VALUE;
    ((1.0 - left) * 100.0).max(0.0)
}

fn health_word_of(health: Health) -> &'static str {
    match health {
        Health::Safe => "Healthy",
        Health::Watch => "Close to the limit",
        Health::Called => "Margin call",
    }
}

fn note_of(account: &Account, loan: f64) -> String {
    if account.health() == Health::Called {
        let missing = money_of(account.missing());
        return format!("Add {missing}, or positions are sold to cover it.");
    }
    let fall = call_fall_of(loan);
    format!("A margin call starts if prices fall {fall:.1}% from today.")
}

fn note_look_of(health: Health) -> Look {
    match health {
        Health::Safe => cn([
            note_look(),
            Look::new()
                .bg(theme().success.opacity(0.1))
                .text_color(theme().success_foreground),
        ]),
        Health::Watch => cn([
            note_look(),
            Look::new()
                .bg(theme().warning.opacity(0.1))
                .text_color(theme().warning_foreground),
        ]),
        Health::Called => cn([
            note_look(),
            Look::new()
                .bg(theme().destructive.opacity(0.1))
                .text_color(theme().destructive_ink),
        ]),
    }
}

fn fill_look_of(health: Health) -> Look {
    match health {
        Health::Safe => cn([fill_look(), Look::new().bg(theme().success)]),
        Health::Watch => cn([fill_look(), Look::new().bg(theme().warning)]),
        Health::Called => cn([fill_look(), Look::new().bg(theme().destructive)]),
    }
}

fn fill_style_of(used: f64) -> Look {
    let share = used / 100.0;
    Look::new().scale_x(share as f32)
}

fn fall_words_of(fall: f64) -> String {
    if fall == 0.0 {
        return "Today's prices".to_string();
    }
    format!("{fall:.0}% lower")
}

pub struct Trading22 {
    key: Key,
}

component!(Trading22);
ndekoui_gpui::default_new!(Trading22);

#[allow(dead_code)]
impl Trading22 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Trading22 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let fall = use_signal(window, cx, || 0.0_f64);
        let loan = use_signal(window, cx, || FIRST_LOAN);
        let account = Account::after(fall(), loan());
        let health = account.health();
        let used = account.used();
        let is_first = loan() == FIRST_LOAN && fall() == 0.0;
        let is_paid = loan() <= 0.0;
        let word = health_word_of(health);
        Panel::new()
            .look(Look::new().max_w_96())
            .title("Account")
            .note(ILLUSTRATIVE)
            .actions(
                Button::new()
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::Sm)
                    .disabled(is_first)
                    .on_click({
                        let fall = fall.clone();
                        let loan = loan.clone();
                        move |_| {
                            fall.set(0.0);
                            loan.set(FIRST_LOAN);
                        }
                    })
                    .child("Reset")
                    .into_any_element(),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_4().px_4().pb_4())
                    .child(
                        div()
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child("Your own money"),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_2xl()
                                            .line_height(rems(2.0))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .tabular(),
                                    )
                                    .child(money_of(account.equity())),
                            ),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().gap_2())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .flex()
                                            .items_baseline()
                                            .justify_between()
                                            .gap_3()
                                            .text_size(px(13.0)),
                                    )
                                    .child(
                                        div()
                                            .look(Look::new().font_weight(FontWeight::MEDIUM))
                                            .child("Margin used"),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .font_weight(FontWeight::MEDIUM)
                                                    .tabular(),
                                            )
                                            .child(format!("{used:.0}%")),
                                    ),
                            )
                            .child(
                                div()
                                    .look(track_look())
                                    .role(Role::Meter)
                                    .aria_label("Margin used")
                                    .aria_min_numeric_value(0f64)
                                    .aria_max_numeric_value(100f64)
                                    .aria_numeric_value(used)
                                    .aria_value(format!("{used:.0}%, {word}"))
                                    .child(
                                        div().look(cn([fill_look_of(health), fill_style_of(used)])),
                                    ),
                            )
                            .child(
                                AnimatedSize::new().child(
                                    div()
                                        .look(note_look_of(health))
                                        .role(Role::Status)
                                        .child(
                                            div()
                                                .look(Look::new().font_weight(FontWeight::MEDIUM))
                                                .child(format!("{word}. ")),
                                        )
                                        .child(note_of(&account, loan())),
                                ),
                            ),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().gap_2())
                            .child(
                                div()
                                    .look(Look::new().flex().justify_between().text_size(px(13.0)))
                                    .child(
                                        div()
                                            .look(Look::new().font_weight(FontWeight::MEDIUM))
                                            .child("If prices fall"),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .tabular(),
                                            )
                                            .child(fall_words_of(fall())),
                                    ),
                            )
                            .child(
                                Slider::new()
                                    .value(vec![fall()])
                                    .min(0.0)
                                    .max(DEEPEST_FALL)
                                    .step(1.0)
                                    .thumb_labels(vec!["Fall in prices, in percent".to_string()])
                                    .on_value_change(move |values: Vec<f64>| {
                                        fall.set(values.first().copied().unwrap_or(0.0));
                                    }),
                            ),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().flex_col())
                            .child(
                                FigureRow::new()
                                    .label("Holdings")
                                    .child(money_of(account.holdings)),
                            )
                            .child(
                                FigureRow::new()
                                    .label("Borrowed")
                                    .child(money_of(account.loan)),
                            )
                            .child(
                                FigureRow::new()
                                    .label("Must keep")
                                    .child(money_of(account.required())),
                            ),
                    )
                    .child(
                        Button::new()
                            .variant(ButtonVariant::Outline)
                            .disabled(is_paid)
                            .on_click(move |_| {
                                let next = loan() - DEPOSIT;
                                loan.set(next.max(0.0));
                            })
                            .child(format!("Add {}", money_of(DEPOSIT))),
                    ),
            )
    }
}
