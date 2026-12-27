use dioxus::prelude::*;

use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{BellIcon, BellOffIcon, TriangleAlertIcon};

use crate::components::label::Label;
use crate::components::slider::Slider;
use crate::components::switch::Switch;

use self::parts::panel::{ENTER, HINT, PanelCard, WELL};

const DAYS: usize = 30;

const SPEND: [f64; DAYS] = [
    6.0, 7.0, 5.0, 9.0, 11.0, 4.0, 3.0, 8.0, 10.0, 12.0, 9.0, 14.0, 5.0, 4.0, 13.0, 15.0, 11.0,
    16.0, 18.0, 6.0, 5.0, 14.0, 17.0, 19.0, 15.0, 21.0, 8.0, 7.0, 18.0, 20.0,
];

const HIGHEST_DAY: f64 = 21.0;

const BAR: &str = "min-w-0 flex-1 origin-bottom rounded-t-[3px] transition-[background-color,opacity] duration-200";

#[derive(Clone, Copy, PartialEq)]
struct Alert {
    share: f64,
    title: &'static str,
    action: &'static str,
    is_on: bool,
}

const START_ALERTS: [Alert; 3] = [
    Alert {
        share: 0.5,
        title: "Half of the budget",
        action: "Send an email to the owner",
        is_on: true,
    },
    Alert {
        share: 0.8,
        title: "80% of the budget",
        action: "Email everyone with a key",
        is_on: true,
    },
    Alert {
        share: 1.0,
        title: "Budget reached",
        action: "Pause every key until next month",
        is_on: false,
    },
];

fn spent_by(day: usize) -> f64 {
    SPEND.iter().take(day).sum()
}

fn day_reaching(amount: f64) -> Option<usize> {
    let mut days = 1..=DAYS;
    days.find(|day| spent_by(*day) >= amount)
}

fn is_stopped_by(alerts: &[Alert; 3], budget: f64) -> Option<usize> {
    let last = alerts[2];
    if !last.is_on {
        return None;
    }
    day_reaching(budget * last.share)
}

fn counted_day_of(day: usize, stop: Option<usize>) -> usize {
    match stop {
        Some(stop) => day.min(stop),
        None => day,
    }
}

fn projection_of(day: usize) -> f64 {
    let pace = spent_by(day) / day as f64;
    pace * DAYS as f64
}

fn money(amount: f64) -> String {
    format!("${amount:.0}")
}

fn percent(share: f64) -> String {
    let percent = share * 100.0;
    format!("{percent:.0}%")
}

fn projection_line_of(day: usize, budget: f64, stop: Option<usize>) -> String {
    if let Some(stop) = stop.filter(|stop| *stop <= day) {
        return format!("Keys are paused since day {stop}.");
    }
    let projected = projection_of(day);
    let amount = money(projected);
    if projected > budget {
        return format!("At this pace the month ends at {amount}, above the budget.");
    }
    format!("At this pace the month ends at {amount}.")
}

fn alert_line_of(alert: &Alert, budget: f64, day: usize) -> String {
    let amount = budget * alert.share;
    if !alert.is_on {
        return "Off".to_string();
    }
    match day_reaching(amount) {
        Some(reached) if reached <= day => format!("Sent on day {reached}, at {}", money(amount)),
        _ => format!("Waits for {}", money(amount)),
    }
}

fn is_fired(alert: &Alert, budget: f64, day: usize) -> bool {
    let reached = day_reaching(budget * alert.share);
    let is_reached = reached.is_some_and(|reached| reached <= day);
    alert.is_on && is_reached
}

fn alert_class_of(is_fired: bool) -> String {
    let base = "flex items-center gap-3 p-3 transition-colors duration-200";
    if is_fired {
        return cn(&[WELL, base, "bg-warning/10"]);
    }
    cn(&[WELL, base])
}

fn bar_class_of(index: usize, day: usize, stop: Option<usize>) -> String {
    let is_ahead = index >= day;
    let is_paused = stop.is_some_and(|stop| index >= stop);
    if is_ahead {
        return cn(&[BAR, "bg-foreground/10"]);
    }
    if is_paused {
        return cn(&[BAR, "bg-foreground/10 opacity-50"]);
    }
    cn(&[BAR, "bg-primary"])
}

fn bar_style_of(index: usize) -> String {
    let share = SPEND[index] / HIGHEST_DAY * 100.0;
    format!("height:{share:.1}%")
}

fn fill_style_of(share: f64) -> String {
    let shown = share.min(1.0);
    format!("scale:{shown:.4} 1")
}

fn fill_class_of(share: f64) -> &'static str {
    if share >= 1.0 {
        return "bg-destructive absolute inset-0 origin-left transition-[scale,background-color] duration-300 ease-(--ease-out-strong) motion-reduce:transition-none";
    }
    if share >= 0.8 {
        return "bg-warning absolute inset-0 origin-left transition-[scale,background-color] duration-300 ease-(--ease-out-strong) motion-reduce:transition-none";
    }
    "bg-primary absolute inset-0 origin-left transition-[scale,background-color] duration-300 ease-(--ease-out-strong) motion-reduce:transition-none"
}

fn tick_style_of(share: f64) -> String {
    let left = share * 100.0;
    format!("left:{left}%")
}

#[component]
pub fn AiStudio15() -> Element {
    let mut budget = use_signal(|| 300.0);
    let mut day = use_signal(|| 18_usize);
    let mut alerts = use_signal(|| START_ALERTS);
    let limit = budget();
    let today = day();
    let current = alerts();
    let stop = is_stopped_by(&current, limit);
    let spent = spent_by(counted_day_of(today, stop));
    let share = spent / limit;

    rsx! {
        PanelCard {
            class: "max-w-2xl",
            title: "Usage and budget",
            hint: "Move the day to see when each alert goes out.",
            note: "Illustrative spend for a fictional workspace.",
            div { class: "flex flex-col gap-2",
                div { class: "flex flex-wrap items-baseline justify-between gap-x-4 gap-y-1",
                    p { class: "text-2xl font-semibold tabular-nums",
                        {money(spent)}
                        span { class: "text-muted-foreground text-[13px] font-normal", " of {money(limit)}" }
                    }
                    span { class: "text-[13px] tabular-nums", "{percent(share)} used" }
                }
                div { "aria-hidden": "true", class: "relative pb-1.5",
                    div { class: "bg-foreground/10 relative h-2 overflow-hidden rounded-full",
                        span { class: fill_class_of(share), style: fill_style_of(share) }
                    }
                    for alert in current.iter().filter(|alert| alert.is_on && alert.share < 1.0) {
                        span {
                            key: "{alert.title}",
                            class: "bg-foreground/50 absolute top-0 h-3.5 w-px",
                            style: tick_style_of(alert.share),
                        }
                    }
                }
                p { "aria-live": "polite", class: HINT, {projection_line_of(today, limit, stop)} }
            }
            div { "aria-hidden": "true", class: "flex h-24 items-end gap-[3px]",
                for index in 0..DAYS {
                    span { key: "{index}", class: bar_class_of(index, today, stop), style: bar_style_of(index) }
                }
            }
            div { class: "grid gap-5 sm:grid-cols-2",
                div { class: "flex flex-col gap-2.5",
                    div { class: "flex justify-between text-[13px]",
                        span { "Day of the month" }
                        span { class: "tabular-nums", "{today}" }
                    }
                    Slider {
                        value: vec![today as f64],
                        min: 1.0,
                        max: 30.0,
                        step: 1.0,
                        thumb_labels: vec!["Day of the month".to_string()],
                        on_value_change: move |next: Vec<f64>| day.set(next[0] as usize),
                    }
                }
                div { class: "flex flex-col gap-2.5",
                    div { class: "flex justify-between text-[13px]",
                        span { "Monthly budget" }
                        span { class: "tabular-nums", {money(limit)} }
                    }
                    Slider {
                        value: vec![limit],
                        min: 100.0,
                        max: 500.0,
                        step: 20.0,
                        thumb_labels: vec!["Monthly budget in dollars".to_string()],
                        on_value_change: move |next: Vec<f64>| budget.set(next[0]),
                    }
                }
            }
            div { class: "flex flex-col gap-1.5",
                for (index, alert) in current.into_iter().enumerate() {
                    Label { key: "{index}", class: alert_class_of(is_fired(&alert, limit, today)),
                        span { class: "text-muted-foreground [&_svg]:size-4",
                            if is_fired(&alert, limit, today) {
                                TriangleAlertIcon { class: cn(&["text-warning-foreground", ENTER]) }
                            } else if alert.is_on {
                                BellIcon {}
                            } else {
                                BellOffIcon {}
                            }
                        }
                        span { class: "flex min-w-0 flex-1 flex-col gap-1",
                            span { "{alert.title}" }
                            span { class: "text-muted-foreground text-xs leading-normal font-normal text-pretty",
                                "{alert.action}. {alert_line_of(&alert, limit, today)}"
                            }
                        }
                        Switch {
                            checked: alert.is_on,
                            on_checked_change: move |next: bool| alerts.write()[index].is_on = next,
                        }
                    }
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
