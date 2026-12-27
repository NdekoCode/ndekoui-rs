use dioxus::prelude::*;
use ndekoui_dioxus::toast::ToastOptions;
use ndekoui_dioxus::{toast, use_id};

use crate::components::words::count_of;
use crate::components::payment_08::parts::money::money_of_cents;
use crate::components::payment_08::parts::panel::{Illustrative, Panel};
use crate::components::button::{Button, ButtonVariant};
use crate::components::chat_motion::Fold;
use crate::components::label::Label;
use crate::components::popover::Align;
use crate::components::segments::{Segment, Segments};
use crate::components::select::{
    ItemLabel, Select, SelectContent, SelectItem, SelectTrigger, SelectValue,
};
use crate::components::switch::Switch;

const DAILY_CENTS: [i64; 7] = [41_200, 38_650, 44_900, 52_300, 61_750, 28_400, 19_900];

const FIRST_WEEKDAY: usize = 2;

const WEEKDAYS: [&str; 7] = [
    "Monday",
    "Tuesday",
    "Wednesday",
    "Thursday",
    "Friday",
    "Saturday",
    "Sunday",
];

const MONTHS: [(&str, usize); 3] = [("December", 31), ("January", 31), ("February", 28)];

const FIRST_DAY: usize = 23;

const SHOWN_PAYOUTS: usize = 4;

const HOLD_CENTS: i64 = 100_000;

struct Payout {
    label: String,
    days: usize,
    cents: i64,
    is_held: bool,
}

fn rhythms() -> Vec<Segment> {
    vec![
        Segment::new("daily", "Daily"),
        Segment::new("weekly", "Weekly"),
        Segment::new("fortnight", "Every 2 weeks"),
    ]
}

fn weekday_of(offset: usize) -> usize {
    (FIRST_WEEKDAY + offset) % WEEKDAYS.len()
}

fn date_label_of(offset: usize) -> String {
    let weekday = WEEKDAYS[weekday_of(offset)];
    let mut day = FIRST_DAY + offset;
    for (month, length) in MONTHS {
        if day <= length {
            return format!("{weekday} {day} {month}");
        }
        day -= length;
    }
    weekday.to_string()
}

fn sales_between(from: usize, to: usize) -> i64 {
    (from..to)
        .map(|offset| DAILY_CENTS[weekday_of(offset)])
        .sum()
}

fn first_payout_of(weekday: usize) -> usize {
    let ahead = weekday + WEEKDAYS.len() - FIRST_WEEKDAY;
    let days = ahead % WEEKDAYS.len();
    if days == 0 {
        return WEEKDAYS.len();
    }
    days
}

fn payout_days_of(rhythm: &str, weekday: usize) -> Vec<usize> {
    let step = match rhythm {
        "daily" => 1,
        "fortnight" => 14,
        _ => 7,
    };
    if rhythm == "daily" {
        return (1..=SHOWN_PAYOUTS).collect();
    }
    let first = first_payout_of(weekday);
    (0..SHOWN_PAYOUTS).map(|turn| first + turn * step).collect()
}

fn payouts_of(rhythm: &str, weekday: usize, holds_small: bool) -> Vec<Payout> {
    let mut last_paid = 0;
    let mut payouts = Vec::new();
    for day in payout_days_of(rhythm, weekday) {
        let cents = sales_between(last_paid, day);
        let is_held = holds_small && cents < HOLD_CENTS;
        payouts.push(Payout {
            label: date_label_of(day),
            days: day - last_paid,
            cents,
            is_held,
        });
        if !is_held {
            last_paid = day;
        }
    }
    payouts
}

fn covers_of(payout: &Payout) -> String {
    if payout.is_held {
        return "Under $1,000, joins the next one".to_string();
    }
    let days = count_of(payout.days, "day", None);
    format!("{days} of sales")
}

fn amount_ink_of(is_held: bool) -> &'static str {
    if is_held {
        return "text-muted-foreground text-[13px] tabular-nums line-through";
    }
    "text-[13px] font-medium tabular-nums"
}

fn day_items() -> Vec<ItemLabel> {
    WEEKDAYS
        .into_iter()
        .take(5)
        .map(|day| ItemLabel::new(day, day))
        .collect()
}

fn weekday_from(name: &str) -> usize {
    let place = WEEKDAYS.iter().position(|day| *day == name);
    place.unwrap_or(4)
}

#[component]
pub fn Payment08() -> Element {
    let mut rhythm = use_signal(|| "weekly".to_string());
    let mut weekday = use_signal(|| 4_usize);
    let mut holds_small = use_signal(|| true);
    let mut saved = use_signal(|| ("weekly".to_string(), 4_usize, true));
    let switch_id = use_id();
    let chosen = (rhythm(), weekday(), holds_small());
    let is_changed = saved() != chosen;
    let has_weekday = rhythm() != "daily";
    let payouts = payouts_of(&rhythm(), weekday(), holds_small());

    let change_day = move |next: Option<String>| {
        let Some(next) = next else {
            return;
        };
        weekday.set(weekday_from(&next));
    };
    let save = move |_| {
        saved.set((rhythm(), weekday(), holds_small()));
        toast::success("Payout schedule saved", ToastOptions::new());
    };
    let undo = move |_| {
        let (old_rhythm, old_weekday, old_hold) = saved();
        rhythm.set(old_rhythm);
        weekday.set(old_weekday);
        holds_small.set(old_hold);
    };

    rsx! {
        Panel { title: "Payout schedule", hint: "Sent to Alderbank, ends in 0871",
            Segments {
                value: rhythm(),
                segments: rhythms(),
                label: "How often",
                class: "w-full",
                item_class: "flex-1",
                on_value_change: move |next: String| rhythm.set(next),
            }
            Fold { open: has_weekday,
                div { class: "flex items-center justify-between gap-3 text-[13px]",
                    span { "Paid out on" }
                    Select {
                        items: day_items(),
                        value: Some(WEEKDAYS[weekday()].to_string()),
                        on_value_change: change_day,
                        SelectTrigger { aria_label: "Paid out on", class: "w-36", SelectValue {} }
                        SelectContent { align: Align::End,
                            for day in WEEKDAYS.into_iter().take(5) {
                                SelectItem { key: "{day}", value: day, label: day, "{day}" }
                            }
                        }
                    }
                }
            }
            div { class: "flex items-center justify-between gap-3",
                Label { r#for: "{switch_id}", class: "font-normal", "Wait until there is $1,000 to send" }
                Switch {
                    id: "{switch_id}",
                    checked: holds_small(),
                    on_checked_change: move |next: bool| holds_small.set(next),
                }
            }
            div { class: "bg-foreground/[0.03] flex flex-col gap-3 rounded-lg p-3",
                p { class: "text-muted-foreground text-xs", "Next payouts, estimated from last week" }
                ol { class: "flex flex-col gap-3",
                    for payout in payouts {
                        li { key: "{payout.label}", class: "flex items-center justify-between gap-3",
                            div { class: "flex min-w-0 flex-col",
                                span { class: "truncate text-[13px] font-medium", "{payout.label}" }
                                span { class: "text-muted-foreground text-xs", {covers_of(&payout)} }
                            }
                            span { class: amount_ink_of(payout.is_held), {money_of_cents(payout.cents)} }
                        }
                    }
                }
            }
            Illustrative { text: "Illustrative sales" }
            div { class: "flex justify-end gap-2",
                Button { variant: ButtonVariant::Ghost, disabled: !is_changed, onclick: undo, "Undo" }
                Button { disabled: !is_changed, onclick: save, "Save the schedule" }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
