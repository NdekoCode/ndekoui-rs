use dioxus::prelude::*;
use ndekoui_dioxus::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_presence, use_presence_list, use_row_presence,
};
use ndekoui_dioxus::{cn, use_prefers_reduced_motion};

use crate::components::button::{Button, ButtonSize, ButtonVariant};

use self::parts::activity_model::{
    ActivityDay, ActivityEvent, ActivityKind, TASK_HISTORY, change_of, comment_of, days_of,
    kind_of, newest_first,
};
use self::parts::event_parts::{ActorName, ChangeDetail, EventGlyph, sentence_of};
use self::parts::motion_parts::{RollingCount, height_presence_of};
use self::parts::time::clock_of;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum FilterId {
    Properties,
    People,
    Schedule,
    Comments,
}

#[derive(Clone, Copy, PartialEq)]
struct Filter {
    id: FilterId,
    label: &'static str,
}

const FILTERS: [Filter; 4] = [
    Filter {
        id: FilterId::Properties,
        label: "Properties",
    },
    Filter {
        id: FilterId::People,
        label: "People",
    },
    Filter {
        id: FilterId::Schedule,
        label: "Schedule",
    },
    Filter {
        id: FilterId::Comments,
        label: "Comments",
    },
];

const ALL_FILTERS: [FilterId; 4] = [
    FilterId::Properties,
    FilterId::People,
    FilterId::Schedule,
    FilterId::Comments,
];

const CHIP: &str = "text-muted-foreground hover:bg-foreground/[0.04] hover:text-foreground focus-visible:ring-ring/25 inline-flex h-7 cursor-pointer items-center gap-1.5 rounded-full px-2.5 text-xs font-medium transition-[color,background-color,scale] duration-150 ease-(--ease-out-strong) outline-none focus-visible:ring-[3px] active:scale-[0.97]";

const CHIP_ACTIVE: &str = "bg-foreground/[0.06] text-foreground hover:bg-foreground/[0.08]";

const EMPTY: &str = "hairline-border border-foreground/20 mt-3 flex flex-col items-center gap-2 rounded-xl border-dashed px-4 py-5 text-center";

fn filter_of_kind(kind: ActivityKind) -> FilterId {
    match kind {
        ActivityKind::Created => FilterId::Properties,
        ActivityKind::Status => FilterId::Properties,
        ActivityKind::Priority => FilterId::Properties,
        ActivityKind::Label => FilterId::Properties,
        ActivityKind::Assignee => FilterId::People,
        ActivityKind::Estimate => FilterId::Schedule,
        ActivityKind::Due => FilterId::Schedule,
        ActivityKind::Comment => FilterId::Comments,
    }
}

fn filter_of(event: &ActivityEvent) -> FilterId {
    let kind = kind_of(event);
    filter_of_kind(kind)
}

fn count_of(filter: FilterId) -> usize {
    let events = TASK_HISTORY.iter();
    let matching = events.filter(|event| filter_of(event) == filter);
    matching.count()
}

fn toggled(active: &[FilterId], filter: FilterId) -> Vec<FilterId> {
    let is_active = active.contains(&filter);
    if is_active {
        let kept = active.iter().filter(|current| **current != filter);
        return kept.copied().collect();
    }
    let mut next = active.to_vec();
    next.push(filter);
    next
}

fn is_shown(event: &ActivityEvent, active: &[FilterId]) -> bool {
    let filter = filter_of(event);
    active.contains(&filter)
}

fn shown_events_of(active: &[FilterId]) -> Vec<ActivityEvent> {
    let mut events = TASK_HISTORY.to_vec();
    events.retain(|event| is_shown(event, active));
    events
}

fn days_shown_of(events: &[ActivityEvent]) -> Vec<ActivityDay> {
    let newest = newest_first(events);
    days_of(&newest)
}

fn chip_class_of(is_active: bool) -> String {
    if is_active {
        return cn(&[CHIP, CHIP_ACTIVE]);
    }
    cn(&[CHIP])
}

#[component]
fn FilterChip(filter: Filter, active: Signal<Vec<FilterId>>) -> Element {
    let mut active = active;
    let is_active = active.read().contains(&filter.id);
    let toggle = move |_| {
        let next = toggled(&active.peek(), filter.id);
        active.set(next);
    };
    rsx! {
        button {
            r#type: "button",
            aria_pressed: is_active.to_string(),
            onclick: toggle,
            class: chip_class_of(is_active),
            "{filter.label}"
            span { class: "text-muted-foreground tabular-nums", {count_of(filter.id).to_string()} }
        }
    }
}

#[component]
fn FeedRow(event: ActivityEvent, presence: PresenceRow, motion: PresenceMotion) -> Element {
    let presence = use_row_presence(presence, motion);
    let detail = change_of(&event);
    let comment = comment_of(&event);
    rsx! {
        li {
            class: "overflow-hidden",
            style: presence.style(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |mounted| presence.on_mounted(mounted),
            div { class: "flex gap-3 py-1.5",
                EventGlyph { kind: kind_of(&event) }
                div { class: "min-w-0 flex-1 pt-0.5",
                    p { class: "text-muted-foreground text-[13px] leading-5",
                        ActorName { actor_id: event.actor_id }
                        " "
                        {sentence_of(&event)}
                        time {
                            datetime: event.at,
                            class: "ms-2 text-xs tabular-nums",
                            {clock_of(event.at)}
                        }
                    }
                    if let Some(change) = detail {
                        ChangeDetail { change, class: "mt-1" }
                    }
                    if let Some(body) = comment {
                        p { class: "mt-1 text-[13px] leading-5", "{body}" }
                    }
                }
            }
        }
    }
}

#[component]
fn DayGroup(day: ActivityDay, presence: PresenceRow, motion: PresenceMotion) -> Element {
    let presence = use_row_presence(presence, motion);
    let list = use_presence_list(
        &day.events,
        |event: &ActivityEvent| event.id,
        PresenceMode::Sync,
    );
    let rows = list.rows();
    rsx! {
        li {
            class: "overflow-hidden",
            style: presence.style(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |mounted| presence.on_mounted(mounted),
            h4 { class: "text-muted-foreground pt-3 pb-1 text-xs font-medium", "{day.label}" }
            ul {
                for row in rows {
                    FeedRow {
                        key: "{row.key}",
                        event: row.item,
                        presence: row.presence,
                        motion,
                    }
                }
            }
        }
    }
}

/// A task's activity grouped by day, newest first, with chips that hide or
/// show each kind of event; the rows open and close as the filters change.
#[component]
pub fn Activity02() -> Element {
    let mut active = use_signal(|| ALL_FILTERS.to_vec());
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = height_presence_of(should_reduce_motion());
    let shown = shown_events_of(&active.read());
    let shown_count = shown.len();
    let is_empty = shown.is_empty();
    let days = days_shown_of(&shown);
    let day_list = use_presence_list(
        &days,
        |day: &ActivityDay| day.key.clone(),
        PresenceMode::Sync,
    );
    let day_rows = day_list.rows();
    let empty = use_presence(is_empty, motion);
    let total = TASK_HISTORY.len();
    rsx! {
        section { aria_label: "Activity", class: "w-full max-w-md",
            header { class: "flex items-baseline justify-between gap-3",
                h3 { class: "text-sm font-medium", "Activity" }
                p { class: "text-muted-foreground text-xs",
                    RollingCount { value: shown_count }
                    " of {total} shown"
                }
            }
            div {
                role: "group",
                aria_label: "Kinds of activity to show",
                class: "mt-3 flex flex-wrap gap-1",
                for filter in FILTERS {
                    FilterChip { key: "{filter.label}", filter, active }
                }
            }
            ul { class: "mt-1",
                for row in day_rows {
                    DayGroup {
                        key: "{row.key}",
                        day: row.item,
                        presence: row.presence,
                        motion,
                    }
                }
            }
            if empty.is_mounted() {
                div {
                    class: "overflow-hidden",
                    style: empty.style(),
                    "data-ndekoui-presence": empty.mark(),
                    onmounted: move |mounted| empty.on_mounted(mounted),
                    div { class: EMPTY,
                        p { class: "text-muted-foreground text-[13px]",
                            "No activity matches these filters"
                        }
                        Button {
                            variant: ButtonVariant::Outline,
                            size: ButtonSize::Sm,
                            onclick: move |_| active.set(ALL_FILTERS.to_vec()),
                            "Show everything"
                        }
                    }
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
