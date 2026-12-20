pub mod data;
pub mod estimate_card;
pub mod meter_slider;
pub mod plan_columns;
pub mod pricing_model;

use dioxus::prelude::*;
use ndekoui_dioxus::motion::use_travel_group;
use ndekoui_dioxus::use_id;

use crate::components::core::motion_number::MotionNumber;
use crate::components::core::word_roll::{WordRoll, WordRollWord};
use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};
use crate::components::hooks::use_kept_height::use_kept_height;
use crate::components::lib::demonstration::{
    PRESS_LEAD_MS, key_delay_of, spoken_unless, use_press,
};
use crate::components::lib::words::count_of;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::segments::{Segment, Segments};

use self::data::{BillingPeriod, HOUR_RANGE, Plan, SEAT_RANGE, SECTION, START};
use self::estimate_card::EstimateCard;
use self::meter_slider::MeterSlider;
use self::plan_columns::PlanColumns;
use self::pricing_model::{
    CapNotice, MONEY_FORMAT, Usage, cap_notice_of, estimate_of, fitting_plan_of, format_money,
    hour_ticks_of, period_order_of, seat_ticks_of, yearly_saving_of,
};

const MONTHLY: &str = "monthly";

const YEARLY: &str = "yearly";

/// The control the demonstration presses.
const FIX: &str = "fix";

/// Where the demonstration takes the two numbers: past the cap of Starter,
/// then past the hours it includes.
const DEMO_SEATS: f64 = 14.0;

const DEMO_HOURS_PER_PERSON: f64 = 30.0;

/// The pause between two notches of a slider the demonstration drags.
const DRAG_STEP_MS: u64 = 110;

const LOOP_AFTER_MS: f64 = 3200.0;

const NUMBERS: &str = "bg-card hairline-ring ring-border dark:bg-foreground/[0.03] grid gap-x-8 gap-y-4 rounded-xl p-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)] @md:p-5 @2xl:grid-cols-2";

fn periods() -> Vec<Segment> {
    vec![
        Segment::new(MONTHLY, "Monthly"),
        Segment::new(YEARLY, "Yearly"),
    ]
}

fn period_value_of(period: BillingPeriod) -> &'static str {
    match period {
        BillingPeriod::Monthly => MONTHLY,
        BillingPeriod::Yearly => YEARLY,
    }
}

fn period_of_value(value: &str) -> Option<BillingPeriod> {
    match value {
        MONTHLY => Some(BillingPeriod::Monthly),
        YEARLY => Some(BillingPeriod::Yearly),
        _ => None,
    }
}

/// A drag of the demonstration, one notch after the other, through the same
/// handler a hand uses.
fn drag_steps(
    from: f64,
    to: f64,
    mut write: impl FnMut(f64) + Copy + 'static,
    start_after: u64,
) -> Vec<AutoplayStep> {
    let distance = to - from;
    let direction = distance.signum();
    let span = distance.abs();
    let count = span as usize;
    let mut steps = Vec::new();
    for index in 0..count {
        let walked = index + 1;
        let walked_notches = walked as f64;
        let offset = walked_notches * direction;
        let value = from + offset;
        let delay = key_delay_of(index, start_after, DRAG_STEP_MS);
        let after = delay as f64;
        let step = AutoplayStep::new(after, move || write(value));
        steps.push(step);
    }
    steps
}

/// The amount keeps its place while its digits roll; only a change of
/// period rolls the words around it.
fn saving_words_of(period: BillingPeriod, saving: f64) -> Vec<WordRollWord> {
    let text = format_money(saving);
    let number = rsx! {
        MotionNumber {
            value: saving,
            format: MONEY_FORMAT,
            class: "text-foreground font-medium",
        }
    };
    let amount = WordRollWord::node("saving", text, number);
    if period == BillingPeriod::Yearly {
        return vec!["Saving".into(), amount, "a".into(), "year".into()];
    }
    vec!["Yearly".into(), "billing".into(), "saves".into(), amount]
}

fn announcement_of(fit: &Plan, notice: Option<CapNotice>) -> String {
    let fit_name = fit.name;
    let Some(notice) = notice else {
        return format!("{fit_name} fits your numbers.");
    };
    let notice_name = notice.plan.name;
    let seats = notice.seats;
    format!("{fit_name} fits. {notice_name} holds up to {seats} seats.")
}

/// A per-seat pricing section with metered hours: two sliders set how many
/// people record and how long, the plan that fits lifts under the numbers,
/// and the estimate adds up the month line by line.
#[component]
pub fn Pricing03() -> Element {
    let mut seats = use_signal(|| START.seats);
    let mut hours_per_person = use_signal(|| START.hours_per_person);
    let mut period = use_signal(|| START.period);
    let (pressed, press) = use_press::<&'static str>();
    let marker = use_travel_group();
    let seats_id = use_id();
    let hours_id = use_id();
    let usage = Usage {
        seats: seats(),
        hours_per_person: hours_per_person(),
        period: period(),
    };
    let fit = fitting_plan_of(usage);
    let estimate = estimate_of(fit, usage);
    let notice = cap_notice_of(usage, fit);
    let seat_ticks = seat_ticks_of(usage);
    let hour_ticks = hour_ticks_of(usage);
    let saving = yearly_saving_of(fit, usage.seats);
    let saving_words = saving_words_of(usage.period, saving);
    let period_order = period_order_of(usage.period);
    let period_value = period_value_of(usage.period);
    let is_fix_pressed = pressed() == Some(FIX);
    let mut fix_seats = move || {
        let Some(notice) = notice else {
            return;
        };
        seats.set(notice.seats);
    };
    let start_over = move || {
        seats.set(START.seats);
        hours_per_person.set(START.hours_per_person);
        period.set(START.period);
    };
    let seats_text_of = use_callback(move |value: f64| {
        let value_usage = Usage {
            seats: value,
            ..usage
        };
        let plan = fitting_plan_of(value_usage);
        let label = count_of(value as usize, "seat", None);
        format!("{label}, {} fits", plan.name)
    });
    let hours_text_of = use_callback(move |value: f64| {
        let value_usage = Usage {
            hours_per_person: value,
            ..usage
        };
        let plan = fitting_plan_of(value_usage);
        let label = count_of(value as usize, "hour", None);
        format!("{label} each, {} fits", plan.name)
    });
    let mut write_seats = move |value: f64| seats.set(value);
    let mut write_hours = move |value: f64| hours_per_person.set(value);
    let change_period = move |value: String| {
        let Some(next) = period_of_value(&value) else {
            return;
        };
        period.set(next);
    };
    let mut steps = drag_steps(START.seats, DEMO_SEATS, write_seats, 1400);
    steps.push(AutoplayStep::new(1700.0, move || press.call(FIX)));
    let press_lead = PRESS_LEAD_MS as f64;
    steps.push(AutoplayStep::new(press_lead, fix_seats));
    let hour_drag = drag_steps(
        START.hours_per_person,
        DEMO_HOURS_PER_PERSON,
        write_hours,
        1500,
    );
    steps.extend(hour_drag);
    steps.push(AutoplayStep::new(1600.0, move || {
        period.set(BillingPeriod::Yearly);
    }));
    let options = AutoplayOptions::new()
        .loop_after(LOOP_AFTER_MS)
        .on_reset(start_over);
    let autoplay = use_autoplay(steps, options);
    let kept = use_kept_height();
    let is_autoplaying = autoplay.is_autoplaying();
    let announcement = announcement_of(fit, notice);
    let spoken = spoken_unless(is_autoplaying, &announcement);
    let message = spoken.to_string();
    rsx! {
        section { class: "@container",
            div {
                class: "mx-auto flex min-h-[55rem] max-w-6xl flex-col gap-8 px-4 py-16 @2xl:gap-10 @2xl:px-6 @2xl:py-24",
                "data-ndekoui-autoplay": autoplay.mark(),
                "data-ndekoui-kept-height": kept.mark(),
                onmounted: move |event| {
                    autoplay.on_mounted(event.clone());
                    kept.on_mounted(event);
                },
                div { class: "flex flex-col gap-6 @4xl:flex-row @4xl:items-end @4xl:justify-between",
                    div { class: "flex max-w-2xl flex-col gap-3",
                        h2 { class: "text-2xl font-semibold text-balance @2xl:text-3xl",
                            "{SECTION.title}"
                        }
                        p { class: "text-muted-foreground text-base text-pretty",
                            "{SECTION.description}"
                        }
                    }
                    div { class: "flex flex-wrap items-center gap-x-3 gap-y-2",
                        Segments {
                            value: period_value,
                            segments: periods(),
                            on_value_change: change_period,
                            label: "Billing period",
                        }
                        p { class: "text-muted-foreground text-xs tabular-nums",
                            WordRoll { words: saving_words, value: period_order }
                        }
                    }
                }
                div { class: "grid items-start gap-6 @4xl:grid-cols-[minmax(0,1fr)_20rem]",
                    div { class: "flex min-w-0 flex-col gap-4",
                        div { class: NUMBERS,
                            MeterSlider {
                                id: seats_id,
                                label: "People who record",
                                unit: "seats",
                                range: SEAT_RANGE,
                                value: usage.seats,
                                ticks: seat_ticks,
                                value_text_of: seats_text_of,
                                on_value_change: move |value: f64| write_seats(value),
                            }
                            MeterSlider {
                                id: hours_id,
                                label: "Hours each one records a month",
                                unit: "hours",
                                range: HOUR_RANGE,
                                value: usage.hours_per_person,
                                ticks: hour_ticks,
                                value_text_of: hours_text_of,
                                on_value_change: move |value: f64| write_hours(value),
                            }
                        }
                        PlanColumns { period: usage.period, fit, marker }
                    }
                    EstimateCard {
                        estimate,
                        period: usage.period,
                        notice,
                        is_fix_pressed,
                        on_fix: move |()| fix_seats(),
                    }
                }
            }
            LiveRegion { message }
        }
    }
}
