use dioxus::prelude::*;
use ndekoui_dioxus::icons::{CheckIcon, TriangleAlertIcon, UndoIcon};

use crate::components::gantt_03::parts::chart::GanttChart;
use crate::components::gantt_03::parts::plan::{Plan, Zoom, plan_named, replaced, span_text};
use crate::components::words::count_of;
use crate::components::avatar::Avatar;
use crate::components::button::{Button, ButtonSize, ButtonVariant};

const FRAME: &str = "bg-background hairline-ring ring-border flex w-full min-w-0 max-w-4xl flex-col gap-3 rounded-2xl p-3";

const FIRST_DAY: i64 = 21067;

const DAYS: i64 = 28;

const TEAM: [(&str, &str); 3] = [
    ("Nils Weber", "var(--series-1)"),
    ("Pia Lund", "var(--series-2)"),
    ("Jules Okafor", "var(--series-4)"),
];

const PLANS: [Plan; 6] = [
    Plan::new("ground", "Level the ground", 0, 4)
        .by("Nils Weber")
        .color("var(--series-1)"),
    Plan::new("frame", "Raise the frame", 3, 6)
        .by("Nils Weber")
        .color("var(--series-1)"),
    Plan::new("glass", "Fit the glass", 9, 5)
        .by("Pia Lund")
        .color("var(--series-2)"),
    Plan::new("water", "Lay the water pipe", 7, 4)
        .by("Jules Okafor")
        .color("var(--series-4)"),
    Plan::new("beds", "Build six beds", 14, 6)
        .by("Pia Lund")
        .color("var(--series-2)"),
    Plan::new("soil", "Bring in the soil", 20, 4)
        .by("Jules Okafor")
        .color("var(--series-4)"),
];

fn shared_days_of(plans: &[Plan], who: &str) -> usize {
    let own: Vec<&Plan> = plans.iter().filter(|plan| plan.who == who).collect();
    let is_shared = |day: &i64| {
        let busy = own
            .iter()
            .filter(|plan| (plan.start..plan.end()).contains(day));
        busy.count() > 1
    };
    (0..DAYS).filter(is_shared).count()
}

fn load_text_of(shared: usize) -> String {
    match shared {
        0 => "No clash".to_string(),
        _ => format!("Booked twice on {}", count_of(shared, "day", None)),
    }
}

fn load_tone_of(shared: usize) -> &'static str {
    if shared > 0 {
        return "text-warning-foreground flex items-center gap-1 text-xs tabular-nums";
    }
    "text-muted-foreground flex items-center gap-1 text-xs tabular-nums"
}

fn news_of(plans: &[Plan], id: Option<&str>) -> String {
    let plan = id.and_then(|id| plan_named(plans, id));
    let Some(plan) = plan else {
        return "Drag a bar to move it, or its right edge to change its length.".to_string();
    };
    let span = span_text(FIRST_DAY, plan);
    let length = count_of(plan.length as usize, "day", None);
    format!("{}: {span}, {length}", plan.name)
}

#[component]
fn Mate(who: &'static str, color: &'static str, shared: usize) -> Element {
    rsx! {
        li { class: "bg-card hairline-ring ring-border flex min-w-0 items-center gap-2.5 rounded-xl p-2.5",
            Avatar { seed: who, class: "size-7 shrink-0" }
            div { class: "min-w-0",
                p { class: "flex items-center gap-1.5 text-[13px] font-medium",
                    span { class: "truncate", "{who}" }
                    span {
                        "aria-hidden": "true",
                        style: "background:{color}",
                        class: "size-2 shrink-0 rounded-full",
                    }
                }
                p { class: load_tone_of(shared),
                    if shared > 0 {
                        TriangleAlertIcon { class: "size-3 shrink-0" }
                    } else {
                        CheckIcon { class: "size-3 shrink-0" }
                    }
                    "{load_text_of(shared)}"
                }
            }
        }
    }
}

#[component]
pub fn Gantt03() -> Element {
    let mut plans = use_signal(|| PLANS.to_vec());
    let mut past = use_signal(Vec::<Vec<Plan>>::new);
    let mut touched = use_signal(|| None::<&'static str>);
    let on_grab = use_callback(move |_: ()| {
        let current = plans.peek().clone();
        let is_new = past.peek().last() != Some(&current);
        if is_new {
            past.write().push(current);
        }
    });
    let on_change = use_callback(move |changed: Plan| {
        let next = replaced(&plans.peek(), changed);
        plans.set(next);
        touched.set(Some(changed.id));
    });
    let on_select = use_callback(move |id: &'static str| touched.set(Some(id)));
    let undo = move |_: MouseEvent| {
        let current = plans.peek().clone();
        let mut before = past.write().pop();
        if before.as_ref() == Some(&current) {
            before = past.write().pop();
        }
        if let Some(before) = before {
            plans.set(before);
        }
    };
    let can_undo = past.read().iter().any(|saved| *saved != *plans.read());
    let news = news_of(&plans.read(), touched());
    rsx! {
        section { aria_label: "Greenhouse plan", class: FRAME,
            div { class: "flex items-center justify-between gap-3 px-1",
                div { class: "min-w-0",
                    h3 { class: "text-sm font-medium", "Greenhouse, four weeks" }
                    p { "aria-live": "polite", class: "text-muted-foreground text-xs text-pretty tabular-nums", "{news}" }
                }
                Button {
                    variant: ButtonVariant::Outline,
                    size: ButtonSize::Sm,
                    disabled: !can_undo,
                    focusable_when_disabled: true,
                    onclick: undo,
                    UndoIcon {}
                    "Undo"
                }
            }
            GanttChart {
                label: "Greenhouse jobs",
                plans: plans(),
                first: FIRST_DAY,
                days: DAYS,
                zoom: Zoom::Day,
                selected: touched(),
                on_select,
                on_grab,
                on_change,
            }
            ul { aria_label: "Team", class: "grid gap-2 sm:grid-cols-3",
                for (who , color) in TEAM {
                    Mate { key: "{who}", who, color, shared: shared_days_of(&plans.read(), who) }
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
