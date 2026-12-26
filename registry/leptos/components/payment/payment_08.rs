use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::toast::ToastOptions;
use ndekoui_leptos::{toast, use_id};

use crate::components::lib::words::count_of;
use crate::components::payment::parts::money::money_of_cents;
use crate::components::payment::parts::panel::{Illustrative, Panel};
use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::chat_motion::Fold;
use crate::components::ui::label::Label;
use crate::components::ui::popover::Align;
use crate::components::ui::segments::{Segment, Segments};
use crate::components::ui::select::{
    ItemLabel, Select, SelectContent, SelectItem, SelectTrigger, SelectValue,
};
use crate::components::ui::switch::Switch;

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

fn payout_row(payout: Payout) -> impl IntoView {
    let covers = covers_of(&payout);
    view! {
        <li class="flex items-center justify-between gap-3">
            <div class="flex min-w-0 flex-col">
                <span class="truncate text-[13px] font-medium">{payout.label}</span>
                <span class="text-muted-foreground text-xs">{covers}</span>
            </div>
            <span class=amount_ink_of(payout.is_held)>{money_of_cents(payout.cents)}</span>
        </li>
    }
}

#[component]
pub fn Payment08() -> impl IntoView {
    let rhythm = RwSignal::new("weekly".to_string());
    let weekday = RwSignal::new(4_usize);
    let holds_small = RwSignal::new(true);
    let saved = RwSignal::new(("weekly".to_string(), 4_usize, true));
    let switch_id = use_id();
    let label_for = switch_id.clone();
    let chosen = move || (rhythm.get(), weekday.get(), holds_small.get());
    let is_unchanged = Signal::derive(move || saved.get() == chosen());
    let has_weekday = Signal::derive(move || rhythm.get() != "daily");
    let picked_day = Signal::derive(move || Some(WEEKDAYS[weekday.get()].to_string()));

    let change_day = move |next: Option<String>| {
        let Some(next) = next else {
            return;
        };
        weekday.set(weekday_from(&next));
    };
    let save = Callback::new(move |_: ev::MouseEvent| {
        saved.set(untrack(chosen));
        toast::success("Payout schedule saved", ToastOptions::new());
    });
    let undo = Callback::new(move |_: ev::MouseEvent| {
        let (old_rhythm, old_weekday, old_hold) = saved.get_untracked();
        rhythm.set(old_rhythm);
        weekday.set(old_weekday);
        holds_small.set(old_hold);
    });
    let days = move || {
        let items = WEEKDAYS.into_iter().take(5).map(|day| {
            view! {
                <SelectItem value=day label=day>
                    {day}
                </SelectItem>
            }
        });
        items.collect_view()
    };
    let payouts = move || {
        let payouts = payouts_of(&rhythm.get(), weekday.get(), holds_small.get());
        payouts.into_iter().map(payout_row).collect_view()
    };

    view! {
        <Panel title="Payout schedule" hint="Sent to Alderbank, ends in 0871">
            <Segments
                value=rhythm
                segments=rhythms()
                label="How often"
                class="w-full"
                item_class="flex-1"
                on_value_change=move |next: String| rhythm.set(next)
            />
            <Fold open=has_weekday>
                <div class="flex items-center justify-between gap-3 text-[13px]">
                    <span>"Paid out on"</span>
                    <Select items=day_items() value=picked_day on_value_change=change_day>
                        <SelectTrigger attr:aria-label="Paid out on" class="w-36">
                            <SelectValue />
                        </SelectTrigger>
                        <SelectContent align=Align::End>{days}</SelectContent>
                    </Select>
                </div>
            </Fold>
            <div class="flex items-center justify-between gap-3">
                <Label attr:r#for=label_for class="font-normal">
                    "Wait until there is $1,000 to send"
                </Label>
                <Switch
                    id=switch_id
                    checked=holds_small
                    on_checked_change=move |next: bool| holds_small.set(next)
                />
            </div>
            <div class="bg-foreground/[0.03] flex flex-col gap-3 rounded-lg p-3">
                <p class="text-muted-foreground text-xs">
                    "Next payouts, estimated from last week"
                </p>
                <ol class="flex flex-col gap-3">{payouts}</ol>
            </div>
            <Illustrative text="Illustrative sales" />
            <div class="flex justify-end gap-2">
                <Button variant=ButtonVariant::Ghost disabled=is_unchanged on_click=undo>
                    "Undo"
                </Button>
                <Button disabled=is_unchanged on_click=save>
                    "Save the schedule"
                </Button>
            </div>
        </Panel>
    }
}
