use dioxus::prelude::*;
use ndekoui_dioxus::{cn, use_id};

use crate::components::avatar::Avatar;

use self::parts::people::{Member, member_by_id};
use self::parts::segments::{Segment, Segments};
use self::parts::sliding_count::SlidingCount;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Load {
    member_id: &'static str,
    capacity_hours: usize,
    this_week_hours: usize,
    next_week_hours: usize,
}

const WEEK_SEGMENTS: [Segment; 2] = [("this", "This week"), ("next", "Next week")];

const LOADS: [Load; 5] = [
    Load {
        member_id: "amara",
        capacity_hours: 40,
        this_week_hours: 34,
        next_week_hours: 30,
    },
    Load {
        member_id: "leo",
        capacity_hours: 40,
        this_week_hours: 38,
        next_week_hours: 42,
    },
    Load {
        member_id: "sana",
        capacity_hours: 40,
        this_week_hours: 44,
        next_week_hours: 36,
    },
    Load {
        member_id: "tomas",
        capacity_hours: 32,
        this_week_hours: 22,
        next_week_hours: 28,
    },
    Load {
        member_id: "mei",
        capacity_hours: 20,
        this_week_hours: 12,
        next_week_hours: 18,
    },
];

const FILL: &str = "block h-full origin-left rounded-full transition-[transform,background-color] duration-300 ease-(--ease-out-strong)";

fn hours_of(hours: usize) -> String {
    format!("{hours}h")
}

fn planned_of(load: Load, week: &str) -> usize {
    if week == "next" {
        return load.next_week_hours;
    }
    load.this_week_hours
}

fn share_of(planned: usize, capacity: usize) -> f64 {
    let share = planned as f64 / capacity as f64;
    share.min(1.0)
}

fn is_over_of(planned: usize, capacity: usize) -> bool {
    planned > capacity
}

fn fill_tone_of(is_over: bool) -> &'static str {
    if is_over {
        return "bg-warning";
    }
    "bg-primary"
}

fn count_tone_of(is_over: bool) -> &'static str {
    if is_over {
        return "text-warning-foreground";
    }
    ""
}

fn load_label_of(member: Member, planned: usize, capacity: usize) -> String {
    let is_over = is_over_of(planned, capacity);
    if is_over {
        return format!(
            "{}: {planned} of {capacity} hours planned, over capacity",
            member.name
        );
    }
    format!("{}: {planned} of {capacity} hours planned", member.name)
}

fn total_planned_of(week: &str) -> usize {
    LOADS.iter().map(|load| planned_of(*load, week)).sum()
}

fn total_capacity() -> usize {
    LOADS.iter().map(|load| load.capacity_hours).sum()
}

/// One member's planned hours against their capacity.
#[component]
fn LoadRow(load: Load, week: &'static str) -> Element {
    let member = member_by_id(load.member_id);
    let capacity = load.capacity_hours;
    let planned = planned_of(load, week);
    let is_over = is_over_of(planned, capacity);
    let share = share_of(planned, capacity);
    let fill_style = format!("transform:scaleX({share})");
    let fill_class = cn(&[FILL, fill_tone_of(is_over)]);
    let count_class = cn(&[
        "font-medium transition-colors duration-300",
        count_tone_of(is_over),
    ]);
    let label = load_label_of(member, planned, capacity);
    rsx! {
        li { class: "grid grid-cols-[minmax(0,9rem)_minmax(0,1fr)_4.5rem] items-center gap-3 py-2",
            span { class: "flex min-w-0 items-center gap-2.5",
                Avatar { class: "size-7", seed: member.name }
                span { class: "min-w-0",
                    span { class: "block truncate text-[13px] leading-5 font-medium",
                        "{member.name}"
                    }
                    span { class: "text-muted-foreground block truncate text-xs", "{member.title}" }
                }
            }
            span {
                role: "img",
                aria_label: label,
                class: "bg-foreground/[0.06] block h-1.5 overflow-hidden rounded-full",
                span { style: fill_style, class: fill_class }
            }
            span {
                aria_hidden: "true",
                class: "flex justify-end text-[13px] tabular-nums",
                SlidingCount { value: planned, format: hours_of, class: count_class }
                span { class: "text-muted-foreground", "\u{a0}/ {capacity}h" }
            }
        }
    }
}

/// Planned hours against each member's capacity, this week or the next.
#[component]
pub fn Teams08() -> Element {
    let title_id = use_id();
    let mut week = use_signal(|| "this");
    let current = week();
    let total_planned = total_planned_of(current);
    rsx! {
        section {
            aria_labelledby: title_id.clone(),
            class: "bg-card hairline-ring ring-border w-full max-w-[34rem] rounded-xl p-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)]",
            header { class: "flex flex-wrap items-start justify-between gap-3",
                div {
                    h3 { id: title_id, class: "text-sm font-medium", "Workload" }
                    p { class: "text-muted-foreground text-xs",
                        "Planned hours against each capacity · Illustrative"
                    }
                }
                Segments {
                    value: current,
                    segments: &WEEK_SEGMENTS,
                    on_value_change: move |value: &'static str| week.set(value),
                    label: "Week",
                }
            }
            ul { aria_label: "Members", class: "mt-3",
                for load in LOADS {
                    LoadRow { key: "{load.member_id}", load, week: current }
                }
            }
            p { class: "text-muted-foreground mt-2 flex items-center justify-end gap-1 text-xs",
                "Team"
                SlidingCount {
                    value: total_planned,
                    format: hours_of,
                    class: "text-foreground font-medium",
                }
                "planned of {total_capacity()}h"
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
