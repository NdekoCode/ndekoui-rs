use leptos::prelude::*;
use ndekoui_leptos::progress::number_text;
use ndekoui_leptos::{cn, use_prefers_reduced_motion};

use crate::components::core::motion_number::MotionNumber;

use super::data::{SPEND, TASKS_DONE, WEEK_DAYS};

const STAGGER_MS: usize = 60;

const CARD: &str = "bg-card hairline-ring ring-border dark:bg-foreground/[0.03] flex flex-col gap-4 rounded-xl p-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)] @2xl:p-5";

fn eased_of(should_reduce_motion: bool) -> &'static str {
    if should_reduce_motion {
        return "transition-none";
    }
    "transition-transform duration-700 ease-(--ease-out-strong)"
}

fn tallest_of(values: &[f64]) -> f64 {
    let all = values.iter().copied();
    all.fold(f64::from(1), f64::max)
}

fn rolled_share_of(value: f64, tallest: f64, is_rolled: bool) -> f64 {
    if is_rolled {
        return value / tallest;
    }
    f64::from(0)
}

fn bar_style_of(value: f64, tallest: f64, is_rolled: bool, index: usize) -> String {
    let share = rolled_share_of(value, tallest, is_rolled);
    let scale = number_text(share);
    let delay = index * STAGGER_MS;
    format!("transform:scaleY({scale});transition-delay:{delay}ms")
}

fn bar_tone_of(is_today: bool) -> &'static str {
    if is_today {
        return "bg-primary";
    }
    "bg-primary/35"
}

fn shown_of(is_rolled: bool, value: f64) -> f64 {
    if is_rolled {
        return value;
    }
    f64::from(0)
}

fn meter_style_of(share: f64, is_rolled: bool) -> String {
    let shown = shown_of(is_rolled, share);
    let open = f64::from(1) - shown;
    let remaining = open * f64::from(100);
    let length = number_text(remaining);
    format!("transform:translateX(-{length}%)")
}

/// The week as five bars, today's in full colour, with a table of the same
/// values for assistive technology. The bars rise from the floor the first
/// time the page is seen.
#[component]
fn MiniBars(
    values: &'static [f64],
    is_rolled: Signal<bool>,
    caption: &'static str,
    unit: &'static str,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let tallest = tallest_of(values);
    let last_index = values.len().saturating_sub(1);
    let bar = move |(index, value): (usize, &f64)| {
        let value = *value;
        let is_today = index == last_index;
        let style = move || bar_style_of(value, tallest, is_rolled.get(), index);
        let class = move || {
            let eased = eased_of(should_reduce_motion.get());
            let tone = bar_tone_of(is_today);
            cn(&["absolute inset-0 origin-bottom", eased, tone])
        };
        view! {
            <span class="bg-foreground/[0.04] relative flex-1 overflow-hidden rounded-[3px]">
                <span style=style class=class></span>
            </span>
        }
    };
    let day = |day: &&'static str| {
        let day = *day;
        view! { <span class="text-muted-foreground flex-1 text-center text-[11px]">{day}</span> }
    };
    let row = move |(index, value): (usize, &f64)| {
        let day = WEEK_DAYS[index];
        let number = number_text(*value);
        let cell = format!("{number} {unit}");
        view! {
            <tr>
                <th scope="row">{day}</th>
                <td>{cell}</td>
            </tr>
        }
    };

    view! {
        <div class="relative flex flex-col gap-1.5">
            <div aria-hidden="true" class="flex h-16 items-stretch gap-1.5">
                {values.iter().enumerate().map(bar).collect_view()}
            </div>
            <div aria-hidden="true" class="flex gap-1.5">
                {WEEK_DAYS.iter().map(day).collect_view()}
            </div>
            <div class="sr-only">
                <table>
                    <caption>{caption}</caption>
                    <tbody>{values.iter().enumerate().map(row).collect_view()}</tbody>
                </table>
            </div>
        </div>
    }
}

/// The month's spend against the budget, as a figure, a meter and the week
/// by day.
#[component]
pub fn SpendCard(is_rolled: Signal<bool>) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let share = SPEND.used_usd / SPEND.budget_usd;
    let meter_style = move || meter_style_of(share, is_rolled.get());
    let meter_class = move || {
        let eased = eased_of(should_reduce_motion.get());
        cn(&["bg-primary block h-full rounded-full", eased])
    };
    let used = Signal::derive(move || shown_of(is_rolled.get(), SPEND.used_usd));
    let budget = number_text(SPEND.budget_usd);
    let budget_line = format!("of ${budget} budget");
    let used_text = number_text(SPEND.used_usd);

    view! {
        <section aria-label="Spend against budget" class=CARD>
            <header class="flex flex-col gap-1">
                <h3 class="text-muted-foreground text-[13px] font-medium">"Spend this month"</h3>
                <p class="flex items-baseline gap-2">
                    <MotionNumber value=used prefix="$" class="text-2xl font-semibold" />
                    <span class="text-muted-foreground text-[13px] tabular-nums">
                        {budget_line}
                    </span>
                </p>
            </header>
            <div
                role="meter"
                aria-label="Budget used"
                aria-valuemin="0"
                aria-valuemax=budget
                aria-valuenow=used_text
                class="bg-foreground/[0.06] h-1.5 overflow-hidden rounded-full"
            >
                <span style=meter_style class=meter_class></span>
            </div>
            <MiniBars
                values=SPEND.by_day
                is_rolled=is_rolled
                caption="Dollars spent by day this week, illustrative"
                unit="dollars"
            />
        </section>
    }
}

/// The tasks done this week, as a figure and the week by day.
#[component]
pub fn TasksCard(is_rolled: Signal<bool>) -> impl IntoView {
    let total = Signal::derive(move || shown_of(is_rolled.get(), TASKS_DONE.total));

    view! {
        <section aria-label="Tasks done this week" class=CARD>
            <header class="flex flex-col gap-1">
                <h3 class="text-muted-foreground text-[13px] font-medium">"Tasks done this week"</h3>
                <p class="flex">
                    <MotionNumber value=total class="text-2xl font-semibold" />
                </p>
            </header>
            <MiniBars
                values=TASKS_DONE.by_day
                is_rolled=is_rolled
                caption="Tasks done by day this week, illustrative"
                unit="tasks"
            />
        </section>
    }
}
