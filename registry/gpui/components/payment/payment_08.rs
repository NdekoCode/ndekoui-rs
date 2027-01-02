use gpui::Role;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::toast;
use ndekoui_gpui::toast::ToastOptions;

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

#[derive(Clone)]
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

fn amount_ink_of(is_held: bool) -> Look {
    if is_held {
        return Look::new()
            .text_color(theme().muted_foreground)
            .text_size(px(13.0))
            .tabular()
            .line_through();
    }
    Look::new()
        .text_size(px(13.0))
        .font_weight(FontWeight::MEDIUM)
        .tabular()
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

pub struct Payment08 {
    key: Key,
}

component!(Payment08);
ndekoui_gpui::default_new!(Payment08);

#[allow(dead_code)]
impl Payment08 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Payment08 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let rhythm = use_signal(window, cx, || "weekly".to_string());
        let weekday = use_signal(window, cx, || 4_usize);
        let holds_small = use_signal(window, cx, || true);
        let saved = use_signal(window, cx, || ("weekly".to_string(), 4_usize, true));
        let switch_id = use_id(window, cx);
        let chosen = (rhythm(), weekday(), holds_small());
        let is_changed = saved() != chosen;
        let has_weekday = rhythm() != "daily";
        let payouts = payouts_of(&rhythm(), weekday(), holds_small());

        let change_day = {
            let weekday = weekday.clone();
            move |next: Option<String>| {
                let Some(next) = next else {
                    return;
                };
                weekday.set(weekday_from(&next));
            }
        };
        let save = {
            let holds_small = holds_small.clone();
            let rhythm = rhythm.clone();
            let saved = saved.clone();
            let weekday = weekday.clone();
            move |_| {
                saved.set((rhythm(), weekday(), holds_small()));
                toast::success("Payout schedule saved", ToastOptions::new());
            }
        };
        let undo = {
            let holds_small = holds_small.clone();
            let rhythm = rhythm.clone();
            let weekday = weekday.clone();
            move |_| {
                let (old_rhythm, old_weekday, old_hold) = saved();
                rhythm.set(old_rhythm);
                weekday.set(old_weekday);
                holds_small.set(old_hold);
            }
        };

        Panel::new()
            .title("Payout schedule")
            .hint("Sent to Alderbank, ends in 0871")
            .child(
                Segments::new()
                    .look(Look::new().w_full())
                    .value(rhythm())
                    .segments(rhythms())
                    .label("How often")
                    .item_look(Look::new().flex_1())
                    .on_value_change(move |next: String| rhythm.set(next)),
            )
            .child(
                Fold::new().open(has_weekday).child(
                    div()
                        .look(
                            Look::new()
                                .flex()
                                .items_center()
                                .justify_between()
                                .gap_3()
                                .text_size(px(13.0)),
                        )
                        .child(div().child("Paid out on"))
                        .child(
                            Select::new()
                                .items(day_items())
                                .value(Some(WEEKDAYS[weekday()].to_string()))
                                .on_value_change(change_day)
                                .child(
                                    SelectTrigger::new()
                                        .look(Look::new().w(rems(9.0)))
                                        .aria_label("Paid out on")
                                        .child(SelectValue::new()),
                                )
                                .child(SelectContent::new().align(Align::End).children(
                                    WEEKDAYS.into_iter().take(5).map(|day| {
                                        SelectItem::new().key(day).value(day).label(day).child(day)
                                    }),
                                )),
                        ),
                ),
            )
            .child(
                div()
                    .look(Look::new().flex().items_center().justify_between().gap_3())
                    .child(
                        Label::new()
                            .look(Look::new().font_weight(FontWeight::NORMAL))
                            .r#for(switch_id.clone())
                            .child("Wait until there is $1,000 to send"),
                    )
                    .child(
                        Switch::new()
                            .id(switch_id)
                            .checked(holds_small())
                            .on_checked_change(move |next: bool| holds_small.set(next)),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .bg(theme().foreground.opacity(0.03))
                            .flex()
                            .flex_col()
                            .gap_3()
                            .rounded(theme().radius_lg)
                            .p_3(),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child("Next payouts, estimated from last week"),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().gap_3())
                            .role(Role::List)
                            .children(payouts.into_iter().map(|payout| {
                                div()
                                    .id(payout.label.clone())
                                    .look(
                                        Look::new().flex().items_center().justify_between().gap_3(),
                                    )
                                    .child(
                                        div()
                                            .look(Look::new().flex().min_w_0().flex_col())
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .truncate()
                                                            .text_size(px(13.0))
                                                            .font_weight(FontWeight::MEDIUM),
                                                    )
                                                    .child(payout.label.clone()),
                                            )
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .text_color(theme().muted_foreground)
                                                            .text_xs()
                                                            .line_height(rems(1.0)),
                                                    )
                                                    .child(covers_of(&payout)),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .look(amount_ink_of(payout.is_held))
                                            .child(money_of_cents(payout.cents)),
                                    )
                            })),
                    ),
            )
            .child(Illustrative::new().text("Illustrative sales"))
            .child(
                div()
                    .look(Look::new().flex().justify_end().gap_2())
                    .child(
                        Button::new()
                            .variant(ButtonVariant::Ghost)
                            .disabled(!is_changed)
                            .on_click(undo)
                            .child("Undo"),
                    )
                    .child(
                        Button::new()
                            .disabled(!is_changed)
                            .on_click(save)
                            .child("Save the schedule"),
                    ),
            )
    }
}
