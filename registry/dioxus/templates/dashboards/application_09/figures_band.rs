use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::number_format::{Currency, NumberFormatOptions, NumberStyle};

use crate::components::core::motion_number::MotionNumber;
use crate::components::core::word_roll::WordRoll;

use super::data::{BUDGET_LABEL, FIGURE_LABELS, RequestId, request_of};

const WHOLE: NumberFormatOptions = NumberFormatOptions {
    maximum_fraction_digits: Some(0),
    ..NumberFormatOptions::new()
};

const ONE_DECIMAL: NumberFormatOptions = NumberFormatOptions {
    minimum_fraction_digits: Some(1),
    maximum_fraction_digits: Some(1),
    ..NumberFormatOptions::new()
};

const CENTS: NumberFormatOptions = NumberFormatOptions {
    style: NumberStyle::Currency(Currency::Usd),
    minimum_fraction_digits: Some(2),
    maximum_fraction_digits: Some(2),
    ..NumberFormatOptions::new()
};

const RUNNING_LABELS: [&str; 2] = ["None running now", "1 running now"];

const OLDEST_LABELS: [&str; 5] = [
    "All answered",
    "Just arrived",
    "Waiting for 6 min",
    "Waiting for 14 min",
    "Waiting for 22 min",
];

const DOT: &str = "bg-warning size-1.5 shrink-0 rounded-full transition-opacity duration-200";

fn labels_of(labels: &[&str]) -> Vec<String> {
    let owned = labels.iter().map(|label| label.to_string());
    owned.collect()
}

fn running_line_of(running_now: usize) -> String {
    if running_now == 0 {
        return "None running now".to_string();
    }
    format!("{running_now} running now")
}

fn oldest_line_of(pending: &[RequestId]) -> String {
    let Some(oldest) = pending.first() else {
        return "All answered".to_string();
    };
    let request = request_of(*oldest);
    request.waiting.to_string()
}

fn dot_class_of(has_dot: bool) -> String {
    if has_dot {
        return DOT.to_string();
    }
    cn(&[DOT, "opacity-0"])
}

/// One figure: its label, with a dot while it waits on the person, the
/// number, and a line under it.
#[component]
fn Figure(
    label: &'static str,
    #[props(default)] has_dot: bool,
    detail: Element,
    children: Element,
) -> Element {
    let dot_class = dot_class_of(has_dot);
    rsx! {
        div { class: "flex min-w-0 flex-col gap-1 rounded-lg px-3 py-2.5",
            span { class: "text-muted-foreground flex items-center gap-1.5 text-xs font-medium",
                span { "aria-hidden": "true", class: dot_class }
                "{label}"
            }
            span { class: "flex text-2xl leading-8 font-semibold", {children} }
            span { class: "text-muted-foreground flex text-xs", {detail} }
        }
    }
}

/// The four figures of the week: runs today, what needs the person, the
/// hours saved and the spend.
#[component]
pub fn FiguresBand(
    runs_today: u32,
    running_now: usize,
    pending: Vec<RequestId>,
    hours_saved: f64,
    spend_usd: f64,
) -> Element {
    let pending_count = pending.len();
    let has_pending = pending_count > 0;
    let running_line = running_line_of(running_now);
    let oldest_line = oldest_line_of(&pending);
    let runs_value = f64::from(runs_today);
    let pending_value = pending_count as f64;
    rsx! {
        section {
            aria_label: "Figures",
            class: "bg-card hairline-ring ring-border dark:bg-foreground/[0.03] grid grid-cols-2 gap-1 rounded-xl p-1.5 shadow-[0_1px_2px_rgb(0_0_0/0.04)] @3xl/page:grid-cols-4",
            Figure {
                label: FIGURE_LABELS.runs,
                detail: rsx! {
                    WordRoll { text: running_line, labels: labels_of(&RUNNING_LABELS) }
                },
                MotionNumber { value: runs_value, format: WHOLE }
            }
            Figure {
                label: FIGURE_LABELS.waiting,
                has_dot: has_pending,
                detail: rsx! {
                    WordRoll { text: oldest_line, labels: labels_of(&OLDEST_LABELS) }
                },
                MotionNumber { value: pending_value, format: WHOLE }
            }
            Figure { label: FIGURE_LABELS.hours, detail: rsx! { "Since Monday" },
                MotionNumber { value: hours_saved, format: ONE_DECIMAL, suffix: " h" }
            }
            Figure {
                label: FIGURE_LABELS.spend,
                detail: rsx! { "of {BUDGET_LABEL} budget" },
                MotionNumber { value: spend_usd, format: CENTS }
            }
        }
    }
}
