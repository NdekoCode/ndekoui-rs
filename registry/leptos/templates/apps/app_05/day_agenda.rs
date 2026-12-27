use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::MapPinIcon;

use crate::components::ui::popover::{OpenChangeReason, Popover, PopoverTrigger};

use super::data::{CALENDARS, TODAY};
use super::dates::{clock_of, date_of, long_date_of, short_weekday_of};
use super::event_details::EventDetails;
use super::model::Event;
use super::store::{Store, act};

const STRIP_DAY: &str = "relative flex h-14 min-w-0 cursor-pointer flex-col items-center justify-center gap-0.5 rounded-xl text-xs outline-none transition-[background-color,scale] duration-150 active:scale-[0.97] motion-reduce:active:scale-100 focus-visible:ring-[3px] focus-visible:ring-ring/40";

const ROW: &str = "hover:bg-foreground/[0.04] data-popup-open:bg-foreground/[0.05] flex min-h-14 w-full cursor-pointer items-stretch gap-3 rounded-xl px-2 py-2 text-start outline-none transition-colors duration-150 focus-visible:ring-[3px] focus-visible:ring-ring/40";

const DAYS_AHEAD: i32 = 7;

fn strip_tone_of(is_chosen: bool, is_today: bool) -> &'static str {
    match (is_chosen, is_today) {
        (true, _) => "bg-primary text-primary-foreground",
        (false, true) => "text-primary-ink bg-primary/10",
        (false, false) => "hover:bg-foreground/[0.05]",
    }
}

fn heading_of(day: i32) -> String {
    let date = long_date_of(day);
    match day - TODAY {
        0 => format!("Today, {date}"),
        1 => format!("Tomorrow, {date}"),
        _ => date,
    }
}

fn row_face(event: Event) -> impl IntoView {
    let color = CALENDARS[event.calendar].color;
    let has_place = !event.place.is_empty();
    let place = has_place.then(|| {
        view! {
            <span class="text-muted-foreground flex min-w-0 items-center gap-1 text-xs leading-5">
                <MapPinIcon class="size-3 shrink-0" />
                <span class="truncate">{event.place}</span>
            </span>
        }
    });
    view! {
        <span class="text-muted-foreground flex w-10 shrink-0 flex-col text-xs leading-5 tabular-nums">
            <span class="text-foreground">{clock_of(event.start)}</span>
            <span>{clock_of(event.end)}</span>
        </span>
        <span
            aria-hidden="true"
            class="w-1 shrink-0 rounded-full"
            style=format!("background-color:{color}")
        ></span>
        <span class="flex min-w-0 flex-1 flex-col">
            <span class="truncate text-sm font-medium">{event.title}</span>
            {place}
        </span>
    }
}

#[component]
fn AgendaRow(store: Store, id: u32) -> impl IntoView {
    let is_open = Memo::new(move |_| store.with(|agenda| agenda.open == Some(id)));
    let event = Memo::new(move |_| store.with(|agenda| agenda.event(id).cloned()));
    let face = move || event.get().map(row_face);
    let change = move |(is_open, _): (bool, OpenChangeReason)| {
        act(store, |agenda| agenda.set_open(id, is_open));
    };
    view! {
        <li>
            <Popover open=is_open on_open_change=change>
                <PopoverTrigger class=ROW>{face}</PopoverTrigger>
                <EventDetails store=store id=id />
            </Popover>
        </li>
    }
}

#[component]
fn AgendaDay(store: Store, day: i32) -> impl IntoView {
    let ids = Memo::new(move |_| {
        let events = store.with(|agenda| agenda.events_on(day));
        let ids = events.iter().map(|event| event.id);
        ids.collect::<Vec<u32>>()
    });
    let nothing = || {
        view! { <p class="text-muted-foreground px-2 py-2 text-[13px]">"Nothing planned."</p> }
    };
    view! {
        <section class="flex flex-col gap-0.5">
            <h2 class="bg-background text-muted-foreground sticky top-0 z-10 px-2 py-1.5 text-xs font-medium">
                {heading_of(day)}
            </h2>
            <Show when=move || ids.with(|ids| !ids.is_empty()) fallback=nothing>
                <ul class="flex flex-col">
                    <For
                        each=move || ids.get()
                        key=|id| *id
                        children=move |id| view! { <AgendaRow store=store id=id /> }
                    />
                </ul>
            </Show>
        </section>
    }
}

fn strip_day(store: Store, day: i32) -> impl IntoView {
    let is_chosen = Memo::new(move |_| store.with(|agenda| agenda.day == day));
    let has_events = Memo::new(move |_| store.with(|agenda| agenda.has_events_on(day)));
    view! {
        <button
            type="button"
            aria-label=long_date_of(day)
            aria-pressed=move || is_chosen.get().to_string()
            class=move || cn(&[STRIP_DAY, strip_tone_of(is_chosen.get(), day == TODAY)])
            on:click=move |_| act(store, |agenda| agenda.go_to(day))
        >
            <span>{short_weekday_of(day)}</span>
            <span class="text-[15px] font-medium tabular-nums">{date_of(day).day}</span>
            <Show when=move || has_events.get()>
                <span class="absolute bottom-1 size-1 rounded-full bg-current opacity-60"></span>
            </Show>
        </button>
    }
}

#[component]
pub fn DayAgenda(store: Store) -> impl IntoView {
    let week = Memo::new(move |_| store.with(|agenda| agenda.week()));
    let days = Memo::new(move |_| {
        let first = store.with(|agenda| agenda.day);
        (first..first + DAYS_AHEAD).collect::<Vec<i32>>()
    });
    view! {
        <div class="flex min-h-0 flex-1 flex-col">
            <div
                role="group"
                aria-label="Days of this week"
                class="grid shrink-0 grid-cols-7 gap-0.5 px-2 pb-2"
            >
                <For
                    each=move || week.get()
                    key=|day| *day
                    children=move |day| strip_day(store, day)
                />
            </div>
            <div class="flex min-h-0 flex-1 flex-col gap-3 overflow-y-auto px-2 pb-6">
                <For
                    each=move || days.get()
                    key=|day| *day
                    children=move |day| view! { <AgendaDay store=store day=day /> }
                />
            </div>
        </div>
    }
}
