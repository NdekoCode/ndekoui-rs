use dioxus::prelude::*;
use ndekoui_dioxus::cn;

use super::model::{Day, Journal};

const DAY: &str = "focus-visible:ring-ring/25 flex min-w-0 flex-1 cursor-pointer flex-col items-center gap-1.5 rounded-lg px-1 py-2 text-xs outline-none transition-colors duration-150 focus-visible:ring-[3px] @3xl:max-w-20";

const ARC: &str = "stroke-primary fill-none transition-[stroke-dashoffset] duration-300 ease-(--ease-out-strong) motion-reduce:transition-none";

fn day_look_of(is_selected: bool) -> &'static str {
    if is_selected {
        return "bg-foreground/[0.07] font-medium";
    }
    "text-muted-foreground hover:bg-foreground/[0.03]"
}

fn arc_style_of(met: usize, total: usize) -> String {
    let left = 1.0 - met as f64 / total as f64;
    format!("stroke-dasharray:1;stroke-dashoffset:{left:.3}")
}

fn arc_look_of(met: usize) -> &'static str {
    if met == 0 {
        return "opacity-0";
    }
    ""
}

#[component]
fn StripDay(index: usize, day: Day, journal: Signal<Journal>) -> Element {
    let mut journal = journal;
    let is_selected = journal.read().selected == index;
    let met = journal.read().met_count(index);
    let total = journal.read().habits.len();
    let short = &day.name[..3];
    rsx! {
        button {
            r#type: "button",
            aria_pressed: "{is_selected}",
            aria_label: "{day.name} {day.date} March, {met} of {total} habits",
            onclick: move |_| journal.write().select(index),
            class: cn(&[DAY, day_look_of(is_selected)]),
            span { "{short}" }
            span { class: "relative flex size-9 items-center justify-center",
                svg { "viewBox": "0 0 36 36", "aria-hidden": "true", class: "absolute inset-0 size-full -rotate-90",
                    circle { cx: "18", cy: "18", r: "16", "stroke-width": "3", class: "stroke-foreground/10 fill-none" }
                    circle {
                        cx: "18",
                        cy: "18",
                        r: "16",
                        "pathLength": "1",
                        "stroke-width": "3",
                        "stroke-linecap": "round",
                        class: cn(&[ARC, arc_look_of(met)]),
                        style: arc_style_of(met, total),
                    }
                }
                span { class: "text-foreground text-[13px] tabular-nums", "{day.date}" }
            }
        }
    }
}

#[component]
pub fn WeekStrip(journal: Signal<Journal>) -> Element {
    let week = journal.read().week();
    rsx! {
        div { role: "group", aria_label: "Last 7 days", class: "flex shrink-0 justify-between gap-0.5 @3xl:justify-start @3xl:gap-2",
            for (index , day) in week {
                StripDay { key: "{index}", index, day, journal }
            }
        }
    }
}
