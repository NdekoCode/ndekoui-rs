use leptos::prelude::*;
use ndekoui_leptos::cn;

use super::model::{Journal, TrendBar, column_of, height_of};

const METRIC: &str = "focus-visible:ring-ring/25 h-8 shrink-0 cursor-pointer rounded-full px-3 text-[13px] font-medium whitespace-nowrap outline-none transition-colors duration-150 focus-visible:ring-[3px]";

const COLUMN: &str = "block h-full w-full max-w-9 origin-bottom rounded-t-md transition-[transform,background-color] duration-300 ease-(--ease-out-strong) motion-reduce:transition-none";

fn metric_look_of(is_shown: bool) -> &'static str {
    if is_shown {
        return "bg-foreground/[0.07]";
    }
    "text-muted-foreground hover:bg-foreground/5"
}

fn column_look_of(is_met: bool) -> &'static str {
    if is_met {
        return "bg-primary";
    }
    "bg-primary/35"
}

#[component]
fn MetricButton(
    label: &'static str,
    metric: Option<usize>,
    journal: RwSignal<Journal>,
) -> impl IntoView {
    let is_shown = Memo::new(move |_| journal.with(|journal| journal.metric == metric));
    view! {
        <button
            type="button"
            aria-pressed=move || is_shown.get().to_string()
            on:click=move |_| journal.update(|journal| journal.metric = metric)
            class=move || cn(&[METRIC, metric_look_of(is_shown.get())])
        >
            {label}
        </button>
    }
}

#[component]
fn Column(first: TrendBar, bars: Memo<Vec<TrendBar>>) -> impl IntoView {
    let index = first.day;
    let name = first.name;
    let bar = Memo::new(move |_| {
        let found = bars.with(|bars| bars.get(index).cloned());
        found.unwrap_or_else(|| first.clone())
    });
    let value = move || bar.with(|bar| bar.value.clone());
    let look = move || {
        let is_met = bar.with(|bar| bar.is_met);
        cn(&[COLUMN, column_look_of(is_met)])
    };
    view! {
        <li class="group relative flex h-full min-w-0 flex-1 flex-col items-center">
            <span
                aria-hidden="true"
                class="bg-popover text-popover-foreground hairline-ring ring-border pointer-events-none absolute -top-7 z-10 rounded-md px-2 py-1 text-xs whitespace-nowrap tabular-nums opacity-0 transition-opacity duration-150 group-hover:opacity-100"
            >
                {value}
            </span>
            <span class="sr-only">{name} ", " {value}</span>
            <span aria-hidden="true" class="flex min-h-0 w-full flex-1 justify-center">
                <span class=look style=move || column_of(bar.with(|bar| bar.share))></span>
            </span>
            <span aria-hidden="true" class="text-muted-foreground h-6 pt-1.5 text-xs">
                {&name[..1]}
            </span>
        </li>
    }
}

#[component]
pub fn Trends(journal: RwSignal<Journal>) -> impl IntoView {
    let bars = Memo::new(move |_| journal.with(Journal::bars));
    let average = move || journal.with(Journal::average_text);
    let change = move || journal.with(Journal::change_text);
    let columns = bars
        .get_untracked()
        .into_iter()
        .map(|bar| view! { <Column first=bar bars=bars /> })
        .collect_view();
    let habits = journal.with_untracked(|journal| journal.habits);
    let metrics = habits
        .into_iter()
        .enumerate()
        .map(|(index, habit)| {
            view! { <MetricButton label=habit.name metric=Some(index) journal=journal /> }
        })
        .collect_view();
    let goal = move || {
        let share = journal.with(Journal::target_share);
        let target = journal.with(Journal::metric_target);
        share.map(|share| {
            view! {
                <div
                    aria-hidden="true"
                    class="pointer-events-none absolute inset-x-0 top-0 bottom-6 z-10"
                >
                    <div
                        class="border-foreground/25 absolute inset-x-0 border-t border-dashed"
                        style=height_of(share)
                    >
                        <span class="bg-card text-muted-foreground absolute right-0 -top-2 pl-2 text-xs tabular-nums">
                            "Goal " {target}
                        </span>
                    </div>
                </div>
            }
        })
    };
    view! {
        <section
            aria-label="Trends"
            class="bg-card hairline-ring ring-border flex flex-col gap-5 rounded-xl p-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)]"
        >
            <div
                role="group"
                aria-label="What to show"
                class="-mx-1 flex flex-wrap gap-1 p-1"
            >
                <MetricButton label="Sleep" metric=None journal=journal />
                {metrics}
            </div>
            <div>
                <p class="text-2xl font-semibold tabular-nums">{average}</p>
                <p class="text-muted-foreground text-[13px]">
                    "A day on average, last 7 days. " {change} "."
                </p>
            </div>
            <div class="relative mt-4 h-56">
                {goal}
                <ol aria-label="Last 14 days" class="flex h-full gap-1 @3xl:gap-2">
                    {columns}
                </ol>
            </div>
        </section>
    }
}
