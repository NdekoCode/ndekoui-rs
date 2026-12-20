use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::progress::number_text;

use crate::components::core::motion_number::MotionNumber;

use super::chart_card::ChartCard;
use super::data::{GOALS, Goal};
use super::format::{COUNT_FORMAT, format_count};
use super::period_data::{GoalResult, PeriodData};

const TICK_COUNT: usize = 28;

/// Each tick follows the one before by this long, so a meter fills like a wave and no two
/// meters move at once alone.
const TICK_WAVE_MS: usize = 14;

const TICK: &str = "min-w-0 flex-1 rounded-[2px] transition-colors duration-300";

fn filled_of(share: f64) -> usize {
    let capped = share.min(1.0);
    let ticks = capped * TICK_COUNT as f64;
    ticks.round() as usize
}

fn tick_tone_of(is_filled: bool, is_reached: bool) -> &'static str {
    if !is_filled {
        return "bg-foreground/[0.08]";
    }
    if is_reached {
        return "bg-success";
    }
    "bg-primary"
}

fn spoken_of(goal: &Goal, result: GoalResult) -> String {
    let actual = format_count(result.actual);
    let target = format_count(result.target);
    format!("{}: {actual} of {target} {}", goal.label, goal.noun)
}

fn tick_view(result: Signal<GoalResult>, tick: usize) -> impl IntoView {
    let class = move || {
        let current = result.get();
        let filled = filled_of(current.share);
        let is_filled = tick < filled;
        let is_reached = current.share >= 1.0;
        let tone = tick_tone_of(is_filled, is_reached);
        cn(&[TICK, tone])
    };
    let delay = tick * TICK_WAVE_MS;
    let style = format!("transition-delay:{delay}ms");
    view! { <span aria-hidden="true" class=class style=style></span> }
}

/// A row of ticks that fill up to the share of the target the period reached.
#[component]
fn TickMeter(goal: &'static Goal, result: Signal<GoalResult>) -> impl IntoView {
    let spoken = move || spoken_of(goal, result.get());
    let target = move || {
        let current = result.get();
        number_text(current.target)
    };
    let actual = move || {
        let current = result.get();
        number_text(current.actual)
    };
    let ticks = move || {
        let range = 0..TICK_COUNT;
        let views = range.map(|tick| tick_view(result, tick));
        views.collect_view()
    };
    view! {
        <div
            role="meter"
            aria-label=spoken
            aria-valuemin="0"
            aria-valuemax=target
            aria-valuenow=actual
            class="flex h-4 gap-0.5"
        >
            {ticks}
        </div>
    }
}

fn goal_row(data: Signal<&'static PeriodData>, index: usize, goal: &'static Goal) -> impl IntoView {
    let result = Signal::derive(move || data.get().goals[index]);
    let percent = Signal::derive(move || {
        let current = result.get();
        let percent = current.share * 100.0;
        percent.round()
    });
    let actual = Signal::derive(move || result.get().actual);
    let target = Signal::derive(move || result.get().target);
    view! {
        <li class="flex flex-col gap-1.5">
            <p class="flex items-baseline gap-2">
                <span class="min-w-0 flex-1 truncate text-[13px] font-medium">{goal.label}</span>
                <MotionNumber
                    value=percent
                    format=COUNT_FORMAT
                    suffix="%"
                    class="text-[13px] font-semibold"
                />
            </p>
            <TickMeter goal=goal result=result />
            <p class="text-muted-foreground flex items-baseline gap-1 text-xs">
                <MotionNumber value=actual format=COUNT_FORMAT />
                <span>"of"</span>
                <MotionNumber value=target format=COUNT_FORMAT />
                <span>{goal.noun}</span>
            </p>
        </li>
    }
}

/// How far the period went toward each of its three targets.
#[component]
pub fn GoalMeters(#[prop(into)] data: Signal<&'static PeriodData>) -> impl IntoView {
    let rows = move || {
        let goals = GOALS.iter().enumerate();
        let views = goals.map(|(index, goal)| goal_row(data, index, goal));
        views.collect_view()
    };
    let description = move || {
        view! { <p class="text-muted-foreground text-xs">"Against the target for the period"</p> }
    };
    view! {
        <ChartCard title="Goals" description=description>
            <ul class="flex flex-col gap-4">{rows}</ul>
        </ChartCard>
    }
}
