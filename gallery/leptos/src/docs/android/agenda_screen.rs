//! The agenda app of the Android examples, as
//! `app/docs/android/agenda-screen.tsx` draws it: a week of days to pick,
//! with the events of the chosen one.

use leptos::prelude::*;

use crate::components::ui::chip::Chip;
use crate::components::ui::toggle_group::{ToggleGroup, ToggleGroupItem};

struct AgendaEvent {
    start: &'static str,
    duration: &'static str,
    title: &'static str,
    place: &'static str,
    is_now: bool,
}

struct Day {
    id: &'static str,
    letter: &'static str,
    date: u32,
    name: &'static str,
    events: &'static [AgendaEvent],
}

const MONDAY: &[AgendaEvent] = &[AgendaEvent {
    start: "10:00",
    duration: "1 h",
    title: "Week planning",
    place: "Room 2",
    is_now: false,
}];

const WEDNESDAY: &[AgendaEvent] = &[
    AgendaEvent {
        start: "10:00",
        duration: "30 min",
        title: "Hiring sync",
        place: "Video call",
        is_now: false,
    },
    AgendaEvent {
        start: "14:00",
        duration: "1 h 30",
        title: "Roadmap planning",
        place: "Room 4",
        is_now: false,
    },
];

const THURSDAY: &[AgendaEvent] = &[
    AgendaEvent {
        start: "9:30",
        duration: "15 min",
        title: "Standup",
        place: "Video call",
        is_now: true,
    },
    AgendaEvent {
        start: "11:00",
        duration: "1 h",
        title: "Design review",
        place: "Room 2",
        is_now: false,
    },
    AgendaEvent {
        start: "13:00",
        duration: "1 h",
        title: "Lunch with Ines Laurent",
        place: "Ground floor café",
        is_now: false,
    },
    AgendaEvent {
        start: "15:30",
        duration: "1 h",
        title: "Sprint review",
        place: "Room 4",
        is_now: false,
    },
];

const FRIDAY: &[AgendaEvent] = &[
    AgendaEvent {
        start: "9:30",
        duration: "15 min",
        title: "Standup",
        place: "Video call",
        is_now: false,
    },
    AgendaEvent {
        start: "16:00",
        duration: "1 h",
        title: "Team retro",
        place: "Room 2",
        is_now: false,
    },
];

const DAYS: [Day; 7] = [
    Day {
        id: "mon",
        letter: "M",
        date: 2,
        name: "Monday",
        events: MONDAY,
    },
    Day {
        id: "tue",
        letter: "T",
        date: 3,
        name: "Tuesday",
        events: &[],
    },
    Day {
        id: "wed",
        letter: "W",
        date: 4,
        name: "Wednesday",
        events: WEDNESDAY,
    },
    Day {
        id: "thu",
        letter: "T",
        date: 5,
        name: "Thursday",
        events: THURSDAY,
    },
    Day {
        id: "fri",
        letter: "F",
        date: 6,
        name: "Friday",
        events: FRIDAY,
    },
    Day {
        id: "sat",
        letter: "S",
        date: 7,
        name: "Saturday",
        events: &[],
    },
    Day {
        id: "sun",
        letter: "S",
        date: 8,
        name: "Sunday",
        events: &[],
    },
];

/// The place of Thursday in `DAYS`: the day the agenda opens on.
const TODAY: usize = 3;

fn index_of_day(id: &str) -> Option<usize> {
    DAYS.iter().position(|day| day.id == id)
}

fn count_label_of(count: usize) -> String {
    if count == 1 {
        return "1 event".to_string();
    }
    format!("{count} events")
}

fn heading_of(day: &Day) -> String {
    let name = day.name;
    let date = day.date;
    format!("{name} {date}")
}

#[component]
fn EventRow(event: &'static AgendaEvent) -> impl IntoView {
    let duration = event.duration;
    let place = event.place;
    let now = event.is_now.then(|| view! { <Chip>"Now"</Chip> });

    view! {
        <li class="flex gap-3">
            <span class="text-muted-foreground w-9 shrink-0 pt-2.5 text-xs tabular-nums">
                {event.start}
            </span>
            <div class="bg-foreground/[0.04] flex min-w-0 flex-1 flex-col gap-0.5 rounded-xl px-3 py-2.5">
                <span class="flex items-center justify-between gap-2">
                    <span class="truncate text-sm font-medium">{event.title}</span>
                    {now}
                </span>
                <span class="text-muted-foreground truncate text-xs">
                    {format!("{duration} · {place}")}
                </span>
            </div>
        </li>
    }
}

#[component]
fn NothingPlanned() -> impl IntoView {
    view! {
        <div class="flex flex-1 flex-col items-center justify-center gap-1 py-10 text-center">
            <span class="text-sm font-medium">"Nothing planned"</span>
            <span class="text-muted-foreground text-xs">"Pick another day to see its events"</span>
        </div>
    }
}

/// The events of a day, or a note when it has none.
fn events_view(day: &'static Day) -> AnyView {
    if day.events.is_empty() {
        return view! { <NothingPlanned /> }.into_any();
    }
    let rows = day
        .events
        .iter()
        .map(|event| view! { <EventRow event=event /> });
    view! { <ul class="flex flex-col gap-2">{rows.collect_view()}</ul> }.into_any()
}

fn day_option(day: &'static Day) -> impl IntoView {
    view! {
        <ToggleGroupItem
            value=day.id
            attr:aria-label=heading_of(day)
            class="data-pressed:text-primary-foreground h-12 min-w-0 flex-1 flex-col gap-0.5 rounded-full px-0"
        >
            <span class="text-[11px] leading-none">{day.letter}</span>
            <span class="text-sm leading-none tabular-nums">{day.date}</span>
        </ToggleGroupItem>
    }
}

#[component]
pub fn AgendaScreen() -> impl IntoView {
    let day_index = RwSignal::new(TODAY);
    let day = move || &DAYS[day_index.get()];
    let pressed = Signal::derive(move || Some(vec![day().id.to_string()]));
    let select_day = move |values: Vec<String>| {
        let next = values.first().and_then(|id| index_of_day(id));
        let Some(next) = next else {
            return;
        };
        day_index.set(next);
    };
    let options = move || DAYS.iter().map(day_option).collect_view();

    view! {
        <div class="flex flex-1 flex-col gap-4 px-4 pt-3 pb-4">
            <div class="flex flex-col gap-0.5">
                <span class="text-muted-foreground text-xs">"November 2026"</span>
                <p class="text-2xl font-semibold">"Agenda"</p>
            </div>
            <ToggleGroup
                travel=true
                attr:aria-label="Day"
                value=pressed
                on_value_change=select_day
                indicator_class="bg-primary"
                class="w-full justify-between"
            >
                {options}
            </ToggleGroup>
            <div class="flex items-baseline justify-between gap-2">
                <span class="text-sm font-medium">{move || heading_of(day())}</span>
                <span class="text-muted-foreground text-xs">
                    {move || count_label_of(day().events.len())}
                </span>
            </div>
            {move || events_view(day())}
        </div>
    }
}
