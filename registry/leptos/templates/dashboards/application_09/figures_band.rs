use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::number_format::{Currency, NumberFormatOptions, NumberStyle};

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
    #[prop(into, optional)] has_dot: Signal<bool>,
    #[prop(into)] detail: ViewFn,
    children: Children,
) -> impl IntoView {
    let dot_class = move || dot_class_of(has_dot.get());
    view! {
        <div class="flex min-w-0 flex-col gap-1 rounded-lg px-3 py-2.5">
            <span class="text-muted-foreground flex items-center gap-1.5 text-xs font-medium">
                <span aria-hidden="true" class=dot_class></span>
                {label}
            </span>
            <span class="flex text-2xl leading-8 font-semibold">{children()}</span>
            <span class="text-muted-foreground flex text-xs">{detail.run()}</span>
        </div>
    }
}

/// The four figures of the week: runs today, what needs the person, the
/// hours saved and the spend.
#[component]
pub fn FiguresBand(
    #[prop(into)] runs_today: Signal<u32>,
    #[prop(into)] running_now: Signal<usize>,
    #[prop(into)] pending: Signal<Vec<RequestId>>,
    #[prop(into)] hours_saved: Signal<f64>,
    #[prop(into)] spend_usd: Signal<f64>,
) -> impl IntoView {
    let pending_count = Signal::derive(move || pending.with(Vec::len));
    let has_pending = Signal::derive(move || pending_count.get() > 0);
    let running_line = Signal::derive(move || running_line_of(running_now.get()));
    let oldest_line = Signal::derive(move || pending.with(|ids| oldest_line_of(ids)));
    let runs_value = Signal::derive(move || f64::from(runs_today.get()));
    let pending_value = Signal::derive(move || pending_count.get() as f64);
    let budget_line = format!("of {BUDGET_LABEL} budget");
    let running_detail = move || {
        view! { <WordRoll text=running_line labels=labels_of(&RUNNING_LABELS) /> }
    };
    let oldest_detail = move || {
        view! { <WordRoll text=oldest_line labels=labels_of(&OLDEST_LABELS) /> }
    };
    view! {
        <section
            aria-label="Figures"
            class="bg-card hairline-ring ring-border dark:bg-foreground/[0.03] grid grid-cols-2 gap-1 rounded-xl p-1.5 shadow-[0_1px_2px_rgb(0_0_0/0.04)] @3xl/page:grid-cols-4"
        >
            <Figure label=FIGURE_LABELS.runs detail=running_detail>
                <MotionNumber value=runs_value format=WHOLE />
            </Figure>
            <Figure label=FIGURE_LABELS.waiting has_dot=has_pending detail=oldest_detail>
                <MotionNumber value=pending_value format=WHOLE />
            </Figure>
            <Figure label=FIGURE_LABELS.hours detail=|| "Since Monday">
                <MotionNumber value=hours_saved format=ONE_DECIMAL suffix=" h" />
            </Figure>
            <Figure label=FIGURE_LABELS.spend detail=move || budget_line.clone()>
                <MotionNumber value=spend_usd format=CENTS />
            </Figure>
        </section>
    }
}
