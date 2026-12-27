use dioxus::prelude::*;
use ndekoui_dioxus::cn;

use self::parts::panel::{FigureRow, ILLUSTRATIVE, Panel};
use crate::components::animated_size::AnimatedSize;
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::slider::Slider;
use crate::components::sparkline::money_of;

const HOLDINGS_VALUE: f64 = 48_200.0;

const FIRST_LOAN: f64 = 27_500.0;

const REQUIRED_SHARE: f64 = 0.3;

const DEPOSIT: f64 = 2_500.0;

const DEEPEST_FALL: f64 = 40.0;

const WATCH_AT: f64 = 75.0;

const TRACK: &str = "bg-foreground/[0.07] relative h-2.5 w-full overflow-hidden rounded-full";

const FILL: &str = "absolute inset-0 origin-left rounded-full transition-[transform,background-color] duration-200 ease-(--ease-out-strong) motion-reduce:transition-none";

const NOTE: &str =
    "rounded-md px-3 py-2 text-[13px] text-pretty tabular-nums transition-colors duration-200";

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

fn note_class_of(health: Health) -> String {
    match health {
        Health::Safe => cn(&[NOTE, "bg-success/10 text-success-foreground"]),
        Health::Watch => cn(&[NOTE, "bg-warning/10 text-warning-foreground"]),
        Health::Called => cn(&[NOTE, "bg-destructive/10 text-destructive-ink"]),
    }
}

fn fill_class_of(health: Health) -> String {
    match health {
        Health::Safe => cn(&[FILL, "bg-success"]),
        Health::Watch => cn(&[FILL, "bg-warning"]),
        Health::Called => cn(&[FILL, "bg-destructive"]),
    }
}

fn fill_style_of(used: f64) -> String {
    let share = used / 100.0;
    format!("transform:scaleX({share:.3})")
}

fn fall_words_of(fall: f64) -> String {
    if fall == 0.0 {
        return "Today's prices".to_string();
    }
    format!("{fall:.0}% lower")
}

#[component]
pub fn Trading22() -> Element {
    let mut fall = use_signal(|| 0.0_f64);
    let mut loan = use_signal(|| FIRST_LOAN);
    let account = Account::after(fall(), loan());
    let health = account.health();
    let used = account.used();
    let is_first = loan() == FIRST_LOAN && fall() == 0.0;
    let is_paid = loan() <= 0.0;
    let word = health_word_of(health);
    rsx! {
        Panel {
            title: "Account",
            note: ILLUSTRATIVE,
            class: "max-w-sm",
            actions: rsx! {
                Button {
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::Sm,
                    disabled: is_first,
                    onclick: move |_| {
                        fall.set(0.0);
                        loan.set(FIRST_LOAN);
                    },
                    "Reset"
                }
            },
            div { class: "flex flex-col gap-4 px-4 pb-4",
                div {
                    p { class: "text-muted-foreground text-xs", "Your own money" }
                    p { class: "text-2xl leading-8 font-semibold tabular-nums", {money_of(account.equity())} }
                }
                div { class: "flex flex-col gap-2",
                    div { class: "flex items-baseline justify-between gap-3 text-[13px]",
                        span { class: "font-medium", "Margin used" }
                        span { class: "font-medium tabular-nums", "{used:.0}%" }
                    }
                    div {
                        role: "meter",
                        "aria-label": "Margin used",
                        "aria-valuemin": "0",
                        "aria-valuemax": "100",
                        "aria-valuenow": "{used:.0}",
                        "aria-valuetext": "{used:.0}%, {word}",
                        class: TRACK,
                        span { class: fill_class_of(health), style: fill_style_of(used) }
                    }
                    AnimatedSize {
                        p { role: "status", class: note_class_of(health),
                            span { class: "font-medium", "{word}. " }
                            {note_of(&account, loan())}
                        }
                    }
                }
                div { class: "flex flex-col gap-2",
                    div { class: "flex justify-between text-[13px]",
                        span { class: "font-medium", "If prices fall" }
                        span { class: "text-muted-foreground tabular-nums", {fall_words_of(fall())} }
                    }
                    Slider {
                        value: vec![fall()],
                        min: 0.0,
                        max: DEEPEST_FALL,
                        step: 1.0,
                        thumb_labels: vec!["Fall in prices, in percent".to_string()],
                        on_value_change: move |values: Vec<f64>| {
                            fall.set(values.first().copied().unwrap_or(0.0));
                        },
                    }
                }
                dl { class: "flex flex-col",
                    FigureRow { label: "Holdings", {money_of(account.holdings)} }
                    FigureRow { label: "Borrowed", {money_of(account.loan)} }
                    FigureRow { label: "Must keep", {money_of(account.required())} }
                }
                Button {
                    variant: ButtonVariant::Outline,
                    disabled: is_paid,
                    onclick: move |_| {
                        let next = loan() - DEPOSIT;
                        loan.set(next.max(0.0));
                    },
                    "Add {money_of(DEPOSIT)}"
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
