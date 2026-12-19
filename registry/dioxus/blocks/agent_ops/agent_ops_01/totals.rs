use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::number_format::{Currency, NumberFormatOptions, NumberStyle};

use crate::components::core::motion_number::MotionNumber;
use crate::components::core::word_roll::WordRoll;

use super::data::PeriodId;
use super::session::Totals;

const USD: NumberFormatOptions = NumberFormatOptions {
    style: NumberStyle::Currency(Currency::Usd),
    ..NumberFormatOptions::new()
};

const PERIOD_IDS: [PeriodId; 2] = [PeriodId::Today, PeriodId::Week];

const TOTAL_VALUE: &str = "text-2xl leading-8 font-semibold transition-colors duration-200";

fn period_words_of(period: PeriodId) -> &'static str {
    match period {
        PeriodId::Today => "today",
        PeriodId::Week => "this week",
    }
}

fn label_of(subject: &str, period: PeriodId) -> String {
    let words = period_words_of(period);
    format!("{subject} {words}")
}

fn labels_of(subject: &str) -> Vec<String> {
    let labels = PERIOD_IDS.iter();
    let labels = labels.map(|period| label_of(subject, *period));
    labels.collect()
}

fn waiting_tone_of(waiting: usize) -> &'static str {
    if waiting > 0 {
        return "text-warning-foreground";
    }
    "text-foreground"
}

#[component]
fn TotalCell(label: Element, #[props(into)] class: Option<String>, children: Element) -> Element {
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[TOTAL_VALUE, &caller_classes]);

    rsx! {
        div { class: "flex min-w-0 flex-col gap-1 px-3 py-2.5 @2xl:px-4",
            dt { class: "text-muted-foreground text-xs", {label} }
            dd { class: classes, {children} }
        }
    }
}

#[component]
fn PeriodLabel(subject: &'static str, period: PeriodId) -> Element {
    let text = label_of(subject, period);

    rsx! {
        WordRoll { text, labels: labels_of(subject) }
    }
}

/// Waiting on you is what waits now, whatever the period.
#[component]
pub fn TotalsBand(totals: Totals, period: PeriodId) -> Element {
    let runs = f64::from(totals.runs);
    let waiting = totals.waiting as f64;
    let failed = f64::from(totals.failed);
    let waiting_tone = waiting_tone_of(totals.waiting);

    rsx! {
        dl { class: "bg-card hairline-ring ring-border dark:bg-foreground/[0.03] grid grid-cols-2 gap-y-1 rounded-xl p-2 shadow-[0_1px_2px_rgb(0_0_0/0.04)] @2xl:grid-cols-4",
            TotalCell {
                label: rsx! {
                    PeriodLabel { subject: "Runs", period }
                },
                MotionNumber { value: runs }
            }
            TotalCell { label: rsx! { "Waiting on you" }, class: waiting_tone,
                MotionNumber { value: waiting }
            }
            TotalCell {
                label: rsx! {
                    PeriodLabel { subject: "Failed", period }
                },
                MotionNumber { value: failed }
            }
            TotalCell {
                label: rsx! {
                    PeriodLabel { subject: "Spend", period }
                },
                MotionNumber { value: totals.spend_usd, format: USD }
            }
        }
    }
}
