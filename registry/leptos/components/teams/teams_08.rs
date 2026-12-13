use leptos::prelude::*;
use ndekoui_leptos::{cn, use_id};

use crate::components::ui::avatar::Avatar;

use super::parts::people::{Member, member_by_id};
use super::parts::segments::{Segment, Segments};
use super::parts::sliding_count::SlidingCount;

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
fn LoadRow(load: Load, #[prop(into)] week: Signal<&'static str>) -> impl IntoView {
    let member = member_by_id(load.member_id);
    let capacity = load.capacity_hours;
    let planned = Signal::derive(move || planned_of(load, week.get()));
    let is_over = Signal::derive(move || is_over_of(planned.get(), capacity));
    let fill_style = move || {
        let share = share_of(planned.get(), capacity);
        format!("transform:scaleX({share})")
    };
    let fill_class = move || cn(&[FILL, fill_tone_of(is_over.get())]);
    let count_class = Signal::derive(move || {
        let tone = count_tone_of(is_over.get());
        cn(&["font-medium transition-colors duration-300", tone])
    });
    let label = move || load_label_of(member, planned.get(), capacity);
    view! {
        <li class="grid grid-cols-[minmax(0,9rem)_minmax(0,1fr)_4.5rem] items-center gap-3 py-2">
            <span class="flex min-w-0 items-center gap-2.5">
                <Avatar class="size-7" seed=member.name />
                <span class="min-w-0">
                    <span class="block truncate text-[13px] leading-5 font-medium">
                        {member.name}
                    </span>
                    <span class="text-muted-foreground block truncate text-xs">{member.title}</span>
                </span>
            </span>
            <span
                role="img"
                aria-label=label
                class="bg-foreground/[0.06] block h-1.5 overflow-hidden rounded-full"
            >
                <span style=fill_style class=fill_class></span>
            </span>
            <span aria-hidden="true" class="flex justify-end text-[13px] tabular-nums">
                <SlidingCount value=planned format=hours_of class=count_class />
                <span class="text-muted-foreground">"\u{a0}/ "{capacity}"h"</span>
            </span>
        </li>
    }
}

/// Planned hours against each member's capacity, this week or the next.
#[component]
pub fn Teams08() -> impl IntoView {
    let title_id = use_id();
    let week = RwSignal::new("this");
    let total_planned = Signal::derive(move || total_planned_of(week.get()));
    let rows = LOADS
        .iter()
        .map(|load| view! { <LoadRow load=*load week=week /> })
        .collect_view();
    let labelled_by = title_id.clone();
    view! {
        <section
            aria-labelledby=labelled_by
            class="bg-card hairline-ring ring-border w-full max-w-[34rem] rounded-xl p-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)]"
        >
            <header class="flex flex-wrap items-start justify-between gap-3">
                <div>
                    <h3 id=title_id class="text-sm font-medium">
                        "Workload"
                    </h3>
                    <p class="text-muted-foreground text-xs">
                        "Planned hours against each capacity · Illustrative"
                    </p>
                </div>
                <Segments
                    value=week
                    segments=&WEEK_SEGMENTS
                    on_value_change=move |value: &'static str| week.set(value)
                    label="Week"
                />
            </header>
            <ul aria-label="Members" class="mt-3">
                {rows}
            </ul>
            <p class="text-muted-foreground mt-2 flex items-center justify-end gap-1 text-xs">
                "Team"
                <SlidingCount value=total_planned format=hours_of class="text-foreground font-medium" />
                "planned of "
                {total_capacity()}
                "h"
            </p>
        </section>
    }
}
