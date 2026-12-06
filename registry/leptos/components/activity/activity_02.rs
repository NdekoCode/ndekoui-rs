use leptos::prelude::*;
use ndekoui_leptos::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_presence, use_presence_list, use_row_presence,
};
use ndekoui_leptos::{cn, use_prefers_reduced_motion};

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use super::parts::activity_model::{
    ActivityDay, ActivityEvent, ActivityKind, TASK_HISTORY, change_of, comment_of, days_of,
    kind_of, newest_first,
};
use super::parts::event_parts::{ActorName, ChangeDetail, EventGlyph, sentence_of};
use super::parts::motion_parts::{RollingCount, height_presence_of};
use super::parts::time::clock_of;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum FilterId {
    Properties,
    People,
    Schedule,
    Comments,
}

#[derive(Clone, Copy)]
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

fn events_in(days: &[ActivityDay], key: &str) -> Option<Vec<ActivityEvent>> {
    let mut candidates = days.iter();
    let day = candidates.find(|day| day.key == key)?;
    Some(day.events.clone())
}

/// A day on its way out keeps the events it showed last.
fn held_events_of(
    previous: Option<&Vec<ActivityEvent>>,
    found: Option<Vec<ActivityEvent>>,
) -> Vec<ActivityEvent> {
    if let Some(events) = found {
        return events;
    }
    previous.cloned().unwrap_or_default()
}

#[component]
fn FilterChip(filter: Filter, active: RwSignal<Vec<FilterId>>) -> impl IntoView {
    let is_active = Signal::derive(move || active.with(|active| active.contains(&filter.id)));
    let pressed = move || is_active.get().to_string();
    let classes = move || chip_class_of(is_active.get());
    let toggle = move |_| active.update(|current| *current = toggled(current, filter.id));
    view! {
        <button type="button" aria-pressed=pressed on:click=toggle class=classes>
            {filter.label}
            <span class="text-muted-foreground tabular-nums">{count_of(filter.id)}</span>
        </button>
    }
}

#[component]
fn FeedRow(
    event: ActivityEvent,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    let detail =
        change_of(&event).map(|change| view! { <ChangeDetail change=change class="mt-1" /> });
    let comment =
        comment_of(&event).map(|body| view! { <p class="mt-1 text-[13px] leading-5">{body}</p> });
    view! {
        <li class="overflow-hidden" style=move || presence.style() node_ref=presence.node()>
            <div class="flex gap-3 py-1.5">
                <EventGlyph kind=kind_of(&event) />
                <div class="min-w-0 flex-1 pt-0.5">
                    <p class="text-muted-foreground text-[13px] leading-5">
                        <ActorName actor_id=event.actor_id />
                        " "
                        {sentence_of(&event)}
                        <time datetime=event.at class="ms-2 text-xs tabular-nums">
                            {clock_of(event.at)}
                        </time>
                    </p>
                    {detail}
                    {comment}
                </div>
            </div>
        </li>
    }
}

#[component]
fn DayGroup(
    day: ActivityDay,
    #[prop(into)] days: Signal<Vec<ActivityDay>>,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    let key = day.key;
    let events = Memo::new(move |previous: Option<&Vec<ActivityEvent>>| {
        let found = days.with(|days| events_in(days, &key));
        held_events_of(previous, found)
    });
    let rows = use_presence_list(events, |event: &ActivityEvent| event.id, PresenceMode::Sync);
    view! {
        <li class="overflow-hidden" style=move || presence.style() node_ref=presence.node()>
            <h4 class="text-muted-foreground pt-3 pb-1 text-xs font-medium">{day.label}</h4>
            <ul>
                <For each=move || rows.rows() key=|row| row.key let:row>
                    <FeedRow event=row.item presence=row.presence motion=motion />
                </For>
            </ul>
        </li>
    }
}

/// A task's activity grouped by day, newest first, with chips that hide or
/// show each kind of event; the rows open and close as the filters change.
#[component]
pub fn Activity02() -> impl IntoView {
    let active = RwSignal::new(ALL_FILTERS.to_vec());
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = Signal::derive(move || height_presence_of(should_reduce_motion.get()));
    let shown = Memo::new(move |_| active.with(|active| shown_events_of(active)));
    let shown_count = Signal::derive(move || shown.with(Vec::len));
    let is_empty = Signal::derive(move || shown.with(Vec::is_empty));
    let days = Memo::new(move |_| shown.with(|events| days_shown_of(events)));
    let day_rows = use_presence_list(
        days,
        |day: &ActivityDay| day.key.clone(),
        PresenceMode::Sync,
    );
    let empty = use_presence(is_empty, motion);
    let total = TASK_HISTORY.len();
    let show_everything = move |_| active.set(ALL_FILTERS.to_vec());
    let chips = FILTERS
        .into_iter()
        .map(|filter| view! { <FilterChip filter=filter active=active /> })
        .collect_view();
    view! {
        <section aria-label="Activity" class="w-full max-w-md">
            <header class="flex items-baseline justify-between gap-3">
                <h3 class="text-sm font-medium">"Activity"</h3>
                <p class="text-muted-foreground text-xs">
                    <RollingCount value=shown_count />
                    " of "
                    {total}
                    " shown"
                </p>
            </header>
            <div role="group" aria-label="Kinds of activity to show" class="mt-3 flex flex-wrap gap-1">
                {chips}
            </div>
            <ul class="mt-1">
                <For each=move || day_rows.rows() key=|row| row.key.clone() let:row>
                    <DayGroup day=row.item days=days presence=row.presence motion=motion />
                </For>
            </ul>
            <Show when=move || empty.is_mounted()>
                <div class="overflow-hidden" style=move || empty.style() node_ref=empty.node()>
                    <div class=EMPTY>
                        <p class="text-muted-foreground text-[13px]">
                            "No activity matches these filters"
                        </p>
                        <Button
                            variant=ButtonVariant::Outline
                            size=ButtonSize::Sm
                            on_click=show_everything
                        >
                            "Show everything"
                        </Button>
                    </div>
                </div>
            </Show>
        </section>
    }
}
