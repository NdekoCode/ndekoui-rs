use dioxus::prelude::*;
use ndekoui_dioxus::cn;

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
fn MetricButton(label: &'static str, metric: Option<usize>, journal: Signal<Journal>) -> Element {
    let mut journal = journal;
    let is_shown = journal.read().metric == metric;
    rsx! {
        button {
            r#type: "button",
            aria_pressed: "{is_shown}",
            onclick: move |_| journal.write().metric = metric,
            class: cn(&[METRIC, metric_look_of(is_shown)]),
            "{label}"
        }
    }
}

#[component]
fn Column(bar: TrendBar) -> Element {
    let initial = &bar.name[..1];
    rsx! {
        li { class: "group relative flex h-full min-w-0 flex-1 flex-col items-center",
            span { "aria-hidden": "true", class: "bg-popover text-popover-foreground hairline-ring ring-border pointer-events-none absolute -top-7 z-10 rounded-md px-2 py-1 text-xs whitespace-nowrap tabular-nums opacity-0 transition-opacity duration-150 group-hover:opacity-100",
                "{bar.value}"
            }
            span { class: "sr-only", "{bar.name}, {bar.value}" }
            span { "aria-hidden": "true", class: "flex min-h-0 w-full flex-1 justify-center",
                span { class: cn(&[COLUMN, column_look_of(bar.is_met)]), style: column_of(bar.share) }
            }
            span { "aria-hidden": "true", class: "text-muted-foreground h-6 pt-1.5 text-xs", "{initial}" }
        }
    }
}

#[component]
pub fn Trends(journal: Signal<Journal>) -> Element {
    let bars = journal.read().bars();
    let habits = journal.read().habits;
    let average = journal.read().average_text();
    let change = journal.read().change_text();
    let target_share = journal.read().target_share();
    let target = journal.read().metric_target().unwrap_or_default();
    rsx! {
        section { "aria-label": "Trends", class: "bg-card hairline-ring ring-border flex flex-col gap-5 rounded-xl p-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)]",
            div { role: "group", aria_label: "What to show", class: "-mx-1 flex flex-wrap gap-1 p-1",
                MetricButton { label: "Sleep", metric: None, journal }
                for (index , habit) in habits.into_iter().enumerate() {
                    MetricButton { key: "{index}", label: habit.name, metric: Some(index), journal }
                }
            }
            div {
                p { class: "text-2xl font-semibold tabular-nums", "{average}" }
                p { class: "text-muted-foreground text-[13px]", "A day on average, last 7 days. {change}." }
            }
            div { class: "relative mt-4 h-56",
                if let Some(share) = target_share {
                    div { "aria-hidden": "true", class: "pointer-events-none absolute inset-x-0 top-0 bottom-6 z-10",
                        div { class: "border-foreground/25 absolute inset-x-0 border-t border-dashed", style: height_of(share),
                            span { class: "bg-card text-muted-foreground absolute right-0 -top-2 pl-2 text-xs tabular-nums", "Goal {target}" }
                        }
                    }
                }
                ol { "aria-label": "Last 14 days", class: "flex h-full gap-1 @3xl:gap-2",
                    for bar in bars {
                        Column { key: "{bar.day}", bar }
                    }
                }
            }
        }
    }
}
