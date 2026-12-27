use dioxus::prelude::*;
use ndekoui_dioxus::icons::{BellIcon, TrashIcon};
use ndekoui_dioxus::toast::{self, ToastOptions};

use self::parts::live::use_live_board;
use self::parts::panel::{Panel, SIMULATED};
use self::parts::ticket::price_from;
use crate::components::animated_size::AnimatedSize;
use crate::components::auth_card::ErrorPresence;
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::field::{Field, FieldLabel};
use crate::components::input::Input;
use crate::components::segments::{Segment, Segments};
use crate::components::slider::Slider;
use crate::components::sparkline::{figure_of, percent_change_of, signed_percent_of};
use crate::components::switch::Switch;

const SYMBOL: &str = "ORTL";

const REACH: f64 = 15.0;

const ALERT_ROW: &str = "flex min-h-12 items-center gap-3 rounded-md px-2 transition-[opacity,background-color] duration-200 starting:opacity-0";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Direction {
    Above,
    Below,
}

fn direction_from(id: &str) -> Direction {
    if id == "below" {
        return Direction::Below;
    }
    Direction::Above
}

fn direction_id_of(direction: Direction) -> &'static str {
    match direction {
        Direction::Above => "above",
        Direction::Below => "below",
    }
}

fn direction_verb_of(direction: Direction) -> &'static str {
    match direction {
        Direction::Above => "Rises to",
        Direction::Below => "Falls to",
    }
}

fn direction_segments() -> Vec<Segment> {
    vec![
        Segment::new("above", "Rises to"),
        Segment::new("below", "Falls to"),
    ]
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct PriceAlert {
    id: u32,
    direction: Direction,
    price: f64,
    is_on: bool,
}

const FIRST_ALERTS: [PriceAlert; 2] = [
    PriceAlert {
        id: 1,
        direction: Direction::Above,
        price: 80.0,
        is_on: true,
    },
    PriceAlert {
        id: 2,
        direction: Direction::Below,
        price: 68.5,
        is_on: false,
    },
];

fn target_of(last: f64, percent: f64) -> f64 {
    let target = last * (1.0 + percent / 100.0);
    (target * 100.0).round() / 100.0
}

fn first_percent_of(direction: Direction) -> f64 {
    match direction {
        Direction::Above => 5.0,
        Direction::Below => -5.0,
    }
}

fn problem_of(
    price: Option<f64>,
    direction: Direction,
    last: f64,
    alerts: &[PriceAlert],
) -> Option<String> {
    let Some(price) = price else {
        return Some("Enter a price above zero".to_string());
    };
    let last_text = figure_of(last, 2);
    if direction == Direction::Above && price <= last {
        return Some(format!("Choose a price above {last_text}"));
    }
    if direction == Direction::Below && price >= last {
        return Some(format!("Choose a price below {last_text}"));
    }
    let is_known = alerts
        .iter()
        .any(|alert| alert.direction == direction && alert.price == price);
    if is_known {
        return Some("You already watch this price".to_string());
    }
    None
}

fn next_id_of(alerts: &[PriceAlert]) -> u32 {
    let highest = alerts.iter().map(|alert| alert.id).max();
    highest.unwrap_or(0) + 1
}

fn alert_words_of(alert: &PriceAlert) -> String {
    let verb = direction_verb_of(alert.direction);
    let price = figure_of(alert.price, 2);
    format!("{verb} {price}")
}

fn distance_words_of(price: f64, last: f64) -> String {
    let percent = percent_change_of(last, price);
    let text = signed_percent_of(percent);
    format!("{text} from the last price")
}

#[component]
pub fn Trading12() -> Element {
    let is_running = use_signal(|| true);
    let board = use_live_board(is_running);
    let last = board.read().price(SYMBOL);
    let first_last = use_hook(|| last);
    let mut direction = use_signal(|| Direction::Above);
    let mut price_text = use_signal(|| format!("{:.2}", target_of(first_last, 5.0)));
    let mut alerts = use_signal(|| FIRST_ALERTS.to_vec());
    let price = price_from(&price_text.read());
    let problem = problem_of(price, direction(), last, &alerts.read());
    let is_ready = problem.is_none();
    let percent = price.map_or(0.0, |price| percent_change_of(last, price));
    let slider_value = percent.clamp(-REACH, REACH);
    let change_direction = move |id: String| {
        let next = direction_from(&id);
        direction.set(next);
        let target = target_of(last, first_percent_of(next));
        price_text.set(format!("{target:.2}"));
    };
    let slide = move |values: Vec<f64>| {
        let percent = values.first().copied().unwrap_or(0.0);
        let mut next = Direction::Above;
        if percent < 0.0 {
            next = Direction::Below;
        }
        direction.set(next);
        price_text.set(format!("{:.2}", target_of(last, percent)));
    };
    let create = move |event: FormEvent| {
        event.prevent_default();
        let Some(price) = price.filter(|_| is_ready) else {
            return;
        };
        let id = next_id_of(&alerts.peek());
        let alert = PriceAlert {
            id,
            direction: direction(),
            price,
            is_on: true,
        };
        alerts.write().insert(0, alert);
        toast::success(
            format!("{SYMBOL}: {}", alert_words_of(&alert)),
            ToastOptions::new(),
        );
    };
    rsx! {
        Panel {
            title: "Price alert",
            note: SIMULATED,
            class: "max-w-sm",
            form { novalidate: true, onsubmit: create, class: "flex flex-col gap-4 px-4 pb-4",
                p { class: "text-[13px] tabular-nums",
                    span { class: "text-muted-foreground", "Tell me when {SYMBOL}, now at " }
                    span { class: "font-medium", {figure_of(last, 2)} }
                }
                Segments {
                    value: direction_id_of(direction()),
                    segments: direction_segments(),
                    label: "Condition",
                    class: "w-full",
                    on_value_change: change_direction,
                }
                Field { invalid: !is_ready, class: "gap-0",
                    FieldLabel { class: "mb-1.5", "Price" }
                    Input {
                        inputmode: "decimal",
                        autocomplete: "off",
                        class: "tabular-nums",
                        value: price_text(),
                        on_value_change: move |text: String| price_text.set(text),
                    }
                    ErrorPresence { error: problem }
                }
                div { class: "flex flex-col gap-2",
                    Slider {
                        value: vec![slider_value],
                        min: -REACH,
                        max: REACH,
                        step: 0.5,
                        thumb_labels: vec!["Distance from the last price, in percent".to_string()],
                        on_value_change: slide,
                    }
                    p { class: "text-muted-foreground text-center text-xs tabular-nums",
                        {distance_words_of(price.unwrap_or(last), last)}
                    }
                }
                Button { r#type: "submit", size: ButtonSize::Lg, disabled: !is_ready,
                    BellIcon {}
                    "Create alert"
                }
            }
            AnimatedSize {
                ul { class: "flex flex-col px-2 pb-2",
                    if alerts.read().is_empty() {
                        li { class: "text-muted-foreground px-2 py-3 text-[13px]", "No alerts on {SYMBOL} yet" }
                    }
                    for alert in alerts() {
                        li { key: "{alert.id}", class: ALERT_ROW,
                            Switch {
                                checked: alert.is_on,
                                aria_label: "{SYMBOL}: {alert_words_of(&alert)}",
                                on_checked_change: move |is_on: bool| {
                                    for kept in alerts.write().iter_mut() {
                                        if kept.id == alert.id {
                                            kept.is_on = is_on;
                                        }
                                    }
                                },
                            }
                            span { class: "flex min-w-0 flex-1 flex-col tabular-nums",
                                span { class: "text-[13px] font-medium", {alert_words_of(&alert)} }
                                span { class: "text-muted-foreground text-xs", {distance_words_of(alert.price, last)} }
                            }
                            Button {
                                variant: ButtonVariant::Ghost,
                                size: ButtonSize::IconSm,
                                aria_label: "Delete the alert: {alert_words_of(&alert)}",
                                onclick: move |_| alerts.write().retain(|kept| kept.id != alert.id),
                                TrashIcon { class: "size-3.5" }
                            }
                        }
                    }
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
