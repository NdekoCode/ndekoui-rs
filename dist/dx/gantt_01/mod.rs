use dioxus::prelude::*;

use crate::components::gantt_01::parts::chart::GanttChart;
use crate::components::gantt_01::parts::plan::{Plan, Zoom, day_text, plan_named, span_text};
use crate::components::words::count_of;
use crate::components::avatar::Avatar;
use crate::components::segments::{Segment, Segments};

const FRAME: &str = "bg-background hairline-ring ring-border flex w-full min-w-0 max-w-4xl flex-col gap-3 rounded-2xl p-3";

const FIRST_DAY: i64 = 20878;

const DAYS: i64 = 98;

const TODAY: i64 = 24;

const PLANS: [Plan; 7] = [
    Plan::new("strip", "Strip the old room", 0, 8)
        .by("Tomas Reyes")
        .color("var(--series-4)")
        .progress(100),
    Plan::new("wiring", "Wiring and pipes", 7, 14)
        .by("Hana Suzuki")
        .color("var(--series-1)")
        .progress(100),
    Plan::new("floor", "Oak floor", 21, 10)
        .by("Tomas Reyes")
        .color("var(--series-4)")
        .progress(40),
    Plan::new("counter", "Build the counter", 28, 18)
        .by("Ravi Menon")
        .color("var(--series-2)")
        .progress(15),
    Plan::new("permit", "Kitchen inspection", 45, 3)
        .by("Clara Voss")
        .color("var(--series-3)"),
    Plan::new("paint", "Paint and lights", 49, 13)
        .by("Hana Suzuki")
        .color("var(--series-1)"),
    Plan::new("trial", "Trial evenings", 70, 15)
        .by("Clara Voss")
        .color("var(--series-5)"),
];

fn zooms() -> Vec<Segment> {
    let zooms = Zoom::ALL.map(|zoom| Segment::new(zoom.label(), zoom.label()));
    zooms.to_vec()
}

fn when_text_of(plan: Plan) -> String {
    let until = plan.start - TODAY;
    let left = plan.end() - TODAY;
    if left <= 0 {
        return "Finished".to_string();
    }
    if until > 0 {
        return format!("Starts in {}", count_of(until as usize, "day", None));
    }
    format!("{} left", count_of(left as usize, "day", None))
}

#[component]
fn PlanLine(plan: Plan) -> Element {
    rsx! {
        div { "aria-live": "polite", class: "flex min-h-10 items-center gap-2.5 px-1",
            Avatar { seed: plan.who, class: "size-8 shrink-0" }
            div { class: "min-w-0 flex-1",
                p { class: "truncate text-[13px] font-medium", "{plan.name}" }
                p { class: "text-muted-foreground truncate text-xs tabular-nums",
                    "{plan.who}, {span_text(FIRST_DAY, plan)}"
                }
            }
            div { class: "shrink-0 text-end text-xs tabular-nums",
                p { "{plan.progress}% done" }
                p { class: "text-muted-foreground", "{when_text_of(plan)}" }
            }
        }
    }
}

#[component]
pub fn Gantt01() -> Element {
    let mut zoom = use_signal(Zoom::default);
    let mut selected = use_signal(|| "floor");
    let on_select = use_callback(move |id: &'static str| selected.set(id));
    let shown = plan_named(&PLANS, selected());
    rsx! {
        section { aria_label: "Works calendar", class: FRAME,
            div { class: "flex flex-wrap items-center justify-between gap-3 px-1",
                div {
                    h3 { class: "text-sm font-medium", "Corner café, the works" }
                    p { class: "text-muted-foreground text-xs tabular-nums", "Today is {day_text(FIRST_DAY, TODAY)}" }
                }
                Segments {
                    label: "Scale of the calendar",
                    value: zoom().label(),
                    segments: zooms(),
                    on_value_change: move |next: String| zoom.set(Zoom::from_label(&next)),
                }
            }
            GanttChart {
                label: "Works from March to June",
                plans: PLANS.to_vec(),
                first: FIRST_DAY,
                days: DAYS,
                zoom: zoom(),
                today: TODAY,
                selected: selected(),
                on_select,
            }
            if let Some(plan) = shown {
                PlanLine { plan }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
