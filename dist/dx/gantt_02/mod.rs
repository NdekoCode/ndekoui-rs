use dioxus::prelude::*;

use crate::components::gantt_02::parts::chart::GanttChart;
use crate::components::gantt_02::parts::plan::{
    Plan, Zoom, day_text, is_too_early, plan_named, pushed, replaced,
};
use crate::components::words::count_of;
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::switch::Switch;

const FRAME: &str = "bg-background hairline-ring ring-border flex w-full min-w-0 max-w-4xl flex-col gap-3 rounded-2xl p-3";

const FIRST_DAY: i64 = 20913;

const DAYS: i64 = 42;

const PLANS: [Plan; 7] = [
    Plan::new("script", "Finish the script", 0, 6).color("var(--series-3)"),
    Plan::new("places", "Find the places", 6, 5)
        .color("var(--series-3)")
        .after(&["script"]),
    Plan::new("cast", "Choose the cast", 6, 8)
        .color("var(--series-3)")
        .after(&["script"]),
    Plan::new("shoot", "Shoot, five days", 14, 5)
        .color("var(--series-1)")
        .after(&["places", "cast"]),
    Plan::new("cut", "First cut", 20, 8)
        .color("var(--series-2)")
        .after(&["shoot"]),
    Plan::new("music", "Record the music", 21, 5)
        .color("var(--series-5)")
        .after(&["shoot"]),
    Plan::new("mix", "Mix and colours", 28, 6)
        .color("var(--series-2)")
        .after(&["cut", "music"]),
];

fn early_count_of(plans: &[Plan]) -> usize {
    let early = plans.iter().filter(|plan| is_too_early(plans, **plan));
    early.count()
}

fn last_day_of(plans: &[Plan]) -> i64 {
    let ends = plans.iter().map(|plan| plan.end());
    let end = ends.max().unwrap_or(1);
    end - 1
}

fn applied(plans: &[Plan], changed: Plan, pushes: bool) -> Vec<Plan> {
    let next = replaced(plans, changed);
    if pushes {
        return pushed(&next);
    }
    next
}

fn shifted(plans: &[Plan], id: &str, by: i64, pushes: bool) -> Vec<Plan> {
    let Some(plan) = plan_named(plans, id) else {
        return plans.to_vec();
    };
    applied(plans, plan.moved(by, DAYS), pushes)
}

fn order_text_of(early: usize) -> String {
    match early {
        0 => "Every step waits for the ones before it.".to_string(),
        1 => "1 step starts before the one it needs is finished.".to_string(),
        _ => format!("{early} steps start before the ones they need are finished."),
    }
}

fn order_tone_of(early: usize) -> &'static str {
    if early > 0 {
        return "text-destructive-ink text-xs text-pretty";
    }
    "text-muted-foreground text-xs text-pretty"
}

fn selected_text_of(plans: &[Plan], id: &str) -> String {
    let Some(plan) = plan_named(plans, id) else {
        return String::new();
    };
    let length = count_of(plan.length as usize, "day", None);
    let start = day_text(FIRST_DAY, plan.start);
    format!("{}: {length} from {start}", plan.name)
}

#[component]
pub fn Gantt02() -> Element {
    let mut plans = use_signal(|| PLANS.to_vec());
    let mut pushes = use_signal(|| true);
    let mut selected = use_signal(|| "cast");
    let on_select = use_callback(move |id: &'static str| selected.set(id));
    let on_change = use_callback(move |changed: Plan| {
        let next = applied(&plans.peek(), changed, *pushes.peek());
        plans.set(next);
    });
    let mut shift = move |by: i64| {
        let next = shifted(&plans.peek(), *selected.peek(), by, *pushes.peek());
        plans.set(next);
    };
    let early = early_count_of(&plans.read());
    let last_day = day_text(FIRST_DAY, last_day_of(&plans.read()));
    let selected_text = selected_text_of(&plans.read(), selected());
    rsx! {
        section { aria_label: "Film schedule", class: FRAME,
            div { class: "flex flex-wrap items-center justify-between gap-3 px-1",
                div {
                    h3 { class: "text-sm font-medium", "Short film, The Salt Road" }
                    p { "aria-live": "polite", class: "text-muted-foreground text-xs tabular-nums", "Ready on {last_day}" }
                }
                label { class: "flex items-center gap-2 text-[13px]",
                    Switch {
                        checked: pushes(),
                        on_checked_change: move |next: bool| pushes.set(next),
                    }
                    "Push the steps that follow"
                }
            }
            GanttChart {
                label: "Steps of the film",
                plans: plans(),
                first: FIRST_DAY,
                days: DAYS,
                zoom: Zoom::Week,
                selected: selected(),
                on_select,
                on_change,
            }
            div { class: "flex flex-wrap items-center gap-2 px-1",
                p { class: "min-w-0 flex-1 basis-48 truncate text-[13px] tabular-nums", "{selected_text}" }
                Button {
                    variant: ButtonVariant::Outline,
                    size: ButtonSize::Sm,
                    onclick: move |_| shift(-1),
                    "One day earlier"
                }
                Button {
                    variant: ButtonVariant::Outline,
                    size: ButtonSize::Sm,
                    onclick: move |_| shift(1),
                    "One day later"
                }
            }
            div { "aria-live": "polite", class: "flex min-h-8 items-center justify-between gap-3 px-1",
                p { class: order_tone_of(early), "{order_text_of(early)}" }
                if early > 0 {
                    Button {
                        size: ButtonSize::Sm,
                        onclick: move |_| {
                            let next = pushed(&plans.peek());
                            plans.set(next);
                        },
                        "Put in order"
                    }
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
