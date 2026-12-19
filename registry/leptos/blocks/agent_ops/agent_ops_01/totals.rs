use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::number_format::{Currency, NumberFormatOptions, NumberStyle};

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
fn TotalCell(
    #[prop(into)] label: ViewFn,
    #[prop(into, optional)] class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let classes = move || {
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&[TOTAL_VALUE, &caller_classes])
    };

    view! {
        <div class="flex min-w-0 flex-col gap-1 px-3 py-2.5 @2xl:px-4">
            <dt class="text-muted-foreground text-xs">{label.run()}</dt>
            <dd class=classes>{children()}</dd>
        </div>
    }
}

#[component]
fn PeriodLabel(subject: &'static str, #[prop(into)] period: Signal<PeriodId>) -> impl IntoView {
    let text = Signal::derive(move || label_of(subject, period.get()));

    view! { <WordRoll text=text labels=labels_of(subject) /> }
}

/// Waiting on you is what waits now, whatever the period.
#[component]
pub fn TotalsBand(
    #[prop(into)] totals: Signal<Totals>,
    #[prop(into)] period: Signal<PeriodId>,
) -> impl IntoView {
    let runs = Signal::derive(move || f64::from(totals.get().runs));
    let waiting_count = Signal::derive(move || totals.get().waiting);
    let waiting = Signal::derive(move || waiting_count.get() as f64);
    let failed = Signal::derive(move || f64::from(totals.get().failed));
    let spend = Signal::derive(move || totals.get().spend_usd);
    let waiting_tone = Signal::derive(move || waiting_tone_of(waiting_count.get()).to_string());

    view! {
        <dl class="bg-card hairline-ring ring-border dark:bg-foreground/[0.03] grid grid-cols-2 gap-y-1 rounded-xl p-2 shadow-[0_1px_2px_rgb(0_0_0/0.04)] @2xl:grid-cols-4">
            <TotalCell label=move || view! { <PeriodLabel subject="Runs" period=period /> }>
                <MotionNumber value=runs />
            </TotalCell>
            <TotalCell label=|| "Waiting on you" class=waiting_tone>
                <MotionNumber value=waiting />
            </TotalCell>
            <TotalCell label=move || view! { <PeriodLabel subject="Failed" period=period /> }>
                <MotionNumber value=failed />
            </TotalCell>
            <TotalCell label=move || view! { <PeriodLabel subject="Spend" period=period /> }>
                <MotionNumber value=spend format=USD />
            </TotalCell>
        </dl>
    }
}
