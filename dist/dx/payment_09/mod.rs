use dioxus::prelude::*;
use ndekoui_dioxus::toast;
use ndekoui_dioxus::toast::ToastOptions;

use crate::components::motion_number::MotionNumber;
use crate::components::words::count_of;
use crate::components::payment_09::parts::money::{MONEY, money_of_cents};
use crate::components::payment_09::parts::panel::{DetailRow, Panel, morph_state_of, use_work};
use crate::components::badge::{Badge, BadgeVariant};
use crate::components::button::ButtonSize;
use crate::components::chat_motion::Fold;
use crate::components::morph_button::{MorphButton, MorphLabels};
use crate::components::radio_group::{RadioGroup, RadioGroupItem};
use crate::components::slider::Slider;

const CHANGE_MS: u64 = 1200;

const CYCLE_DAYS: i64 = 30;

const STARTING_DAYS_LEFT: f64 = 18.0;

const ROW: &str = "bg-foreground/[0.03] has-data-checked:bg-foreground/[0.07] flex cursor-pointer items-center gap-3 rounded-lg p-3 transition-colors duration-150";

struct Plan {
    id: &'static str,
    name: &'static str,
    detail: &'static str,
    cents: i64,
}

static PLANS: [Plan; 3] = [
    Plan {
        id: "solo",
        name: "Solo",
        detail: "1 person, 5 projects",
        cents: 1_200,
    },
    Plan {
        id: "studio",
        name: "Studio",
        detail: "8 people, 40 projects",
        cents: 2_900,
    },
    Plan {
        id: "fleet",
        name: "Fleet",
        detail: "50 people, no project limit",
        cents: 7_900,
    },
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Proration {
    credit: i64,
    charge: i64,
}

impl Proration {
    fn due(self) -> i64 {
        let difference = self.charge - self.credit;
        difference.max(0)
    }

    fn kept_credit(self) -> i64 {
        let difference = self.credit - self.charge;
        difference.max(0)
    }
}

fn plan_of(id: &str) -> &'static Plan {
    let plan = PLANS.iter().find(|plan| plan.id == id);
    plan.unwrap_or(&PLANS[0])
}

fn part_of(cents: i64, days: i64) -> i64 {
    let whole = cents * days;
    (whole + CYCLE_DAYS / 2) / CYCLE_DAYS
}

fn proration_of(current: &str, next: &str, days: i64) -> Proration {
    Proration {
        credit: part_of(plan_of(current).cents, days),
        charge: part_of(plan_of(next).cents, days),
    }
}

fn day_words_of(days: i64) -> String {
    let count = usize::try_from(days).unwrap_or(0);
    count_of(count, "day", None)
}

fn next_bill_of(proration: Proration, next: &str) -> i64 {
    let bill = plan_of(next).cents - proration.kept_credit();
    bill.max(0)
}

fn action_of(current: &str, next: &str) -> String {
    if current == next {
        return "This is your plan".to_string();
    }
    format!("Change to {}", plan_of(next).name)
}

fn note_of(proration: Proration) -> String {
    let kept = proration.kept_credit();
    if kept > 0 {
        let kept = money_of_cents(kept);
        return format!("Nothing to pay today. {kept} is taken off your next bill.");
    }
    "You pay only for the days that are left.".to_string()
}

#[component]
pub fn Payment09() -> Element {
    let mut current = use_signal(|| "studio");
    let mut picked = use_signal(|| "fleet".to_string());
    let mut days = use_signal(|| STARTING_DAYS_LEFT);
    let mut is_changing = use_signal(|| false);
    let days_left = days() as i64;
    let proration = proration_of(current(), &picked(), days_left);
    let is_same = current() == picked();
    let old_name = plan_of(current()).name;
    let new_name = plan_of(&picked()).name;

    use_work(is_changing, CHANGE_MS, move || {
        let plan = plan_of(&picked());
        current.set(plan.id);
        toast::success("Plan changed", ToastOptions::new());
    });

    rsx! {
        Panel { title: "Change the plan", hint: "Billed on the 1st, {day_words_of(days_left)} left in this month",
            RadioGroup {
                aria_label: "Plan",
                class: "flex flex-col gap-1.5",
                value: picked(),
                disabled: is_changing(),
                on_value_change: move |next: String| picked.set(next),
                for plan in PLANS.iter() {
                    label { key: "{plan.id}", class: ROW,
                        RadioGroupItem { value: plan.id }
                        span { class: "flex min-w-0 flex-1 flex-col",
                            span { class: "flex items-center gap-2 text-[13px] font-medium",
                                "{plan.name}"
                                if plan.id == current() {
                                    Badge { variant: BadgeVariant::Secondary, "Current" }
                                }
                            }
                            span { class: "text-muted-foreground text-xs text-pretty", "{plan.detail}" }
                        }
                        span { class: "text-[13px] tabular-nums",
                            {money_of_cents(plan.cents)}
                            span { class: "text-muted-foreground", " a month" }
                        }
                    }
                }
            }
            div { class: "flex flex-col gap-2.5",
                div { class: "flex items-baseline justify-between text-[13px]",
                    span { class: "text-muted-foreground", "Days left when you change" }
                    span { class: "tabular-nums", "{days_left} of {CYCLE_DAYS}" }
                }
                Slider {
                    value: vec![days()],
                    min: 1.0,
                    max: 30.0,
                    step: 1.0,
                    thumb_labels: vec!["Days left".to_string()],
                    disabled: is_changing(),
                    on_value_change: move |next: Vec<f64>| {
                        let first = next.first().copied();
                        days.set(first.unwrap_or(STARTING_DAYS_LEFT));
                    },
                }
            }
            Fold { open: !is_same,
                div { class: "bg-foreground/[0.03] flex flex-col gap-2 rounded-lg p-3",
                    DetailRow { label: "{new_name}, {day_words_of(days_left)}", {money_of_cents(proration.charge)} }
                    DetailRow { label: "{old_name}, not used", {money_of_cents(-proration.credit)} }
                    DetailRow { label: "Due today",
                        MotionNumber {
                            value: proration.due() as f64 / 100.0,
                            format: MONEY,
                            class: "font-medium",
                        }
                    }
                    DetailRow { label: "Next bill, on the 1st", {money_of_cents(next_bill_of(proration, &picked()))} }
                    p { class: "text-muted-foreground pt-1 text-xs text-pretty", {note_of(proration)} }
                }
            }
            MorphButton {
                state: morph_state_of(is_changing()),
                labels: MorphLabels::new(action_of(current(), &picked()), "Changing the plan", "Changed"),
                size: ButtonSize::Lg,
                class: "w-full",
                disabled: is_same,
                onclick: move |_| is_changing.set(true),
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
