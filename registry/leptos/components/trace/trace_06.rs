use leptos::prelude::*;
use ndekoui_leptos::cn;

use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::chat_motion::Fold;
use crate::components::ui::switch::Switch;

use super::parts::looks::{BAR, CARD, FACT_NAME, ms_text_of};

struct Measure {
    name: &'static str,
    before: f64,
    after: f64,
    unit: &'static str,
}

const MEASURES: [Measure; 4] = [
    Measure {
        name: "Time",
        before: 18.4,
        after: 11.2,
        unit: "s",
    },
    Measure {
        name: "Tokens",
        before: 9.6,
        after: 7.1,
        unit: "k",
    },
    Measure {
        name: "Tool calls",
        before: 6.0,
        after: 4.0,
        unit: "",
    },
    Measure {
        name: "Stops missed",
        before: 1.0,
        after: 2.0,
        unit: "",
    },
];

struct Step {
    name: &'static str,
    before: Option<u32>,
    after: Option<u32>,
    note: &'static str,
}

const STEPS: [Step; 7] = [
    Step {
        name: "Read the request",
        before: Some(2100),
        after: Some(2050),
        note: "The same words came back both times.",
    },
    Step {
        name: "List the orders",
        before: Some(640),
        after: Some(660),
        note: "The same 41 orders.",
    },
    Step {
        name: "Measure the roads, all at once",
        before: Some(3000),
        after: None,
        note: "It failed in the first run. The second run knows the limit.",
    },
    Step {
        name: "Measure the roads in two halves",
        before: Some(2600),
        after: Some(2400),
        note: "The same 820 distances.",
    },
    Step {
        name: "Order the stops",
        before: Some(5700),
        after: Some(3100),
        note: "The second run skipped the opening hours of two customers.",
    },
    Step {
        name: "Check the opening hours",
        before: None,
        after: Some(900),
        note: "New in the second run, it found two stops that would be missed.",
    },
    Step {
        name: "Write the summary",
        before: Some(3200),
        after: Some(2100),
        note: "Shorter, and it names the two missed stops.",
    },
];

const LONGEST_MS: f64 = 5700.0;

const SMALL_CHANGE: f64 = 0.1;

const ROW: &str = "hover:bg-foreground/[0.03] focus-visible:inset-ring-ring/40 grid w-full cursor-pointer grid-cols-[1fr_auto] items-center gap-x-4 gap-y-2 px-4 py-3 text-left outline-none transition-colors duration-150 focus-visible:inset-ring-2 sm:grid-cols-[13rem_1fr_5rem]";

const TRACK_FILL: &str = "block h-1.5 origin-left rounded-full";

#[derive(Clone, Copy, Debug, PartialEq)]
enum Change {
    Same,
    Faster,
    Slower,
    Gone,
    New,
}

fn change_of(step: &Step) -> Change {
    let (Some(before), Some(after)) = (step.before, step.after) else {
        if step.after.is_some() {
            return Change::New;
        }
        return Change::Gone;
    };
    let ratio = f64::from(after) / f64::from(before) - 1.0;
    if ratio.abs() < SMALL_CHANGE {
        return Change::Same;
    }
    if ratio < 0.0 {
        return Change::Faster;
    }
    Change::Slower
}

fn change_variant_of(change: Change) -> BadgeVariant {
    match change {
        Change::Same => BadgeVariant::Outline,
        Change::Faster => BadgeVariant::Success,
        Change::Slower => BadgeVariant::Warning,
        Change::Gone => BadgeVariant::Secondary,
        Change::New => BadgeVariant::Info,
    }
}

fn change_text_of(step: &Step) -> String {
    let (Some(before), Some(after)) = (step.before, step.after) else {
        if step.after.is_some() {
            return "New".to_string();
        }
        return "Gone".to_string();
    };
    let percent = (f64::from(after) / f64::from(before) - 1.0) * 100.0;
    signed_text_of(percent)
}

fn signed_text_of(percent: f64) -> String {
    let rounded = percent.round();
    if rounded > 0.0 {
        return format!("+{rounded}%");
    }
    format!("{rounded}%")
}

fn bar_style_of(time: Option<u32>) -> String {
    let share = f64::from(time.unwrap_or_default()) / LONGEST_MS;
    let width = share * 100.0;
    format!("width:{width:.1}%")
}

fn time_text_of(time: Option<u32>) -> String {
    match time {
        Some(time) => ms_text_of(time),
        None => "Absent".to_string(),
    }
}

fn measure_text_of(value: f64, unit: &str) -> String {
    let is_whole = value.fract() == 0.0;
    let mut number = format!("{value:.1}");
    if is_whole {
        number = format!("{value:.0}");
    }
    if unit.is_empty() {
        return number;
    }
    format!("{number} {unit}")
}

fn measure_change_of(measure: &Measure) -> String {
    let percent = (measure.after / measure.before - 1.0) * 100.0;
    signed_text_of(percent)
}

fn measure_class_of(measure: &Measure) -> &'static str {
    if measure.after <= measure.before {
        return "text-success-foreground text-xs font-medium tabular-nums";
    }
    "text-destructive-ink text-xs font-medium tabular-nums"
}

fn shown_steps(only_changes: bool) -> Vec<usize> {
    let indexes = 0..STEPS.len();
    indexes
        .filter(|index| !only_changes || change_of(&STEPS[*index]) != Change::Same)
        .collect()
}

fn toggled(open: Option<usize>, index: usize) -> Option<usize> {
    Some(index).filter(|index| open != Some(*index))
}

fn legend_dot_of(is_after: bool) -> &'static str {
    if is_after {
        return "bg-primary size-2 rounded-full";
    }
    "bg-foreground/25 size-2 rounded-full"
}

#[component]
pub fn Trace06() -> impl IntoView {
    let only_changes = RwSignal::new(true);
    let open = RwSignal::new(Some(4_usize));
    let toggle = move |index: usize| {
        let current = *open.read_untracked();
        open.set(toggled(current, index));
    };
    view! {
        <section aria-label="Two runs compared" class=cn(&[CARD, "max-w-3xl"])>
            <header class=BAR>
                <h3 class="text-sm font-medium">"Run 18 and run 19"</h3>
                <ul aria-hidden="true" class="text-muted-foreground flex gap-3 text-xs">
                    <li class="flex items-center gap-1.5">
                        <span class=legend_dot_of(false)></span>
                        "Run 18"
                    </li>
                    <li class="flex items-center gap-1.5">
                        <span class=legend_dot_of(true)></span>
                        "Run 19"
                    </li>
                </ul>
                <label class="ml-auto flex cursor-pointer items-center gap-2 text-xs">
                    "Changes only"
                    <Switch
                        checked=Signal::derive(move || *only_changes.read())
                        on_checked_change=move |next: bool| only_changes.set(next)
                    />
                </label>
            </header>
            <dl
                class="hairline-b border-border grid grid-cols-2 gap-x-4 gap-y-4 p-4 sm:grid-cols-4"
            >
                <For each=move || 0..MEASURES.len() key=|index| *index let:index>
                    <div class="flex flex-col">
                        <dt class=FACT_NAME>{MEASURES[index].name}</dt>
                        <dd class="flex items-baseline gap-2">
                            <span class="text-lg font-semibold tabular-nums">
                                {measure_text_of(MEASURES[index].after, MEASURES[index].unit)}
                            </span>
                            <span class=measure_class_of(&MEASURES[index])>
                                {measure_change_of(&MEASURES[index])}
                            </span>
                        </dd>
                        <dd class="text-muted-foreground text-xs tabular-nums">
                            {format!("was {}", measure_text_of(MEASURES[index].before, MEASURES[index].unit))}
                        </dd>
                    </div>
                </For>
            </dl>
            <ol aria-label="Steps" class="flex flex-col">
                <For each=move || shown_steps(*only_changes.read()) key=|index| *index let:index>
                    <li
                        class="hairline-b border-border transition-opacity duration-200 last:border-b-0 starting:opacity-0"
                    >
                        <button
                            type="button"
                            aria-expanded=move || (*open.read() == Some(index)).to_string()
                            class=ROW
                            on:click=move |_| toggle(index)
                        >
                            <span class="text-[13px] font-medium text-pretty">
                                {STEPS[index].name}
                            </span>
                            <span
                                class="col-span-2 flex flex-col gap-1 max-sm:order-3 sm:col-span-1"
                            >
                                <span class="flex items-center gap-2">
                                    <span class="flex-1">
                                        <span
                                            class=cn(&[TRACK_FILL, "bg-foreground/25"])
                                            style=bar_style_of(STEPS[index].before)
                                        ></span>
                                    </span>
                                    <span
                                        class="text-muted-foreground w-14 text-right text-xs tabular-nums"
                                    >
                                        {time_text_of(STEPS[index].before)}
                                    </span>
                                </span>
                                <span class="flex items-center gap-2">
                                    <span class="flex-1">
                                        <span
                                            class=cn(&[TRACK_FILL, "bg-primary"])
                                            style=bar_style_of(STEPS[index].after)
                                        ></span>
                                    </span>
                                    <span class="w-14 text-right text-xs tabular-nums">
                                        {time_text_of(STEPS[index].after)}
                                    </span>
                                </span>
                            </span>
                            <span class="flex justify-end">
                                <Badge variant=change_variant_of(change_of(&STEPS[index]))>
                                    {change_text_of(&STEPS[index])}
                                </Badge>
                            </span>
                        </button>
                        <Fold open=Signal::derive(move || *open.read() == Some(index))>
                            <p class="text-muted-foreground px-4 pb-3 text-[13px] text-pretty">
                                {STEPS[index].note}
                            </p>
                        </Fold>
                    </li>
                </For>
            </ol>
            <p class="text-muted-foreground hairline-t border-border px-4 py-2.5 text-xs">
                "Illustrative figures"
            </p>
        </section>
    }
}
