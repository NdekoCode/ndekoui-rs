use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::number_format::NumberFormatOptions;

use crate::components::core::motion_number::MotionNumber;

use super::chart_card::ChartCard;
use super::data::{STAGES, SectionId, Stage};
use super::format::{COUNT_FORMAT, percent_of};
use super::period_data::PeriodData;

/// The narrowest a bar gets, so the last stage stays a bar and not a line.
const MIN_SHARE: f64 = 0.16;

const PRECISE_PERCENT: NumberFormatOptions = NumberFormatOptions {
    minimum_fraction_digits: Some(1),
    maximum_fraction_digits: Some(1),
    ..NumberFormatOptions::new()
};

/// The first three stages are the primary colour, fading as the funnel narrows. The last one
/// is a customer won.
const BAR_FILL: [&str; 4] = [
    "bg-primary/90",
    "bg-primary/72",
    "bg-primary/54",
    "bg-success/80",
];

const BAR: &str = "absolute inset-0 transition-[clip-path] duration-500 ease-(--ease-out-strong)";

const RATE: &str = "text-muted-foreground hidden w-9 justify-end text-xs @sm/card:inline-flex";

/// Counts fall faster than a person can read bars, so a bar is as wide as the square root of
/// its count.
fn width_share_of(count: f64, first: f64) -> f64 {
    if first == 0.0 {
        return MIN_SHARE;
    }
    let ratio = count / first;
    let share = ratio.sqrt();
    share.max(MIN_SHARE)
}

fn inset_of(share: f64) -> String {
    let side = (1.0 - share) / 2.0 * 100.0;
    format!("inset(0 {side:.2}% 0 {side:.2}% round 6px)")
}

fn move_on_of(count: f64, before: f64) -> f64 {
    if before == 0.0 {
        return 0.0;
    }
    let share = count / before;
    percent_of(share)
}

fn invisible_of(has_rate: bool) -> &'static str {
    if has_rate {
        return "";
    }
    "invisible"
}

fn before_of(funnel: &[f64], index: usize) -> f64 {
    let Some(previous) = index.checked_sub(1) else {
        return 0.0;
    };
    funnel[previous]
}

fn stage_row(
    data: Signal<&'static PeriodData>,
    index: usize,
    stage: &'static Stage,
) -> impl IntoView {
    let count = Signal::derive(move || data.get().funnel[index]);
    let clip = move || {
        let current = data.get();
        let first = current.funnel[0];
        let share = width_share_of(current.funnel[index], first);
        let inset = inset_of(share);
        format!("clip-path:{inset}")
    };
    let move_on = Signal::derive(move || {
        let current = data.get();
        let before = before_of(&current.funnel, index);
        move_on_of(current.funnel[index], before)
    });
    let has_rate = index > 0;
    let bar_class = cn(&[BAR, BAR_FILL[index]]);
    let rate_class = cn(&[RATE, invisible_of(has_rate)]);
    view! {
        <li class="grid grid-cols-[6.5rem_minmax(0,1fr)_auto] items-center gap-x-3">
            <span class="text-muted-foreground truncate text-xs">{stage.label}</span>
            <span aria-hidden="true" class="relative h-7">
                <span class=bar_class style=clip></span>
            </span>
            <span class="flex items-baseline justify-end gap-2">
                <MotionNumber
                    value=count
                    format=COUNT_FORMAT
                    class="w-14 justify-end text-[13px] font-medium"
                />
                <span class=rate_class>
                    <MotionNumber value=move_on format=COUNT_FORMAT suffix="%" />
                    <span class="sr-only">" of the stage before"</span>
                </span>
            </span>
        </li>
    }
}

/// How many leads reach each stage, and how many of them become customers.
#[component]
pub fn ConversionFunnel(#[prop(into)] data: Signal<&'static PeriodData>) -> impl IntoView {
    let overall = Signal::derive(move || {
        let current = data.get();
        let first = current.funnel[0];
        let last_index = current.funnel.len() - 1;
        let last = current.funnel[last_index];
        let ratio = last / first;
        ratio * 100.0
    });
    let rows = move || {
        let stages = STAGES.iter().enumerate();
        let views = stages.map(|(index, stage)| stage_row(data, index, stage));
        views.collect_view()
    };
    let description = move || {
        view! { <p class="text-muted-foreground text-xs">"From lead to customer"</p> }
    };
    view! {
        <ChartCard title="Conversion funnel" section=SectionId::Funnel description=description>
            <ol aria-label="Conversion funnel" class="flex flex-col gap-2">
                {rows}
            </ol>
            <p class="text-muted-foreground flex items-baseline gap-1 text-xs">
                <span>"Overall"</span>
                <MotionNumber
                    value=overall
                    format=PRECISE_PERCENT
                    suffix="%"
                    class="text-foreground font-medium"
                />
                <span>"of leads become customers"</span>
            </p>
        </ChartCard>
    }
}
